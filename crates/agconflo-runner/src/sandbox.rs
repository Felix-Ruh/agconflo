//! The sandbox: the containers a run's tool steps are performed in, reached
//! through the `docker` command, one for each container name each run uses, made
//! at its first step, locked down as granted, and removed with its run or the sandbox.

use std::collections::BTreeMap;
use std::fmt;
use std::io::{Read, Write};
use std::net::IpAddr;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::time::{Duration, Instant};

use crate::grants::{CommandLimits, Docker, Folder, Grants, Secret, Setting, View};

/// The label every container a run makes carries, with the run's record file
/// as its value.
pub(crate) const LABEL: &str = "agconflo.record";

/// The label every container carries with its container name as its value.
const CONTAINER_LABEL: &str = "agconflo.container";

/// The container name a step runs in when it is asked for with none.
pub const SHARED: &str = "tools";

/// The user and group a container's own process runs as when its steps run
/// as root.
const OWN_USER_BESIDE_ROOT: &str = "65534:65534";

/// Where each granted secret a container holds is mounted, under its name.
const SECRETS: &str = "/run/secrets";

/// The variables a container is given the grants' proxy in.
pub(crate) const PROXY_VARIABLES: [&str; 4] =
    ["HTTP_PROXY", "HTTPS_PROXY", "http_proxy", "https_proxy"];

/// The variables a container is given the names it reaches directly in, past the proxy.
pub(crate) const DIRECT_VARIABLES: [&str; 2] = ["NO_PROXY", "no_proxy"];

/// Where the grants' trust file is mounted in each container.
const TRUST: &str = "/etc/agconflo/trust.pem";

/// The label every Docker engine carries with its container's name as its
/// value.
const ENGINE_LABEL: &str = "agconflo.engine";

/// The time a Docker engine is given to answer once started.
const ENGINE_WAIT: Duration = Duration::from_secs(120);

/// The annotation of a saved image's index that a loading engine names the
/// image by.
const IMAGE_NAME: &str = "io.containerd.image.name";

/// The script each step runs in: the command `$3` with any further arguments, held to `$1`
/// seconds, its output to standard output, cut in its middle past `$2` bytes; to standard error
/// [`ENDED`] once it ended, and last its status, the bytes cut and whether `/tmp` was full.
// @The command under timeout and how it ended told on standard error,TRACE_SANDBOX_WRAPPER,trace,[],[DEC_COMMAND_WRAPPED, DEC_COMMAND_END_TOLD, DEC_OUTPUT_KEEPS_BOTH_ENDS, DEC_TMP_LIMITED_BY_GRANTS]
const WRAPPER: &str = r#"T=$1 L=$2 C=$3; shift 3
timeout -s KILL "$T" sh -c 'sh -c "$0" sh "$@" 3>&-; S=$?; echo ended >&3; exit $S' "$C" "$@" 3>&2 >/tmp/out 2>&1
S=$? K=0 F=0
kill -KILL -1 2>/dev/null
N=$(wc -c </tmp/out)
if [ "$N" -le "$L" ]; then cat /tmp/out; else K=$((N - L)); H=$((L / 2)); head -c "$H" /tmp/out; printf "\n[%d bytes cut]\n" "$K"; tail -c $((L - H)) /tmp/out; fi
if set -- $(df -P /tmp 2>/dev/null | tail -n 1) && [ "${4:-1}" = 0 ]; then F=1; printf "\n[/tmp is full: what the command printed may have been lost]\n"; fi
rm -f /tmp/out
echo "$S $K $F" >&2"#;

/// The line [`WRAPPER`] writes to standard error once a command came to its end.
const ENDED: &str = "ended";

/// A read step's command: the file named by its argument, to standard output.
const READ: &str = r#"cat -- "$1""#;

/// A write step's command: the folders the file named by its argument lies
/// in made, and the file replaced by standard input.
const WRITE: &str = r#"mkdir -p -- "$(dirname -- "$1")" && cat > "$1""#;

/// The container engine's own failure, told apart from any step's: its
/// message.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EngineFailure {
    /// What the engine, or the `docker` command, said.
    pub message: String,
}

impl fmt::Display for EngineFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "the container engine failed: {}", self.message)
    }
}

impl std::error::Error for EngineFailure {}

/// Why the grants' image cannot be used for a run's tool steps.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum NotReady {
    /// The image is not present, and is not pulled.
    Absent {
        /// The image, as the grants name it.
        image: String,
    },
    /// The image holds no `sh`.
    NoShell {
        /// The image, as the grants name it.
        image: String,
    },
    /// The image holds no `timeout`.
    NoTimeout {
        /// The image, as the grants name it.
        image: String,
    },
    /// The engine has no runtime of the name the grants' Docker engine runs
    /// under.
    NoRuntime {
        /// The runtime, as the grants name it.
        runtime: String,
    },
    /// The engine keeps images in Docker's classic store, where an image
    /// saved loses the digest it was pulled by.
    ClassicStore,
    /// The engine could not be asked.
    Engine(EngineFailure),
}

impl fmt::Display for NotReady {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Absent { image } => write!(
                f,
                "the image {image} is not present, and is never pulled; pull it with docker pull {image}"
            ),
            Self::NoShell { image } => {
                write!(f, "the image {image} holds no sh, which every step runs in")
            }
            Self::NoTimeout { image } => write!(
                f,
                "the image {image} holds no timeout, which every step's command runs under"
            ),
            Self::NoRuntime { runtime } => write!(
                f,
                "the container engine has no runtime {runtime}, which the grants' Docker engine runs under; docker info lists those it has"
            ),
            Self::ClassicStore => f.write_str(
                "the container engine keeps its images in Docker's classic store, which saves an image without the digest it was pulled by, so none can be loaded into the grants' Docker engine under its reference; turn on the containerd image store",
            ),
            Self::Engine(failure) => failure.fmt(f),
        }
    }
}

impl std::error::Error for NotReady {}

/// What a step's command came to: its exit status and its output, standard
/// output and errors together, cut to the grants' limit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Done {
    /// The command's exit status: 137 for one ended by its time limit.
    pub status: i32,
    /// What it printed, a character broken by a cut replaced.
    pub output: String,
    /// What stopped the command before it came to its end, in words, or `None`
    /// for one that ended by itself.
    pub stopped: Option<String>,
    /// Why `output` is not all the command printed, in words, or `None` where
    /// it is.
    pub lost: Option<String>,
}

impl Done {
    /// A command that ended by itself with `status`, all it printed `output`.
    pub fn ended(status: i32, output: impl Into<String>) -> Self {
        Self {
            status,
            output: output.into(),
            stopped: None,
            lost: None,
        }
    }
}

/// Where a step is performed: the container it runs in, by name, the image
/// that container is made from, the run it is performed for, and how that
/// container sees the granted folders its tool names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Environment<'e> {
    /// The container's name.
    pub container: &'e str,
    /// The image it is made from.
    pub image: &'e str,
    /// The record file of the run the step belongs to, whose containers it uses.
    pub run: &'e Path,
    /// Each granted folder seen otherwise than granted, by its name.
    pub folders: &'e BTreeMap<String, View>,
    /// The granted secrets mounted in it, by their names.
    pub secrets: &'e [String],
    /// Whether it asks for the network the grants grant.
    pub network: bool,
    /// Whether it asks for the Docker engine the grants give.
    pub docker: bool,
    /// The settings its step's command is handed, each as a variable of its name.
    pub settings: &'e [Setting],
}

/// No folder seen otherwise than granted.
static AS_GRANTED: BTreeMap<String, View> = BTreeMap::new();

impl<'e> Environment<'e> {
    /// The container `container`, of `image`, of the run whose record file is
    /// `run`, seeing every granted folder as granted, holding no secret and
    /// asking for no network and no Docker engine.
    pub fn new(container: &'e str, image: &'e str, run: &'e Path) -> Self {
        Self {
            container,
            image,
            run,
            folders: &AS_GRANTED,
            secrets: &[],
            network: false,
            docker: false,
            settings: &[],
        }
    }

    /// The same environment, seeing each folder `folders` names as it says.
    pub fn seeing(self, folders: &'e BTreeMap<String, View>) -> Self {
        Self { folders, ..self }
    }

    /// The same environment, holding the granted secrets `secrets` names.
    pub fn holding(self, secrets: &'e [String]) -> Self {
        Self { secrets, ..self }
    }

    /// The same environment, asking for the network where `network` says so.
    pub fn online(self, network: bool) -> Self {
        Self { network, ..self }
    }

    /// The same environment, asking for a Docker engine where `docker` says so.
    pub fn with_engine(self, docker: bool) -> Self {
        Self { docker, ..self }
    }

    /// The same environment, its step's command handed `settings`.
    pub fn given(self, settings: &'e [Setting]) -> Self {
        Self { settings, ..self }
    }
}

/// What a sandbox made beside its containers, removed after them in the
/// reverse of the order it was made in.
#[derive(Debug)]
enum Beside {
    /// A Docker engine's container, by its id.
    Engine(String),
    /// A network, by its name.
    Network(String),
    /// A volume, by its name.
    Volume(String),
    /// The folder holding an engine's data, which is that engine's image's to
    /// remove, as it is root's.
    Storage {
        /// The folder the grants name.
        within: PathBuf,
        /// The engine's own in it.
        name: String,
        /// The engine's image.
        image: String,
    },
}

/// A Docker engine beside a container: its container's name, the network it
/// shares with that container, and the volume that is both their `/tmp`.
struct Engine {
    name: String,
    network: String,
    volume: String,
}

/// One container a sandbox made: the id of the run it was made for, its name,
/// and its id.
#[derive(Debug)]
struct Made {
    run: String,
    name: String,
    id: String,
}

/// The containers a run's tool steps are performed in, each made at the first
/// step asked for in it and all removed when this is dropped.
#[derive(Debug)]
pub struct Sandbox {
    image: String,
    folders: Vec<Folder>,
    network: bool,
    proxy: Option<String>,
    hosts: Vec<(String, IpAddr)>,
    trust: Option<PathBuf>,
    secrets: Vec<Secret>,
    limits: CommandLimits,
    docker: Option<Docker>,
    label: String,
    record: PathBuf,
    user: (u32, u32),
    env: Vec<(String, String)>,
    containers: Vec<Made>,
    beside: Vec<(String, Beside)>,
    cleared: bool,
}

impl Sandbox {
    /// A sandbox for the run whose record file is `record`, as `grants`
    /// grant it. Nothing is made until a step is asked for.
    pub fn new(grants: &Grants, record: &Path) -> Self {
        Self {
            image: grants.image().to_owned(),
            folders: grants.folders().to_vec(),
            network: grants.network(),
            proxy: grants.proxy().map(str::to_owned),
            hosts: grants.hosts().to_vec(),
            trust: grants.trust().map(Path::to_owned),
            secrets: grants.secrets().to_vec(),
            limits: grants.limits(),
            docker: grants.docker().cloned(),
            label: label(record),
            record: record.to_owned(),
            user: step_ids(),
            env: Vec::new(),
            containers: Vec::new(),
            beside: Vec::new(),
            cleared: false,
        }
    }

    /// The same sandbox, running `docker` with `name` set to `value`.
    #[cfg(test)]
    pub(crate) fn with_env(mut self, name: &str, value: &str) -> Self {
        self.env.push((name.to_owned(), value.to_owned()));
        self
    }

    /// The same sandbox, running its steps as `user` and `group`.
    #[cfg(test)]
    pub(crate) fn with_user(mut self, user: u32, group: u32) -> Self {
        self.user = (user, group);
        self
    }

    /// The first container made for the run, if one has been.
    #[cfg(test)]
    pub(crate) fn container(&self) -> Option<&str> {
        self.containers.first().map(|made| made.id.as_str())
    }

    /// The first container of the name `container` made, if one has been.
    #[cfg(test)]
    pub(crate) fn container_named(&self, container: &str) -> Option<&str> {
        self.containers
            .iter()
            .find(|made| made.name == container)
            .map(|made| made.id.as_str())
    }

    /// Nothing, or why the grants' image cannot be used, as [`Sandbox::ready_image`]
    /// says.
    pub fn ready(&self) -> Result<(), NotReady> {
        self.ready_image(&self.image)
    }

    /// Nothing, or why `image` cannot be used: absent, holding no `sh` or no
    /// `timeout`, or the engine not reached. The image is never pulled, and
    /// nothing is made but one short container of the image's own, removed as
    /// it ends.
    // @An image found present with sh and timeout and never pulled,IMPL_SANDBOX_READY,impl,[CREQ_SANDBOX_IMAGE_READY, CREQ_SANDBOX_EACH_IMAGE_READY],[DEC_IMAGE_BY_DIGEST_NEVER_PULLED]
    pub fn ready_image(&self, image: &str) -> Result<(), NotReady> {
        let named = image;
        let image = || named.to_owned();
        self.present(named)?;

        let probed = self
            .docker(
                &[
                    "run",
                    "--rm",
                    "--pull",
                    "never",
                    "--network",
                    "none",
                    "--cap-drop",
                    "ALL",
                    "--security-opt",
                    "no-new-privileges",
                    "--entrypoint",
                    "sh",
                    named,
                    "-c",
                    "command -v timeout >/dev/null && echo ready || echo no-timeout",
                ],
                b"",
            )
            .map_err(NotReady::Engine)?;
        match String::from_utf8_lossy(&probed.stdout).trim() {
            "ready" if probed.status.success() => Ok(()),
            "no-timeout" if probed.status.success() => Err(NotReady::NoTimeout { image: image() }),
            "" if matches!(probed.status.code(), Some(126 | 127)) => {
                Err(NotReady::NoShell { image: image() })
            }
            _ => Err(NotReady::Engine(failure(&probed))),
        }
    }

    /// Nothing, or why `image` cannot be used: absent, or the engine not
    /// reached. Nothing is pulled or made.
    fn present(&self, image: &str) -> Result<(), NotReady> {
        let inspected = self
            .docker(&["image", "inspect", "--format", "{{.Id}}", image], b"")
            .map_err(NotReady::Engine)?;
        if inspected.status.success() {
            return Ok(());
        }
        let version = self
            .docker(&["version", "--format", "{{.Server.Version}}"], b"")
            .map_err(NotReady::Engine)?;
        Err(if version.status.success() {
            NotReady::Absent {
                image: image.to_owned(),
            }
        } else {
            NotReady::Engine(failure(&version))
        })
    }

    /// Every reason the Docker engine `docker` grants cannot be made: the
    /// engine out of reach alone, or a runtime it lacks, a store its images
    /// lose their digests in, and each image absent. Nothing is pulled or made.
    // @A Docker engine found makeable without pulling or making anything,IMPL_SANDBOX_DOCKER_READY,impl,[CREQ_SANDBOX_DOCKER_READY],[DEC_IMAGE_BY_DIGEST_NEVER_PULLED, DEC_ENGINE_CONFINED_AS_GRANTED, DEC_ENGINE_IMAGES_LOADED]
    pub fn ready_docker(&self, docker: &Docker) -> Vec<NotReady> {
        let mut faults = Vec::new();
        let version = ["version", "--format", "{{.Server.Version}}"];
        let format = "{{json .DriverStatus}}\n{{range $name, $_ := .Runtimes}}{{$name}}\n{{end}}";
        let listed = match self
            .done(&version)
            .and_then(|_| self.done(&["info", "--format", format]))
        {
            Ok(listed) => String::from_utf8_lossy(&listed.stdout).into_owned(),
            Err(failure) => return vec![NotReady::Engine(failure)],
        };
        let mut lines = listed.lines();
        let store = lines.next().unwrap_or_default();
        if let Some(runtime) = &docker.runtime
            && !lines.any(|name| name.trim() == runtime)
        {
            faults.push(NotReady::NoRuntime {
                runtime: runtime.clone(),
            });
        }
        if !docker.images.is_empty() && !keeps_digests(store) {
            faults.push(NotReady::ClassicStore);
        }
        for image in std::iter::once(&docker.image).chain(&docker.images) {
            match self.present(image) {
                Ok(()) => {}
                Err(why @ NotReady::Engine(_)) => {
                    faults.push(why);
                    break;
                }
                Err(why) => faults.push(why),
            }
        }
        faults
    }

    /// The file at `path`, relative to `/work`: its text as the command's
    /// output, or what `cat` said and its status - in the shared container,
    /// of the grants' image.
    pub fn read(&mut self, path: &str) -> Result<Done, EngineFailure> {
        let (image, record) = (self.image.clone(), self.record.clone());
        self.read_in(shared(&image, &record), path)
    }

    /// The file at `path`, relative to `/work`, replaced by `text` exactly,
    /// with the folders it lies in made first - in the shared container, of
    /// the grants' image.
    pub fn write(&mut self, path: &str, text: &str) -> Result<Done, EngineFailure> {
        let (image, record) = (self.image.clone(), self.record.clone());
        self.write_in(shared(&image, &record), path, text)
    }

    /// `command` run by `sh` in `/work` - in the shared container, of the
    /// grants' image.
    pub fn run(&mut self, command: &str) -> Result<Done, EngineFailure> {
        let (image, record) = (self.image.clone(), self.record.clone());
        self.run_in(shared(&image, &record), command)
    }

    /// [`Sandbox::read`], in `environment`.
    pub fn read_in(
        &mut self,
        environment: Environment<'_>,
        path: &str,
    ) -> Result<Done, EngineFailure> {
        self.step(environment, READ, &[path], b"")
    }

    /// [`Sandbox::write`], in `environment`.
    pub fn write_in(
        &mut self,
        environment: Environment<'_>,
        path: &str,
        text: &str,
    ) -> Result<Done, EngineFailure> {
        self.step(environment, WRITE, &[path], text.as_bytes())
    }

    /// [`Sandbox::run`], in `environment`.
    pub fn run_in(
        &mut self,
        environment: Environment<'_>,
        command: &str,
    ) -> Result<Done, EngineFailure> {
        self.step(environment, command, &[], b"")
    }

    /// `command` run by `sh` in `/work` in `environment`, with `arguments` as
    /// its `$1` onwards, each passed apart and never as part of its text.
    // @A fixed command's arguments passed apart from its text,IMPL_SANDBOX_ARGUMENTS,impl,[CREQ_SANDBOX_ARGUMENTS_APART],[DEC_ARGUMENTS_NAMED_IN_ORDER, DEC_PATHS_AS_ARGUMENTS]
    pub fn run_fixed_in(
        &mut self,
        environment: Environment<'_>,
        command: &str,
        arguments: &[String],
    ) -> Result<Done, EngineFailure> {
        let arguments: Vec<&str> = arguments.iter().map(String::as_str).collect();
        self.step(environment, command, &arguments, b"")
    }

    /// `script` run in the container of `environment`, as its home `/tmp`, with `arguments` as
    /// its `$1` onwards and `input` on its standard input: its status and output, or the
    /// engine's failure, told apart as the decisions its marker names say.
    // @A path as an argument and text as input to the wrapped command,IMPL_SANDBOX_STEP,impl,[CREQ_SANDBOX_PATHS_AS_ARGUMENTS, CREQ_SANDBOX_STEP_USER, CREQ_SANDBOX_TIME_LIMIT, CREQ_SANDBOX_NOTHING_LEFT_RUNNING, CREQ_SANDBOX_OUTPUT_LIMIT, CREQ_SANDBOX_ENGINE_FAILURE_APART, CREQ_SANDBOX_STEP_HOME, CREQ_SANDBOX_TELLS_FULL_TMP, CREQ_SANDBOX_TRUSTS_GRANTED],[DEC_PATHS_AS_ARGUMENTS, DEC_COMMAND_WRAPPED, DEC_STEP_USER_ROOT_INCLUDED, DEC_ENGINE_THROUGH_ITS_COMMAND, DEC_KILLED_WRAPPER_TOLD_BY_ITS_CONTAINER, DEC_STEP_HOME_IN_TMP, DEC_TRUST_MOUNTED_READ_ONLY]
    fn step(
        &mut self,
        environment: Environment<'_>,
        script: &str,
        arguments: &[&str],
        input: &[u8],
    ) -> Result<Done, EngineFailure> {
        let container = self.made(environment)?;
        let user = format!("{}:{}", self.user.0, self.user.1);
        let seconds = self.limits.seconds.to_string();
        let output = self.limits.output.to_string();
        let mut args = vec!["exec", "-i", "-u", &user, "-e", "HOME=/tmp"];
        let trust = format!("SSL_CERT_FILE={TRUST}");
        if self.trust.is_some() {
            args.extend(["-e", &trust]);
        }
        // @Each setting the step is given as a variable of its name,IMPL_SANDBOX_SETTINGS,impl,[CREQ_SANDBOX_HANDS_NAMED_SETTINGS],[DEC_SETTING_AS_AN_ENVIRONMENT_VARIABLE]
        let settings: Vec<String> = environment
            .settings
            .iter()
            .map(|setting| format!("{}={}", setting.name, setting.text))
            .collect();
        for setting in &settings {
            args.extend(["-e", setting]);
        }
        args.extend([
            "-w", "/work", &container, "sh", "-c", WRAPPER, "wrapper", &seconds, &output, script,
        ]);
        args.extend(arguments);
        let done = self.docker(&args, input)?;

        let mut output = String::from_utf8_lossy(&done.stdout).into_owned();
        let stderr = String::from_utf8_lossy(&done.stderr).into_owned();
        let mut lines: Vec<&str> = stderr.lines().collect();
        // @A command stopped and an output not whole told from the wrapper's lines,IMPL_SANDBOX_END_TOLD,impl,[CREQ_SANDBOX_TELLS_A_STOPPED_COMMAND, CREQ_SANDBOX_TELLS_LOST_OUTPUT],[DEC_COMMAND_END_TOLD]
        match lines.pop().and_then(how_it_ended) {
            Some((status, cut, full)) if done.status.success() => {
                let ended = lines.iter().position(|line| *line == ENDED);
                if let Some(at) = ended {
                    lines.remove(at);
                }
                for line in lines {
                    output.push_str(line);
                    output.push('\n');
                }
                let lost = if full {
                    Some("/tmp was full, so what it printed may have been lost".to_owned())
                } else if cut != 0 {
                    Some(format!(
                        "it was cut at the {} bytes the grants let a step give back",
                        self.limits.output
                    ))
                } else {
                    None
                };
                Ok(Done {
                    status,
                    output,
                    stopped: ended.is_none().then(|| {
                        format!(
                            "it was stopped before it came to its end, as the grants' limit of {} seconds stops a longer one",
                            self.limits.seconds
                        )
                    }),
                    lost,
                })
            }
            _ if done.status.code().is_some_and(|code| code > 128) && self.running(&container) => {
                let _ = self.docker(
                    &["exec", "-u", &user, &container, "sh", "-c", "kill -KILL -1"],
                    b"",
                );
                output.push_str(&stderr);
                Ok(Done {
                    status: done.status.code().unwrap_or_default(),
                    output,
                    stopped: Some(
                        "it killed the shell it was run by, so how it ended is not known"
                            .to_owned(),
                    ),
                    lost: Some("it killed the shell that keeps what it printed".to_owned()),
                })
            }
            _ => Err(failure(&done)),
        }
    }

    /// Whether `container` is there and running.
    fn running(&self, container: &str) -> bool {
        self.docker(
            &["inspect", "--format", "{{.State.Running}}", container],
            b"",
        )
        .is_ok_and(|inspected| {
            inspected.status.success()
                && String::from_utf8_lossy(&inspected.stdout).trim() == "true"
        })
    }

    /// The container of `environment`'s run and name, made from its image first
    /// if it has not been, with every container a killed run left under the
    /// same label removed before the first is made.
    // @Leftovers removed before each named container of a run is made locked down,IMPL_SANDBOX_MAKE,impl,[CREQ_SANDBOX_LOCKED_DOWN, CREQ_SANDBOX_REMOVES_LEFTOVERS, CREQ_SANDBOX_CONTAINER_PER_NAME, CREQ_SANDBOX_TMP_LIMIT, CREQ_SANDBOX_NETWORK_WHERE_ASKED],[DEC_CONTAINER_OWN_USER_APART, DEC_GRANTS_NARROW_BY_DEFAULT, DEC_LEFTOVER_CONTAINERS_REMOVED, DEC_ONE_CONTAINER_PER_NAME, DEC_PATHS_IN_GRANTED_FOLDERS, DEC_TMP_LIMITED_BY_GRANTS, DEC_INVOKED_RUN_IN_CONTAINERS_OF_ITS_OWN, DEC_NETWORK_ASKED_BY_THE_TOOL]
    fn made(&mut self, environment: Environment<'_>) -> Result<String, EngineFailure> {
        let run = run_id(environment.run);
        if let Some(made) = self
            .containers
            .iter()
            .find(|made| made.run == run && made.name == environment.container)
        {
            return Ok(made.id.clone());
        }
        if !self.cleared {
            self.clear()?;
            self.cleared = true;
        }

        let label = format!("{LABEL}={}", self.label);
        let named = format!("{CONTAINER_LABEL}={}", environment.container);
        let name = format!("agconflo-{run}-{}", environment.container);
        let folders = self.folder_mounts(&name, &run, environment)?;
        // @An engine made only for a container that asks for one,IMPL_SANDBOX_ENGINE_ASKED,impl,[CREQ_SANDBOX_ENGINE_BESIDE],[DEC_ENGINE_ASKED_BY_THE_TOOL]
        let engine = match self.docker.clone().filter(|_| environment.docker) {
            Some(docker) => {
                Some(self.engine(&name, &run, environment.container, &docker, &folders)?)
            }
            None => None,
        };
        let tmp = format!("/tmp:mode=1777,size={}", self.limits.tmp);
        let online = self.network && environment.network;
        let network = match &engine {
            Some(engine) => engine.network.as_str(),
            None if online => "bridge",
            None => "none",
        };
        let mut mounts = folders;
        mounts.extend(self.trust.as_deref().map(trusted));
        mounts.extend(self.secret_mounts(environment)?);
        mounts.extend(engine.as_ref().map(|engine| tmp_volume(&engine.volume)));
        let host = engine
            .as_ref()
            .map(|engine| format!("DOCKER_HOST=tcp://{}:2375", engine.name));
        let mut args = vec![
            "run",
            "-d",
            "--pull",
            "never",
            "--init",
            "--name",
            &name,
            "--network",
            network,
            "--read-only",
        ];
        if engine.is_none() {
            args.extend(["--tmpfs", &tmp]);
        }
        args.extend([
            "--cap-drop",
            "ALL",
            "--security-opt",
            "no-new-privileges",
            "--label",
            &label,
            "--label",
            &named,
            "--workdir",
            "/work",
        ]);
        if let Some(host) = &host {
            args.extend(["-e", host]);
        }
        let reach = self.reach(engine.as_ref().map(|engine| engine.name.as_str()));
        args.extend(reach.iter().map(String::as_str));
        // The container's own process, as a user its steps are not.
        if self.user.0 == 0 {
            args.extend(["--user", OWN_USER_BESIDE_ROOT]);
        }
        for mount in &mounts {
            args.extend(["--mount", mount]);
        }
        args.extend([environment.image, "sleep", "infinity"]);
        let made = self.docker(&args, b"")?;
        if !made.status.success() {
            return Err(failure(&made));
        }
        let id = String::from_utf8_lossy(&made.stdout).trim().to_owned();
        self.containers.push(Made {
            run,
            name: environment.container.to_owned(),
            id: id.clone(),
        });
        if engine.is_some() && online {
            self.done(&["network", "connect", "bridge", &id])?;
        }
        Ok(id)
    }

    /// The `--mount` value of each granted secret `environment` names, or the
    /// engine's failure naming the first the grants do not give.
    // @Each secret a container holds mounted read-only under its name,IMPL_SANDBOX_SECRETS,impl,[CREQ_SANDBOX_MOUNTS_NAMED_SECRETS],[DEC_TOOL_SECRET_AS_A_MOUNTED_FILE]
    fn secret_mounts(&self, environment: Environment<'_>) -> Result<Vec<String>, EngineFailure> {
        environment
            .secrets
            .iter()
            .map(|name| {
                self.secrets
                    .iter()
                    .find(|secret| secret.name == *name)
                    .map(secret_mount)
                    .ok_or_else(|| EngineFailure {
                        message: format!("the secret {name} is not granted"),
                    })
            })
            .collect()
    }

    /// The engine beside the container `name` (`container` in its manifest) of
    /// the run `run`, made as `docker` grants with `folders` mounted, answering
    /// and holding its images - or the engine's failure, the rest left for the drop.
    // @An engine beside each container on a network of their own and sharing its /tmp,IMPL_SANDBOX_ENGINE,impl,[CREQ_SANDBOX_ENGINE_BESIDE, CREQ_SANDBOX_ENGINE_FAILURE, CREQ_SANDBOX_FOLDER_READ_ONLY, CREQ_SANDBOX_FOLDER_COPY],[DEC_ENGINE_ASKED_BY_THE_TOOL, DEC_ENGINE_CONFINED_AS_GRANTED, DEC_ENGINE_SHARES_TMP]
    fn engine(
        &mut self,
        name: &str,
        run: &str,
        container: &str,
        docker: &Docker,
        folders: &[String],
    ) -> Result<Engine, EngineFailure> {
        let label = format!("{LABEL}={}", self.label);
        let network = name.to_owned();
        self.done(&[
            "network",
            "create",
            "--internal",
            "--label",
            &label,
            &network,
        ])?;
        self.beside
            .push((run.to_owned(), Beside::Network(network.clone())));

        let volume = format!("{name}-tmp");
        let options = format!("o=size={},mode=1777", self.limits.tmp);
        self.done(&[
            "volume",
            "create",
            "--driver",
            "local",
            "--opt",
            "type=tmpfs",
            "--opt",
            "device=tmpfs",
            "--opt",
            &options,
            "--label",
            &label,
            &volume,
        ])?;
        self.beside
            .push((run.to_owned(), Beside::Volume(volume.clone())));

        let engine = format!("agconflo-engine-{run}-{container}");
        let beside = format!("{ENGINE_LABEL}={container}");
        let mut mounts = folders.to_vec();
        mounts.push(tmp_volume(&volume));
        if let Some(within) = &docker.storage {
            mounts.push(self.storage(within, run, &engine, &docker.image)?);
        }
        let mut args = vec![
            "create",
            "--pull",
            "never",
            "--name",
            &engine,
            "--network",
            &network,
            "--label",
            &label,
            "--label",
            &beside,
        ];
        if let Some(runtime) = &docker.runtime {
            args.extend(["--runtime", runtime]);
        }
        if docker.privileged {
            args.push("--privileged");
        }
        for mount in &mounts {
            args.extend(["--mount", mount]);
        }
        args.extend([
            docker.image.as_str(),
            "dockerd",
            "--host=unix:///var/run/docker.sock",
            "--host=tcp://0.0.0.0:2375",
            "--tls=false",
        ]);
        let made = self.done(&args)?;
        let id = String::from_utf8_lossy(&made.stdout).trim().to_owned();
        self.beside
            .push((run.to_owned(), Beside::Engine(id.clone())));
        self.done(&["start", &id])?;
        self.answering(&id, &engine)?;
        for image in &docker.images {
            self.load(&id, &engine, image)?;
        }
        Ok(Engine {
            name: engine,
            network,
            volume,
        })
    }

    /// The folder `engine` of the run `run` keeps its data in, new in `within`, as
    /// a `--mount` value - or the engine's failure. What a killed run's engines
    /// left there is removed first.
    // @An engine's data in a folder of its own where the grants name one,IMPL_SANDBOX_ENGINE_STORAGE,impl,[CREQ_SANDBOX_ENGINE_STORAGE],[DEC_ENGINE_STORAGE_WHERE_GRANTED]
    fn storage(
        &mut self,
        within: &Path,
        run: &str,
        engine: &str,
        image: &str,
    ) -> Result<String, EngineFailure> {
        let refused = |error: std::io::Error| EngineFailure {
            message: format!(
                "the Docker engine {engine} could not be given a folder for its data in {}: {error}",
                within.display()
            ),
        };
        let ours = format!("agconflo-engine-{run}-");
        for entry in std::fs::read_dir(within).map_err(refused)? {
            let name = entry
                .map_err(refused)?
                .file_name()
                .to_string_lossy()
                .into_owned();
            let kept = self.beside.iter().any(
                |(_, made)| matches!(made, Beside::Storage { name: held, .. } if *held == name),
            );
            if name.starts_with(&ours) && !kept {
                self.emptied(within, &name, image)?;
            }
        }
        let own = within.join(engine);
        std::fs::create_dir(&own).map_err(refused)?;
        self.beside.push((
            run.to_owned(),
            Beside::Storage {
                within: within.to_owned(),
                name: engine.to_owned(),
                image: image.to_owned(),
            },
        ));
        Ok(bind(&own, "/var/lib/docker", true))
    }

    /// The folder `name` in `within` removed with all it holds by a confined
    /// one-shot root container of `image`, as its files are not this user's.
    fn emptied(&self, within: &Path, name: &str, image: &str) -> Result<(), EngineFailure> {
        let label = format!("{LABEL}={}", self.label);
        let mounted = bind(within, "/storage", true);
        let gone = format!("/storage/{name}");
        self.done(&[
            "run",
            "--rm",
            "--pull",
            "never",
            "--network",
            "none",
            "--read-only",
            "--user",
            "0:0",
            "--cap-drop",
            "ALL",
            "--cap-add",
            "DAC_OVERRIDE",
            "--cap-add",
            "FOWNER",
            "--security-opt",
            "no-new-privileges",
            "--label",
            &label,
            "--mount",
            &mounted,
            "--entrypoint",
            "rm",
            image,
            "-rf",
            &gone,
        ])
        .map(|_| ())
    }

    /// Nothing once the engine in the container `id`, named `engine`, answers -
    /// or the engine's failure, with the end of its log, once its container has
    /// stopped or the wait for it is over.
    fn answering(&self, id: &str, engine: &str) -> Result<(), EngineFailure> {
        let started = Instant::now();
        loop {
            let asked = self.docker(&["exec", id, "docker", "info", "--format", "{{.ID}}"], b"")?;
            if asked.status.success() {
                return Ok(());
            }
            let running = self.running(id);
            if !running || started.elapsed() > ENGINE_WAIT {
                let logs = self.docker(&["logs", "--tail", "20", id], b"")?;
                let said = format!(
                    "{}{}",
                    String::from_utf8_lossy(&logs.stdout),
                    String::from_utf8_lossy(&logs.stderr)
                );
                let how = if running {
                    format!("did not answer within {} s", ENGINE_WAIT.as_secs())
                } else {
                    "stopped before it answered".to_owned()
                };
                return Err(EngineFailure {
                    message: format!("the Docker engine {engine} {how}: {}", said.trim()),
                });
            }
            std::thread::sleep(Duration::from_millis(250));
        }
    }

    /// `image` loaded from the container engine into the Docker engine in the
    /// container `id`, named `engine`, under the reference it is named by - or
    /// the engine's failure naming the image.
    // @Each image to load saved and loaded under its digest reference,IMPL_SANDBOX_ENGINE_LOAD,impl,[CREQ_SANDBOX_ENGINE_LOADED, CREQ_SANDBOX_ENGINE_FAILURE],[DEC_ENGINE_IMAGES_LOADED]
    fn load(&self, id: &str, engine: &str, image: &str) -> Result<(), EngineFailure> {
        let refused = |what: String| EngineFailure {
            message: format!(
                "the image {image} could not be loaded into the Docker engine {engine}: {what}"
            ),
        };
        let spawn = |args: &[&str]| {
            Command::new("docker")
                .args(args)
                .envs(self.env.iter().map(|(name, value)| (name, value)))
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .spawn()
                .map_err(|error| refused(format!("docker could not be run: {error}")))
        };
        let mut save = spawn(&["save", image])?;
        let mut load = match spawn(&["exec", "-i", id, "docker", "load", "-q"]) {
            Ok(load) => load,
            Err(refusal) => {
                let _ = save.kill();
                let _ = save.wait();
                return Err(refusal);
            }
        };
        drop(save.stdin.take());
        let from = save.stdout.take().expect("a piped standard output");
        let to = load.stdin.take().expect("a piped standard input");
        let copied = named(from, to, image);
        let waited = |child: std::process::Child| {
            child
                .wait_with_output()
                .map_err(|error| refused(format!("docker could not be waited for: {error}")))
        };
        let saved = waited(save)?;
        let loaded = waited(load)?;
        if !saved.status.success() {
            return Err(refused(failure(&saved).message));
        }
        if !loaded.status.success() {
            return Err(refused(failure(&loaded).message));
        }
        copied.map_err(|error| refused(error.to_string()))
    }

    /// `docker run`'s arguments giving a container the grants' proxy in the
    /// variables tools read it from, `engine` among the names reached directly,
    /// and the grants' hosts.
    // @The granted proxy and hosts given to every container,IMPL_SANDBOX_REACH,impl,[CREQ_SANDBOX_STEPS_REACH_AS_GRANTED],[DEC_REACH_IN_THE_GRANTS]
    fn reach(&self, engine: Option<&str>) -> Vec<String> {
        let mut args = Vec::new();
        if let Some(proxy) = &self.proxy {
            let direct = match engine {
                Some(engine) => format!("localhost,127.0.0.1,{engine}"),
                None => "localhost,127.0.0.1".to_owned(),
            };
            for name in PROXY_VARIABLES {
                args.extend(["-e".to_owned(), format!("{name}={proxy}")]);
            }
            for name in DIRECT_VARIABLES {
                args.extend(["-e".to_owned(), format!("{name}={direct}")]);
            }
        }
        for (name, address) in &self.hosts {
            args.extend(["--add-host".to_owned(), format!("{name}={address}")]);
        }
        args
    }

    /// What `docker` run with `args` gave back, or the engine's failure when
    /// it could not be run or did not succeed.
    fn done(&self, args: &[&str]) -> Result<Output, EngineFailure> {
        let output = self.docker(args, b"")?;
        if output.status.success() {
            Ok(output)
        } else {
            Err(failure(&output))
        }
    }

    /// Every container carrying the run's label removed with the volumes its
    /// image declares, then every network and volume carrying the label.
    // @Leftover engines networks and volumes removed by the run's label,IMPL_SANDBOX_CLEAR,impl,[CREQ_SANDBOX_REMOVES_LEFTOVERS, CREQ_SANDBOX_ENGINE_REMOVED],[DEC_LEFTOVER_CONTAINERS_REMOVED]
    fn clear(&self) -> Result<(), EngineFailure> {
        let filter = format!("label={LABEL}={}", self.label);
        let lists: [&[&str]; 3] = [
            &["ps", "-aq", "--no-trunc", "--filter", &filter],
            &["network", "ls", "-q", "--filter", &filter],
            &["volume", "ls", "-q", "--filter", &filter],
        ];
        let removals: [&[&str]; 3] = [
            &["rm", "-f", "-v"],
            &["network", "rm"],
            &["volume", "rm", "-f"],
        ];
        for (list, removal) in lists.into_iter().zip(removals) {
            let listed = self.done(list)?;
            let left = String::from_utf8_lossy(&listed.stdout).into_owned();
            let left: Vec<&str> = left.split_whitespace().collect();
            if !left.is_empty() {
                let mut args = removal.to_vec();
                args.extend(&left);
                self.done(&args)?;
            }
        }
        Ok(())
    }

    /// `docker` run with `args` and `input` on its standard input, with this
    /// sandbox's variables set, and what it gave back - or, when it could not
    /// be run at all, that as the engine's failure.
    fn docker(&self, args: &[&str], input: &[u8]) -> Result<Output, EngineFailure> {
        let mut child = Command::new("docker")
            .args(args)
            .envs(self.env.iter().map(|(name, value)| (name, value)))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|error| EngineFailure {
                message: format!("docker could not be run: {error}"),
            })?;
        let mut stdin = child.stdin.take().expect("a piped standard input");
        let input = input.to_vec();
        let writer = std::thread::spawn(move || {
            let _ = stdin.write_all(&input);
        });
        let output = child.wait_with_output().map_err(|error| EngineFailure {
            message: format!("docker could not be waited for: {error}"),
        })?;
        let _ = writer.join();
        Ok(output)
    }

    /// Each granted folder as a `--mount` value for the container `name` of the
    /// run `run`: bound as granted or read-only, or a copy made now, as its tool
    /// names it - or the engine's failure, no copy left for the failed folder.
    fn folder_mounts(
        &mut self,
        name: &str,
        run: &str,
        environment: Environment<'_>,
    ) -> Result<Vec<String>, EngineFailure> {
        let mut mounts = Vec::new();
        for (place, folder) in self.folders.clone().iter().enumerate() {
            let view = environment.folders.get(&folder.name).copied();
            if view == Some(View::Copy) {
                let volume = format!("{name}-copy-{place}");
                self.copy(folder, &volume, run, environment.image)?;
                mounts.push(volume_at(&volume, &format!("/work/{}", folder.name)));
            } else {
                mounts.push(mount(folder, view));
            }
        }
        Ok(mounts)
    }

    /// `folder` copied into the new volume `volume`, kept with the run `run`, by
    /// a confined one-shot root container of `image` - or the engine's failure
    /// naming the folder and what the copier said, the volume removed.
    // @A granted folder copied into a volume of its run by a one-shot root copier,IMPL_SANDBOX_COPY,impl,[CREQ_SANDBOX_FOLDER_COPY, CREQ_SANDBOX_COPY_FAILURE, CREQ_SANDBOX_COPIER_CONFINED],[DEC_COPY_IN_A_VOLUME]
    fn copy(
        &mut self,
        folder: &Folder,
        volume: &str,
        run: &str,
        image: &str,
    ) -> Result<(), EngineFailure> {
        let refused = |said: String| EngineFailure {
            message: format!("the folder {} could not be copied: {said}", folder.name),
        };
        let label = format!("{LABEL}={}", self.label);
        self.done(&["volume", "create", "--label", &label, volume])
            .map_err(|failure| refused(failure.message))?;
        let from = bind(&folder.path, "/from", false);
        let to = volume_at(volume, "/to");
        let copied = self.docker(
            &[
                "run",
                "--rm",
                "--pull",
                "never",
                "--network",
                "none",
                "--read-only",
                "--user",
                "0:0",
                "--cap-drop",
                "ALL",
                "--cap-add",
                "CHOWN",
                "--cap-add",
                "DAC_OVERRIDE",
                "--cap-add",
                "FOWNER",
                "--security-opt",
                "no-new-privileges",
                "--label",
                &label,
                "--mount",
                &from,
                "--mount",
                &to,
                "--entrypoint",
                "cp",
                image,
                "-a",
                "/from/.",
                "/to/",
            ],
            b"",
        );
        match copied {
            Ok(output) if output.status.success() => {
                self.beside
                    .push((run.to_owned(), Beside::Volume(volume.to_owned())));
                Ok(())
            }
            copied => {
                let _ = self.docker(&["volume", "rm", "-f", volume], b"");
                Err(refused(match copied {
                    Ok(output) => failure(&output).message,
                    Err(failure) => failure.message,
                }))
            }
        }
    }

    /// Every container made for the run whose record file is `run` removed,
    /// then what was made beside them; what was made for another run is kept.
    // @A run's containers removed when it ends and no other run's,IMPL_SANDBOX_RELEASE,impl,[CREQ_SANDBOX_RELEASES_A_RUN],[DEC_INVOKED_RUN_IN_CONTAINERS_OF_ITS_OWN]
    pub fn release(&mut self, run: &Path) {
        let run = run_id(run);
        self.remove(|made| made == run);
    }

    /// Every container made for a run `which` picks by its id removed with the
    /// volumes its image declares, then what was made beside them, in the
    /// reverse of the order it was made in; a failure left for the run's next call.
    fn remove(&mut self, which: impl Fn(&str) -> bool) {
        let (gone, kept): (Vec<Made>, Vec<Made>) =
            self.containers.drain(..).partition(|made| which(&made.run));
        self.containers = kept;
        let (beside, kept): (Vec<_>, Vec<_>) =
            self.beside.drain(..).partition(|(run, _)| which(run));
        self.beside = kept;
        let beside: Vec<Beside> = beside.into_iter().rev().map(|(_, made)| made).collect();
        let mut containers: Vec<String> = gone.into_iter().map(|made| made.id).collect();
        containers.extend(beside.iter().filter_map(|made| match made {
            Beside::Engine(id) => Some(id.clone()),
            _ => None,
        }));
        if !containers.is_empty() {
            let mut args = vec!["rm", "-f", "-v"];
            args.extend(containers.iter().map(String::as_str));
            let _ = self.docker(&args, b"");
        }
        for made in &beside {
            let _ = match made {
                Beside::Engine(_) => continue,
                Beside::Storage {
                    within,
                    name,
                    image,
                } => {
                    let _ = self.emptied(within, name, image);
                    continue;
                }
                Beside::Network(name) => self.docker(&["network", "rm", name], b""),
                Beside::Volume(name) => self.docker(&["volume", "rm", "-f", name], b""),
            };
        }
    }
}

impl Drop for Sandbox {
    /// Every container made for any run removed with its image's volumes, then
    /// what was made beside them. A failure to remove one is left for the next
    /// call of the same run, which removes it first.
    // @Every container removed however its call ends,IMPL_SANDBOX_REMOVE,impl,[CREQ_SANDBOX_REMOVED_AT_THE_END, CREQ_SANDBOX_ENGINE_REMOVED],[DEC_ONE_CONTAINER_PER_NAME]
    fn drop(&mut self) {
        self.remove(|_| true);
    }
}

/// The label value for the run whose record file is `record`: its path made
/// absolute.
pub(crate) fn label(record: &Path) -> String {
    std::path::absolute(record)
        .unwrap_or_else(|_| record.to_owned())
        .display()
        .to_string()
}

/// Eight hexadecimal digits of the FNV-1a hash of the run's record file's
/// absolute path, which name its containers.
fn run_id(record: &Path) -> String {
    let hash = label(record).bytes().fold(0x811c_9dc5_u32, |hash, byte| {
        (hash ^ u32::from(byte)).wrapping_mul(0x0100_0193)
    });
    format!("{hash:08x}")
}

/// The shared container, of `image`, of the run whose record file is `run`.
fn shared<'e>(image: &'e str, run: &'e Path) -> Environment<'e> {
    Environment::new(SHARED, image, run)
}

/// `folder` as `docker run`'s `--mount` value: its absolute path bound at
/// `/work` under its name, read-only unless it is writable and `view` is none.
// @A granted folder mounted read-only where its tool names it so,IMPL_SANDBOX_MOUNT,impl,[CREQ_SANDBOX_FOLDER_READ_ONLY],[DEC_TOOL_NAMES_ITS_FOLDERS, DEC_GRANTS_NARROW_BY_DEFAULT]
fn mount(folder: &Folder, view: Option<View>) -> String {
    let writable = folder.writable && view != Some(View::ReadOnly);
    bind(&folder.path, &format!("/work/{}", folder.name), writable)
}

/// The secret `secret` as `docker run`'s `--mount` value: its file bound
/// read-only at `/run/secrets/<name>`.
fn secret_mount(secret: &Secret) -> String {
    bind(&secret.path, &format!("{SECRETS}/{}", secret.name), false)
}

/// The trust file at `path` as `docker run`'s `--mount` value: bound
/// read-only where every step is told it is.
// @The trust file mounted read-only outside /work,IMPL_SANDBOX_TRUST,impl,[CREQ_SANDBOX_TRUSTS_GRANTED],[DEC_TRUST_MOUNTED_READ_ONLY]
fn trusted(path: &Path) -> String {
    bind(path, TRUST, false)
}

/// Whether a container engine whose `docker info` gives `status` as its
/// driver's status keeps images in the containerd store.
fn keeps_digests(status: &str) -> bool {
    status.contains("io.containerd.snapshotter")
}

/// The volume `volume` as `docker run`'s `--mount` value at `/tmp`.
fn tmp_volume(volume: &str) -> String {
    format!("type=volume,source={volume},target=/tmp")
}

/// The volume `volume` as `docker run`'s `--mount` value at `target`, the
/// target quoted with a comma in it kept, as [`bind`] quotes it.
fn volume_at(volume: &str, target: &str) -> String {
    format!(
        "type=volume,source={volume},\"target={}\"",
        target.replace('"', "\"\"")
    )
}

/// The archive `docker save` wrote, copied from `from` to `to` with each
/// manifest its `index.json` lists annotated as named `image` - or why not:
/// no `index.json`, one that is no image index, or the archive cut short.
// @A saved image's index annotated with the reference it is loaded under,IMPL_SANDBOX_NAMED,impl,[CREQ_SANDBOX_ENGINE_LOADED],[DEC_ENGINE_IMAGES_LOADED]
fn named(mut from: impl Read, mut to: impl Write, image: &str) -> std::io::Result<()> {
    let refused = |what: &str| std::io::Error::other(format!("the saved archive {what}"));
    let mut header = [0u8; 512];
    let mut indexed = false;
    loop {
        from.read_exact(&mut header)
            .map_err(|_| refused("ended before its end"))?;
        if header.iter().all(|&byte| byte == 0) {
            if !indexed {
                return Err(refused("holds no index.json"));
            }
            to.write_all(&header)?;
            std::io::copy(&mut from, &mut to)?;
            return to.flush();
        }
        let size = entry_size(&header).ok_or_else(|| refused("has an entry of no size"))?;
        let padded = size.div_ceil(512) * 512;
        let name = entry_name(&header);
        if matches!(name.as_str(), "index.json" | "./index.json") && matches!(header[156], b'0' | 0)
        {
            let mut body = vec![0u8; padded as usize];
            from.read_exact(&mut body)
                .map_err(|_| refused("ended inside index.json"))?;
            body.truncate(size as usize);
            let text = annotated(&body, image)
                .ok_or_else(|| refused("has an index.json that is no image index"))?;
            set_entry_size(&mut header, text.len() as u64);
            to.write_all(&header)?;
            to.write_all(&text)?;
            to.write_all(&vec![
                0u8;
                (text.len() as u64).div_ceil(512) as usize * 512
                    - text.len()
            ])?;
            indexed = true;
        } else {
            to.write_all(&header)?;
            let copied = std::io::copy(&mut (&mut from).take(padded), &mut to)?;
            if copied != padded {
                return Err(refused("ended inside an entry"));
            }
        }
    }
}

/// The name of the tar entry whose header is `header`: its ustar prefix, if
/// any, and its name.
fn entry_name(header: &[u8; 512]) -> String {
    let field = |bytes: &[u8]| {
        let end = bytes
            .iter()
            .position(|&byte| byte == 0)
            .unwrap_or(bytes.len());
        String::from_utf8_lossy(&bytes[..end]).into_owned()
    };
    let name = field(&header[..100]);
    let prefix = if &header[257..262] == b"ustar" {
        field(&header[345..500])
    } else {
        String::new()
    };
    if prefix.is_empty() {
        name
    } else {
        format!("{prefix}/{name}")
    }
}

/// The size the tar header `header` gives its entry, in octal or in base 256,
/// or `None` when it is neither.
fn entry_size(header: &[u8; 512]) -> Option<u64> {
    let field = &header[124..136];
    if field[0] & 0x80 != 0 {
        return field[1..]
            .iter()
            .try_fold(u64::from(field[0] & 0x7f), |size, &byte| {
                size.checked_mul(256).map(|size| size + u64::from(byte))
            });
    }
    let digits: String = field
        .iter()
        .map(|&byte| byte as char)
        .take_while(|c| *c != '\0')
        .collect();
    u64::from_str_radix(digits.trim(), 8).ok()
}

/// The tar header `header` given `size` as its entry's size, in octal, and its
/// checksum made again.
fn set_entry_size(header: &mut [u8; 512], size: u64) {
    header[124..136].copy_from_slice(format!("{size:011o}\0").as_bytes());
    header[148..156].copy_from_slice(b"        ");
    let sum: u32 = header.iter().map(|&byte| u32::from(byte)).sum();
    header[148..156].copy_from_slice(format!("{sum:06o}\0 ").as_bytes());
}

/// The image index `body` with every manifest it lists annotated as named
/// `image`, or `None` when it is no image index.
fn annotated(body: &[u8], image: &str) -> Option<Vec<u8>> {
    let mut index: serde_json::Value = serde_json::from_slice(body).ok()?;
    for manifest in index.get_mut("manifests")?.as_array_mut()? {
        let manifest = manifest.as_object_mut()?;
        let annotations = manifest
            .entry("annotations")
            .or_insert_with(|| serde_json::json!({}))
            .as_object_mut()?;
        annotations.insert(IMAGE_NAME.to_owned(), image.into());
    }
    serde_json::to_vec(&index).ok()
}

/// A bind of `source`, made absolute, at `target` as `docker run`'s `--mount`
/// value, read-only unless `writable`, with each field quoted and a comma in
/// it kept.
fn bind(source: &Path, target: &str, writable: bool) -> String {
    let source: PathBuf = std::path::absolute(source).unwrap_or_else(|_| source.to_owned());
    let quoted = |field: String| format!("\"{}\"", field.replace('"', "\"\""));
    let mut mount = format!(
        "type=bind,{},{}",
        quoted(format!("source={}", source.display())),
        quoted(format!("target={target}"))
    );
    if !writable {
        mount.push_str(",readonly");
    }
    mount
}

/// The wrapper's last line taken apart: the command's status, the bytes cut from its output and
/// whether `/tmp` was full; `None` for any other line.
fn how_it_ended(line: &str) -> Option<(i32, i64, bool)> {
    let mut fields = line.split(' ');
    let status = fields.next()?.parse().ok()?;
    let cut = fields.next()?.parse().ok()?;
    let full = fields.next()? == "1";
    fields.next().is_none().then_some((status, cut, full))
}

/// `output`'s failure: what `docker` wrote to standard error, or its status
/// when it wrote nothing.
fn failure(output: &Output) -> EngineFailure {
    let said = String::from_utf8_lossy(&output.stderr).trim().to_owned();
    EngineFailure {
        message: if said.is_empty() {
            format!("docker exited with {}", output.status)
        } else {
            said
        },
    }
}

/// The user and group a step runs as: on Linux the effective ones of this
/// process, root included, unless they cannot be read, and elsewhere 1000 and
/// 1000.
// @The person's user on Linux root included,IMPL_SANDBOX_STEP_USER,impl,[CREQ_SANDBOX_STEP_USER],[DEC_STEP_USER_ROOT_INCLUDED]
fn step_ids() -> (u32, u32) {
    let own = if cfg!(target_os = "linux") {
        std::fs::read_to_string("/proc/self/status")
            .ok()
            .and_then(|status| ids_from_status(&status))
    } else {
        None
    };
    own.unwrap_or((1000, 1000))
}

/// The effective user and group a process's status file, as Linux writes
/// `/proc/<pid>/status`, gives, or `None` when it lacks either line.
fn ids_from_status(status: &str) -> Option<(u32, u32)> {
    let effective = |key: &str| {
        status
            .lines()
            .find_map(|line| line.strip_prefix(key))
            .and_then(|ids| ids.split_whitespace().nth(1))
            .and_then(|id| id.parse().ok())
    };
    Some((effective("Uid:")?, effective("Gid:")?))
}

// --- tests -------------------------------------------------------------------
// Bare functions named after their test cases.

#[cfg(test)]
use crate::testing::{
    DIND, IMAGE, PYTHON, Scratch, confinement, docker, grants, labelled, labelled_by, needs_docker,
    needs_image,
};

/// A sandbox for a run whose record file is in `scratch`, granted each of
/// `folders` by name, writable or not, with `limits`.
#[cfg(test)]
fn sandbox(
    scratch: &Scratch,
    folders: &[(&str, bool)],
    network: bool,
    limits: CommandLimits,
) -> Sandbox {
    needs_docker();
    Sandbox::new(
        &grants(scratch, folders, network, limits),
        &scratch.path("run.toml"),
    )
}

/// The step `done` came to, or a panic naming the engine's failure.
#[cfg(test)]
fn done(done: Result<Done, EngineFailure>) -> Done {
    done.unwrap_or_else(|failure| panic!("expected the step performed, got {failure}"))
}

/// Each mount of the container `id`, as its target and whether it is
/// writable, sorted.
#[cfg(test)]
fn mounts(id: &str) -> Vec<(String, bool)> {
    let listed = docker(&[
        "inspect",
        "--format",
        "{{range .Mounts}}{{.Destination}} {{.RW}}\n{{end}}",
        id,
    ]);
    assert!(listed.status.success(), "{listed:?}");
    let mut mounts: Vec<(String, bool)> = String::from_utf8_lossy(&listed.stdout)
        .lines()
        .filter_map(|line| line.rsplit_once(' '))
        .map(|(target, writable)| (target.to_owned(), writable == "true"))
        .collect();
    mounts.sort();
    mounts
}

#[cfg(test)]
#[test]
fn paths_and_text_not_shell() {
    let scratch = Scratch::new("sandbox_paths_and_text_not_shell");
    let mut sandbox = sandbox(&scratch, &[("w", true)], false, CommandLimits::default());

    let name = "a'; touch pwned; '";
    let written = done(sandbox.write(&format!("w/{name}"), "quoted"));
    assert_eq!(written.status, 0, "{}", written.output);
    assert_eq!(
        std::fs::read_to_string(scratch.path("w").join(name)).expect("the file"),
        "quoted"
    );
    assert!(!scratch.path("w/pwned").exists());
    assert!(!scratch.path("pwned").exists());

    // Past the 131072 bytes one argument may hold on Linux.
    let long: String = (0..300_000u32)
        .map(|i| char::from(b'a' + (i % 26) as u8))
        .collect();
    let written = done(sandbox.write("w/long.txt", &long));
    assert_eq!(written.status, 0, "{}", written.output);
    assert_eq!(
        std::fs::read_to_string(scratch.path("w/long.txt")).expect("the file"),
        long
    );
}

#[cfg(test)]
#[test]
fn confined_to_grants() {
    let scratch = Scratch::new("sandbox_confined_to_grants");
    scratch.write("kept/k.txt", "kept");
    scratch.write("open/o.txt", "open");
    scratch.write("beside/b.txt", "beside");
    let limits = CommandLimits::default();
    let mut sandbox = sandbox(&scratch, &[("kept", false), ("open", true)], false, limits);

    let removed = done(sandbox.run("rm -rf /work/kept/*"));
    assert_ne!(removed.status, 0, "{}", removed.output);
    assert_eq!(
        std::fs::read_to_string(scratch.path("kept/k.txt")).expect("kept"),
        "kept"
    );

    done(sandbox.run("rm -rf /"));
    assert_eq!(
        std::fs::read_to_string(scratch.path("kept/k.txt")).expect("kept"),
        "kept"
    );
    assert_eq!(
        std::fs::read_to_string(scratch.path("beside/b.txt")).expect("beside"),
        "beside"
    );
    assert!(!scratch.path("open/o.txt").exists());

    let capabilities = done(sandbox.run("grep CapEff /proc/self/status"));
    assert_eq!(
        capabilities.output.split_whitespace().nth(1),
        Some("0000000000000000"),
        "{}",
        capabilities.output
    );

    let id = sandbox.container().expect("a container");
    assert_eq!(
        mounts(id),
        [
            ("/work/kept".to_owned(), false),
            ("/work/open".to_owned(), true)
        ]
    );

    let offline = done(sandbox.run("ls /sys/class/net"));
    assert_eq!(
        offline.output.split_whitespace().collect::<Vec<_>>(),
        ["lo"]
    );
    drop(sandbox);
    let scratch = Scratch::new("sandbox_confined_to_grants_online");
    let mut online = self::sandbox(&scratch, &[], true, limits);
    let (image, record) = (online.image.clone(), scratch.path("run.toml"));
    let asking = shared(&image, &record).online(true);
    let networked = done(online.run_in(asking, "ls /sys/class/net"));
    let interfaces: Vec<_> = networked.output.split_whitespace().collect();
    assert!(
        interfaces.contains(&"lo") && interfaces.len() > 1,
        "{interfaces:?}"
    );
}

#[cfg(test)]
#[test]
fn own_process_survives() {
    let scratch = Scratch::new("sandbox_own_process_survives");
    let mut sandbox = sandbox(&scratch, &[], false, CommandLimits::default());

    done(sandbox.run("kill -KILL -1; kill -KILL 1"));
    let alive = done(sandbox.run("echo alive"));

    assert_eq!((alive.status, alive.output.as_str()), (0, "alive\n"));
}

#[cfg(test)]
#[test]
fn root_step_cleaned_up() {
    let scratch = Scratch::new("sandbox_root_step_cleaned_up");
    let mut sandbox = sandbox(&scratch, &[], false, CommandLimits::default()).with_user(0, 0);

    let root = done(sandbox.run(
        "id -u; id -g; grep CapEff /proc/self/status; chown 4242 /tmp 2>/dev/null || echo refused",
    ));
    assert_eq!(
        root.output, "0\n0\nCapEff:\t0000000000000000\nrefused\n",
        "{}",
        root.output
    );

    let left = done(sandbox.run("sleep 40 & (trap '' TERM HUP; sh -c 'sleep 50 &'); echo ok"));
    assert_eq!(left.output, "ok\n");

    // The container's own processes, then the listing step's: its wrapper,
    // its timeout and ps.
    let listed = done(sandbox.run("ps -o pid,user,args"));
    let processes: Vec<Vec<&str>> = listed
        .output
        .lines()
        .skip(1)
        .map(|line| line.split_whitespace().collect())
        .collect();
    let own: Vec<&Vec<&str>> = processes.iter().filter(|p| p[1] == "nobody").collect();
    assert_eq!(own.len(), 2, "{}", listed.output);
    assert_eq!(own[0][0], "1", "{}", listed.output);
    assert!(
        processes
            .iter()
            .all(|p| p[1] == "nobody" || (p[1] == "root" && !p.contains(&"sleep"))),
        "{}",
        listed.output
    );

    done(sandbox.run("kill -KILL -1; kill -KILL 1"));
    let alive = done(sandbox.run("echo alive"));
    assert_eq!((alive.status, alive.output.as_str()), (0, "alive\n"));
}

#[cfg(test)]
#[test]
fn step_user() {
    let scratch = Scratch::new("sandbox_step_user");
    let mut sandbox = sandbox(&scratch, &[("w", true)], false, CommandLimits::default());

    let ids = done(sandbox.run("id -u; id -g; touch w/mine"));
    let ids: Vec<u32> = ids
        .output
        .split_whitespace()
        .map(|id| id.parse().expect("an id"))
        .collect();

    let expected = if cfg!(target_os = "linux") {
        let status = std::fs::read_to_string("/proc/self/status").expect("the status file");
        let (user, group) = ids_from_status(&status).expect("the ids");
        [user, group]
    } else {
        [1000, 1000]
    };
    assert_eq!(ids, expected);
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        let owner = std::fs::metadata(scratch.path("w/mine")).expect("the file");
        assert_eq!([owner.uid(), owner.gid()], expected);
    }
}

#[cfg(test)]
#[test]
fn user_from_status() {
    let status = "Name:\tsh\nUmask:\t0022\nState:\tR (running)\nTgid:\t7\nNgid:\t0\nPid:\t7\nUid:\t1001\t1002\t1003\t1004\nGid:\t2001\t2002\t2003\t2004\nNSpgid:\t7\n";
    assert_eq!(ids_from_status(status), Some((1002, 2002)));

    let without_gid = status.replace("Gid:", "Xid:");
    assert_eq!(ids_from_status(&without_gid), None);
    let without_uid = status.replace("Uid:", "Xid:");
    assert_eq!(ids_from_status(&without_uid), None);
}

#[cfg(test)]
#[test]
fn leftovers_removed() {
    let scratch = Scratch::new("sandbox_leftovers_removed");
    let mut sandbox = sandbox(&scratch, &[], false, CommandLimits::default());
    let ours = format!("{LABEL}={}", label(&scratch.path("run.toml")));
    let theirs = format!("{LABEL}={}", label(&scratch.path("other.toml")));
    let running = |label: &str| {
        let started = docker(&[
            "run", "-d", "--pull", "never", "--label", label, IMAGE, "sleep", "60",
        ]);
        String::from_utf8_lossy(&started.stdout).trim().to_owned()
    };
    let our_running = running(&ours);
    let created = docker(&[
        "create", "--pull", "never", "--label", &ours, IMAGE, "sleep", "60",
    ]);
    let our_stopped = String::from_utf8_lossy(&created.stdout).trim().to_owned();
    let their_running = running(&theirs);
    assert_eq!(labelled(&scratch.path("run.toml")).len(), 2);

    done(sandbox.run("true"));

    let ours_left = labelled(&scratch.path("run.toml"));
    let theirs_left = labelled(&scratch.path("other.toml"));
    docker(&["rm", "-f", "-v", &their_running]);
    assert_eq!(
        ours_left,
        [sandbox.container().expect("the run's container").to_owned()]
    );
    assert!(!ours_left.contains(&our_running) && !ours_left.contains(&our_stopped));
    assert_eq!(theirs_left, [their_running]);
}

#[cfg(test)]
#[test]
fn time_limit() {
    let scratch = Scratch::new("sandbox_time_limit");
    let limits = CommandLimits {
        seconds: 2,
        ..CommandLimits::default()
    };
    let mut sandbox = sandbox(&scratch, &[], false, limits);
    done(sandbox.run("true"));

    let started = Instant::now();
    let ended = done(sandbox.run("echo started; sleep 30; echo never"));

    assert!(started.elapsed() < Duration::from_secs(10));
    assert_eq!(ended.status, 137);
    assert!(ended.output.contains("started"), "{}", ended.output);
    assert!(!ended.output.contains("never"), "{}", ended.output);
    let listed = done(sandbox.run("ps -o args"));
    assert!(!listed.output.contains("sleep 30"), "{}", listed.output);
}

#[cfg(test)]
#[test]
fn nothing_left_running() {
    let scratch = Scratch::new("sandbox_nothing_left_running");
    let mut sandbox = sandbox(&scratch, &[], false, CommandLimits::default());

    let left = done(sandbox.run("sleep 40 & (trap '' TERM HUP; sh -c 'sleep 50 &'); echo ok"));
    assert_eq!(left.output, "ok\n");

    // Every process but the container's own, its first and the sleep it
    // runs, is the listing step's: its wrapper, its timeout and ps.
    let listed = done(sandbox.run("ps -o pid,user,stat,args"));
    let processes: Vec<&str> = listed.output.lines().skip(1).collect();
    let own_user = processes
        .iter()
        .find_map(|line| {
            let mut fields = line.split_whitespace();
            (fields.next() == Some("1"))
                .then(|| fields.next())
                .flatten()
        })
        .expect("the container's first process");
    let user = |line: &str| line.split_whitespace().nth(1) == Some(own_user);
    assert_eq!(
        processes.iter().filter(|line| user(line)).count(),
        2,
        "{}",
        listed.output
    );
    assert!(
        !processes
            .iter()
            .any(|line| !user(line) && line.contains("sleep")),
        "{}",
        listed.output
    );
    assert!(
        !processes.iter().any(|line| line
            .split_whitespace()
            .nth(2)
            .is_some_and(|s| s.contains('Z'))),
        "{}",
        listed.output
    );

    let after = done(sandbox.run("echo still"));
    assert_eq!((after.status, after.output.as_str()), (0, "still\n"));
}

#[cfg(test)]
#[test]
fn output_keeps_both_ends() {
    let scratch = Scratch::new("sandbox_output_keeps_both_ends");
    let limits = CommandLimits {
        output: 100,
        ..CommandLimits::default()
    };
    let mut sandbox = sandbox(&scratch, &[("w", true)], false, limits);
    let digits =
        |n: usize| -> String { (0..n).map(|i| char::from(b'0' + (i % 10) as u8)).collect() };

    for length in [99, 100] {
        let text = digits(length);
        done(sandbox.write("w/out.txt", &text));
        assert_eq!(done(sandbox.run("cat w/out.txt")).output, text);
    }
    for (length, cut) in [(101, 1), (1000, 900)] {
        let text = digits(length);
        done(sandbox.write("w/out.txt", &text));
        assert_eq!(
            done(sandbox.run("cat w/out.txt")).output,
            format!(
                "{}\n[{cut} bytes cut]\n{}",
                &text[..50],
                &text[length - 50..]
            )
        );
    }

    // A two-byte character across each cut: bytes 49 and 50, and 949 and 950.
    let text = format!(
        "{}\u{e9}{}\u{e9}{}",
        "a".repeat(49),
        "b".repeat(898),
        "c".repeat(49)
    );
    assert_eq!(text.len(), 1000);
    done(sandbox.write("w/out.txt", &text));
    assert_eq!(
        done(sandbox.run("cat w/out.txt")).output,
        format!(
            "{}\u{fffd}\n[900 bytes cut]\n\u{fffd}{}",
            "a".repeat(49),
            "c".repeat(49)
        )
    );
}

#[cfg(test)]
#[test]
fn engine_failure_apart() {
    let scratch = Scratch::new("sandbox_engine_failure_apart");
    let unreachable = sandbox(&scratch, &[], false, CommandLimits::default())
        .with_env("DOCKER_HOST", "tcp://127.0.0.1:1");
    let mut unreachable = unreachable;
    match unreachable.run("true") {
        Err(EngineFailure { message }) => assert!(!message.is_empty()),
        Ok(done) => panic!("expected the engine's failure, got {done:?}"),
    }
    assert!(unreachable.container().is_none());

    let mut sandbox = sandbox(&scratch, &[], false, CommandLimits::default());
    let one = done(sandbox.run("echo one; exit 1"));
    assert_eq!((one.status, one.output.as_str()), (1, "one\n"));
    let own = done(sandbox.run("echo own; exit 125"));
    assert_eq!((own.status, own.output.as_str()), (125, "own\n"));

    let container = sandbox.container().expect("the container").to_owned();
    docker(&["rm", "-f", "-v", &container]);
    match sandbox.run("true") {
        Err(EngineFailure { message }) => assert!(!message.is_empty()),
        Ok(done) => panic!("expected the engine's failure, got {done:?}"),
    }

    // Removed while a step runs, which docker exec reports as it does a
    // step that killed its own wrapper.
    let scratch = Scratch::new("sandbox_engine_failure_apart_during");
    let mut sandbox = self::sandbox(&scratch, &[], false, CommandLimits::default());
    done(sandbox.run("true"));
    let container = sandbox.container().expect("the container").to_owned();
    let remover = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(1500));
        docker(&["rm", "-f", "-v", &container]);
    });
    let during = sandbox.run("sleep 8; echo never");
    remover.join().expect("the container removed");
    match during {
        Err(EngineFailure { .. }) => {}
        Ok(done) => panic!("expected the engine's failure, got {done:?}"),
    }
}

#[cfg(test)]
#[test]
fn removed_at_the_end() {
    let scratch = Scratch::new("sandbox_removed_at_the_end");
    let record = scratch.path("run.toml");

    {
        let mut sandbox = sandbox(&scratch, &[], false, CommandLimits::default());
        done(sandbox.run("true"));
        assert_eq!(labelled(&record).len(), 1);
    }
    assert_eq!(labelled(&record), Vec::<String>::new());

    let returned_early = || -> Result<(), EngineFailure> {
        let mut sandbox = sandbox(&scratch, &[], false, CommandLimits::default());
        sandbox.run("true")?;
        assert_eq!(labelled(&record).len(), 1);
        Err(EngineFailure {
            message: "early".to_owned(),
        })?;
        sandbox.run("true").map(drop)
    };
    assert!(returned_early().is_err());
    assert_eq!(labelled(&record), Vec::<String>::new());

    let panicked = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut sandbox = sandbox(&scratch, &[], false, CommandLimits::default());
        done(sandbox.run("true"));
        assert_eq!(labelled(&record).len(), 1);
        panic!("the owner panics");
    }));
    assert!(panicked.is_err());
    assert_eq!(labelled(&record), Vec::<String>::new());
}

#[cfg(test)]
#[test]
fn image_not_ready() {
    let scratch = Scratch::new("sandbox_image_not_ready");
    needs_docker();
    let with_image = |image: &str| {
        let file = scratch.write("grants.toml", format!("image = \"{image}\"\n"));
        Sandbox::new(
            &crate::grants::read_grants(&file).expect("the grants"),
            &scratch.path("run.toml"),
        )
    };

    let absent = format!("alpine@sha256:{}", "0".repeat(64));
    assert_eq!(
        with_image(&absent).ready(),
        Err(NotReady::Absent {
            image: absent.clone()
        })
    );
    let listed = docker(&[
        "image",
        "ls",
        "-q",
        "--no-trunc",
        "--filter",
        "reference=alpine",
    ]);
    assert!(!String::from_utf8_lossy(&listed.stdout).contains(&"0".repeat(64)));

    // An image of nothing, imported from an empty archive.
    let mut import = Command::new("docker")
        .args(["import", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("docker import");
    import
        .stdin
        .take()
        .expect("its input")
        .write_all(&[0u8; 1024])
        .expect("an empty archive");
    let empty = import.wait_with_output().expect("the import");
    let empty = String::from_utf8_lossy(&empty.stdout).trim().to_owned();

    // The pinned image with timeout removed.
    let made = docker(&[
        "create",
        "--pull",
        "never",
        "--network",
        "none",
        "--entrypoint",
        "rm",
        IMAGE,
        "/usr/bin/timeout",
    ]);
    let container = String::from_utf8_lossy(&made.stdout).trim().to_owned();
    docker(&["start", "-a", &container]);
    let committed = docker(&["commit", &container]);
    docker(&["rm", "-f", "-v", &container]);
    let untimed = String::from_utf8_lossy(&committed.stdout).trim().to_owned();

    let no_shell = with_image(&empty).ready();
    let no_timeout = with_image(&untimed).ready();
    docker(&["image", "rm", "-f", &empty, &untimed]);

    assert_eq!(no_shell, Err(NotReady::NoShell { image: empty }));
    assert_eq!(no_timeout, Err(NotReady::NoTimeout { image: untimed }));
    assert_eq!(with_image(IMAGE).ready(), Ok(()));
}

/// The containers carrying the label of the run whose record file is in
/// `scratch`, by name, sorted.
#[cfg(test)]
fn names(scratch: &Scratch) -> Vec<String> {
    let filter = format!("label={LABEL}={}", label(&scratch.path("run.toml")));
    let listed = docker(&["ps", "-a", "--filter", &filter, "--format", "{{.Names}}"]);
    let mut names: Vec<String> = String::from_utf8_lossy(&listed.stdout)
        .split_whitespace()
        .map(str::to_owned)
        .collect();
    names.sort();
    names
}

#[cfg(test)]
#[test]
fn container_per_name() {
    let scratch = Scratch::new("sandbox_container_per_name");
    needs_image(PYTHON);
    let mut sandbox = sandbox(&scratch, &[], false, CommandLimits::default());
    let record = scratch.path("run.toml");
    let a = Environment::new("a", IMAGE, &record);
    let b = Environment::new("b", PYTHON, &record);
    let prefix = format!("agconflo-{}-", run_id(&record));
    assert_eq!(prefix.len(), "agconflo-".len() + 8 + 1);

    // A killed run's container, holding the name a is to be made under.
    let left = docker(&[
        "run",
        "-d",
        "--pull",
        "never",
        "--name",
        &format!("{prefix}a"),
        "--label",
        &format!("{LABEL}={}", label(&record)),
        IMAGE,
        "sleep",
        "60",
    ]);
    assert!(left.status.success(), "{left:?}");
    let left = String::from_utf8_lossy(&left.stdout).trim().to_owned();

    done(sandbox.run_in(a, "echo left > /tmp/mark"));
    assert_eq!(done(sandbox.run_in(a, "cat /tmp/mark")).output, "left\n");
    let in_b = done(sandbox.run_in(b, "cat /tmp/mark; python3 -c 'print(6 * 7)'"));
    assert!(!in_b.output.contains("left\n"), "{}", in_b.output);
    assert!(in_b.output.contains("42"), "{}", in_b.output);
    assert_ne!(done(sandbox.run_in(a, "command -v python3")).status, 0);

    assert_eq!(
        names(&scratch),
        [format!("{prefix}a"), format!("{prefix}b")]
    );
    assert_ne!(sandbox.container_named("a"), Some(left.as_str()));
    assert!(sandbox.container_named("b").is_some());
    drop(sandbox);
    assert_eq!(names(&scratch), Vec::<String>::new());
}

#[cfg(test)]
#[test]
fn read_only_view() {
    let scratch = Scratch::new("sandbox_read_only_view");
    let mut sandbox = sandbox(&scratch, &[("w", true)], false, CommandLimits::default());
    scratch.write("w/seed.txt", "seed\n");
    let record = scratch.path("run.toml");
    let views = BTreeMap::from([("w".to_owned(), View::ReadOnly)]);
    let look = Environment::new("look", IMAGE, &record).seeing(&views);
    let make = Environment::new("make", IMAGE, &record);

    let refused = done(sandbox.run_in(look, "cat w/seed.txt && echo x > w/look.txt"));
    assert_ne!(refused.status, 0, "{}", refused.output);
    assert!(
        refused.output.starts_with("seed\n") && refused.output.contains("Read-only file system"),
        "{}",
        refused.output
    );
    let made = done(sandbox.run_in(make, "echo made > w/made.txt"));
    assert_eq!(made.status, 0, "{}", made.output);
    assert!(!scratch.path("w/look.txt").exists());
    assert_eq!(
        std::fs::read_to_string(scratch.path("w/made.txt")).expect("made.txt"),
        "made\n"
    );
    let id = |name: &str| {
        sandbox
            .container_named(name)
            .expect("a container")
            .to_owned()
    };
    assert_eq!(mounts(&id("look")), [("/work/w".to_owned(), false)]);
    assert_eq!(mounts(&id("make")), [("/work/w".to_owned(), true)]);
    drop(sandbox);

    // A container the read-only container's engine starts sees it read-only.
    let scratch = Scratch::new("sandbox_read_only_view_engine");
    let mut engined = engined(&scratch, &[("w", true)], &engine_table());
    let record = scratch.path("run.toml");
    let refused = done(engined.run_in(
        in_dind(&record, "look").seeing(&views),
        &format!("docker run --rm --pull never -v /work/w:/w {IMAGE} sh -c 'echo x > /w/new'"),
    ));
    assert_ne!(refused.status, 0, "{}", refused.output);
    assert!(
        refused.output.contains("Read-only file system"),
        "{}",
        refused.output
    );
    assert!(!scratch.path("w/new").exists());
}

/// The owner, group and mode of `path` as `stat -c '%u:%g %a'` prints them,
/// not following a link.
#[cfg(all(test, unix))]
fn owned(path: &Path) -> String {
    use std::os::unix::fs::MetadataExt;
    let meta = std::fs::symlink_metadata(path).expect("the file's metadata");
    format!("{}:{} {:o}", meta.uid(), meta.gid(), meta.mode() & 0o7777)
}

#[cfg(all(test, unix))]
#[test]
fn copy_view() {
    use std::os::unix::fs::PermissionsExt;
    let scratch = Scratch::new("sandbox_copy_view");
    let mut sandbox = sandbox(&scratch, &[("w", true)], false, CommandLimits::default());
    scratch.write("w/seed.txt", "seed\n");
    scratch.write("w/sub/inner.txt", "inner\n");
    let script = scratch.write("w/script.sh", "echo run\n");
    std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o750)).expect("a mode");
    let secret = scratch.write("w/secret.txt", "secret\n");
    std::fs::set_permissions(&secret, std::fs::Permissions::from_mode(0o000)).expect("a mode");
    std::os::unix::fs::symlink("seed.txt", scratch.path("w/link")).expect("a link");
    let record = scratch.path("run.toml");
    let other = scratch.path("run.toml.invoked/2-inner.toml");
    let views = BTreeMap::from([("w".to_owned(), View::Copy)]);
    let own = Environment::new("try", IMAGE, &record).seeing(&views);
    let its = Environment::new("try", IMAGE, &other).seeing(&views);
    let copy = |record: &Path| format!("agconflo-{}-try-copy-0", run_id(record));

    // A killed run's copy, holding the name and a file of its own.
    let ours = format!("{LABEL}={}", label(&record));
    let left = docker(&["volume", "create", "--label", &ours, &copy(&record)]);
    assert!(left.status.success(), "{left:?}");
    let stale = format!("type=volume,source={},target=/v", copy(&record));
    let filled = docker(&[
        "run",
        "--rm",
        "--pull",
        "never",
        "--mount",
        &stale,
        IMAGE,
        "sh",
        "-c",
        "echo stale > /v/stale.txt",
    ]);
    assert!(filled.status.success(), "{filled:?}");

    let tried = done(sandbox.run_in(
        own,
        "cat w/seed.txt w/sub/inner.txt w/link; [ -L w/link ] && echo linked; \
         cat w/secret.txt 2>&1 | grep -c denied; ls w/stale.txt 2>/dev/null || echo fresh; \
         stat -c '%u:%g %a' w w/script.sh w/secret.txt; \
         echo try > w/try.txt && echo more >> w/seed.txt && rm w/sub/inner.txt && echo wrote",
    ));
    let expected = format!(
        "seed\ninner\nseed\nlinked\n1\nfresh\n{}\n{}\n{}\nwrote\n",
        owned(&scratch.path("w")),
        owned(&script),
        owned(&secret)
    );
    assert_eq!(
        (tried.status, tried.output.as_str()),
        (0, expected.as_str())
    );
    // The run's next step sees what the last one left; another run's copy does not.
    let again = done(sandbox.run_in(own, "cat w/try.txt w/seed.txt"));
    assert_eq!(again.output, "try\nseed\nmore\n");
    let apart = done(sandbox.run_in(
        its,
        "cat w/try.txt 2>/dev/null || echo none; cat w/seed.txt",
    ));
    assert_eq!(apart.output, "none\nseed\n");

    // The folder itself is as it was.
    assert!(!scratch.path("w/try.txt").exists());
    assert_eq!(
        std::fs::read_to_string(scratch.path("w/seed.txt")).expect("seed.txt"),
        "seed\n"
    );
    assert!(scratch.path("w/sub/inner.txt").exists());
    let id = sandbox
        .container_named("try")
        .expect("a container")
        .to_owned();
    assert_eq!(mounts(&id), [("/work/w".to_owned(), true)]);

    let mut both = vec![copy(&record), copy(&other)];
    both.sort();
    assert_eq!(networks_and_volumes(&record).1, both);
    sandbox.release(&other);
    assert_eq!(networks_and_volumes(&record).1, [copy(&record)]);
    drop(sandbox);
    assert_eq!(networks_and_volumes(&record), (Vec::new(), Vec::new()));
    std::fs::set_permissions(&secret, std::fs::Permissions::from_mode(0o600)).expect("a mode");

    // A container the copy's container's engine starts sees the copy, not the folder.
    let scratch = Scratch::new("sandbox_copy_view_engine");
    let mut engined = engined(&scratch, &[("w", true)], &engine_table());
    scratch.write("w/seed.txt", "seed\n");
    let record = scratch.path("run.toml");
    let ran = done(engined.run_in(
        in_dind(&record, "try").seeing(&views),
        &format!(
            "docker run --rm --pull never -v /work/w:/w {IMAGE} sh -c 'cat /w/seed.txt && echo inner > /w/inner.txt' && cat w/inner.txt"
        ),
    ));
    assert_eq!((ran.status, ran.output.as_str()), (0, "seed\ninner\n"));
    assert!(!scratch.path("w/inner.txt").exists());
}

#[cfg(test)]
#[test]
fn copy_failure_reported() {
    let scratch = Scratch::new("sandbox_copy_failure_reported");
    let mut sandbox = sandbox(&scratch, &[("w", true)], false, CommandLimits::default());
    scratch.write("w/seed.txt", "seed\n");
    let record = scratch.path("run.toml");

    // The pinned image with cp removed.
    let made = docker(&[
        "create",
        "--pull",
        "never",
        "--network",
        "none",
        "--entrypoint",
        "rm",
        IMAGE,
        "/bin/cp",
    ]);
    let container = String::from_utf8_lossy(&made.stdout).trim().to_owned();
    docker(&["start", "-a", &container]);
    let committed = docker(&["commit", &container]);
    docker(&["rm", "-f", "-v", &container]);
    let uncopying = String::from_utf8_lossy(&committed.stdout).trim().to_owned();

    let views = BTreeMap::from([("w".to_owned(), View::Copy)]);
    let failed = sandbox.run_in(
        Environment::new("try", &uncopying, &record).seeing(&views),
        "echo never > w/never.txt",
    );
    let left = (labelled(&record), networks_and_volumes(&record));
    drop(sandbox);
    docker(&["image", "rm", "-f", &uncopying]);

    let failure = failed.expect_err("the copy fails");
    assert!(
        failure
            .message
            .starts_with("the folder w could not be copied: ")
            && failure.message.contains("cp"),
        "{failure}"
    );
    assert_eq!(left, (Vec::new(), (Vec::new(), Vec::new())));
    assert!(!scratch.path("w/never.txt").exists());
    assert_eq!(
        std::fs::read_to_string(scratch.path("w/seed.txt")).expect("seed.txt"),
        "seed\n"
    );
}

#[cfg(test)]
#[test]
fn runs_released_apart() {
    let scratch = Scratch::new("sandbox_runs_released_apart");
    let mut sandbox = sandbox(&scratch, &[], false, CommandLimits::default());
    let record = scratch.path("run.toml");
    let other = scratch.path("run.toml.invoked/2-inner.toml");
    let (own, its) = (
        Environment::new(SHARED, IMAGE, &record),
        Environment::new(SHARED, IMAGE, &other),
    );

    done(sandbox.run_in(own, "echo one > /tmp/mark"));
    let apart = done(sandbox.run_in(its, "cat /tmp/mark 2>/dev/null || echo none"));
    assert_eq!(apart.output, "none\n");
    let named = |record: &Path| format!("agconflo-{}-{SHARED}", run_id(record));
    let mut both = vec![named(&record), named(&other)];
    both.sort();
    assert_eq!(names(&scratch), both);

    sandbox.release(&other);
    assert_eq!(names(&scratch), [named(&record)]);
    assert_eq!(done(sandbox.run_in(own, "cat /tmp/mark")).output, "one\n");
    let again = done(sandbox.run_in(its, "cat /tmp/mark 2>/dev/null || echo none"));
    assert_eq!(again.output, "none\n");
    drop(sandbox);
    assert_eq!(names(&scratch), Vec::<String>::new());

    // Two runs' engines of one container name alive at once, and one released.
    let scratch = Scratch::new("sandbox_runs_released_apart_engines");
    let table = format!("image = \"{DIND}\"\n{}", confinement());
    let mut engined = engined(&scratch, &[], &table);
    let record = scratch.path("run.toml");
    let other = scratch.path("run.toml.invoked/2-inner.toml");
    for run in [&record, &other] {
        let ran = done(engined.run_in(
            in_dind(run, "build"),
            "docker info --format '{{.ID}}' >/dev/null && echo answered",
        ));
        assert_eq!(ran.output, "answered\n");
    }
    assert_eq!(labelled(&record).len(), 4);
    engined.release(&other);
    let kept = format!("agconflo-{}-build", run_id(&record));
    assert_eq!(
        networks_and_volumes(&record),
        (vec![kept.clone()], vec![format!("{kept}-tmp")])
    );
    assert_eq!(labelled(&record).len(), 2);
    let ran = done(engined.run_in(
        in_dind(&record, "build"),
        "docker info --format '{{.ID}}' >/dev/null && echo answered",
    ));
    assert_eq!(ran.output, "answered\n");
    drop(engined);
    assert_eq!(labelled(&record), Vec::<String>::new());
    assert_eq!(networks_and_volumes(&record), (Vec::new(), Vec::new()));
}

#[cfg(test)]
#[test]
fn wrapper_in_another_image() {
    let scratch = Scratch::new("sandbox_wrapper_in_another_image");
    needs_image(PYTHON);
    let limits = CommandLimits {
        seconds: 2,
        output: 100,
        ..CommandLimits::default()
    };
    let mut sandbox = sandbox(&scratch, &[], false, limits);
    let record = scratch.path("run.toml");
    let python = Environment::new("py", PYTHON, &record);

    let three = done(sandbox.run_in(python, "echo out; echo err >&2; exit 3"));
    assert_eq!((three.status, three.output.as_str()), (3, "out\nerr\n"));

    let started = Instant::now();
    let ended = done(sandbox.run_in(python, "echo started; sleep 30; echo never"));
    assert!(started.elapsed() < Duration::from_secs(10));
    assert_eq!(ended.status, 137);
    assert!(ended.output.starts_with("started"), "{}", ended.output);
    assert!(!ended.output.contains("never"), "{}", ended.output);

    let counted = done(sandbox.run_in(python, "seq 1 300"));
    let text: String = (1..=300).map(|n| format!("{n}\n")).collect();
    assert_eq!(
        counted.output,
        format!(
            "{}\n[{} bytes cut]\n{}",
            &text[..50],
            text.len() - 100,
            &text[text.len() - 50..]
        )
    );

    let left = done(sandbox.run_in(
        python,
        "sleep 40 & (trap '' TERM HUP; sh -c 'sleep 50 &'); echo ok",
    ));
    assert_eq!(left.output, "ok\n");
    let processes = done(sandbox.run_in(
        python,
        "for p in /proc/[0-9]*; do tr '\\0' ' ' < $p/cmdline; echo; done",
    ));
    assert!(
        !processes.output.contains("sleep 40"),
        "{}",
        processes.output
    );
    assert!(
        !processes.output.contains("sleep 50"),
        "{}",
        processes.output
    );
}

#[cfg(test)]
#[test]
fn step_home() {
    let scratch = Scratch::new("sandbox_step_home");
    needs_image(PYTHON);
    let mut sandbox = sandbox(&scratch, &[], false, CommandLimits::default());
    let record = scratch.path("run.toml");
    for environment in [
        Environment::new("a", IMAGE, &record),
        Environment::new("py", PYTHON, &record),
    ] {
        let made = done(sandbox.run_in(environment, "cd ~ && touch here && pwd"));
        assert_eq!((made.status, made.output.as_str()), (0, "/tmp\n"));
        assert_eq!(done(sandbox.run_in(environment, "ls ~/here")).status, 0);
    }
}

#[cfg(test)]
#[test]
fn tmp_limited() {
    let scratch = Scratch::new("sandbox_tmp_limited");
    let limits = CommandLimits {
        tmp: 1_048_576,
        ..CommandLimits::default()
    };
    let mut sandbox = sandbox(&scratch, &[], false, limits);
    let blocks = |sandbox: &mut Sandbox| {
        let listed = done(sandbox.run("df -P /tmp | tail -n 1"));
        listed.output.split_whitespace().nth(1).map(str::to_owned)
    };

    let filled = done(sandbox.run("head -c 2000000 /dev/zero > /tmp/big"));
    assert_ne!(filled.status, 0);
    done(sandbox.run("rm -f /tmp/big"));
    assert_eq!(blocks(&mut sandbox).as_deref(), Some("1024"));

    drop(sandbox);
    let scratch = Scratch::new("sandbox_tmp_limited_default");
    let mut sandbox = self::sandbox(&scratch, &[], false, CommandLimits::default());
    assert_eq!(blocks(&mut sandbox).as_deref(), Some("262144"));
}

#[cfg(test)]
#[test]
fn full_tmp_told() {
    let scratch = Scratch::new("sandbox_full_tmp_told");
    let limits = CommandLimits {
        tmp: 1_048_576,
        ..CommandLimits::default()
    };
    let mut sandbox = sandbox(&scratch, &[], false, limits);
    let told = "[/tmp is full: what the command printed may have been lost]";

    let filled = done(sandbox.run("head -c 2000000 /dev/zero > /tmp/big; echo word"));
    assert!(filled.output.contains(told), "{:?}", filled.output);
    let next = done(sandbox.run("echo again"));
    assert!(next.output.contains(told), "{:?}", next.output);

    done(sandbox.run("rm -f /tmp/big"));
    let quiet = done(sandbox.run("true"));
    assert_eq!((quiet.status, quiet.output.as_str()), (0, ""));
}

#[cfg(test)]
#[test]
fn each_image_ready() {
    let scratch = Scratch::new("sandbox_each_image_ready");
    needs_image(PYTHON);
    let sandbox = sandbox(&scratch, &[], false, CommandLimits::default());

    assert_eq!(sandbox.ready_image(IMAGE), Ok(()));
    assert_eq!(sandbox.ready_image(PYTHON), Ok(()));
    let absent = format!("python@sha256:{}", "0".repeat(64));
    assert_eq!(
        sandbox.ready_image(&absent),
        Err(NotReady::Absent {
            image: absent.clone()
        })
    );
    let listed = docker(&[
        "image",
        "ls",
        "-q",
        "--no-trunc",
        "--filter",
        "reference=python",
    ]);
    assert!(!String::from_utf8_lossy(&listed.stdout).contains(&"0".repeat(64)));
}

#[cfg(test)]
#[test]
fn trust_given() {
    let scratch = Scratch::new("sandbox_trust_given");
    needs_docker();
    let pem = "-----BEGIN CERTIFICATE-----\nMIIBone\n-----END CERTIFICATE-----\n";
    scratch.write("ca.pem", pem);
    std::fs::create_dir_all(scratch.path("w")).expect("the folder");
    let granted = crate::grants::read_grants(&scratch.write(
        "grants.toml",
        format!(
            "image = \"{IMAGE}\"\nactions = [\"run\"]\ntrust = \"ca.pem\"\n\n[folders.w]\npath = \"w\"\nwritable = true\n"
        ),
    ))
    .expect("the grants");
    let record = scratch.path("run.toml");
    let mut trusted = Sandbox::new(&granted, &record);

    let print = "printf '%s\\n' \"$SSL_CERT_FILE\" && cat -- \"$SSL_CERT_FILE\"";
    for container in [SHARED, "other"] {
        let environment = Environment::new(container, IMAGE, &record);
        let printed = done(trusted.run_in(environment, print));
        assert_eq!(printed.status, 0, "{}", printed.output);
        let (path, content) = printed.output.split_once('\n').expect("a path");
        assert!(!path.is_empty() && !path.starts_with("/work"), "{path}");
        assert_eq!(content, pem);

        let changed = done(trusted.run_in(
            environment,
            "echo more >> \"$SSL_CERT_FILE\" || rm -f \"$SSL_CERT_FILE\"; cat \"$SSL_CERT_FILE\"",
        ));
        assert!(changed.output.ends_with(pem), "{}", changed.output);
        assert_eq!(
            std::fs::read_to_string(scratch.path("ca.pem")).expect("ca.pem"),
            pem
        );

        let id = trusted.container_named(container).expect("a container");
        assert_eq!(
            mounts(id),
            [(path.to_owned(), false), ("/work/w".to_owned(), true)]
        );
    }
    drop(trusted);

    let mut sandbox = sandbox(&scratch, &[("w", true)], false, CommandLimits::default());
    let printed = done(sandbox.run("echo \"${SSL_CERT_FILE-unset}\""));
    assert_eq!(printed.output, "unset\n");
    let id = sandbox.container().expect("a container");
    assert_eq!(mounts(id), [("/work/w".to_owned(), true)]);
}

/// A sandbox for a run whose record file is in `scratch`, granted each of
/// `folders`, steps in the engine's image too, and the Docker engine `table`.
#[cfg(test)]
fn engined(scratch: &Scratch, folders: &[(&str, bool)], table: &str) -> Sandbox {
    needs_docker();
    needs_image(DIND);
    let mut text = format!(
        "image = \"{IMAGE}\"\nimages = [\"{DIND}\"]\nactions = [\"read\", \"write\", \"run\"]\n"
    );
    for (name, writable) in folders {
        std::fs::create_dir_all(scratch.path(name)).expect("the folder");
        text.push_str(&format!(
            "\n[folders.{name}]\npath = \"{name}\"\nwritable = {writable}\n"
        ));
    }
    text.push_str(&format!("\n[docker]\n{table}"));
    let grants =
        crate::grants::read_grants(&scratch.write("grants.toml", text)).expect("the grants");
    Sandbox::new(&grants, &scratch.path("run.toml"))
}

/// A `[docker]` table of the tests' engine image, confined as this machine
/// allows and loaded with the test image.
#[cfg(test)]
fn engine_table() -> String {
    format!(
        "image = \"{DIND}\"\n{}images = [\"{IMAGE}\"]\n",
        confinement()
    )
}

/// The container named `container` of `DIND`, of the run whose record file is
/// `record`, asking for an engine.
#[cfg(test)]
fn in_dind<'e>(record: &'e Path, container: &'e str) -> Environment<'e> {
    Environment::new(container, DIND, record).with_engine(true)
}

/// Every network and every volume labelled with the record file `record`.
#[cfg(test)]
fn networks_and_volumes(record: &Path) -> (Vec<String>, Vec<String>) {
    (
        labelled_by(&["network", "ls", "-q", "--format", "{{.Name}}"], record),
        labelled_by(&["volume", "ls", "-q"], record),
    )
}

/// The name of the volume the container `id` has at `/var/lib/docker`, the
/// one the engine image declares, or a panic when it has none.
#[cfg(test)]
fn engine_store(id: &str) -> String {
    let listed = docker(&[
        "inspect",
        "--format",
        "{{range .Mounts}}{{if eq .Destination \"/var/lib/docker\"}}{{.Name}}{{end}}{{end}}",
        id,
    ]);
    assert!(listed.status.success(), "{listed:?}");
    let name = String::from_utf8_lossy(&listed.stdout).trim().to_owned();
    assert!(!name.is_empty(), "{id} has no volume at /var/lib/docker");
    name
}

/// Whether a volume named `name` exists.
#[cfg(test)]
fn volume_exists(name: &str) -> bool {
    docker(&["volume", "inspect", name]).status.success()
}

#[cfg(test)]
#[test]
fn engine_runs_containers() {
    let scratch = Scratch::new("sandbox_engine_runs_containers");
    let mut sandbox = engined(
        &scratch,
        &[("project", true), ("notes", false)],
        &engine_table(),
    );
    scratch.write("project/in.txt", "granted\n");
    scratch.write("notes/n.txt", "kept\n");
    let secret = scratch.write("secret.txt", "outside\n");
    let record = scratch.path("run.toml");
    let run = run_id(&record);

    let ran = done(sandbox.run_in(
        in_dind(&record, "build"),
        &format!(
            "mkdir -p /tmp/t && echo from-the-step > /tmp/t/f && echo \"$DOCKER_HOST\" && docker run --rm --pull never -v /work/project:/p -v /tmp/t:/t {IMAGE} sh -c 'cat /p/in.txt /t/f; echo made > /p/out.txt'"
        ),
    ));
    assert_eq!(ran.status, 0, "{}", ran.output);
    assert_eq!(
        ran.output,
        format!("tcp://agconflo-engine-{run}-build:2375\ngranted\nfrom-the-step\n")
    );
    assert_eq!(
        std::fs::read_to_string(scratch.path("project/out.txt")).expect("out.txt"),
        "made\n"
    );

    let refused = done(sandbox.run_in(
        in_dind(&record, "build"),
        &format!("docker run --rm --pull never -v /work/notes:/n {IMAGE} sh -c 'echo x > /n/new'"),
    ));
    assert_ne!(refused.status, 0, "{}", refused.output);
    assert!(
        refused.output.contains("Read-only file system"),
        "{}",
        refused.output
    );
    assert!(!scratch.path("notes/new").exists());

    let root = done(sandbox.run_in(
        in_dind(&record, "build"),
        &format!(
            "docker run --rm --pull never --privileged -v /:/h {IMAGE} sh -c 'cat /h/work/project/in.txt; test -e \"/h{}\" && echo present || echo absent'",
            secret.display()
        ),
    ));
    assert_eq!(root.output, "granted\nabsent\n", "{}", root.output);

    let network = format!("agconflo-{run}-build");
    let attached = |container: &str| {
        let listed = docker(&[
            "inspect",
            "--format",
            "{{range $name, $_ := .NetworkSettings.Networks}}{{$name}} {{end}}",
            container,
        ]);
        String::from_utf8_lossy(&listed.stdout).trim().to_owned()
    };
    assert_eq!(attached(&format!("agconflo-engine-{run}-build")), network);
    assert_eq!(
        attached(sandbox.container_named("build").expect("a container")),
        network
    );
    let internal = docker(&["network", "inspect", "--format", "{{.Internal}}", &network]);
    assert_eq!(String::from_utf8_lossy(&internal.stdout).trim(), "true");
}

#[cfg(test)]
#[test]
fn engines_named_apart() {
    let scratch = Scratch::new("sandbox_engines_named_apart");
    let mut sandbox = engined(&scratch, &[], &engine_table());
    let record = scratch.path("run.toml");
    for container in ["build", "build-engine", "engine"] {
        let ran = done(sandbox.run_in(
            in_dind(&record, container),
            "test -e /tmp/mark && echo seen; touch /tmp/mark; docker info --format '{{.ID}}' >/dev/null && echo answered",
        ));
        assert_eq!(ran.output, "answered\n", "{container}");
    }
    assert_eq!(labelled(&scratch.path("run.toml")).len(), 6);
}

#[cfg(test)]
#[test]
fn engine_off_the_bridge() {
    let scratch = Scratch::new("sandbox_engine_off_the_bridge");
    needs_docker();
    needs_image(DIND);
    let text = format!(
        "image = \"{IMAGE}\"\nimages = [\"{DIND}\"]\nnetwork = true\nactions = [\"run\"]\n\n[docker]\n{}",
        engine_table()
    );
    let grants =
        crate::grants::read_grants(&scratch.write("grants.toml", text)).expect("the grants");
    let record = scratch.path("run.toml");
    let mut sandbox = Sandbox::new(&grants, &record);
    let ran = done(sandbox.run_in(
        in_dind(&record, "build").online(true),
        "docker version --format '{{.Server.Version}}'",
    ));
    assert_eq!(ran.status, 0, "{}", ran.output);

    let network = format!("agconflo-{}-build", run_id(&scratch.path("run.toml")));
    let attached = |container: &str| {
        let listed = docker(&[
            "inspect",
            "--format",
            "{{range $name, $_ := .NetworkSettings.Networks}}{{$name}} {{end}}",
            container,
        ]);
        let mut names: Vec<String> = String::from_utf8_lossy(&listed.stdout)
            .split_whitespace()
            .map(str::to_owned)
            .collect();
        names.sort();
        names
    };
    let container = sandbox
        .container_named("build")
        .expect("a container")
        .to_owned();
    assert_eq!(attached(&container), [network.clone(), "bridge".to_owned()]);
    assert_eq!(
        attached(&format!(
            "agconflo-engine-{}-build",
            run_id(&scratch.path("run.toml"))
        )),
        [network]
    );

    // A container of the same run asking for no network gets its engine's alone.
    let quiet = done(sandbox.run_in(in_dind(&record, "quiet"), "true"));
    assert_eq!(quiet.status, 0, "{}", quiet.output);
    let container = sandbox
        .container_named("quiet")
        .expect("a container")
        .to_owned();
    assert_eq!(
        attached(&container),
        [format!(
            "agconflo-{}-quiet",
            run_id(&scratch.path("run.toml"))
        )]
    );
}

#[cfg(test)]
#[test]
fn secret_mounted_where_named() {
    needs_docker();
    let scratch = Scratch::new("sandbox_secret_mounted_where_named");
    scratch.write("keys/app.pem", "dummy-secret-value\n");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let key = scratch.path("keys/app.pem");
        std::fs::set_permissions(key, std::fs::Permissions::from_mode(0o600)).expect("the mode");
    }
    let grants = crate::grants::read_grants(&scratch.write(
        "grants.toml",
        format!(
            "image = \"{IMAGE}\"\nactions = [\"run\"]\n\n[secrets]\ngithub = \"keys/app.pem\"\n"
        ),
    ))
    .expect("the grants");
    let record = scratch.path("run.toml");
    let other = scratch.path("other.toml");
    let mut sandbox = Sandbox::new(&grants, &record);
    let named = ["github".to_owned()];

    let holding = Environment::new("gh", IMAGE, &record).holding(&named);
    let read = done(sandbox.run_in(
        holding,
        "cat /run/secrets/github; { echo x > /run/secrets/github; } 2>/dev/null || echo unwritable",
    ));
    assert_eq!(read.output, "dummy-secret-value\nunwritable\n");

    // Another container of the run, and the same name in another run, hold none.
    for environment in [
        Environment::new("look", IMAGE, &record),
        Environment::new(SHARED, IMAGE, &record),
        Environment::new("gh", IMAGE, &other),
    ] {
        let looked = done(sandbox.run_in(environment, "test -e /run/secrets/github; echo $?"));
        assert_eq!(looked.output, "1\n", "{environment:?}");
    }

    // How the container was made names the file, never what it holds.
    let id = sandbox
        .container_named("gh")
        .expect("the container")
        .to_owned();
    let inspected = docker(&["inspect", &id]);
    let text = String::from_utf8_lossy(&inspected.stdout);
    assert!(text.contains("/run/secrets/github"), "{text}");
    assert!(!text.contains("dummy-secret-value"), "{text}");

    // A secret the grants do not give is the engine's failure.
    let unknown = ["search".to_owned()];
    match sandbox.run_in(
        Environment::new("web", IMAGE, &record).holding(&unknown),
        "true",
    ) {
        Err(failure) => assert_eq!(failure.message, "the secret search is not granted"),
        Ok(done) => panic!("expected the secret refused, got {done:?}"),
    }
}

#[cfg(test)]
#[test]
fn settings_handed_where_named() {
    needs_docker();
    let scratch = Scratch::new("sandbox_settings_handed_where_named");
    let grants = crate::grants::read_grants(&scratch.write(
        "grants.toml",
        format!("image = \"{IMAGE}\"\nactions = [\"run\"]\n"),
    ))
    .expect("the grants");
    let record = scratch.path("run.toml");
    let mut sandbox = Sandbox::new(&grants, &record);
    let setting = |name: &str, text: &str| Setting {
        name: name.to_owned(),
        text: text.to_owned(),
    };
    // A command over two lines, quoting; and names the step's wrapper once used for its own.
    let given = [
        setting("graph", "x='it'\"'\"'s'\nprintf '%s|%s\\n' \"$x\" \"$1\""),
        setting("t", "kept"),
        setting("c", "kept too"),
    ];

    let handed = done(sandbox.run_fixed_in(
        Environment::new("w", IMAGE, &record).given(&given),
        "printf '%s|%s\\n' \"$t\" \"$c\"; sh -c \"$graph\" graph \"$1\"",
        &["a \"b\" $e".to_owned()],
    ));
    assert_eq!(handed.status, 0);
    assert_eq!(handed.output, "kept|kept too\nit's|a \"b\" $e\n");

    // Another step of the same container, given none, sees none.
    let bare = done(sandbox.run_in(
        Environment::new("w", IMAGE, &record),
        "echo \"${graph-unset} ${t-unset} ${c-unset}\"",
    ));
    assert_eq!(bare.output, "unset unset unset\n");
}

#[cfg(test)]
#[test]
fn network_where_asked() {
    fn interfaces(sandbox: &mut Sandbox, environment: Environment<'_>) -> Vec<String> {
        let listed = done(sandbox.run_in(environment, "ls /sys/class/net"));
        listed
            .output
            .split_whitespace()
            .map(str::to_owned)
            .collect()
    }
    let limits = CommandLimits::default();
    let scratch = Scratch::new("sandbox_network_where_asked");
    let record = scratch.path("run.toml");
    let mut granted = sandbox(&scratch, &[], true, limits);
    let asking = interfaces(
        &mut granted,
        Environment::new("web", IMAGE, &record).online(true),
    );
    assert!(
        asking.contains(&"lo".to_owned()) && asking.len() > 1,
        "{asking:?}"
    );
    assert_eq!(
        interfaces(&mut granted, Environment::new("try", IMAGE, &record)),
        ["lo"]
    );
    drop(granted);

    let scratch = Scratch::new("sandbox_network_where_asked_ungranted");
    let record = scratch.path("run.toml");
    let mut ungranted = sandbox(&scratch, &[], false, limits);
    assert_eq!(
        interfaces(
            &mut ungranted,
            Environment::new("web", IMAGE, &record).online(true)
        ),
        ["lo"]
    );
}

#[cfg(test)]
#[test]
fn engine_removed() {
    let scratch = Scratch::new("sandbox_engine_removed");
    let record = scratch.path("run.toml");
    let run = run_id(&record);
    let ours = format!("{LABEL}={}", label(&record));
    let theirs = format!("{LABEL}={}", label(&scratch.path("other.toml")));
    let left = format!("agconflo-left-{run}");
    let other = format!("agconflo-other-{run}");
    needs_docker();
    needs_image(DIND);
    docker(&["network", "create", "--internal", "--label", &ours, &left]);
    docker(&["volume", "create", "--label", &ours, &left]);
    docker(&[
        "network",
        "create",
        "--internal",
        "--label",
        &theirs,
        &other,
    ]);
    let killed = docker(&["create", "--pull", "never", "--label", &ours, DIND]);
    let killed_store = engine_store(String::from_utf8_lossy(&killed.stdout).trim());
    assert!(volume_exists(&killed_store));
    assert_eq!(
        networks_and_volumes(&record),
        (vec![left.clone()], vec![left.clone()])
    );

    let stores = {
        let mut sandbox = engined(&scratch, &[], &engine_table());
        done(sandbox.run_in(in_dind(&record, "build"), "true"));
        assert_eq!(
            networks_and_volumes(&record),
            (
                vec![format!("agconflo-{run}-build")],
                vec![format!("agconflo-{run}-build-tmp")]
            )
        );
        assert!(!volume_exists(&killed_store), "{killed_store}");
        let made = labelled(&record);
        assert_eq!(made.len(), 2);
        let stores: Vec<String> = made.iter().map(String::as_str).map(engine_store).collect();
        assert!(
            stores.iter().all(|store| volume_exists(store)),
            "{stores:?}"
        );
        stores
    };
    let theirs_left = docker(&["network", "inspect", "--format", "{{.Name}}", &other]);
    docker(&["network", "rm", &other]);
    assert_eq!(labelled(&record), Vec::<String>::new());
    assert_eq!(networks_and_volumes(&record), (Vec::new(), Vec::new()));
    assert!(
        !stores.iter().any(|store| volume_exists(store)),
        "{stores:?}"
    );
    assert_eq!(String::from_utf8_lossy(&theirs_left.stdout).trim(), other);
}

#[cfg(test)]
#[test]
fn engine_failure_reported() {
    let scratch = Scratch::new("sandbox_engine_failure_reported");
    let record = scratch.path("run.toml");
    let absent = format!("python@sha256:{}", "0".repeat(64));
    let cases = [
        (format!("image = \"{IMAGE}\"\n{}", confinement()), "dockerd"),
        (
            format!("image = \"{DIND}\"\nruntime = \"runc\"\n"),
            "stopped before it answered",
        ),
        (
            format!(
                "{}images = [\"{absent}\"]\n",
                engine_table().replace(&format!("images = [\"{IMAGE}\"]\n"), "")
            ),
            "could not be loaded",
        ),
    ];
    for (table, said) in cases {
        {
            let mut sandbox = engined(&scratch, &[("project", true)], &table);
            match sandbox.run_in(in_dind(&record, "build"), "echo ran") {
                Err(EngineFailure { message }) => {
                    assert!(message.contains(said), "{table}: {message}");
                    if said == "could not be loaded" {
                        assert!(message.contains(&absent), "{message}");
                    }
                }
                Ok(done) => panic!("expected the engine's failure for {table}, got {done:?}"),
            }
        }
        assert_eq!(labelled(&record), Vec::<String>::new(), "{table}");
        assert_eq!(
            networks_and_volumes(&record),
            (Vec::new(), Vec::new()),
            "{table}"
        );
    }
}

#[cfg(test)]
#[test]
fn no_engine_unasked() {
    let scratch = Scratch::new("sandbox_no_engine_unasked");
    let mut sandbox = engined(&scratch, &[], &engine_table());
    let record = scratch.path("run.toml");
    let reaching = "echo \"${DOCKER_HOST:-unset}\"; touch /tmp/mark && echo written";
    let unasked = done(sandbox.run_in(Environment::new("look", IMAGE, &record), reaching));
    assert_eq!(unasked.output, "unset\nwritten\n");
    assert_eq!(labelled(&record).len(), 1);
    assert_eq!(networks_and_volumes(&record), (Vec::new(), Vec::new()));

    // Beside it, in the same run, one that asks is given its own.
    let asked = done(sandbox.run_in(in_dind(&record, "build"), reaching));
    let run = run_id(&record);
    assert_eq!(
        asked.output,
        format!("tcp://agconflo-engine-{run}-build:2375\nwritten\n")
    );
    assert_eq!(labelled(&record).len(), 3);
}

#[cfg(test)]
#[test]
fn no_engine_ungranted() {
    let scratch = Scratch::new("sandbox_no_engine_ungranted");
    let record = scratch.path("run.toml");
    let mut sandbox = sandbox(&scratch, &[], false, CommandLimits::default());
    let ran = done(sandbox.run("echo \"${DOCKER_HOST-unset}\""));
    assert_eq!(ran.output, "unset\n");
    assert_eq!(labelled(&record).len(), 1);
    assert_eq!(networks_and_volumes(&record), (Vec::new(), Vec::new()));
}

#[cfg(test)]
#[test]
fn docker_ready() {
    let scratch = Scratch::new("sandbox_docker_ready");
    let sandbox = sandbox(&scratch, &[], false, CommandLimits::default());
    needs_image(DIND);
    let absent = format!("python@sha256:{}", "0".repeat(64));
    let engine = |runtime: Option<&str>, images: &[&str]| Docker {
        image: DIND.to_owned(),
        runtime: runtime.map(str::to_owned),
        privileged: runtime.is_none(),
        images: images.iter().map(|image| (*image).to_owned()).collect(),
        storage: None,
    };

    assert_eq!(
        sandbox.ready_docker(&engine(Some("no-such-runtime"), &[IMAGE, &absent])),
        [
            NotReady::NoRuntime {
                runtime: "no-such-runtime".to_owned()
            },
            NotReady::Absent {
                image: absent.clone()
            },
        ]
    );
    assert_eq!(
        sandbox.ready_docker(&engine(Some("runc"), &[IMAGE, PYTHON])),
        []
    );
    assert_eq!(sandbox.ready_docker(&engine(None, &[IMAGE])), []);

    let unreachable = Sandbox::new(
        &grants(&scratch, &[], false, CommandLimits::default()),
        &scratch.path("run.toml"),
    )
    .with_env("DOCKER_HOST", "tcp://127.0.0.1:1");
    let faults = unreachable.ready_docker(&engine(Some("no-such-runtime"), &[IMAGE, &absent]));
    assert!(
        matches!(faults.as_slice(), [NotReady::Engine(_)]),
        "{faults:?}"
    );
}

#[cfg(test)]
#[test]
fn classic_store_told() {
    let containerd = r#"[["driver-type","io.containerd.snapshotter.v1"]]"#;
    let classic = r#"[["Backing Filesystem","btrfs"],["Supports d_type","true"],["Using metacopy","false"],["Native Overlay Diff","true"],["userxattr","true"]]"#;
    assert!(keeps_digests(containerd));
    assert!(!keeps_digests(classic));
    assert!(!keeps_digests(""));
}

/// A tar entry of ustar's form: `name`'s header, with the size of `content`
/// and its checksum, then `content` padded to whole blocks.
#[cfg(test)]
fn tar_entry(name: &str, content: &[u8]) -> Vec<u8> {
    let mut header = [0u8; 512];
    header[..name.len()].copy_from_slice(name.as_bytes());
    header[100..108].copy_from_slice(b"0000644\0");
    header[124..136].copy_from_slice(format!("{:011o}\0", content.len()).as_bytes());
    header[156] = b'0';
    header[257..265].copy_from_slice(b"ustar\x0000");
    header[148..156].copy_from_slice(b"        ");
    let sum: u32 = header.iter().map(|&byte| u32::from(byte)).sum();
    header[148..156].copy_from_slice(format!("{sum:06o}\0 ").as_bytes());
    let mut entry = header.to_vec();
    entry.extend_from_slice(content);
    entry.resize(512 + content.len().div_ceil(512) * 512, 0);
    entry
}

/// Each entry of the tar archive `archive`, as its name and content, each
/// header's checksum found right - or a panic naming what is wrong.
#[cfg(test)]
fn tar_entries(archive: &[u8]) -> Vec<(String, Vec<u8>)> {
    let mut entries = Vec::new();
    let mut at = 0;
    loop {
        let header: &[u8; 512] = archive[at..at + 512].try_into().expect("a whole header");
        if header.iter().all(|&byte| byte == 0) {
            assert!(
                archive[at..].iter().all(|&byte| byte == 0),
                "only zeros after the end"
            );
            return entries;
        }
        let mut blank = *header;
        blank[148..156].copy_from_slice(b"        ");
        let sum: u32 = blank.iter().map(|&byte| u32::from(byte)).sum();
        let written = String::from_utf8_lossy(&header[148..154]).into_owned();
        assert_eq!(
            u32::from_str_radix(&written, 8),
            Ok(sum),
            "the checksum of {}",
            entry_name(header)
        );
        let size = entry_size(header).expect("a size") as usize;
        entries.push((
            entry_name(header),
            archive[at + 512..at + 512 + size].to_vec(),
        ));
        at += 512 + size.div_ceil(512) * 512;
    }
}

#[cfg(test)]
const INDEX: &str = r#"{"schemaVersion":2,"manifests":[{"mediaType":"application/vnd.oci.image.index.v1+json","digest":"sha256:294b","size":9218},{"digest":"sha256:aaaa","size":1,"annotations":{"kept":"yes"}}]}"#;

#[cfg(test)]
proptest::proptest! {
    #[test]
    fn named_annotates_only_the_index(
        before in proptest::collection::vec(proptest::collection::vec(proptest::num::u8::ANY, 0..1500), 0..4),
        after in proptest::collection::vec(proptest::collection::vec(proptest::num::u8::ANY, 0..1500), 0..4),
    ) {
        let mut archive = Vec::new();
        let mut expected = Vec::new();
        for (n, content) in before.iter().enumerate() {
            archive.extend(tar_entry(&format!("blobs/sha256/b{n}"), content));
            expected.push((format!("blobs/sha256/b{n}"), content.clone()));
        }
        archive.extend(tar_entry("index.json", INDEX.as_bytes()));
        for (n, content) in after.iter().enumerate() {
            archive.extend(tar_entry(&format!("blobs/sha256/a{n}"), content));
        }
        archive.extend([0u8; 1024]);
        let mut out = Vec::new();
        named(archive.as_slice(), &mut out, IMAGE).expect("the archive named");

        let entries = tar_entries(&out);
        let index = entries.iter().position(|(name, _)| name == "index.json").expect("index.json");
        proptest::prop_assert_eq!(&entries[..index], expected.as_slice());
        for (n, content) in after.iter().enumerate() {
            proptest::prop_assert_eq!(&entries[index + 1 + n], &(format!("blobs/sha256/a{n}"), content.clone()));
        }
        let written: serde_json::Value = serde_json::from_slice(&entries[index].1).expect("JSON");
        let manifests = written["manifests"].as_array().expect("manifests");
        proptest::prop_assert_eq!(manifests.len(), 2);
        for manifest in manifests {
            proptest::prop_assert_eq!(manifest["annotations"][IMAGE_NAME].as_str(), Some(IMAGE));
        }
        proptest::prop_assert_eq!(manifests[1]["annotations"]["kept"].as_str(), Some("yes"));
        proptest::prop_assert_eq!(manifests[0]["digest"].as_str(), Some("sha256:294b"));
    }
}

#[cfg(test)]
#[test]
fn named_refuses_broken_archives() {
    let refused = |archive: Vec<u8>| {
        named(archive.as_slice(), Vec::new(), IMAGE)
            .expect_err("the archive refused")
            .to_string()
    };
    let blob = tar_entry("blobs/sha256/b", b"layer");
    let index = tar_entry("index.json", INDEX.as_bytes());
    let end = [0u8; 1024];

    let without = [blob.clone(), end.to_vec()].concat();
    assert!(refused(without).contains("holds no index.json"));
    let cut = [blob.clone(), index.clone()].concat();
    assert!(refused(cut[..cut.len() - 300].to_vec()).contains("ended"));
    assert!(refused(blob[..700].to_vec()).contains("ended"));
    let unindexed = [tar_entry("index.json", b"[1, 2]"), end.to_vec()].concat();
    assert!(refused(unindexed).contains("no image index"));
    let whole = [blob, index, end.to_vec()].concat();
    assert!(named(whole.as_slice(), Vec::new(), IMAGE).is_ok());
}

#[cfg(test)]
#[test]
fn reach_given() {
    let scratch = Scratch::new("sandbox_reach_given");
    needs_docker();
    needs_image(DIND);
    let reach = "network = true\nproxy = \"http://192.0.2.1:3128\"\n\n[hosts]\n\"github.com\" = \"192.0.2.7\"\n\"v6.example\" = \"2001:db8::1\"\n";
    let with = |docker: &str| {
        let text = format!(
            "image = \"{IMAGE}\"\nimages = [\"{DIND}\"]\nactions = [\"run\"]\n{reach}{docker}"
        );
        let grants =
            crate::grants::read_grants(&scratch.write("grants.toml", text)).expect("the grants");
        Sandbox::new(&grants, &scratch.path("run.toml"))
    };
    let print = "for v in HTTP_PROXY HTTPS_PROXY http_proxy https_proxy NO_PROXY no_proxy; do eval \"echo \\\"$v=\\${$v-unset}\\\"\"; done; grep -E 'github.com|v6.example' /etc/hosts | tr -s ' \\t' ' '";
    let proxy = "http://192.0.2.1:3128";
    let expected = |direct: &str| {
        format!(
            "HTTP_PROXY={proxy}\nHTTPS_PROXY={proxy}\nhttp_proxy={proxy}\nhttps_proxy={proxy}\nNO_PROXY={direct}\nno_proxy={direct}\n192.0.2.7 github.com\n2001:db8::1 v6.example\n"
        )
    };

    let mut plain = with("");
    let printed = done(plain.run(print));
    assert_eq!(printed.output, expected("localhost,127.0.0.1"));
    drop(plain);

    let mut engined = with(&format!("\n[docker]\n{}", engine_table()));
    let record = scratch.path("run.toml");
    let printed = done(engined.run_in(in_dind(&record, "build"), print));
    let engine = format!(
        "agconflo-engine-{}-build",
        run_id(&scratch.path("run.toml"))
    );
    assert_eq!(
        printed.output,
        expected(&format!("localhost,127.0.0.1,{engine}"))
    );
    let answered = done(engined.run_in(
        in_dind(&record, "build"),
        "docker version --format '{{.Server.Version}}' >/dev/null && echo answered",
    ));
    assert_eq!(answered.output, "answered\n");
    drop(engined);

    let mut unreached = sandbox(&scratch, &[], true, CommandLimits::default());
    let printed = done(unreached.run(print));
    assert_eq!(
        printed.output,
        "HTTP_PROXY=unset\nHTTPS_PROXY=unset\nhttp_proxy=unset\nhttps_proxy=unset\nNO_PROXY=unset\nno_proxy=unset\n"
    );
}

#[cfg(test)]
#[test]
fn stopped_command_told() {
    let scratch = Scratch::new("sandbox_stopped_command_told");
    let limits = CommandLimits {
        seconds: 2,
        ..CommandLimits::default()
    };
    needs_image(PYTHON);
    let mut sandbox = sandbox(&scratch, &[], false, limits);
    let record = scratch.path("run.toml");

    // Busybox's sh and timeout, then dash and coreutils' timeout.
    for (container, image) in [("tools", IMAGE), ("py", PYTHON)] {
        let mut run = |command: &str| {
            let environment = Environment::new(container, image, &record);
            let ran = done(sandbox.run_in(environment, command));
            assert_eq!(ran.lost.is_some(), command.contains("-9 -1"), "{command}");
            (ran.status, ran.output, ran.stopped)
        };
        for (command, status, output) in [
            ("echo x", 0, "x\n"),
            ("echo x; exit 3", 3, "x\n"),
            ("echo x; exit 137", 137, "x\n"),
            ("echo x; sleep 40 &", 0, "x\n"),
            ("echo ended; echo ended >&3", 2, "ended\n"),
        ] {
            let (ended, printed, stopped) = run(command);
            assert_eq!(stopped, None, "{image}: {command}");
            if command.contains("&3") {
                // The shell's own word of a descriptor it does not hold differs between the two.
                assert!(ended != 0 && printed.starts_with(output), "{printed}");
            } else {
                assert_eq!((ended, printed.as_str()), (status, output), "{command}");
            }
        }
        let (ended, _, stopped) = run("kill -9 $$");
        assert_eq!((ended, stopped), (137, None), "ended by its own signal");

        for command in [
            "echo started; echo ended >&3; echo ended; echo ended >&2; sleep 30; echo never",
            "trap '' TERM; echo started; while :; do :; done",
        ] {
            let (status, output, stopped) = run(command);
            assert_eq!(status, 137);
            assert!(output.starts_with("started\n") && !output.contains("never"));
            assert_eq!(
                stopped.as_deref(),
                Some(
                    "it was stopped before it came to its end, as the grants' limit of 2 seconds stops a longer one"
                ),
                "{image}: {command}"
            );
        }
        let (_, _, stopped) = run("kill -9 -1; sleep 1");
        assert_eq!(
            stopped.as_deref(),
            Some("it killed the shell it was run by, so how it ended is not known")
        );
    }
}

#[cfg(test)]
#[test]
fn lost_output_told() {
    let scratch = Scratch::new("sandbox_lost_output_told");
    let limits = CommandLimits {
        output: 100,
        tmp: 1 << 20,
        ..CommandLimits::default()
    };
    let mut sandbox = sandbox(&scratch, &[], false, limits);
    let mut lost = |command: &str| done(sandbox.run(command)).lost;

    let printing = |bytes: usize| format!("head -c {bytes} /dev/zero | tr '\\0' a");
    for whole in [0, 1, 99, 100] {
        assert_eq!(lost(&printing(whole)), None, "{whole} bytes");
    }
    // What a command prints is not taken for the sandbox's own word of a cut.
    assert_eq!(lost("printf '\\n[900 bytes cut]\\n'"), None);
    for cut in [101, 5000] {
        assert_eq!(
            lost(&printing(cut)).as_deref(),
            Some("it was cut at the 100 bytes the grants let a step give back"),
            "{cut} bytes"
        );
    }
    assert!(lost("rm -rf /tmp/*; echo x").is_some(), "its file removed");

    let full = "/tmp was full, so what it printed may have been lost";
    assert_eq!(
        lost("head -c 3000000 /dev/zero >/tmp/big; echo x").as_deref(),
        Some(full)
    );
    assert_eq!(lost("echo y").as_deref(), Some(full), "while it stays full");
    assert_eq!(lost("rm -f /tmp/big"), None);
    assert_eq!(lost("echo z"), None);
}

#[cfg(test)]
#[test]
fn engine_storage() {
    let scratch = Scratch::new("sandbox_engine_storage");
    let within = scratch.path("storage");
    std::fs::create_dir_all(&within).expect("the storage");
    let record = scratch.path("run.toml");
    let run = run_id(&record);
    let own = format!("agconflo-engine-{run}-build");
    // What a killed run's engine left, and what is none of this run's.
    scratch.write(&format!("storage/agconflo-engine-{run}-gone/left"), "x");
    scratch.write("storage/agconflo-engine-00000000-build/theirs", "x");
    let held = || {
        let mut names: Vec<String> = std::fs::read_dir(&within)
            .expect("the storage")
            .map(|entry| {
                entry
                    .expect("an entry")
                    .file_name()
                    .to_string_lossy()
                    .into_owned()
            })
            .collect();
        names.sort();
        names
    };
    let table = format!("{}storage = \"storage\"\n", engine_table());
    {
        let mut sandbox = engined(&scratch, &[], &table);
        let ran = done(sandbox.run_in(
            in_dind(&record, "build"),
            &format!("docker run --rm --pull never {IMAGE} echo ran"),
        ));
        assert_eq!(
            (ran.status, ran.output.as_str()),
            (0, "ran\n"),
            "{}",
            ran.output
        );
        let mut wanted = vec!["agconflo-engine-00000000-build".to_owned(), own.clone()];
        wanted.sort();
        assert_eq!(held(), wanted, "the engine's own, and no killed one's");
        let mounted = docker(&[
            "inspect",
            "--format",
            "{{range .Mounts}}{{if eq .Destination \"/var/lib/docker\"}}{{.Type}} {{.Source}}{{end}}{{end}}",
            &own,
        ]);
        assert_eq!(
            String::from_utf8_lossy(&mounted.stdout).trim(),
            format!("bind {}", within.join(&own).display()),
            "its data is there and in no volume"
        );
        let second = done(sandbox.run_in(
            in_dind(&record, "gate"),
            &format!("docker image inspect --format there {IMAGE}"),
        ));
        assert_eq!(second.output.trim(), "there", "{}", second.output);
        assert_eq!(
            held().len(),
            3,
            "a second engine has its own beside the first's"
        );
    }
    assert_eq!(
        held(),
        ["agconflo-engine-00000000-build"],
        "gone with their engines"
    );
}
