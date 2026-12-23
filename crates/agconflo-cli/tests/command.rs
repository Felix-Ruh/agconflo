//! The `agconflo` binary, run as a person runs it: in a directory of its own,
//! with a stub provider on the loopback interface for any model, and with no
//! provider's key variable in its environment.

use std::io::{Read, Write};
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const BINARY: &str = env!("CARGO_BIN_EXE_agconflo");

/// Every node type the tests' workflows use.
const TYPES: &str = "[types.begin]\nrequired = { brief = \"note\" }\noutput = \"note\"\n\n[types.ask]\nrequired = { before = \"note\" }\noutput = \"note\"\n\n[types.count]\nrequired = { before = \"note\" }\noutput = \"note\"\n\n[types.review]\nrequired = { before = \"note\" }\noutput = \"note\"\n\n[types.join]\nrequired = { before = \"note\", start = \"note\" }\noutput = \"note\"\n\n[types.add]\nrequired = { before = \"note\" }\noutput = \"note\"\n\n[types.broken]\nrequired = { before = \"note\" }\noutput = \"note\"\n\n[types.stop]\nrequired = { before = \"note\" }\nroutes = true\n";

/// The scripts, by file: `begin` passes its brief on, `ask` and
/// `count` put what came before to the roles `helping` and `counting`, `join`
/// joins the start and what came before with `/`, `add` appends `+c`, and
/// `stop` routes nowhere.
const SCRIPTS: [(&str, &str); 7] = [
    (
        "begin.lua",
        "local given, host = ...\nreturn host.compose(host.output, {given.brief}, '')\n",
    ),
    (
        "ask.lua",
        "local given, host = ...\nreturn host.text(host.output, host.complete('helping', given.before):render())\n",
    ),
    (
        "count.lua",
        "local given, host = ...\nreturn host.text(host.output, host.complete('counting', given.before):render())\n",
    ),
    (
        "join.lua",
        "local given, host = ...\nreturn host.compose(host.output, {given.start, given.before}, '/')\n",
    ),
    (
        "add.lua",
        "local given, host = ...\nreturn host.text(host.output, given.before:render() .. '+c')\n",
    ),
    ("broken.lua", "error('broke here')\n"),
    ("stop.lua", "local given, host = ...\nhost.route({})\n"),
];

/// A directory for one test's files, removed when it is dropped.
struct Scratch {
    root: PathBuf,
}

impl Scratch {
    fn new(test: &str) -> Self {
        let root = std::env::temp_dir().join(format!("agconflo-cli-{test}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).expect("a scratch directory");
        Self { root }
    }

    fn path(&self, file: &str) -> PathBuf {
        self.root.join(file)
    }

    fn write(&self, file: &str, text: impl AsRef<[u8]>) -> PathBuf {
        let path = self.path(file);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).expect("the file's directory");
        }
        std::fs::write(&path, text).expect("the file written");
        path
    }

    /// A project whose workflow document is `flow`, under a budget of `budget`,
    /// with a person performing `review`.
    fn project(&self, flow: &str, budget: usize) {
        self.write("types.toml", TYPES);
        for (file, text) in SCRIPTS {
            self.write(file, text);
        }
        self.write("flow.toml", flow);
        self.write(
            "manifest.toml",
            format!(
                "workflow = \"flow.toml\"\ntypes = [\"types.toml\"]\nbudget = {budget}\npersons = [\"review\"]\n\n[scripts]\nbegin = \"begin.lua\"\nask = \"ask.lua\"\ncount = \"count.lua\"\njoin = \"join.lua\"\nadd = \"add.lua\"\nbroken = \"broken.lua\"\nstop = \"stop.lua\"\n"
            ),
        );
    }

    /// A model mapping sending `helping` to `helping` and `counting` to
    /// `counting`, written as `file`.
    fn models(&self, file: &str, helping: &Stub, counting: &Stub) {
        self.write(
            file,
            format!(
                "[models]\nhelping = {{ model = \"openai::helper\", endpoint = \"{}\" }}\ncounting = {{ model = \"openai::counter\", endpoint = \"{}\" }}\n[roles]\nhelping = [\"helping\"]\ncounting = [\"counting\"]\n",
                helping.base, counting.base
            ),
        );
    }

    /// The binary, run in this directory with `args`.
    fn agconflo(&self, args: &[&str]) -> Command {
        let mut command = Command::new(BINARY);
        command.current_dir(&self.root).args(args);
        for (name, _) in std::env::vars_os() {
            if name.to_string_lossy().ends_with("_API_KEY") {
                command.env_remove(name);
            }
        }
        command
    }

    /// The binary run to its end with `args`: its status, standard output and
    /// standard error.
    fn ran(&self, args: &[&str]) -> (i32, String, String) {
        let output = self.agconflo(args).output().expect("the binary ran");
        (
            output.status.code().expect("an exit status"),
            String::from_utf8(output.stdout).expect("text on standard output"),
            String::from_utf8(output.stderr).expect("text on standard error"),
        )
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

/// A chain: `first` begins, `second` is of `middle`, `third` adds.
fn chain(middle: &str) -> String {
    format!(
        "name = \"chain\"\noutput = \"third\"\n\n[instances.first]\nnode_type = \"begin\"\n\n[instances.second]\nnode_type = \"{middle}\"\nbindings = {{ before = \"first\" }}\n\n[instances.third]\nnode_type = \"add\"\nbindings = {{ before = \"second\" }}\n"
    )
}

/// `first` begins, a person reviews it as `second`, and `third` joins the two.
const PERSON: &str = "name = \"reviewed\"\noutput = \"third\"\n\n[instances.first]\nnode_type = \"begin\"\n\n[instances.second]\nnode_type = \"review\"\nbindings = { before = \"first\" }\n\n[instances.third]\nnode_type = \"join\"\nbindings = { before = \"second\", start = \"first\" }\n";

/// `first` begins, `second` asks the counting role, `third` the helping one.
const TWO_MODELS: &str = "name = \"two\"\noutput = \"third\"\n\n[instances.first]\nnode_type = \"begin\"\n\n[instances.second]\nnode_type = \"count\"\nbindings = { before = \"first\" }\n\n[instances.third]\nnode_type = \"ask\"\nbindings = { before = \"second\" }\n";

/// `first` begins and a router routes nowhere, the designated `second` on
/// its one branch.
const STOPPED: &str = "name = \"stopped\"\noutput = \"second\"\n\n[instances.first]\nnode_type = \"begin\"\n\n[instances.route]\nnode_type = \"stop\"\nbindings = { before = \"first\" }\nbranches = { on = [\"second\"] }\n\n[instances.second]\nnode_type = \"add\"\nbindings = { before = { from = \"route\", input = \"before\" } }\n";

/// The HTTP response of a provider in OpenAI's chat-completions format answering `answer`.
fn completion(answer: &str) -> String {
    let reply = serde_json::json!({
        "id": "c", "object": "chat.completion", "created": 0, "model": "stub",
        "choices": [{"index": 0, "finish_reason": "stop",
                     "message": {"role": "assistant", "content": answer}}],
        "usage": {"prompt_tokens": 1, "completion_tokens": 1, "total_tokens": 2}
    })
    .to_string();
    format!(
        "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{reply}",
        reply.len()
    )
}

/// A stub provider in OpenAI's chat-completions format, answering every
/// request with one text or holding every one open, and counting them.
struct Stub {
    base: String,
    requests: Arc<Mutex<usize>>,
}

impl Stub {
    fn answering(answer: &str) -> Self {
        Self::serving(Some(answer.to_owned()))
    }

    fn holding() -> Self {
        Self::serving(None)
    }

    fn serving(answer: Option<String>) -> Self {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("a loopback port");
        let base = format!("http://{}/v1/", listener.local_addr().expect("an address"));
        let requests = Arc::new(Mutex::new(0));
        let counted = requests.clone();
        std::thread::spawn(move || {
            let mut held = Vec::new();
            for mut connection in listener.incoming().flatten() {
                if !read_request(&mut connection) {
                    continue;
                }
                *counted.lock().expect("the count") += 1;
                let Some(answer) = &answer else {
                    held.push(connection);
                    continue;
                };
                let _ = connection.write_all(completion(answer).as_bytes());
            }
        });
        Self { base, requests }
    }

    fn requests(&self) -> usize {
        *self.requests.lock().expect("the count")
    }

    /// Waits until the stub has been sent `count` requests, for up to ten
    /// seconds.
    fn until(&self, count: usize) {
        let started = Instant::now();
        while self.requests() < count {
            assert!(
                started.elapsed() < Duration::from_secs(10),
                "the stub was never asked"
            );
            std::thread::sleep(Duration::from_millis(10));
        }
    }
}

/// A stub provider answering every request with `answer` once it is let to: requests counted, and
/// the switch letting it.
fn answering_once_let(answer: &'static str) -> (Stub, Arc<std::sync::atomic::AtomicBool>) {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("a loopback port");
    let base = format!("http://{}/v1/", listener.local_addr().expect("an address"));
    let (requests, lets) = (Arc::new(Mutex::new(0)), Arc::default());
    let (counted, let_to): (_, Arc<std::sync::atomic::AtomicBool>) =
        (requests.clone(), Arc::clone(&lets));
    std::thread::spawn(move || {
        for mut connection in listener.incoming().flatten() {
            if !read_request(&mut connection) {
                continue;
            }
            *counted.lock().expect("the count") += 1;
            while !let_to.load(std::sync::atomic::Ordering::SeqCst) {
                std::thread::sleep(Duration::from_millis(5));
            }
            let _ = connection.write_all(completion(answer).as_bytes());
        }
    });
    (Stub { base, requests }, lets)
}

/// A stub provider answering every request with `answer` over connections it keeps, each closed
/// once it has been idle for `idle` after an answer.
fn keeping(answer: &str, idle: Duration) -> Stub {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("a loopback port");
    let base = format!("http://{}/v1/", listener.local_addr().expect("an address"));
    let requests = Arc::new(Mutex::new(0));
    let counted = Arc::clone(&requests);
    let reply = completion(answer).replace("connection: close\r\n", "");
    std::thread::spawn(move || {
        for mut connection in listener.incoming().flatten() {
            let (counted, reply) = (Arc::clone(&counted), reply.clone());
            std::thread::spawn(move || {
                while read_request(&mut connection) {
                    *counted.lock().expect("the count") += 1;
                    let _ = connection.write_all(reply.as_bytes());
                    let _ = connection.set_read_timeout(Some(idle));
                }
            });
        }
    });
    Stub { base, requests }
}

/// Whether one whole HTTP request was read from `connection`.
fn read_request(connection: &mut std::net::TcpStream) -> bool {
    let mut received = Vec::new();
    let mut chunk = [0u8; 8192];
    loop {
        let Ok(read) = connection.read(&mut chunk) else {
            return false;
        };
        if read == 0 {
            return false;
        }
        received.extend_from_slice(&chunk[..read]);
        let Some(end) = received.windows(4).position(|w| w == b"\r\n\r\n") else {
            continue;
        };
        let head = String::from_utf8_lossy(&received[..end]).to_ascii_lowercase();
        let length: usize = head
            .lines()
            .find_map(|line| line.strip_prefix("content-length:"))
            .and_then(|value| value.trim().parse().ok())
            .unwrap_or(0);
        if received.len() >= end + 4 + length {
            return true;
        }
    }
}

/// A child process killed when it is dropped.
struct Running(Child);

impl Drop for Running {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

#[test]
fn commands_reach_the_runner() {
    let scratch = Scratch::new("commands_reach_the_runner");
    scratch.project(PERSON, 5);
    scratch.write("brief.txt", "a b|X Y\r\n");
    scratch.write("answer.txt", "ans wer\r\n");

    let (status, out, _) = scratch.ran(&["check", "manifest.toml"]);
    assert_eq!((status, out.as_str()), (0, ""));

    let (status, out, err) = scratch.ran(&[
        "run",
        "manifest.toml",
        "--record",
        "run.toml",
        "--arg-file",
        "first",
        "brief",
        "brief.txt",
    ]);
    assert_eq!(status, 3, "{err}");
    assert!(out.contains("instance: second"), "{out}");

    let answer = [
        "answer",
        "manifest.toml",
        "--record",
        "run.toml",
        "--instance",
        "second",
        "--text-file",
        "answer.txt",
    ];
    let (status, out, err) = scratch.ran(&answer);
    assert_eq!(
        (status, out.as_str()),
        (0, "a b|X Y\r\n/ans wer\r\n"),
        "{err}"
    );

    let (status, out, err) = scratch.ran(&["resume", "manifest.toml", "--record", "run.toml"]);
    assert_eq!(
        (status, out.as_str()),
        (0, "a b|X Y\r\n/ans wer\r\n"),
        "{err}"
    );
}

/// A project of the chain through `add`, whose `begin` and `add` scripts both
/// require the module `shout`, with `modules` appended to its manifest.
fn shouting(scratch: &Scratch, modules: &str) {
    scratch.project(&chain("add"), 5);
    scratch.write(
        "begin.lua",
        "local given, host = ...\nlocal shout = require('shout')\nreturn host.text(host.output, shout.loud(given.brief:render()))\n",
    );
    scratch.write(
        "add.lua",
        "local given, host = ...\nreturn host.text(host.output, given.before:render() .. '+' .. require('shout').loud('c'))\n",
    );
    let manifest = std::fs::read_to_string(scratch.path("manifest.toml")).expect("the manifest");
    scratch.write("manifest.toml", format!("{manifest}{modules}"));
}

#[test]
fn module_shared() {
    let scratch = Scratch::new("module_shared");
    shouting(&scratch, "\n[modules]\nshout = \"lib/shout.lua\"\n");
    scratch.write(
        "lib/shout.lua",
        "return { loud = function(text) return text:upper() .. '!' end }\n",
    );

    let (status, out, err) = scratch.ran(&["check", "manifest.toml"]);
    assert_eq!((status, out.as_str()), (0, ""), "{err}");
    let (status, out, err) = scratch.ran(&[
        "run",
        "manifest.toml",
        "--record",
        "run.toml",
        "--arg",
        "first",
        "brief",
        "a b",
    ]);
    assert_eq!((status, out.as_str()), (0, "A B!+C!+C!"), "{err}");
}

#[test]
fn unsupplied_module_fails() {
    let scratch = Scratch::new("unsupplied_module_fails");
    shouting(&scratch, "");

    let (status, out, err) = scratch.ran(&[
        "run",
        "manifest.toml",
        "--record",
        "run.toml",
        "--arg",
        "first",
        "brief",
        "a b",
    ]);
    assert_eq!((status, out.as_str()), (5, ""), "{err}");
    assert!(
        err.contains("no module is supplied under the name \"shout\""),
        "{err}"
    );
}

#[test]
fn module_fault_refused() {
    let scratch = Scratch::new("module_fault_refused");
    shouting(&scratch, "\n[modules]\nshout = \"lib/shout.lua\"\n");
    scratch.write("lib/shout.lua", "return {\n  loud = function(text)\n");

    let (status, _, err) = scratch.ran(&["check", "manifest.toml"]);
    assert_eq!(status, 4, "{err}");
    assert!(
        err.contains("the module shout in lib/shout.lua does not compile")
            && err.contains("lib/shout.lua:"),
        "{err}"
    );
    let (status, out, err) = scratch.ran(&[
        "run",
        "manifest.toml",
        "--record",
        "run.toml",
        "--arg",
        "first",
        "brief",
        "a b",
    ]);
    assert_eq!((status, out.as_str()), (4, ""), "{err}");
    assert!(
        err.contains("the module shout in lib/shout.lua does not compile"),
        "{err}"
    );
    assert!(!scratch.path("run.toml").exists(), "no record is left");
}

#[test]
fn resumed_after_a_kill() {
    let scratch = Scratch::new("resumed_after_a_kill");
    scratch.project(TWO_MODELS, 5);
    let counting = Stub::answering("counted");
    let holding = Stub::holding();
    scratch.models("holding.toml", &holding, &counting);

    let running = Running(
        scratch
            .agconflo(&[
                "run",
                "manifest.toml",
                "--record",
                "run.toml",
                "--models",
                "holding.toml",
                "--arg",
                "first",
                "brief",
                "x",
            ])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .expect("the run started"),
    );
    holding.until(1);
    drop(running);

    let answering = Stub::answering("helped");
    scratch.models("answering.toml", &answering, &counting);
    let (status, out, err) = scratch.ran(&[
        "resume",
        "manifest.toml",
        "--record",
        "run.toml",
        "--models",
        "answering.toml",
    ]);
    assert_eq!((status, out.as_str()), (0, "helped"), "{err}");
    assert_eq!(counting.requests(), 1);
}

#[test]
fn paused_and_resumed() {
    let scratch = Scratch::new("paused_and_resumed");
    scratch.project(TWO_MODELS, 5);
    let (counting, lets) = answering_once_let("counted");
    let helping = Stub::answering("helped");
    scratch.models("models.toml", &helping, &counting);
    let files = [
        "manifest.toml",
        "--record",
        "run.toml",
        "--models",
        "models.toml",
    ];

    let mut running = Running(
        scratch
            .agconflo(&[&["run"], &files[..], &["--arg", "first", "brief", "x"]].concat())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("the run started"),
    );
    counting.until(1);
    // Asked while its second step waits for its model: told at once, and the run goes on.
    let (status, out, err) = scratch.ran(&["pause", "run.toml"]);
    assert_eq!((status, out.as_str()), (0, ""), "{err}");
    assert!(err.contains("once the step it performs is done"), "{err}");
    assert!(running.0.try_wait().expect("its state").is_none());

    lets.store(true, std::sync::atomic::Ordering::SeqCst);
    let status = running.0.wait().expect("it stops").code();
    let mut said = (String::new(), String::new());
    let (out, err) = (running.0.stdout.take(), running.0.stderr.take());
    out.expect("piped")
        .read_to_string(&mut said.0)
        .expect("text");
    err.expect("piped")
        .read_to_string(&mut said.1)
        .expect("text");
    assert_eq!((status, said.0.as_str()), (Some(9), ""), "{}", said.1);
    assert!(
        said.1.contains("the run is paused before third"),
        "{}",
        said.1
    );
    assert_eq!(helping.requests(), 0, "the step after it is not begun");

    let (status, out, err) = scratch.ran(&[&["resume"], &files[..]].concat());
    assert_eq!((status, out.as_str()), (0, "helped"), "{err}");
    assert_eq!((counting.requests(), helping.requests()), (1, 1));

    // Over, and never there: nothing to pause.
    for record in ["run.toml", "none.toml"] {
        let (status, out, err) = scratch.ran(&["pause", record]);
        assert_eq!((status, out.as_str()), (4, ""), "{err}");
        assert!(
            err.contains(&format!("no run holds the record {record}")),
            "{err}"
        );
    }
}

#[test]
fn failed_step_begun_anew() {
    let scratch = Scratch::new("failed_step_begun_anew");
    scratch.project(TWO_MODELS, 9);
    scratch.write(
        "count.lua",
        "local given, host = ...\nlocal answer = host.complete('counting', given.before)\nif answer:render() ~= 'good' then error('no usable answer') end\nreturn host.text(host.output, 'counted')\n",
    );
    let (bad, good) = (Stub::answering("no"), Stub::answering("good"));
    let helping = Stub::answering("helped");
    let with = |record: &'static str| {
        [
            "manifest.toml",
            "--record",
            record,
            "--models",
            "models.toml",
        ]
    };
    let failing = |record: &'static str| {
        scratch.models("models.toml", &helping, &bad);
        let given = ["--arg", "first", "brief", "x"];
        let (status, _, err) = scratch.ran(&[&["run"], &with(record)[..], &given].concat());
        assert_eq!(status, 5, "{err}");
        assert!(err.contains("no usable answer"), "{err}");
        let asked = bad.requests();
        scratch.models("models.toml", &helping, &good);
        asked
    };

    // Resumed it fails as it did, on the answer its record holds, though its model would do
    // better; told to begin the step anew, it asks that model.
    let asked = failing("run.toml");
    let (status, out, err) = scratch.ran(&[&["resume"], &with("run.toml")[..]].concat());
    assert_eq!((status, out.as_str()), (5, ""), "{err}");
    assert!(err.contains("the node second failed"), "{err}");
    assert_eq!((bad.requests(), good.requests()), (asked, 0));
    let anew = [&["resume"], &with("run.toml")[..], &["--anew"]].concat();
    let (status, out, err) = scratch.ran(&anew);
    assert_eq!((status, out.as_str()), (0, "helped"), "{err}");
    assert_eq!((bad.requests(), good.requests()), (asked, 1));

    // So does a resume that asks a person on standard error.
    let reviewed = TWO_MODELS.replace("node_type = \"ask\"", "node_type = \"review\"");
    scratch.write("flow.toml", reviewed);
    failing("asking.toml");
    let asking = ["--anew", "--answers-from-stdin"];
    let resumed = [&["resume"], &with("asking.toml")[..], &asking].concat();
    let (status, out, err) = scratch.fed(&resumed, "fine\n.\n");
    assert_eq!((status, out.as_str()), (0, "fine\n"), "{err}");
    assert_eq!(good.requests(), 2);

    // Only a resume is told so.
    for command in ["run", "answer"] {
        let line = [&[command], &with("other.toml")[..], &["--anew"]].concat();
        let (status, _, err) = scratch.ran(&line);
        assert_eq!(status, 2, "{err}");
        assert!(err.contains("--anew"), "{err}");
    }
}

#[test]
fn held_record_refused() {
    let scratch = Scratch::new("held_record_refused");
    scratch.project(&chain("ask"), 5);
    let holding = Stub::holding();
    scratch.models("holding.toml", &holding, &holding);

    let _running = Running(
        scratch
            .agconflo(&[
                "run",
                "manifest.toml",
                "--record",
                "run.toml",
                "--models",
                "holding.toml",
                "--arg",
                "first",
                "brief",
                "x",
            ])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .expect("the run started"),
    );
    holding.until(1);
    let before = std::fs::read(scratch.path("run.toml")).expect("the record");

    let (status, out, err) = scratch.ran(&[
        "resume",
        "manifest.toml",
        "--record",
        "run.toml",
        "--models",
        "holding.toml",
    ]);

    assert_eq!((status, out.as_str()), (4, ""));
    assert!(err.contains("run.toml.lock"), "{err}");
    assert_eq!(
        std::fs::read(scratch.path("run.toml")).expect("the record"),
        before
    );
}

#[test]
fn answered_in_a_new_process() {
    let scratch = Scratch::new("answered_in_a_new_process");
    scratch.project(PERSON, 5);

    let (status, out, err) = scratch.ran(&[
        "run",
        "manifest.toml",
        "--record",
        "run.toml",
        "--arg",
        "first",
        "brief",
        "x",
    ]);
    assert_eq!(status, 3, "{err}");
    assert!(out.contains("instance: second"), "{out}");

    let (status, out, err) = scratch.ran(&[
        "answer",
        "manifest.toml",
        "--record",
        "run.toml",
        "--instance",
        "second",
        "--text",
        "ok",
    ]);
    assert_eq!((status, out.as_str()), (0, "x/ok"), "{err}");
}

#[test]
fn exit_status_per_ending() {
    let scratch = Scratch::new("exit_status_per_ending");
    // A role without a price holds a run to its manifest's budget.
    scratch.write(
        "unpriced.toml",
        "[models]\nunpriced = \"openai::m\"\n[roles]\nunpriced = [\"unpriced\"]\n",
    );
    let run = |flow: &str, budget: usize, record: &str| {
        scratch.project(flow, budget);
        scratch
            .ran(&[
                "run",
                "manifest.toml",
                "--record",
                record,
                "--models",
                "unpriced.toml",
                "--arg",
                "first",
                "brief",
                "x",
            ])
            .0
    };

    let completed = run(&chain("add"), 5, "completed.toml");
    let awaiting = run(PERSON, 5, "awaiting.toml");
    let failed = run(&chain("broken"), 5, "failed.toml");
    let budget = run(&chain("add"), 1, "budget.toml");
    let stuck = run(STOPPED, 5, "stuck.toml");
    scratch.project(&chain("add"), 5);
    let refused = scratch
        .ran(&["run", "absent.toml", "--record", "refused.toml"])
        .0;
    std::fs::create_dir_all(scratch.path("unkept.toml.new/inside")).expect("the block");
    let unkept = run(&chain("add"), 5, "unkept.toml");
    let misuse = scratch.ran(&["run", "manifest.toml"]).0;

    let statuses = [
        completed, misuse, awaiting, refused, failed, budget, stuck, unkept,
    ];
    assert_eq!(statuses, [0, 2, 3, 4, 5, 6, 7, 8]);
}

#[test]
fn result_on_standard_output() {
    let scratch = Scratch::new("result_on_standard_output");
    scratch.project(&chain("add"), 5);
    let holding = Stub::holding();
    scratch.models("models.toml", &holding, &holding);

    let (status, out, _) = scratch.ran(&[
        "run",
        "manifest.toml",
        "--record",
        "completed.toml",
        "--models",
        "models.toml",
        "--arg",
        "first",
        "brief",
        "x",
    ]);
    assert_eq!((status, out.as_str()), (0, "x+c+c"));

    scratch.project(PERSON, 5);
    let (status, out, _) = scratch.ran(&[
        "run",
        "manifest.toml",
        "--record",
        "awaiting.toml",
        "--arg",
        "first",
        "brief",
        "x",
    ]);
    assert_eq!(
        (status, out.as_str()),
        (
            3,
            "instance: second\nproduces: note\ninput before (note):\nx\n"
        )
    );
}

#[test]
fn failure_on_standard_error() {
    let scratch = Scratch::new("failure_on_standard_error");
    scratch.project(&chain("broken"), 5);

    let (status, out, err) = scratch.ran(&[
        "run",
        "manifest.toml",
        "--record",
        "failed.toml",
        "--arg",
        "first",
        "brief",
        "x",
    ]);
    assert_eq!((status, out.as_str()), (5, ""));
    assert!(
        err.contains("second") && err.contains("broke here"),
        "{err}"
    );

    // Refused at its start: the parameter given nothing is named.
    let (status, out, err) = scratch.ran(&["run", "manifest.toml", "--record", "unfilled.toml"]);
    assert_eq!((status, out.as_str()), (4, ""));
    assert!(err.contains("first.brief"), "{err}");

    scratch.write(
        "manifest.toml",
        "workflow = \"flow.toml\"\nbudget = 2\n    = 1\n",
    );
    let (status, out, err) = scratch.ran(&["run", "manifest.toml", "--record", "refused.toml"]);
    assert_eq!((status, out.as_str()), (4, ""));
    assert!(err.contains("manifest.toml:3:5"), "{err}");
}

#[test]
fn unkept_record_told() {
    let scratch = Scratch::new("unkept_record_told");
    scratch.project(&chain("add"), 5);
    std::fs::create_dir_all(scratch.path("run.toml.new/inside")).expect("the block");

    let (status, out, err) = scratch.ran(&[
        "run",
        "manifest.toml",
        "--record",
        "run.toml",
        "--arg",
        "first",
        "brief",
        "x",
    ]);

    assert_eq!((status, out.as_str()), (8, "x+c+c"));
    assert!(err.contains("holds none"), "{err}");
}

#[test]
fn misuse_exits_2() {
    let scratch = Scratch::new("misuse_exits_2");
    for args in [
        &[][..],
        &["frobnicate"][..],
        &["run", "manifest.toml"][..],
        &[
            "answer",
            "manifest.toml",
            "--record",
            "run.toml",
            "--text",
            "t",
        ][..],
        &[
            "run",
            "manifest.toml",
            "--record",
            "run.toml",
            "--arg",
            "first",
        ][..],
        &["check", "manifest.toml", "--bogus"][..],
    ] {
        let (status, out, err) = scratch.ran(args);
        assert_eq!((status, out.as_str()), (2, ""), "{args:?}: {err}");
        assert!(err.contains("Usage"), "{args:?}: {err}");
    }
    let left = std::fs::read_dir(&scratch.root)
        .expect("the directory")
        .count();
    assert_eq!(left, 0);
}

/// The image the tool tests' containers are made from, by its digest.
const IMAGE: &str =
    "alpine@sha256:294b683cb724975bec92580e1e685676bd4b50bda910ddb8c51d4cabeaec77e6";

/// Docker's engine reached and the test image present, or a panic naming
/// which is missing and how to mend it.
fn needs_docker() {
    let version = Command::new("docker")
        .args(["version", "--format", "{{.Server.Version}}"])
        .output();
    match version {
        Ok(version) if version.status.success() => {}
        Ok(version) => panic!(
            "this test needs Docker, and its engine was not reached: {}",
            String::from_utf8_lossy(&version.stderr).trim()
        ),
        Err(error) => panic!("this test needs Docker, and docker could not be run: {error}"),
    }
    let image = docker(&["image", "inspect", "--format", "{{.Id}}", IMAGE]);
    assert!(
        !image.is_empty(),
        "this test needs the image {IMAGE}; pull it with: docker pull {IMAGE}"
    );
}

/// What `docker` with `args` printed to standard output.
fn docker(args: &[&str]) -> String {
    let output = Command::new("docker")
        .args(args)
        .output()
        .expect("docker could be run");
    String::from_utf8_lossy(&output.stdout).trim().to_owned()
}

/// The containers labelled with the record file `record`.
fn labelled(record: &std::path::Path) -> Vec<String> {
    let filter = format!("label=agconflo.record={}", record.display());
    docker(&["ps", "-aq", "--filter", &filter])
        .split_whitespace()
        .map(str::to_owned)
        .collect()
}

/// The node types of a tool workflow: `say`, giving the brief it is given as it
/// is; `fetch`, reading a path; and `exec`, running a command.
const TOOL_TYPES: &str = "[types.say]\nrequired = { brief = \"note\" }\noutput = \"note\"\n\n[types.fetch]\nrequired = { path = \"note\" }\noutput = \"note\"\n\n[types.exec]\nrequired = { command = \"note\" }\noutput = \"note\"\n";

/// `say`'s script.
const SAY: &str = "local given, host = ...\nreturn host.text(host.output, given.brief:render())\n";

impl Scratch {
    /// A project whose workflow document is `flow`, over the tests' node types
    /// and the tool ones, with a person performing `review` and `tools` naming
    /// each tool's node type and action; and grants of the test image allowing
    /// `actions`, with `folders` as their folder tables.
    fn tool_project(&self, flow: &str, tools: &str, actions: &str, folders: &str) {
        self.project(flow, 10);
        self.write("tool-types.toml", TOOL_TYPES);
        self.write("say.lua", SAY);
        let manifest = std::fs::read_to_string(self.path("manifest.toml")).expect("the manifest");
        let manifest = manifest
            .replace(
                "types = [\"types.toml\"]",
                "types = [\"types.toml\", \"tool-types.toml\"]",
            )
            .replace("[scripts]\n", "[scripts]\nsay = \"say.lua\"\n");
        self.write("manifest.toml", format!("{manifest}\n[tools]\n{tools}"));
        self.write(
            "grants.toml",
            format!("image = \"{IMAGE}\"\nactions = [{actions}]\n{folders}"),
        );
    }
}

/// `first` says its brief, `ran` runs it as a command, and `ran` is the
/// result.
const RUN_BRIEF: &str = "name = \"ran\"\noutput = \"ran\"\n\n[instances.first]\nnode_type = \"say\"\n\n[instances.ran]\nnode_type = \"exec\"\nbindings = { command = \"first\" }\n";

#[test]
fn grants_handed_on() {
    needs_docker();
    let scratch = Scratch::new("grants_handed_on");
    scratch.tool_project(
        "name = \"fetched\"\noutput = \"third\"\n\n[instances.first]\nnode_type = \"say\"\n\n[instances.fetched]\nnode_type = \"fetch\"\nbindings = { path = \"first\" }\n\n[instances.second]\nnode_type = \"review\"\nbindings = { before = \"fetched\" }\n\n[instances.third]\nnode_type = \"join\"\nbindings = { before = \"second\", start = \"fetched\" }\n",
        "fetch = \"read\"\n",
        "\"read\"",
        "\n[folders.notes]\npath = \"notes\"\n",
    );
    scratch.write("notes/n.txt", "noted");
    let files = [
        "manifest.toml",
        "--record",
        "run.toml",
        "--grants",
        "grants.toml",
    ];

    let (status, out, err) = scratch.ran(&["check", "manifest.toml", "--grants", "grants.toml"]);
    assert_eq!((status, out.as_str()), (0, ""), "{err}");

    let mut run = vec!["run"];
    run.extend(files);
    run.extend(["--arg", "first", "brief", "notes/n.txt"]);
    let (status, out, err) = scratch.ran(&run);
    assert_eq!(status, 3, "{err}");
    assert!(
        out.contains("instance: second") && out.contains("noted"),
        "{out}"
    );

    let mut answer = vec!["answer"];
    answer.extend(files);
    answer.extend(["--instance", "second", "--text", "ok"]);
    let (status, out, err) = scratch.ran(&answer);
    assert_eq!((status, out.as_str()), (0, "noted/ok"), "{err}");

    let mut resume = vec!["resume"];
    resume.extend(files);
    let (status, out, err) = scratch.ran(&resume);
    assert_eq!((status, out.as_str()), (0, "noted/ok"), "{err}");

    let (status, out, err) = scratch.ran(&[
        "run",
        "manifest.toml",
        "--record",
        "second.toml",
        "--arg",
        "first",
        "brief",
        "notes/n.txt",
    ]);
    assert_eq!((status, out.as_str()), (4, ""));
    assert!(err.contains("--grants"), "{err}");
}

#[test]
fn engine_failure_told() {
    needs_docker();
    let scratch = Scratch::new("engine_failure_told");
    scratch.tool_project(RUN_BRIEF, "exec = \"run\"\n", "\"run\"", "");
    let record = scratch.path("run.toml");

    let running = scratch
        .agconflo(&[
            "run",
            "manifest.toml",
            "--record",
            "run.toml",
            "--grants",
            "grants.toml",
            "--arg",
            "first",
            "brief",
            "sleep 5; echo slept",
        ])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("the run started");
    let started = Instant::now();
    let container = loop {
        if let Some(container) = labelled(&record).pop() {
            break container;
        }
        assert!(
            started.elapsed() < Duration::from_secs(10),
            "no container was made"
        );
        std::thread::sleep(Duration::from_millis(50));
    };
    std::thread::sleep(Duration::from_millis(1500));
    docker(&["rm", "-f", "-v", &container]);
    let output = running.wait_with_output().expect("the run ended");

    let out = String::from_utf8(output.stdout).expect("text");
    let err = String::from_utf8(output.stderr).expect("text");
    assert_eq!(output.status.code(), Some(3), "{err}");
    assert_eq!(
        out,
        "instance: ran\nproduces: note\ninput command (note):\nsleep 5; echo slept\n"
    );
    assert!(
        err.contains("container engine failed") && err.contains("agconflo resume"),
        "{err}"
    );
}

#[test]
fn killed_tool_step_performed_alone() {
    needs_docker();
    let scratch = Scratch::new("killed_tool_step_performed_alone");
    scratch.tool_project(
        RUN_BRIEF,
        "exec = \"run\"\n",
        "\"run\"",
        "\n[folders.w]\npath = \"w\"\nwritable = true\n",
    );
    scratch.write("w/.keep", "");
    let log = scratch.path("w/log");
    let files = [
        "manifest.toml",
        "--record",
        "run.toml",
        "--grants",
        "grants.toml",
    ];
    let mut run = vec!["run"];
    run.extend(files);
    run.extend([
        "--arg",
        "first",
        "brief",
        "echo start >> w/log; sleep 5; echo end >> w/log",
    ]);

    let running = Running(
        scratch
            .agconflo(&run)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .expect("the run started"),
    );
    let started = Instant::now();
    while !std::fs::read_to_string(&log).is_ok_and(|text| text.contains("start")) {
        assert!(
            started.elapsed() < Duration::from_secs(10),
            "the step never started"
        );
        std::thread::sleep(Duration::from_millis(20));
    }
    drop(running);

    let mut resume = vec!["resume"];
    resume.extend(files);
    let (status, _, err) = scratch.ran(&resume);
    assert_eq!(status, 0, "{err}");
    // The resumed step slept as long as the interrupted one would have: any
    // end of that one's is written by now.
    assert_eq!(
        std::fs::read_to_string(&log).expect("the log"),
        "start\nstart\nend\n"
    );
    assert_eq!(labelled(&scratch.path("run.toml")), Vec::<String>::new());
}

#[test]
fn script_reads_exit_status() {
    needs_docker();
    let scratch = Scratch::new("script_reads_exit_status");
    scratch.tool_project(
        "name = \"read\"\noutput = \"read\"\n\n[instances.first]\nnode_type = \"say\"\n\n[instances.ran]\nnode_type = \"exec\"\nbindings = { command = \"first\" }\n\n[instances.read]\nnode_type = \"status\"\nbindings = { ran = \"ran\" }\n",
        "exec = \"run\"\n",
        "\"run\"",
        "",
    );
    scratch.write(
        "tool-types.toml",
        format!(
            "{TOOL_TYPES}\n[types.status]\nrequired = {{ ran = \"note\" }}\noutput = \"note\"\n"
        ),
    );
    scratch.write(
        "status.lua",
        "local given, host = ...\nlocal line, printed = table.unpack(given.ran:parts())\nreturn host.text(host.output, line:parts()[2]:render() .. '|' .. printed:render())\n",
    );
    let manifest = std::fs::read_to_string(scratch.path("manifest.toml"))
        .expect("the manifest")
        .replace("[scripts]\n", "[scripts]\nstatus = \"status.lua\"\n");
    scratch.write("manifest.toml", manifest);

    let (status, out, err) = scratch.ran(&[
        "run",
        "manifest.toml",
        "--record",
        "run.toml",
        "--grants",
        "grants.toml",
        "--arg",
        "first",
        "brief",
        "echo hi; exit 7",
    ]);

    assert_eq!((status, out.as_str()), (0, "7|hi\n"), "{err}");
}

#[test]
fn tool_kept_to_its_grant() {
    needs_docker();
    let scratch = Scratch::new("tool_kept_to_its_grant");
    scratch.tool_project(
        RUN_BRIEF,
        "exec = \"run\"\n",
        "\"run\"",
        "\n[folders.kept]\npath = \"kept\"\n\n[folders.open]\npath = \"open\"\nwritable = true\n",
    );
    scratch.write("kept/k.txt", "kept");
    scratch.write("open/o.txt", "open");
    scratch.write("beside/b.txt", "beside");

    let (status, out, err) = scratch.ran(&[
        "run",
        "manifest.toml",
        "--record",
        "run.toml",
        "--grants",
        "grants.toml",
        "--arg",
        "first",
        "brief",
        "rm -rf /work/* /",
    ]);

    assert_eq!(status, 0, "{err}");
    assert!(out.starts_with("exit status "), "{out}");
    assert_eq!(
        std::fs::read_to_string(scratch.path("kept/k.txt")).expect("kept"),
        "kept"
    );
    assert_eq!(
        std::fs::read_to_string(scratch.path("beside/b.txt")).expect("beside"),
        "beside"
    );
    assert_eq!(
        std::fs::read_dir(scratch.path("open"))
            .expect("the folder")
            .count(),
        0
    );
}

#[test]
fn fixed_command_end_to_end() {
    needs_docker();
    let scratch = Scratch::new("fixed_command_end_to_end");
    let tools = |arguments: &str| {
        format!(
            "exec = {{ action = \"run\", command = 'printf \"[%s]\" \"$1\"', arguments = [{arguments}] }}\n"
        )
    };
    let folder = "\n[folders.w]\npath = \"w\"\nwritable = true\n";
    let given = "x\"; touch w/injected; $(touch w/substituted) `touch w/ticked` -n";
    let run = |scratch: &Scratch| {
        scratch.ran(&[
            "run",
            "manifest.toml",
            "--record",
            "run.toml",
            "--grants",
            "grants.toml",
            "--arg",
            "first",
            "brief",
            given,
        ])
    };

    scratch.tool_project(RUN_BRIEF, &tools("\"command\""), "\"run\"", folder);
    scratch.write("w/.keep", "");
    let (status, out, err) = scratch.ran(&["check", "manifest.toml", "--grants", "grants.toml"]);
    assert_eq!((status, out.as_str()), (0, ""), "{err}");
    let (status, out, err) = run(&scratch);
    assert_eq!(
        (status, out),
        (0, format!("exit status 0\n[{given}]")),
        "{err}"
    );
    for made in ["injected", "substituted", "ticked"] {
        assert!(!scratch.path(&format!("w/{made}")).exists(), "{made}");
    }

    // A parameter its node type lacks: the check names it, and the run is refused.
    scratch.tool_project(RUN_BRIEF, &tools("\"path\""), "\"run\"", folder);
    let (status, out, err) = scratch.ran(&["check", "manifest.toml", "--grants", "grants.toml"]);
    assert_ne!(status, 0, "{out}{err}");
    let told = format!("{out}{err}");
    assert!(
        told.contains("declares no parameter path") && told.contains("names no argument command"),
        "{told}"
    );
    std::fs::remove_file(scratch.path("run.toml")).expect("the first run's record");
    let (status, out, err) = run(&scratch);
    assert_eq!((status, out.as_str()), (4, ""), "{err}");
    assert!(err.contains("names no argument command"), "{err}");
    assert!(!scratch.path("run.toml").exists());
}

#[test]
fn tools_printed_with_their_secrets() {
    needs_docker();
    let scratch = Scratch::new("tools_printed_with_their_secrets");
    scratch.tool_project(
        "name = \"pushed\"\noutput = \"pushed\"\n\n[instances.first]\nnode_type = \"say\"\n\n[instances.fetched]\nnode_type = \"fetch\"\nbindings = { path = \"first\" }\n\n[instances.pushed]\nnode_type = \"exec\"\nbindings = { command = \"fetched\" }\n",
        "fetch = \"read\"\nexec = { action = \"run\", container = \"github\", secrets = [\"key\"], network = true }\n",
        "\"read\", \"run\"",
        "network = true\n\n[secrets]\nkey = \"key.pem\"\n",
    );
    scratch.write("key.pem", "a dummy, no key");
    let (status, out, err) = scratch.ran(&[
        "check",
        "manifest.toml",
        "--grants",
        "grants.toml",
        "--structure",
    ]);
    assert_eq!(status, 0, "{err}");
    let printed: serde_json::Value = serde_json::from_str(&out).expect("JSON on standard output");
    let tool = |name: &str| {
        printed["instances"]
            .as_array()
            .expect("its instances")
            .iter()
            .find(|instance| instance["name"] == name)
            .expect("the instance")["tool"]
            .clone()
    };
    // A tool naming a secret and the network, a tool naming neither, and a script, printed with no tool.
    assert_eq!(
        tool("pushed"),
        serde_json::json!({ "secrets": ["key"], "network": true, "must_succeed": false, "list": null })
    );
    assert_eq!(
        tool("fetched"),
        serde_json::json!({ "secrets": [], "network": false, "must_succeed": false, "list": null })
    );
    assert_eq!(tool("first"), serde_json::Value::Null);
}

/// A second image by its digest, present on a machine running these tests.
const PYTHON: &str =
    "python@sha256:cea0e6040540fb2b965b6e7fb5ffa00871e632eef63719f0ea54bca189ce14a6";

#[test]
fn environment_ungranted_refused() {
    needs_docker();
    let python = docker(&["image", "inspect", "--format", "{{.Id}}", PYTHON]);
    assert!(
        !python.is_empty(),
        "this test needs the image {PYTHON}; pull it with: docker pull {PYTHON}"
    );
    let scratch = Scratch::new("environment_ungranted_refused");
    let in_python =
        format!("exec = {{ action = \"run\", container = \"py\", image = \"{PYTHON}\" }}\n");
    let absent = format!("python@sha256:{}", "0".repeat(64));
    let run = |scratch: &Scratch| {
        scratch.ran(&[
            "run",
            "manifest.toml",
            "--record",
            "run.toml",
            "--grants",
            "grants.toml",
            "--arg",
            "first",
            "brief",
            "python3 -c 'print(40 + 2)'",
        ])
    };

    for (tools, images, named) in [
        (in_python.clone(), String::new(), "exec".to_owned()),
        (
            format!("exec = {{ action = \"run\", container = \"py\", image = \"{absent}\" }}\n"),
            format!("images = [\"{absent}\"]\n"),
            absent.clone(),
        ),
    ] {
        scratch.tool_project(RUN_BRIEF, &tools, "\"run\"", "");
        let grants = std::fs::read_to_string(scratch.path("grants.toml")).expect("the grants");
        scratch.write("grants.toml", format!("{images}{grants}"));
        let (status, out, err) = run(&scratch);
        assert_eq!((status, out.as_str()), (4, ""), "{err}");
        assert!(err.contains(&named), "{err}");
        assert!(!scratch.path("run.toml").exists());
    }

    // Two tools, one container, two images: refused when the manifest is read.
    scratch.tool_project(
        RUN_BRIEF,
        &format!("{in_python}say = {{ action = \"read\", container = \"py\" }}\n"),
        "\"run\", \"read\"",
        "",
    );
    let manifest = std::fs::read_to_string(scratch.path("manifest.toml"))
        .expect("the manifest")
        .replace("say = \"say.lua\"\n", "");
    scratch.write("manifest.toml", manifest);
    let (status, _, err) = run(&scratch);
    assert_eq!(status, 4, "{err}");
    assert!(err.contains("say") && err.contains("container py"), "{err}");
    assert!(!scratch.path("run.toml").exists());

    // The image listed and present: the run completes in it.
    scratch.tool_project(RUN_BRIEF, &in_python, "\"run\"", "");
    let grants = std::fs::read_to_string(scratch.path("grants.toml")).expect("the grants");
    scratch.write("grants.toml", format!("images = [\"{PYTHON}\"]\n{grants}"));
    let (status, out, err) = run(&scratch);
    assert_eq!((status, out.as_str()), (0, "exit status 0\n42\n"), "{err}");
}

#[test]
fn person_routes() {
    let scratch = Scratch::new("person_routes");
    // A router a person performs, with two branches after it.
    scratch.write(
        "types.toml",
        "[types.begin]\nrequired = { brief = \"note\" }\noutput = \"note\"\n\n[types.route]\nrequired = { before = \"note\" }\nroutes = true\n\n[types.add]\nrequired = { before = \"note\" }\noutput = \"note\"\n",
    );
    for (file, text) in SCRIPTS {
        scratch.write(file, text);
    }
    scratch.write(
        "flow.toml",
        "name = \"routed\"\noutput = \"a\"\n\n[instances.first]\nnode_type = \"begin\"\n\n[instances.r]\nnode_type = \"route\"\nbindings = { before = \"first\" }\nbranches = { a = [\"a\"], b = [\"b\"] }\n\n[instances.a]\nnode_type = \"add\"\nbindings = { before = { from = \"r\", input = \"before\" } }\n\n[instances.b]\nnode_type = \"add\"\nbindings = { before = { from = \"r\", input = \"before\" } }\n",
    );
    scratch.write(
        "manifest.toml",
        "workflow = \"flow.toml\"\ntypes = [\"types.toml\"]\nbudget = 10\npersons = [\"route\"]\n\n[scripts]\nbegin = \"begin.lua\"\nadd = \"add.lua\"\n",
    );
    let started = |record: &str| {
        let (status, out, err) = scratch.ran(&[
            "run",
            "manifest.toml",
            "--record",
            record,
            "--arg",
            "first",
            "brief",
            "x",
        ]);
        assert_eq!(status, 3, "{err}");
        out
    };
    let answered = |record: &str, answer: &[&str]| {
        let mut args = vec![
            "answer",
            "manifest.toml",
            "--record",
            record,
            "--instance",
            "r",
        ];
        args.extend_from_slice(answer);
        scratch.ran(&args)
    };

    // The step is printed with the instances it may name, and no type of
    // context, on standard output.
    let out = started("run.toml");
    assert!(out.contains("instance: r\n"), "{out}");
    assert!(out.contains("routes to: a b\n"), "{out}");
    assert!(!out.contains("produces:"), "{out}");

    // Text for the router's step is refused, and so is an answer of nothing;
    // the step is still awaited after both.
    let (status, out, err) = answered("run.toml", &["--text", "ok", "--route", "a"]);
    assert_eq!((status, out.as_str()), (4, ""), "{err}");
    assert!(
        err.contains("r is a router, which makes no context: answer with the instances its run goes on to and no text"),
        "{err}"
    );
    let (status, out, err) = answered("run.toml", &[]);
    assert_eq!((status, out.as_str()), (2, ""), "{err}");
    assert!(
        err.contains("an answer needs --text or --text-file, or --route for a router's step"),
        "{err}"
    );

    // Named for a with no text, the run goes on to a with what the router was
    // given, and completes.
    let (status, out, err) = answered("run.toml", &["--route", "a"]);
    assert_eq!((status, out.as_str()), (0, "x+c"), "{err}");

    // `--route ""` names nothing: the run goes nowhere and ends stuck, rather
    // than refusing an empty name.
    started("nowhere.toml");
    let (status, out, err) = answered("nowhere.toml", &["--route", ""]);
    assert_eq!((status, out.as_str()), (7, ""), "{err}");
}

/// A workflow invoking the one in `stage/`: `first` begins, `second` is a step
/// that workflow performs, declared to produce `output`, and `third` adds.
/// The workflow in `stage/` begins with `first` and then has `last`, of the
/// node type `last_type`, designated.
fn invoking(scratch: &Scratch, output: &str, last_type: &str) {
    scratch.project(&chain("add"), 20);
    scratch.write(
        "types.toml",
        format!(
            "{TYPES}\n[types.staged]\nrequired = {{ first = \"note\" }}\noutput = \"{output}\"\n"
        ),
    );
    scratch.write(
        "flow.toml",
        "name = \"invoking\"\noutput = \"third\"\n\n[instances.first]\nnode_type = \"begin\"\n\n[instances.second]\nnode_type = \"staged\"\nbindings = { first = \"first\" }\n\n[instances.third]\nnode_type = \"add\"\nbindings = { before = \"second\" }\n",
    );
    let manifest = std::fs::read_to_string(scratch.path("manifest.toml")).expect("the manifest");
    scratch.write(
        "manifest.toml",
        format!("{manifest}\n[workflows]\nstaged = \"stage/manifest.toml\"\n"),
    );
    scratch.write("stage/types.toml", TYPES);
    for (file, text) in SCRIPTS {
        scratch.write(&format!("stage/{file}"), text);
    }
    scratch.write(
        "stage/flow.toml",
        format!(
            "name = \"stage\"\noutput = \"last\"\n\n[instances.first]\nnode_type = \"begin\"\n\n[instances.last]\nnode_type = \"{last_type}\"\nbindings = {{ before = \"first\" }}\n"
        ),
    );
    scratch.write(
        "stage/manifest.toml",
        "workflow = \"flow.toml\"\ntypes = [\"types.toml\"]\nbudget = 10\npersons = [\"review\"]\n\n[scripts]\nbegin = \"begin.lua\"\nadd = \"add.lua\"\n",
    );
}

#[test]
fn structure_printed() {
    let scratch = Scratch::new("structure_printed");
    invoking(&scratch, "note", "review");
    scratch.write(
        "flow.toml",
        "name = \"invoking\"\noutput = \"third\"\n\n[instances.first]\nnode_type = \"begin\"\nlabel = \"STEP_FIRST\"\n\n[instances.second]\nnode_type = \"staged\"\nbindings = { first = { from = \"first\", label = \"FLOW_INTO_THE_STAGE\" } }\n\n[instances.third]\nnode_type = \"add\"\nbindings = { before = \"second\" }\n",
    );
    let (status, out, err) = scratch.ran(&["check", "manifest.toml", "--structure"]);
    assert_eq!(status, 0, "{err}");
    assert!(
        err.contains("nothing found that would refuse a run"),
        "{err}"
    );
    let printed: serde_json::Value = serde_json::from_str(&out).expect("JSON on standard output");

    assert_eq!(
        (
            &printed["manifest"],
            &printed["workflow"],
            &printed["output"]
        ),
        (&"manifest.toml".into(), &"invoking".into(), &"third".into())
    );
    let instances = printed["instances"].as_array().expect("its instances");
    let named: Vec<(&str, &str, Option<&str>)> = instances
        .iter()
        .map(|instance| {
            (
                instance["name"].as_str().expect("a name"),
                instance["kind"].as_str().expect("a kind"),
                instance["label"].as_str(),
            )
        })
        .collect();
    assert_eq!(
        named,
        [
            ("first", "script", Some("STEP_FIRST")),
            ("second", "workflow", None),
            ("third", "script", None),
        ]
    );

    // The binding into the invoked workflow, labelled, and which instance of it the parameter fills;
    // the invoked workflow under it, named by its file from the top manifest's folder.
    let second = &instances[1];
    assert_eq!(second["bindings"][0]["label"], "FLOW_INTO_THE_STAGE");
    assert_eq!(second["bindings"][0]["sources"][0]["instance"], "first");
    assert_eq!(second["fills"][0]["parameter"], "first");
    assert_eq!(second["fills"][0]["instance"], "first");
    let invoked = &second["invokes"];
    assert_eq!(invoked["manifest"], "stage/manifest.toml");
    assert_eq!(invoked["workflow"], "stage");
    let inner: Vec<(&str, &str)> = invoked["instances"]
        .as_array()
        .expect("its instances")
        .iter()
        .map(|instance| {
            (
                instance["name"].as_str().expect("a name"),
                instance["kind"].as_str().expect("a kind"),
            )
        })
        .collect();
    assert_eq!(inner, [("first", "script"), ("last", "person")]);
    assert_eq!(
        instances[2]["bindings"][0]["label"],
        serde_json::Value::Null
    );
}

#[test]
fn structure_of_a_workflow_invoking_itself_ends() {
    let scratch = Scratch::new("structure_of_a_workflow_invoking_itself_ends");
    scratch.write(
        "types.toml",
        "[types.begin]\nrequired = { text = \"note\" }\noutput = \"note\"\n\n[types.again]\nrequired = { first = \"note\" }\noutput = \"note\"\n",
    );
    scratch.write(
        "flow.toml",
        "name = \"self\"\noutput = \"first\"\n\n[instances.first]\nnode_type = \"begin\"\n\n[instances.second]\nnode_type = \"again\"\nbindings = { first = \"first\" }\n",
    );
    scratch.write(
        "begin.lua",
        "local given, host = ...\nreturn host.text(host.output, given.text:render())\n",
    );
    scratch.write(
        "manifest.toml",
        "workflow = \"flow.toml\"\ntypes = [\"types.toml\"]\nbudget = 10\n\n[scripts]\nbegin = \"begin.lua\"\n\n[workflows]\nagain = \"manifest.toml\"\n",
    );
    let (status, out, err) = scratch.ran(&["check", "manifest.toml", "--structure"]);
    assert_eq!(status, 0, "{err}");
    let printed: serde_json::Value = serde_json::from_str(&out).expect("JSON on standard output");
    // Named where it invokes itself, and not printed again.
    assert_eq!(
        printed["instances"][1]["invokes"],
        serde_json::json!({ "manifest": "manifest.toml", "workflow": "self", "again": true })
    );
}

#[test]
fn scripts_and_globals_printed() {
    let scratch = Scratch::new("scripts_and_globals_printed");
    scratch.write(
        "types.toml",
        "[types.begin]\nrequired = { text = \"note\" }\nglobals = [\"rules_implement\", \"issue\"]\noutput = \"note\"\n\n[types.review]\nrequired = { first = \"note\" }\noutput = \"note\"\n",
    );
    scratch.write(
        "flow.toml",
        "name = \"read\"\noutput = \"second\"\n\n[instances.first]\nnode_type = \"begin\"\n\n[instances.second]\nnode_type = \"review\"\nbindings = { first = \"first\" }\n",
    );
    scratch.write(
        "steps/begin.lua",
        "local given, host = ...\nreturn host.text(host.output, given.text:render())\n",
    );
    scratch.write(
        "manifest.toml",
        "workflow = \"flow.toml\"\ntypes = [\"types.toml\"]\nbudget = 10\npersons = [\"review\"]\n\n[modules]\nask = \"lib/ask.lua\"\n\n[scripts]\nbegin = \"steps/begin.lua\"\n",
    );
    scratch.write("lib/ask.lua", "return {}\n");
    let (status, out, err) = scratch.ran(&["check", "manifest.toml", "--structure"]);
    assert_eq!(status, 0, "{err}");
    let printed: serde_json::Value = serde_json::from_str(&out).expect("JSON on standard output");
    assert_eq!(
        printed["modules"],
        serde_json::json!([{ "name": "ask", "file": "lib/ask.lua" }])
    );
    // The script's file as the manifest writes it and the globals its node type reads, in order;
    // a person's step with no script and no globals.
    let first = &printed["instances"][0];
    assert_eq!(first["script"], "steps/begin.lua");
    assert_eq!(
        first["globals"],
        serde_json::json!(["rules_implement", "issue"])
    );
    let second = &printed["instances"][1];
    assert_eq!(second["script"], serde_json::Value::Null);
    assert_eq!(second["globals"], serde_json::json!([]));
}

#[test]
fn sections_checked_and_printed() {
    let scratch = Scratch::new("sections_checked_and_printed");
    invoking(&scratch, "note", "review");
    scratch.write(
        "flow.toml",
        "name = \"invoking\"\noutput = \"third\"\n\n[sections.understand]\ntitle = \"1 · Understand\"\nlabel = \"PART_UNDERSTAND\"\n\n[sections.group]\nwithin = \"understand\"\n\n[instances.first]\nnode_type = \"begin\"\nsection = \"understand\"\n\n[instances.second]\nnode_type = \"staged\"\nsection = \"group\"\nbindings = { first = \"first\" }\n\n[instances.third]\nnode_type = \"add\"\nbindings = { before = \"second\" }\n",
    );
    scratch.write(
        "stage/flow.toml",
        "name = \"stage\"\noutput = \"last\"\n\n[sections.inner]\ntitle = \"Inside\"\n\n[instances.first]\nnode_type = \"begin\"\nsection = \"inner\"\n\n[instances.last]\nnode_type = \"review\"\nbindings = { before = \"first\" }\n",
    );
    let (status, out, err) = scratch.ran(&["check", "manifest.toml", "--structure"]);
    assert_eq!(status, 0, "{err}");
    let printed: serde_json::Value = serde_json::from_str(&out).expect("JSON on standard output");
    assert_eq!(
        printed["sections"],
        serde_json::json!([
            { "name": "understand", "title": "1 · Understand", "within": null, "label": "PART_UNDERSTAND" },
            { "name": "group", "title": null, "within": "understand", "label": null },
        ])
    );
    let placed: Vec<&serde_json::Value> = printed["instances"]
        .as_array()
        .expect("its instances")
        .iter()
        .map(|instance| &instance["section"])
        .collect();
    assert_eq!(
        placed,
        [
            &serde_json::Value::from("understand"),
            &serde_json::Value::from("group"),
            &serde_json::Value::Null
        ]
    );
    let invoked = &printed["instances"][1]["invokes"];
    assert_eq!(invoked["sections"][0]["name"], "inner");
    assert_eq!(invoked["instances"][0]["section"], "inner");
}

#[test]
fn faulty_sections_refused_by_check() {
    let scratch = Scratch::new("faulty_sections_refused_by_check");
    invoking(&scratch, "note", "review");
    scratch.write(
        "stage/flow.toml",
        "name = \"stage\"\noutput = \"last\"\n\n[sections.empty]\ntitle = \"Nothing\"\n\n[instances.first]\nnode_type = \"begin\"\nsection = \"gone\"\n\n[instances.last]\nnode_type = \"review\"\nbindings = { before = \"first\" }\n",
    );
    let (status, out, err) = scratch.ran(&["check", "manifest.toml", "--structure"]);
    assert_eq!((status, out.as_str()), (4, ""), "{err}");
    assert!(
        err.contains("in the workflow stage/manifest.toml: the instance 'first' lies in the section 'gone', which the document does not declare"),
        "{err}"
    );
    assert!(
        err.contains("in the workflow stage/manifest.toml: the section 'empty' holds no instance and no section"),
        "{err}"
    );

    // A key a section's table does not take refuses the document at that key.
    scratch.write(
        "stage/flow.toml",
        "name = \"stage\"\noutput = \"last\"\n\n[sections.inner]\ntitel = \"Inside\"\n\n[instances.first]\nnode_type = \"begin\"\nsection = \"inner\"\n\n[instances.last]\nnode_type = \"review\"\nbindings = { before = \"first\" }\n",
    );
    let (status, out, err) = scratch.ran(&["check", "manifest.toml"]);
    assert_eq!((status, out.as_str()), (4, ""), "{err}");
    assert!(err.contains("titel"), "{err}");
}

#[test]
fn structure_not_printed_where_check_refuses() {
    let scratch = Scratch::new("structure_not_printed_where_check_refuses");
    invoking(&scratch, "note", "review");
    scratch.write(
        "stage/flow.toml",
        "name = \"stage\"\noutput = \"last\"\n\n[instances.first]\nnode_type = \"begin\"\n\n[instances.last]\nnode_type = \"review\"\nbindings = { before = \"gone\" }\n",
    );
    let (status, out, err) = scratch.ran(&["check", "manifest.toml", "--structure"]);
    assert_eq!((status, out.as_str()), (4, ""), "{err}");
    assert!(err.contains("gone"), "{err}");
    assert!(!err.contains("nothing found"), "{err}");
}

/// `first` begins; `b`, written before `a`, adds to it, and with `after` comes after `a`, which
/// adds to it too; `third` joins them.
fn ordered(after: &str) -> String {
    format!(
        "name = \"ordered\"\noutput = \"third\"\n\n[instances.first]\nnode_type = \"begin\"\n\n[instances.b]\nnode_type = \"add\"\nbindings = {{ before = \"first\" }}\n{after}\n\n[instances.a]\nnode_type = \"add\"\nbindings = {{ before = \"first\" }}\n\n[instances.third]\nnode_type = \"join\"\nbindings = {{ before = \"b\", start = \"a\" }}\n"
    )
}

/// The instances whose events the record in `file` holds, in order.
fn recorded(scratch: &Scratch, file: &str) -> Vec<String> {
    let text = std::fs::read_to_string(scratch.path(file)).expect("the record");
    let mut events = Vec::new();
    let mut in_event = false;
    for line in text.lines() {
        if line.starts_with('[') {
            in_event = line == "[[event]]";
        } else if in_event && let Some(name) = line.strip_prefix("instance = \"") {
            events.push(name.trim_end_matches('"').to_owned());
        }
    }
    events
}

#[test]
fn orders_run_checked_and_printed() {
    let scratch = Scratch::new("orders_run_checked_and_printed");
    let run = |record: &str| {
        scratch.ran(&[
            "run",
            "manifest.toml",
            "--record",
            record,
            "--arg",
            "first",
            "brief",
            "x",
        ])
    };

    // The run keeps the order its document's order contradicts; without it, b comes first.
    scratch.project(
        &ordered("after = [{ from = \"a\", label = \"FLOW_A_TO_B\" }]"),
        20,
    );
    let (status, out, err) = run("ordered.toml");
    assert_eq!((status, out.as_str()), (0, "x+c/x+c"), "{err}");
    assert_eq!(
        recorded(&scratch, "ordered.toml"),
        ["first", "a", "b", "third"]
    );
    let (status, out, err) = scratch.ran(&["check", "manifest.toml", "--structure"]);
    assert_eq!(status, 0, "{err}");
    let printed: serde_json::Value = serde_json::from_str(&out).expect("JSON on standard output");
    assert_eq!(
        printed["instances"][1]["after"],
        serde_json::json!([{ "instance": "a", "ending": null, "label": "FLOW_A_TO_B" }])
    );
    assert_eq!(printed["instances"][2]["after"], serde_json::json!([]));
    scratch.project(&ordered(""), 20);
    let (status, _, err) = run("control.toml");
    assert_eq!(status, 0, "{err}");
    assert_eq!(
        recorded(&scratch, "control.toml"),
        ["first", "b", "a", "third"]
    );

    // An order naming nothing is refused by check and by a run, which writes no record.
    scratch.project(&ordered("after = [\"gone\"]"), 20);
    let (status, out, err) = scratch.ran(&["check", "manifest.toml", "--structure"]);
    assert_eq!((status, out.as_str()), (4, ""), "{err}");
    assert!(
        err.contains("the node 'b' comes after 'gone', which this workflow does not carry"),
        "{err}"
    );
    let (status, _, err) = run("refused.toml");
    assert_eq!(status, 4, "{err}");
    assert!(!scratch.path("refused.toml").exists());
}

/// The scripts of `rounds_run_checked_and_printed`: `candidates` lists its brief's names, then
/// the names the results so far call new and none looked at; `look` says what it looked at and,
/// for a, b and c, the name it found new; `answer` passes what it is given on; `decide` decides.
const ROUNDS_SCRIPTS: [(&str, &str); 4] = [
    (
        "candidates.lua",
        "local given, host = ...\nlocal more = given.more:render()\nlocal names = {}\nif more == \"\" then\n  for name in given.brief:render():gmatch(\"%S+\") do names[#names + 1] = name end\nelse\n  local seen = {}\n  for name in more:gmatch(\"looked at (%a)\") do seen[name] = true end\n  for name in more:gmatch(\"new: (%a)\") do\n    if not seen[name] then seen[name] = true; names[#names + 1] = name end\n  end\nend\nlocal parts = {}\nfor _, name in ipairs(names) do parts[#parts + 1] = host.text(\"item\", name) end\nreturn host.compose(host.output, parts, \" \")\n",
    ),
    (
        "look.lua",
        "local given, host = ...\nlocal item = given.item:render()\nlocal next = ({ a = \"c\", b = \"c\", c = \"d\" })[item]\nreturn host.text(host.output, \"looked at \" .. item .. (next and (\"; new: \" .. next) or \"\"))\n",
    ),
    (
        "answer.lua",
        "local given, host = ...\nreturn host.text(host.output, given.said:render())\n",
    ),
    (
        "decide.lua",
        "local given, host = ...\nreturn host.text(host.output, \"decided on: \" .. given.facts:render())\n",
    ),
];

/// A loop in rounds: `candidates` reads `back` from `back_from`, its first context declared,
/// `look` takes its list with `look_binding`, `answer` reads `look`, and `decide` reads `facts`.
fn rounds_flow(back_from: &str, look_binding: &str, facts: &str) -> String {
    format!(
        "name = \"rounds\"\noutput = \"decide\"\n\n[instances.candidates]\nnode_type = \"candidates\"\nbindings = {{ more = {back_from} }}\n\n[instances.look]\nnode_type = \"look\"\nbindings = {{ item = {look_binding} }}\n\n[instances.answer]\nnode_type = \"answer\"\nbindings = {{ said = \"look\" }}\n\n[instances.decide]\nnode_type = \"decide\"\nbindings = {{ facts = \"{facts}\" }}\n"
    )
}

#[test]
fn rounds_run_checked_and_printed() {
    let scratch = Scratch::new("rounds_run_checked_and_printed");
    for (file, text) in ROUNDS_SCRIPTS {
        scratch.write(file, text);
    }
    scratch.write(
        "types.toml",
        "[types.candidates]\nrequired = { brief = \"note\", more = \"found\" }\noutput = \"item\"\n\n[types.look]\nrequired = { item = \"item\" }\noutput = \"found\"\n\n[types.answer]\nrequired = { said = \"found\" }\noutput = \"found\"\n\n[types.decide]\nrequired = { facts = \"found\" }\noutput = \"note\"\n",
    );
    scratch.write(
        "manifest.toml",
        "workflow = \"flow.toml\"\ntypes = [\"types.toml\"]\nbudget = 40\n\n[scripts]\ncandidates = \"candidates.lua\"\nlook = \"look.lua\"\nanswer = \"answer.lua\"\ndecide = \"decide.lua\"\n",
    );
    let run = |record: &str| {
        scratch.ran(&[
            "run",
            "manifest.toml",
            "--record",
            record,
            "--arg",
            "candidates",
            "brief",
            "a b",
        ])
    };
    let record = |file: &str| std::fs::read_to_string(scratch.path(file)).expect("the record");
    let back = |from: &str| format!("{{ from = \"{from}\", first = {{ text = \"\" }} }}");
    let taken = |rounds: &str| format!("{{ from = \"candidates\", each = true{rounds} }}");

    // Fed back from inside the loop: a b, then c, then d, then nothing new; decide given all
    // four once, after the rounds, and a resume of the finished record the same.
    scratch.write(
        "flow.toml",
        rounds_flow(&back("look"), &taken(", rounds = 5"), "look"),
    );
    let all = "decided on: looked at a; new: c looked at b; new: c looked at c; new: d looked at d";
    let (status, out, err) = run("inside.toml");
    assert_eq!((status, out.as_str()), (0, all), "{err}");
    let inside = record("inside.toml");
    assert_eq!(
        top(&inside, "spent"),
        "10",
        "four lists, four looks, then answer and decide off the loop"
    );
    assert_eq!(inside.matches("gathered = ").count(), 3);
    let (status, out, err) = scratch.ran(&["resume", "manifest.toml", "--record", "inside.toml"]);
    assert_eq!((status, out.as_str()), (0, all), "{err}");
    let (status, out, err) = scratch.ran(&["check", "manifest.toml", "--structure"]);
    assert_eq!(status, 0, "{err}");
    let printed: serde_json::Value = serde_json::from_str(&out).expect("JSON on standard output");
    assert_eq!(printed["instances"][1]["bindings"][0]["rounds"], 5);
    assert_eq!(
        printed["instances"][0]["bindings"][0]["rounds"],
        serde_json::Value::Null
    );

    // Fed back from the step answering after the loop, which always finds one more: ended by
    // the cap of two, decide given the second answer.
    scratch.write(
        "flow.toml",
        rounds_flow(&back("answer"), &taken(", rounds = 2"), "answer"),
    );
    let (status, out, err) = run("after.toml");
    assert_eq!(
        (status, out.as_str()),
        (
            0,
            "decided on: looked at a; new: c looked at b; new: c looked at c; new: d"
        ),
        "{err}"
    );
    let after = record("after.toml");
    assert_eq!(
        top(&after, "spent"),
        "8",
        "two rounds of three steps and decide"
    );
    assert_eq!(after.matches("gathered = ").count(), 2);

    // Refused by check and by a run, which writes no record: rounds without each, of 0, and on
    // no loop through the list's source.
    for (flow, said) in [
        (
            rounds_flow(
                &back("look"),
                "{ from = \"candidates\", rounds = 5 }",
                "look",
            ),
            "'instances.look.bindings.item.rounds' takes a list in rounds, and only a binding taking its source part by part",
        ),
        (
            rounds_flow(&back("look"), &taken(", rounds = 0"), "look"),
            "'instances.look.bindings.item.rounds' is below 1",
        ),
        (
            rounds_flow(&back("look"), &taken(", rounds = 5"), "look")
                .replace(&format!("{{ more = {} }}", back("look")), "{}"),
            "'item' of the node 'look' takes its list in rounds, which go round a cycle through the node and the list's source",
        ),
    ] {
        scratch.write("flow.toml", flow);
        let (status, out, err) = scratch.ran(&["check", "manifest.toml", "--structure"]);
        assert_eq!((status, out.as_str()), (4, ""), "{err}");
        assert!(err.contains(said), "{err}");
        let (status, _, err) = run("refused.toml");
        assert_eq!(status, 4, "{err}");
        assert!(!scratch.path("refused.toml").exists());
    }
}

#[test]
fn endings_told() {
    // `gate` sends its argument to `done` or, for "stop", to `early`, each an ending of the
    // workflow; `after`, reading `done`, would run if the run went on.
    let scratch = Scratch::new("endings_told");
    scratch.write(
        "gate.lua",
        "local given, host = ...\nif given.x:render() == \"stop\" then host.route({ \"early\" }) else host.route({ \"done\" }) end\n",
    );
    for step in ["done", "early", "after"] {
        scratch.write(
            &format!("{step}.lua"),
            format!(
                "local given, host = ...\nreturn host.text(host.output, \"{step} \" .. given.x:render())\n"
            ),
        );
    }
    scratch.write(
        "types.toml",
        "[types.gate]\nrequired = { x = \"note\" }\nroutes = true\n\n[types.done]\nrequired = { x = \"note\" }\noutput = \"note\"\n\n[types.early]\nrequired = { x = \"note\" }\noutput = \"note\"\n\n[types.after]\nrequired = { x = \"note\" }\noutput = \"note\"\n",
    );
    scratch.write(
        "flow.toml",
        "name = \"ends\"\nendings = { finished = \"done\", early = { from = \"early\", label = \"MARK_EARLY\" } }\n\n[instances.gate]\nnode_type = \"gate\"\nbranches = { go = [\"done\"], stop = [\"early\"] }\n\n[instances.done]\nnode_type = \"done\"\nbindings = { x = { from = \"gate\", input = \"x\" } }\n\n[instances.early]\nnode_type = \"early\"\nbindings = { x = { from = \"gate\", input = \"x\" } }\n\n[instances.after]\nnode_type = \"after\"\nbindings = { x = \"done\" }\n",
    );
    scratch.write(
        "manifest.toml",
        "workflow = \"flow.toml\"\ntypes = [\"types.toml\"]\n\n[scripts]\ngate = \"gate.lua\"\ndone = \"done.lua\"\nearly = \"early.lua\"\nafter = \"after.lua\"\n",
    );
    for (argument, ending, result) in [
        ("go", "finished", "done go"),
        ("stop", "early", "early stop"),
    ] {
        let record = format!("{argument}.toml");
        let (status, out, err) = scratch.ran(&[
            "run",
            "manifest.toml",
            "--record",
            &record,
            "--arg",
            "gate",
            "x",
            argument,
        ]);
        assert_eq!((status, out.as_str()), (0, result), "{err}");
        assert!(
            err.contains(&format!("agconflo: the run ended at {ending}")),
            "{err}"
        );
        let written = std::fs::read_to_string(scratch.path(&record)).expect("the record");
        assert_eq!(top(&written, "ending"), ending);
        let (status, out, err) = scratch.ran(&["resume", "manifest.toml", "--record", &record]);
        assert_eq!((status, out.as_str()), (0, result), "{err}");
        assert!(err.contains(&format!("the run ended at {ending}")), "{err}");
    }

    // Invoked by a workflow whose node type gives back the endings' type and declares them,
    // passing both on, it checks; of another type, or declaring none, it is refused.
    scratch.write(
        "outer/seed.lua",
        "local given, host = ...\nreturn host.text(host.output, \"go\")\n",
    );
    scratch.write(
        "outer/flow.toml",
        "name = \"outer\"\nendings = { finished = { from = \"run\", ending = \"finished\" }, early = { from = \"run\", ending = \"early\" } }\n\n[instances.seed]\nnode_type = \"seed\"\n\n[instances.run]\nnode_type = \"ends\"\nbindings = { gate = \"seed\" }\n",
    );
    scratch.write(
        "outer/manifest.toml",
        "workflow = \"flow.toml\"\ntypes = [\"types.toml\"]\n\n[workflows]\nends = \"../manifest.toml\"\n\n[scripts]\nseed = \"seed.lua\"\n",
    );
    for (output, endings, status, said) in [
        ("note", "endings = [\"early\", \"finished\"]\n", 0, ""),
        (
            "item",
            "endings = [\"early\", \"finished\"]\n",
            4,
            "its output is of the type item",
        ),
        (
            "note",
            "",
            4,
            "it declares no endings, and the workflow ends at 'finished', 'early'",
        ),
    ] {
        scratch.write(
            "outer/types.toml",
            format!("[types.seed]\nrequired = {{}}\noutput = \"note\"\n\n[types.ends]\nrequired = {{ gate = \"note\" }}\noutput = \"{output}\"\n{endings}"),
        );
        let (checked, _, err) = scratch.ran(&["check", "outer/manifest.toml"]);
        assert_eq!(checked, status, "{output} {endings}: {err}");
        assert!(err.contains(said), "{err}");
    }

    // A workflow with one output prints no ending, and its record names none.
    scratch.write(
        "flow.toml",
        "name = \"one\"\noutput = \"done\"\n\n[instances.gate]\nnode_type = \"gate\"\nbranches = { go = [\"done\"], stop = [\"early\"] }\n\n[instances.done]\nnode_type = \"done\"\nbindings = { x = { from = \"gate\", input = \"x\" } }\n\n[instances.early]\nnode_type = \"early\"\nbindings = { x = { from = \"gate\", input = \"x\" } }\n",
    );
    let (status, out, err) = scratch.ran(&[
        "run",
        "manifest.toml",
        "--record",
        "one.toml",
        "--arg",
        "gate",
        "x",
        "go",
    ]);
    assert_eq!(
        (status, out.as_str(), err.contains("ended at")),
        (0, "done go", false),
        "{err}"
    );
    let written = std::fs::read_to_string(scratch.path("one.toml")).expect("the record");
    assert!(!written.contains("ending ="), "{written}");
}

#[test]
fn invoked_step_answered_by_path() {
    let scratch = Scratch::new("invoked_step_answered_by_path");
    invoking(&scratch, "note", "review");
    let (status, out, err) = scratch.ran(&[
        "run",
        "manifest.toml",
        "--record",
        "run.toml",
        "--arg",
        "first",
        "brief",
        "x",
    ]);
    assert_eq!(status, 3, "{err}");
    assert!(out.contains("instance: second/last\n"), "{out}");
    assert!(err.contains("awaits a person for second/last"), "{err}");

    let answer = |instance: &str| {
        scratch.ran(&[
            "answer",
            "manifest.toml",
            "--record",
            "run.toml",
            "--instance",
            instance,
            "--text",
            "ok",
        ])
    };
    let (status, out, err) = answer("last");
    assert_eq!((status, out.as_str()), (4, ""), "{err}");
    assert!(
        err.contains("does not await last; it offers second/last next"),
        "{err}"
    );
    let (status, out, err) = answer("second/last");
    assert_eq!((status, out.as_str()), (0, "ok+c"), "{err}");
}

#[test]
fn invoked_workflow_runs() {
    let scratch = Scratch::new("invoked_workflow_runs");
    invoking(&scratch, "note", "add");
    let (status, out, err) = scratch.ran(&["check", "manifest.toml"]);
    assert_eq!(status, 0, "{out}{err}");
    let (status, out, err) = scratch.ran(&[
        "run",
        "manifest.toml",
        "--record",
        "run.toml",
        "--arg",
        "first",
        "brief",
        "x",
    ]);
    // first x; the invoked run's first x and last +c; third +c.
    assert_eq!((status, out.as_str()), (0, "x+c+c"), "{err}");
    assert!(
        scratch.path("run.toml.invoked/2-second.toml").exists(),
        "the invoked run's record beside the run's"
    );

    // The node type's output of another type than the invoked workflow's.
    let scratch = Scratch::new("invoked_workflow_runs_mismatched");
    invoking(&scratch, "verdict", "add");
    let (status, _, err) = scratch.ran(&["check", "manifest.toml"]);
    assert_eq!(status, 4, "{err}");
    assert!(
        err.contains("staged, performed by the workflow stage/manifest.toml: its output is of the type verdict"),
        "{err}"
    );
    let (status, out, err) = scratch.ran(&[
        "run",
        "manifest.toml",
        "--record",
        "run.toml",
        "--arg",
        "first",
        "brief",
        "x",
    ]);
    assert_eq!((status, out.as_str()), (4, ""), "{err}");
    assert!(!scratch.path("run.toml").exists(), "nothing ran");
}

/// The value of the key `key` in a record's top table.
fn top(record: &str, key: &str) -> String {
    record
        .lines()
        .find_map(|line| line.strip_prefix(&format!("{key} = \"")))
        .and_then(|rest| rest.strip_suffix('"'))
        .unwrap_or_default()
        .to_owned()
}

/// The scripts of the runs part by part below: `split` makes a list of its lines, `astext` one
/// text of them, `work` answers for its item, `grow` makes a list one longer than the results it
/// is given, `more` goes round until three stand, and `final` hands the results on.
const EACH_SCRIPTS: [(&str, &str); 6] = [
    (
        "split.lua",
        "local given, host = ...\nlocal parts = {}\nfor line in given.text:render():gmatch(\"[^\\n]+\") do\n  parts[#parts + 1] = host.text(host.output, line)\nend\nreturn host.compose(host.output, parts, \"\\n\")\n",
    ),
    (
        "astext.lua",
        "local given, host = ...\nreturn host.text(host.output, given.text:render())\n",
    ),
    (
        "work.lua",
        "local given, host = ...\nreturn host.text(host.output, \"done: \" .. given.item:render())\n",
    ),
    (
        "grow.lua",
        "local given, host = ...\nlocal parts = {}\nfor i = 1, #given.before:parts() + 1 do\n  parts[#parts + 1] = host.text(host.output, \"item \" .. i)\nend\nreturn host.compose(host.output, parts, \", \")\n",
    ),
    (
        "more.lua",
        "local given, host = ...\nif #given.results:parts() < 3 then host.route({ \"grow\" }) else host.route({ \"final\" }) end\n",
    ),
    (
        "final.lua",
        "local given, host = ...\nreturn host.text(host.output, given.results:render())\n",
    ),
];

#[test]
fn each_part_run_end_to_end() {
    let scratch = Scratch::new("each_part_run_end_to_end");
    for (file, text) in EACH_SCRIPTS {
        scratch.write(file, text);
    }
    scratch.write(
        "types.toml",
        "[types.split]\nrequired = { text = \"item\" }\noutput = \"item\"\n\n[types.work]\nrequired = { item = \"item\" }\noutput = \"item\"\n\n[types.grow]\nrequired = { before = \"item\" }\noutput = \"item\"\n\n[types.more]\nrequired = { results = \"item\" }\nroutes = true\n\n[types.final]\nrequired = { results = \"item\" }\noutput = \"item\"\n",
    );
    scratch.write(
        "flow.toml",
        "name = \"each\"\noutput = \"work\"\n\n[instances.split]\nnode_type = \"split\"\n\n[instances.work]\nnode_type = \"work\"\nbindings = { item = { from = \"split\", each = true } }\n",
    );
    let manifest = |name: &str, split: &str| {
        scratch.write(
            name,
            format!("workflow = \"flow.toml\"\ntypes = [\"types.toml\"]\nbudget = 20\n\n[scripts]\nsplit = \"{split}\"\nwork = \"work.lua\"\n"),
        );
    };
    manifest("manifest.toml", "split.lua");
    let run = |record: &str, text: &str| {
        scratch.ran(&[
            "run",
            "manifest.toml",
            "--record",
            record,
            "--arg",
            "split",
            "text",
            text,
        ])
    };
    let record = |file: &str| std::fs::read_to_string(scratch.path(file)).expect("the record");

    // Three lines: one activation each, the results back in their order.
    let (status, out, err) = run("three.toml", "a\nb\nc");
    assert_eq!(
        (status, out.as_str()),
        (0, "done: a\ndone: b\ndone: c"),
        "{err}"
    );
    let three = record("three.toml");
    assert_eq!(top(&three, "spent"), "4", "the list and its three parts");
    assert_eq!(three.matches("gathered = ").count(), 1);

    // No line: no activation of work, and an empty result.
    let (status, out, err) = run("none.toml", "");
    assert_eq!((status, out.as_str()), (0, ""), "{err}");
    assert_eq!(top(&record("none.toml"), "spent"), "1");

    // A text taken part by part: the run stops at the step that made it.
    manifest("manifest.toml", "astext.lua");
    let (status, out, err) = run("text.toml", "a\nb");
    assert_eq!((status, out.as_str()), (5, ""));
    assert!(
        err.contains("split was reported producing a text, which work takes part by part for item"),
        "{err}"
    );

    // A list on every pass of a loop, one item longer each time, each gone
    // through part by part: three passes, three gatherings.
    scratch.write(
        "flow.toml",
        "name = \"loop-of-lists\"\noutput = \"final\"\n\n[instances.grow]\nnode_type = \"grow\"\nbindings = { before = { from = \"more\", input = \"results\", first = { text = \"\" } } }\n\n[instances.work]\nnode_type = \"work\"\nbindings = { item = { from = \"grow\", each = true } }\n\n[instances.more]\nnode_type = \"more\"\nbindings = { results = \"work\" }\nbranches = { again = [\"grow\"], finish = [\"final\"] }\n\n[instances.final]\nnode_type = \"final\"\nbindings = { results = { from = \"more\", input = \"results\" } }\n",
    );
    scratch.write(
        "manifest.toml",
        "workflow = \"flow.toml\"\ntypes = [\"types.toml\"]\nbudget = 40\n\n[scripts]\ngrow = \"grow.lua\"\nwork = \"work.lua\"\nmore = \"more.lua\"\nfinal = \"final.lua\"\n",
    );
    let (status, out, err) = scratch.ran(&["run", "manifest.toml", "--record", "loop.toml"]);
    assert_eq!(
        (status, out.as_str()),
        (0, "done: item 1, done: item 2, done: item 3"),
        "{err}"
    );
    let looped = record("loop.toml");
    assert_eq!(
        top(&looped, "spent"),
        "13",
        "three passes of grow, more and their parts, and final"
    );
    assert_eq!(looped.matches("gathered = ").count(), 3);
}

/// The scripts of `branches_meet_end_to_end`: a draft, a router fixing it or
/// not, the fix, and a result of whichever the run took.
const MEET_SCRIPTS: [(&str, &str); 4] = [
    (
        "draft.lua",
        "local given, host = ...\nreturn host.text(host.output, given.text:render())\n",
    ),
    (
        "pick.lua",
        "local given, host = ...\nif given.draft:render() == \"fix\" then host.route({ \"fix\" }) else host.route({ \"result\" }) end\n",
    ),
    (
        "fix.lua",
        "local given, host = ...\nreturn host.text(host.output, \"fixed \" .. given.draft:render())\n",
    ),
    (
        "result.lua",
        "local given, host = ...\nreturn host.text(host.output, \"result: \" .. given.seed:render())\n",
    ),
];

/// Two loops one after the other, a list taken in rounds on one branch between them and the other
/// branch's step met with it, the second loop gone back to from two routers and left badly from
/// either.
const LOOPS_FLOW: &str = r#"name = "loops"
endings = { done = "done", wrong = "wrong" }

[instances.draft]
node_type = "draft"
bindings = { back = { from = "approve", input = "v", first = { text = "" } } }

[instances.approve]
node_type = "approve"
bindings = { v = "draft" }
branches = { again = ["draft"], on = ["way", "edit"] }

[instances.way]
node_type = "way"
bindings = { v = { from = "approve", input = "v" } }
branches = { find = ["list"], try = ["guess"] }

[instances.list]
node_type = "list"
bindings = { v = { from = "way", input = "v" }, more = { from = "look", first = { text = "" } } }

[instances.look]
node_type = "look"
bindings = { v = { from = "list", each = true, rounds = 3 } }

[instances.guess]
node_type = "guess"
bindings = { v = { from = "way", input = "v" } }

[instances.known]
node_type = "known"
bindings = { v = { either = ["look", "guess"] } }

[instances.edit]
node_type = "edit"

[instances.edit.bindings]
draft = { from = "approve", input = "v" }
known = "known"
back = { either = [{ from = "built", input = "v" }, { from = "reviewed", input = "v" }], first = { text = "" } }

[instances.built]
node_type = "built"
bindings = { v = "edit" }
branches = { again = ["edit"], bad = ["wrong"], on = ["read"] }

[instances.read]
node_type = "read"
bindings = { v = { from = "built", input = "v" } }

[instances.reviewed]
node_type = "reviewed"
bindings = { v = "read" }
branches = { again = ["edit"], bad = ["wrong"], on = ["done"] }

[instances.wrong]
node_type = "wrong"
bindings = { v = { either = [{ from = "built", input = "v" }, { from = "reviewed", input = "v" }] } }

[instances.done]
node_type = "done"
bindings = { v = { from = "reviewed", input = "v" } }
"#;

/// The scripts of `LOOPS_FLOW` by node type: a draft approved at two dots, an edit built at its
/// second `e` and reviewed at its third, each left badly where the task says so.
const LOOPS_SCRIPTS: [(&str, &str); 13] = [
    (
        "draft",
        "local b = given.back:render()\nreturn host.text(host.output, (b == '' and given.task:render() or b) .. '.')",
    ),
    (
        "approve",
        "host.route(given.v:render():find('%.%.') and { 'way', 'edit' } or { 'draft' })",
    ),
    (
        "way",
        "host.route(given.v:render():find('^find') and { 'list' } or { 'guess' })",
    ),
    (
        "list",
        "local items = {}\nif given.more:render() == '' then items = { host.text('note', 'x'), host.text('note', 'y') } end\nreturn host.compose(host.output, items, ',')",
    ),
    (
        "look",
        "return host.text(host.output, '<' .. given.v:render() .. '>')",
    ),
    ("guess", "return host.text(host.output, 'guess')"),
    ("known", "return host.text(host.output, given.v:render())"),
    (
        "edit",
        "local b = given.back:render()\nreturn host.text(host.output, (b == '' and given.draft:render() .. '|' .. given.known:render() .. '|' or b) .. 'e')",
    ),
    (
        "built",
        "local v = given.v:render()\nlocal _, n = v:match('|([er]*)$'):gsub('e', '')\nhost.route(n < 2 and { 'edit' } or v:find('^%a+ unbuilt') and { 'wrong' } or { 'read' })",
    ),
    (
        "read",
        "return host.text(host.output, given.v:render() .. 'r')",
    ),
    (
        "reviewed",
        "local v = given.v:render()\nlocal _, n = v:match('|([er]*)$'):gsub('e', '')\nhost.route(n < 3 and { 'edit' } or v:find('^%a+ refused') and { 'wrong' } or { 'done' })",
    ),
    (
        "wrong",
        "return host.text(host.output, 'wrong ' .. given.v:render())",
    ),
    (
        "done",
        "return host.text(host.output, 'done ' .. given.v:render())",
    ),
];

#[test]
fn loops_follow_one_another_end_to_end() {
    let scratch = Scratch::new("loops_follow_one_another_end_to_end");
    let (mut types, mut scripts) = (String::new(), String::new());
    for (name, text) in LOOPS_SCRIPTS {
        scratch.write(
            &format!("{name}.lua"),
            format!("local given, host = ...\n{text}\n"),
        );
        let required = match name {
            "draft" => "task = \"note\", back = \"note\"",
            "list" => "v = \"note\", more = \"note\"",
            "edit" => "draft = \"note\", known = \"note\", back = \"note\"",
            _ => "v = \"note\"",
        };
        let gives = if text.contains("host.route") {
            "routes = true"
        } else {
            "output = \"note\""
        };
        types += &format!("[types.{name}]\nrequired = {{ {required} }}\n{gives}\n\n");
        scripts += &format!("{name} = \"{name}.lua\"\n");
    }
    scratch.write("types.toml", types);
    scratch.write("flow.toml", LOOPS_FLOW);
    scratch.write(
        "manifest.toml",
        format!("workflow = \"flow.toml\"\ntypes = [\"types.toml\"]\nbudget = 60\n\n[scripts]\n{scripts}"),
    );
    let (status, out, err) = scratch.ran(&["check", "manifest.toml"]);
    assert_eq!((status, out.as_str()), (0, ""), "{err}");

    // Both branches between the loops, and each way out of the second.
    for (record, task, result, ending) in [
        ("a.toml", "find it", "done find it..|<x>,<y>|eerer", "done"),
        (
            "b.toml",
            "try unbuilt",
            "wrong try unbuilt..|guess|ee",
            "wrong",
        ),
        (
            "c.toml",
            "find refused",
            "wrong find refused..|<x>,<y>|eerer",
            "wrong",
        ),
    ] {
        let run = ["run", "manifest.toml", "--record", record];
        let task = ["--arg", "draft", "task", task];
        let (status, out, err) = scratch.ran(&[&run[..], &task[..]].concat());
        assert_eq!((status, out.as_str()), (0, result), "{err}");
        assert!(err.contains(&format!("the run ended at {ending}")), "{err}");
        let (status, out, err) = scratch.ran(&["resume", "manifest.toml", "--record", record]);
        assert_eq!((status, out.as_str()), (0, result), "{err}");
    }

    // The second loop entered on each pass of the first: a loop inside a loop, refused.
    scratch.write(
        "flow.toml",
        LOOPS_FLOW.replace(
            "again = [\"draft\"], on = [\"way\", \"edit\"]",
            "again = [\"draft\", \"way\", \"edit\"]",
        ),
    );
    let (status, _, err) = scratch.ran(&["check", "manifest.toml"]);
    assert_eq!(status, 4, "{err}");
    assert!(
        err.contains("the inputs of 'edit' come on passes no one of which encloses the others"),
        "{err}"
    );
}

#[test]
fn hint_on_one_way_back_end_to_end() {
    // An edit gone back to on two branches, its history on both and a hint made on one.
    let scratch = Scratch::new("hint_on_one_way_back_end_to_end");
    scratch.write(
        "types.toml",
        "[types.edit]\nrequired = { back = \"note\", hint = \"note\" }\noutput = \"note\"\n\n[types.passed]\nrequired = { v = \"note\" }\nroutes = true\n\n[types.hint]\nrequired = { v = \"note\" }\noutput = \"note\"\n\n[types.last]\nrequired = { v = \"note\" }\noutput = \"note\"\n",
    );
    let flow = |ask: &str, otherwise: &str| {
        scratch.write(
            "flow.toml",
            format!("name = \"hinted\"\noutput = \"last\"\n\n[instances.edit]\nnode_type = \"edit\"\nbindings = {{ back = {{ from = \"passed\", input = \"v\", first = {{ text = \"\" }} }}, hint = {{ from = \"hint\", first = {{ text = \"(first)\" }}{otherwise} }} }}\n\n[instances.passed]\nnode_type = \"passed\"\nbindings = {{ v = \"edit\" }}\nbranches = {{ again = [\"edit\"], ask = {ask}, on = [\"last\"] }}\n\n[instances.hint]\nnode_type = \"hint\"\nbindings = {{ v = {{ from = \"passed\", input = \"v\" }} }}\n\n[instances.last]\nnode_type = \"last\"\nbindings = {{ v = {{ from = \"passed\", input = \"v\" }} }}\n"),
        );
    };
    for (file, text) in [
        (
            "edit.lua",
            "return host.text(host.output, given.back:render() .. 'e' .. given.hint:render())",
        ),
        (
            "passed.lua",
            "local _, n = given.v:render():gsub('e', '')\nhost.route(n == 2 and { 'edit', 'hint' } or n < 4 and { 'edit' } or { 'last' })",
        ),
        ("hint.lua", "return host.text(host.output, '(hint)')"),
        (
            "last.lua",
            "return host.text(host.output, given.v:render())",
        ),
    ] {
        scratch.write(file, format!("local given, host = ...\n{text}\n"));
    }
    scratch.write(
        "manifest.toml",
        "workflow = \"flow.toml\"\ntypes = [\"types.toml\"]\nbudget = 20\n\n[scripts]\nedit = \"edit.lua\"\npassed = \"passed.lua\"\nhint = \"hint.lua\"\nlast = \"last.lua\"\n",
    );
    let otherwise = ", otherwise = { text = \"-\" }";

    // Without what to read on the other way back the two share no pass; with it, but the way back
    // that makes the hint not naming the edit, the hint would go unread.
    flow("[\"edit\", \"hint\"]", "");
    let (status, _, err) = scratch.ran(&["check", "manifest.toml"]);
    assert_eq!(status, 4, "{err}");
    assert!(err.contains("the inputs of 'edit' come on passes"), "{err}");
    flow("[\"hint\"]", otherwise);
    let (status, _, err) = scratch.ran(&["check", "manifest.toml"]);
    assert_eq!(status, 4, "{err}");
    assert!(
        err.contains("what 'hint' of the node 'edit' carries is made on passes the node has none to read it on, where it would go unread"),
        "{err}"
    );

    flow("[\"edit\", \"hint\"]", otherwise);
    let (status, out, err) = scratch.ran(&["check", "manifest.toml", "--structure"]);
    assert_eq!(status, 0, "{err}");
    let printed: serde_json::Value = serde_json::from_str(&out).expect("JSON on standard output");
    let bindings = &printed["instances"][0]["bindings"];
    assert_eq!(bindings[0]["otherwise"], serde_json::Value::Null);
    assert_eq!(bindings[1]["otherwise"], "-");

    // The hint read on the third pass alone, and the same from the finished record.
    let result = "e(first)e-e(hint)e-";
    let (status, out, err) = scratch.ran(&["run", "manifest.toml", "--record", "run.toml"]);
    assert_eq!((status, out.as_str()), (0, result), "{err}");
    let (status, out, err) = scratch.ran(&["resume", "manifest.toml", "--record", "run.toml"]);
    assert_eq!((status, out.as_str()), (0, result), "{err}");
}

#[test]
fn branches_meet_end_to_end() {
    let scratch = Scratch::new("branches_meet_end_to_end");
    for (file, text) in MEET_SCRIPTS {
        scratch.write(file, text);
    }
    scratch.write(
        "types.toml",
        "[types.draft]\nrequired = { text = \"note\" }\noutput = \"note\"\n\n[types.pick]\nrequired = { draft = \"note\" }\nroutes = true\n\n[types.fix]\nrequired = { draft = \"note\" }\noutput = \"note\"\n\n[types.result]\nrequired = { seed = \"note\" }\noutput = \"note\"\n",
    );
    let flow = |branches: &str| {
        scratch.write(
            "flow.toml",
            format!("name = \"meet\"\noutput = \"result\"\n\n[instances.draft]\nnode_type = \"draft\"\n\n[instances.pick]\nnode_type = \"pick\"\nbindings = {{ draft = \"draft\" }}\nbranches = {branches}\n\n[instances.fix]\nnode_type = \"fix\"\nbindings = {{ draft = {{ from = \"pick\", input = \"draft\" }} }}\n\n[instances.result]\nnode_type = \"result\"\nbindings = {{ seed = {{ either = [\"fix\", {{ from = \"pick\", input = \"draft\" }}] }} }}\n"),
        );
    };
    flow("{ fix = [\"fix\"], keep = [\"result\"] }");
    scratch.write(
        "manifest.toml",
        "workflow = \"flow.toml\"\ntypes = [\"types.toml\"]\nbudget = 10\n\n[scripts]\ndraft = \"draft.lua\"\npick = \"pick.lua\"\nfix = \"fix.lua\"\nresult = \"result.lua\"\n",
    );
    let run = |record: &str, text: &str| {
        scratch.ran(&[
            "run",
            "manifest.toml",
            "--record",
            record,
            "--arg",
            "draft",
            "text",
            text,
        ])
    };

    // Checked clean; each branch gives the result what it made, and a record
    // of either resumes to the same result.
    let (status, out, err) = scratch.ran(&["check", "manifest.toml"]);
    assert_eq!((status, out.as_str()), (0, ""), "{err}");
    let (status, out, err) = run("fixed.toml", "fix");
    assert_eq!((status, out.as_str()), (0, "result: fixed fix"), "{err}");
    let (status, out, err) = run("kept.toml", "keep");
    assert_eq!((status, out.as_str()), (0, "result: keep"), "{err}");
    for (record, result) in [
        ("fixed.toml", "result: fixed fix"),
        ("kept.toml", "result: keep"),
    ] {
        let (status, out, err) = scratch.ran(&["resume", "manifest.toml", "--record", record]);
        assert_eq!((status, out.as_str()), (0, result), "{err}");
    }

    // Both sources on one branch: refused by the check, and by a run before
    // any node runs, naming the binding and each source's passes.
    flow("{ fix = [\"fix\", \"result\"], keep = [] }");
    let unsound = "'seed' of the node 'result' is given whichever of its sources was made on a pass, and two of them could be made on one pass: 'fix' on the passes on which 'pick' takes 'fix', the input 'draft' of 'pick' on the passes on which 'pick' takes 'fix'";
    let (status, _, err) = scratch.ran(&["check", "manifest.toml"]);
    assert_eq!(status, 4, "{err}");
    assert!(err.contains(unsound), "{err}");
    let (status, out, err) = run("shared.toml", "fix");
    assert_eq!((status, out.as_str()), (4, ""), "{err}");
    assert!(err.contains(unsound), "{err}");
    assert!(!scratch.path("shared.toml").exists(), "no record is left");
}

/// A run whose items are checked one by one by an invoked workflow failing for the item `b`:
/// `split` makes a list of its lines, `show` writes each result with its type, and `look`, in the
/// workflow `check`, raises an error for `b` and answers the others. `mid` runs `check` in a step.
const FAILED_ITEM_FILES: [(&str, &str); 12] = [
    (
        "types.toml",
        "[types.split]\nrequired = { text = \"item\" }\noutput = \"item\"\n\n[types.check]\nrequired = { look = \"item\" }\noutput = \"verdict\"\n\n[types.show]\nrequired = { verdicts = \"verdict\" }\noutput = \"verdict\"\n",
    ),
    (
        "split.lua",
        "local given, host = ...\nlocal parts = {}\nfor line in given.text:render():gmatch(\"[^\\n]+\") do\n  parts[#parts + 1] = host.text(host.output, line)\nend\nreturn host.compose(host.output, parts, \"\\n\")\n",
    ),
    (
        "show.lua",
        "local given, host = ...\nlocal lines = {}\nfor _, part in ipairs(given.verdicts:parts()) do\n  lines[#lines + 1] = part:type() .. \": \" .. part:render():match(\"[^\\n]*\")\nend\nreturn host.text(host.output, table.concat(lines, \"\\n\"))\n",
    ),
    (
        "check/manifest.toml",
        "workflow = \"flow.toml\"\ntypes = [\"types.toml\"]\nbudget = 10\n\n[scripts]\nlook = \"look.lua\"\n",
    ),
    (
        "check/types.toml",
        "[types.look]\nrequired = { item = \"item\" }\noutput = \"verdict\"\n",
    ),
    (
        "check/flow.toml",
        "name = \"check\"\noutput = \"look\"\n\n[instances.look]\nnode_type = \"look\"\n",
    ),
    (
        "check/look.lua",
        "local given, host = ...\nlocal item = given.item:render()\nif item == \"b\" then\n  error(\"no usable answer after 3 tries\")\nend\nreturn host.text(host.output, \"refuted \" .. item)\n",
    ),
    (
        "mid/manifest.toml",
        "workflow = \"flow.toml\"\ntypes = [\"types.toml\"]\nbudget = 10\n\n[workflows]\ndeep = \"../check/manifest.toml\"\n",
    ),
    (
        "mid/types.toml",
        "[types.deep]\nrequired = { look = \"item\" }\noutput = \"verdict\"\n",
    ),
    (
        "mid/flow.toml",
        "name = \"mid\"\noutput = \"look\"\n\n[instances.look]\nnode_type = \"deep\"\n",
    ),
    (
        "kept.toml",
        "name = \"probe\"\noutput = \"show\"\n\n[instances.split]\nnode_type = \"split\"\n\n[instances.check]\nnode_type = \"check\"\nbindings = { look = { from = \"split\", each = true, failed = \"unchecked\" } }\n\n[instances.show]\nnode_type = \"show\"\nbindings = { verdicts = \"check\" }\n",
    ),
    (
        "ended.toml",
        "name = \"probe\"\noutput = \"show\"\n\n[instances.split]\nnode_type = \"split\"\n\n[instances.check]\nnode_type = \"check\"\nbindings = { look = { from = \"split\", each = true } }\n\n[instances.show]\nnode_type = \"show\"\nbindings = { verdicts = \"check\" }\n",
    ),
];

#[test]
fn failed_items_run_end_to_end() {
    let scratch = Scratch::new("failed_items_run_end_to_end");
    for (file, text) in FAILED_ITEM_FILES {
        scratch.write(file, text);
    }
    let manifest = |name: &str, flow: &str, check: &str| {
        scratch.write(
            name,
            format!("workflow = \"{flow}\"\ntypes = [\"types.toml\"]\nbudget = 40\n\n[scripts]\nsplit = \"split.lua\"\nshow = \"show.lua\"\n\n[workflows]\ncheck = \"{check}\"\n"),
        );
    };
    manifest("kept-manifest.toml", "kept.toml", "check/manifest.toml");
    manifest("nested-manifest.toml", "kept.toml", "mid/manifest.toml");
    manifest("ended-manifest.toml", "ended.toml", "check/manifest.toml");
    let run = |manifest: &str, record: &str| {
        scratch.ran(&[
            "run", manifest, "--record", record, "--arg", "split", "text", "a\nb\nc",
        ])
    };
    let record = |file: &str| std::fs::read_to_string(scratch.path(file)).expect("the record");
    let expected = "verdict: refuted a\nunchecked: the workflow check/manifest.toml ended with the node look failed: the script raised an error: runtime error: look.lua:4: no usable answer after 3 tries\nverdict: refuted c";

    // Kept: b's failure in its place, c checked, and each invocation's activation counted.
    let (status, out, err) = run("kept-manifest.toml", "kept.toml.record");
    assert_eq!((status, out.as_str()), (0, expected), "{err}");
    let kept = record("kept.toml.record");
    assert_eq!(top(&kept, "spent"), "8", "split, three items of 2, show");
    assert_eq!(kept.matches("\nfailed = ").count(), 1, "{kept}");
    assert_eq!(kept.matches("activations = \"1\"").count(), 3, "{kept}");
    assert!(
        scratch
            .path("kept.toml.record.invoked/6-check.toml")
            .exists()
    );

    // Resumed once finished, it ends the same and works nothing again.
    let (status, out, err) = scratch.ran(&[
        "resume",
        "kept-manifest.toml",
        "--record",
        "kept.toml.record",
    ]);
    assert_eq!((status, out.as_str()), (0, expected), "{err}");
    assert_eq!(record("kept.toml.record"), kept);

    // Two workflows down: the failure surfaces through both, and the failed item counts the
    // activation of each.
    let (status, out, err) = run("nested-manifest.toml", "nested.toml");
    assert_eq!(status, 0, "{err}");
    assert!(
        out.contains("unchecked: the workflow mid/manifest.toml ended with the node look failed: the workflow check/manifest.toml ended with the node look failed: "),
        "{out}"
    );
    let nested = record("nested.toml");
    assert_eq!(top(&nested, "spent"), "11", "split, three items of 3, show");
    assert_eq!(nested.matches("activations = \"2\"").count(), 3, "{nested}");

    // The control: where the binding keeps no failed item, b ends the run as before.
    let (status, out, err) = run("ended-manifest.toml", "ended.toml.record");
    assert_eq!((status, out.as_str()), (5, ""));
    assert!(err.contains("the node check failed"), "{err}");
    assert!(
        !scratch
            .path("ended.toml.record.invoked/6-check.toml")
            .exists()
    );
}

/// A loop whose `work` fails on its second pass, `judge` going round until the third: `kept.toml`
/// declares the failure and `judge` takes either, `ended.toml` neither. `step` performs `work` as
/// a workflow of its own, each parameter passed on by an instance of its name.
const FAILED_PASS_FILES: [(&str, &str); 13] = [
    (
        "types.toml",
        "[types.begin]\nrequired = { brief = \"note\" }\noutput = \"note\"\n\n[types.work]\nrequired = { goal = \"note\", previous = \"note\" }\noutput = \"note\"\n\n[types.judge]\nrequired = { goal = \"note\", state = \"note\" }\nroutes = true\n\n[types.take]\nrequired = { input = \"note\" }\noutput = \"note\"\n",
    ),
    (
        "begin.lua",
        "local given, host = ...\nreturn host.text(host.output, given.brief:render())\n",
    ),
    (
        "work.lua",
        "local given, host = ...\nlocal n = (tonumber(given.previous:render():match(\"pass (%d+)\")) or 0) + 1\nif n == 2 then error(\"pass 2 breaks\") end\nreturn host.text(host.output, \"pass \" .. n)\n",
    ),
    (
        "judge.lua",
        "local given, host = ...\nlocal n = tonumber(given.state:render():match(\"pass (%d+)\")) or 0\nif n < 3 then host.route({ \"work\" }) else host.route({ \"out\" }) end\n",
    ),
    (
        "take.lua",
        "local given, host = ...\nreturn host.text(host.output, given.input:render())\n",
    ),
    (
        "kept.toml",
        "name = \"probe\"\noutput = \"out\"\n\n[instances.g]\nnode_type = \"begin\"\n\n[instances.work]\nnode_type = \"work\"\nfailed = \"lost\"\nbindings = { goal = \"g\", previous = { from = \"judge\", input = \"state\", first = { text = \"\" } } }\n\n[instances.judge]\nnode_type = \"judge\"\nbindings = { goal = \"g\", state = { either = [\"work\", { failure = \"work\" }] } }\nbranches = { again = [\"work\"], done = [\"out\"] }\n\n[instances.out]\nnode_type = \"take\"\nbindings = { input = { from = \"judge\", input = \"state\" } }\n",
    ),
    (
        "ended.toml",
        "name = \"probe\"\noutput = \"out\"\n\n[instances.g]\nnode_type = \"begin\"\n\n[instances.work]\nnode_type = \"work\"\nbindings = { goal = \"g\", previous = { from = \"judge\", input = \"state\", first = { text = \"\" } } }\n\n[instances.judge]\nnode_type = \"judge\"\nbindings = { goal = \"g\", state = \"work\" }\nbranches = { again = [\"work\"], done = [\"out\"] }\n\n[instances.out]\nnode_type = \"take\"\nbindings = { input = { from = \"judge\", input = \"state\" } }\n",
    ),
    (
        "step/manifest.toml",
        "workflow = \"flow.toml\"\ntypes = [\"types.toml\"]\nbudget = 10\n\n[scripts]\npass = \"pass.lua\"\nw = \"../work.lua\"\n",
    ),
    (
        "step/pass.lua",
        "local given, host = ...\nreturn host.text(host.output, given.text:render())\n",
    ),
    (
        "step/types.toml",
        "[types.pass]\nrequired = { text = \"note\" }\noutput = \"note\"\n\n[types.w]\nrequired = { goal = \"note\", previous = \"note\" }\noutput = \"note\"\n",
    ),
    (
        "step/flow.toml",
        "name = \"step\"\noutput = \"w\"\n\n[instances.goal]\nnode_type = \"pass\"\n\n[instances.previous]\nnode_type = \"pass\"\n\n[instances.w]\nnode_type = \"w\"\nbindings = { goal = \"goal\", previous = \"previous\" }\n",
    ),
    (
        "kept-manifest.toml",
        "workflow = \"kept.toml\"\ntypes = [\"types.toml\"]\nbudget = 40\n\n[scripts]\nbegin = \"begin.lua\"\nwork = \"work.lua\"\njudge = \"judge.lua\"\ntake = \"take.lua\"\n",
    ),
    (
        "invoked-manifest.toml",
        "workflow = \"kept.toml\"\ntypes = [\"types.toml\"]\nbudget = 40\n\n[scripts]\nbegin = \"begin.lua\"\njudge = \"judge.lua\"\ntake = \"take.lua\"\n\n[workflows]\nwork = \"step/manifest.toml\"\n",
    ),
];

#[test]
fn failed_pass_run_end_to_end() {
    let scratch = Scratch::new("failed_pass_run_end_to_end");
    for (file, text) in FAILED_PASS_FILES {
        scratch.write(file, text);
    }
    scratch.write(
        "ended-manifest.toml",
        "workflow = \"ended.toml\"\ntypes = [\"types.toml\"]\nbudget = 40\n\n[scripts]\nbegin = \"begin.lua\"\nwork = \"work.lua\"\njudge = \"judge.lua\"\ntake = \"take.lua\"\n",
    );
    let run = |manifest: &str, record: &str| {
        scratch.ran(&[
            "run", manifest, "--record", record, "--arg", "g", "brief", "go",
        ])
    };
    let record = |file: &str| std::fs::read_to_string(scratch.path(file)).expect("the record");

    // Kept: the second pass's failure goes to the judge, which goes round, and the third pass
    // makes the result.
    let (status, out, err) = run("kept-manifest.toml", "kept.toml.record");
    assert_eq!((status, out.as_str()), (0, "pass 3"), "{err}");
    let kept = record("kept.toml.record");
    assert_eq!(
        top(&kept, "spent"),
        "8",
        "g, three passes of work and judge, out"
    );
    assert_eq!(kept.matches("\nfailed = ").count(), 1, "{kept}");

    // Resumed once finished, it ends the same and works nothing again.
    let (status, out, err) = scratch.ran(&[
        "resume",
        "kept-manifest.toml",
        "--record",
        "kept.toml.record",
    ]);
    assert_eq!((status, out.as_str()), (0, "pass 3"), "{err}");
    assert_eq!(record("kept.toml.record"), kept);

    // Performed by a workflow of its own: its run's failure is the pass's, and each invocation's
    // activation is counted.
    let (status, out, err) = run("invoked-manifest.toml", "invoked.toml.record");
    assert_eq!((status, out.as_str()), (0, "pass 3"), "{err}");
    let invoked = record("invoked.toml.record");
    assert_eq!(
        top(&invoked, "spent"),
        "17",
        "g, three passes of 4 and judge, out"
    );
    assert_eq!(invoked.matches("\nfailed = ").count(), 1, "{invoked}");
    assert_eq!(
        invoked.matches("activations = \"3\"").count(),
        3,
        "{invoked}"
    );

    // The control: where nothing declares the failure, it ends the run on the second pass.
    let (status, out, err) = run("ended-manifest.toml", "ended.toml.record");
    assert_eq!((status, out.as_str()), (5, ""));
    assert!(err.contains("the node work failed"), "{err}");
    assert!(err.contains("pass 2 breaks"), "{err}");
}

impl Scratch {
    /// The binary run to its end with `args` and `input` on its standard
    /// input: its status, standard output and standard error.
    fn fed(&self, args: &[&str], input: impl AsRef<[u8]>) -> (i32, String, String) {
        let mut child = self
            .agconflo(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("the binary started");
        let mut stdin = child.stdin.take().expect("its standard input");
        let input = input.as_ref().to_vec();
        let writer = std::thread::spawn(move || {
            let _ = stdin.write_all(&input);
        });
        let output = child.wait_with_output().expect("the binary ended");
        writer.join().expect("the input written");
        (
            output.status.code().expect("an exit status"),
            String::from_utf8(output.stdout).expect("text on standard output"),
            String::from_utf8(output.stderr).expect("text on standard error"),
        )
    }
}

/// `first` begins, a person reviews it as `second` and that as `third`, and
/// `fourth` adds.
const TWO_REVIEWS: &str = "name = \"reviews\"\noutput = \"fourth\"\n\n[instances.first]\nnode_type = \"begin\"\n\n[instances.second]\nnode_type = \"review\"\nbindings = { before = \"first\" }\n\n[instances.third]\nnode_type = \"review\"\nbindings = { before = \"second\" }\n\n[instances.fourth]\nnode_type = \"add\"\nbindings = { before = \"third\" }\n";

/// The line that closes the asking for a step that is not a router's.
const ANSWER_ENDS: &str = "agconflo: answer on standard input, ending with a line holding only .\n";

/// `run` of the tests' manifest from the brief `x`, its record in `record`,
/// asking on standard error.
fn asking_run(record: &str) -> [&str; 9] {
    [
        "run",
        "manifest.toml",
        "--record",
        record,
        "--arg",
        "first",
        "brief",
        "x",
        "--answers-from-stdin",
    ]
}

#[test]
fn default_taken_where_nobody_answers_and_told() {
    let scratch = Scratch::new("default_taken_where_nobody_answers_and_told");
    invoking(&scratch, "note", "review");
    // Inside the invoked workflow, a person's router whose default goes on to its last step.
    scratch.write(
        "stage/flow.toml",
        "name = \"stage\"\noutput = \"last\"\n\n[instances.first]\nnode_type = \"begin\"\n\n[instances.choose]\nnode_type = \"stop\"\nbindings = { before = \"first\" }\nbranches = { on = [\"last\"], off = [] }\ndefault = \"on\"\n\n[instances.last]\nnode_type = \"add\"\nbindings = { before = { from = \"choose\", input = \"before\" } }\n",
    );
    scratch.write(
        "stage/manifest.toml",
        "workflow = \"flow.toml\"\ntypes = [\"types.toml\"]\nbudget = 10\npersons = [\"stop\"]\n\n[scripts]\nbegin = \"begin.lua\"\nadd = \"add.lua\"\n",
    );

    // Without the flag the run goes past the router on its default, and says so.
    let (status, out, err) = scratch.ran(&[
        "run",
        "manifest.toml",
        "--record",
        "run.toml",
        "--arg",
        "first",
        "brief",
        "x",
    ]);
    assert_eq!(status, 0, "{out}{err}");
    assert!(
        err.contains("agconflo: second/choose was answered with its default, on, as the run does not answer from standard input"),
        "{err}"
    );

    // With it the run asks at the same step, and goes where the answer says.
    let (status, out, err) = scratch.fed(&asking_run("asked.toml"), "last\n.\n");
    assert_eq!(status, 0, "{out}{err}");
    assert!(
        err.contains("agconflo: the run asks a person for second/choose"),
        "{err}"
    );
    assert!(!err.contains("answered with its default"), "{err}");

    // The structure printed names the router's default.
    let (status, out, err) = scratch.ran(&["check", "manifest.toml", "--structure"]);
    assert_eq!(status, 0, "{err}");
    let printed: serde_json::Value = serde_json::from_str(&out).expect("JSON on standard output");
    assert_eq!(
        printed["instances"][1]["invokes"]["instances"][1]["default"],
        "on"
    );
    assert_eq!(printed["instances"][0]["default"], serde_json::Value::Null);
}

#[test]
fn answers_from_stdin() {
    let scratch = Scratch::new("answers_from_stdin");
    scratch.project(TWO_REVIEWS, 10);

    // Both steps answered in one process, the result alone on standard
    // output; a leading dot is taken off, and a line of a dot and CRLF ends.
    let (status, out, err) = scratch.fed(
        &asking_run("run.toml"),
        "one\n.\ntwo\r\n..\n...x\n.y\n.\r\n",
    );
    assert_eq!((status, out.as_str()), (0, "two\r\n.\n..x\ny\n+c"), "{err}");
    assert!(
        err.contains(&format!(
            "agconflo: the run asks a person for second:\ninstance: second\nproduces: note\ninput before (note):\nx\n{ANSWER_ENDS}"
        )),
        "{err}"
    );
    assert!(
        err.contains(&format!(
            "agconflo: the run asks a person for third:\ninstance: third\nproduces: note\ninput before (note):\none\n\n{ANSWER_ENDS}"
        )),
        "{err}"
    );
    assert_eq!(err.matches(ANSWER_ENDS).count(), 2, "{err}");

    // A dot the input ends right after ends the last answer too.
    let (status, out, err) = scratch.fed(&asking_run("ended.toml"), "one\n.\ntwo\n.");
    assert_eq!((status, out.as_str()), (0, "two\n+c"), "{err}");
}

#[test]
fn router_answered_from_stdin() {
    let scratch = Scratch::new("router_answered_from_stdin");
    scratch.write(
        "types.toml",
        "[types.begin]\nrequired = { brief = \"note\" }\noutput = \"note\"\n\n[types.route]\nrequired = { before = \"note\" }\nroutes = true\n\n[types.add]\nrequired = { before = \"note\" }\noutput = \"note\"\n",
    );
    for (file, text) in SCRIPTS {
        scratch.write(file, text);
    }
    scratch.write(
        "flow.toml",
        "name = \"routed\"\noutput = \"a\"\n\n[instances.first]\nnode_type = \"begin\"\n\n[instances.r]\nnode_type = \"route\"\nbindings = { before = \"first\" }\nbranches = { a = [\"a\"], b = [\"b\"] }\n\n[instances.a]\nnode_type = \"add\"\nbindings = { before = { from = \"r\", input = \"before\" } }\n\n[instances.b]\nnode_type = \"add\"\nbindings = { before = { from = \"r\", input = \"before\" } }\n",
    );
    scratch.write(
        "manifest.toml",
        "workflow = \"flow.toml\"\ntypes = [\"types.toml\"]\nbudget = 10\npersons = [\"route\"]\n\n[scripts]\nbegin = \"begin.lua\"\nadd = \"add.lua\"\n",
    );
    let asked = "agconflo: the run asks a person for r:\ninstance: r\nroutes to: a b\ninput before (note):\nx\nagconflo: answer on standard input with one name a line of those it routes to, or none, ending with a line holding only .\n";

    // A name no edge enters is refused and the step asked again; then a name
    // with blanks around it, beside an empty line, routes the run.
    let (status, out, err) = scratch.fed(&asking_run("run.toml"), "nowhere\n.\n\n a \n.\n");
    assert_eq!((status, out.as_str()), (0, "x+c"), "{err}");
    assert_eq!(err.matches(asked).count(), 2, "{err}");
    let refused = err.find("agconflo: refused: ").expect("the refusal told");
    assert!(err[refused..].contains("; answer again\n"), "{err}");
    assert!(
        err[refused..].starts_with("agconflo: refused: ") && err[refused..].contains("nowhere"),
        "{err}"
    );

    // No name at all routes it nowhere, and the run ends stuck.
    let (status, out, err) = scratch.fed(&asking_run("nowhere.toml"), ".\n");
    assert_eq!((status, out.as_str()), (7, ""), "{err}");
}

#[test]
fn resumed_and_answered_ask_on_stdin() {
    let scratch = Scratch::new("resumed_and_answered_ask_on_stdin");
    scratch.project(TWO_REVIEWS, 10);
    let held = |record: &str| {
        let (status, _, err) = scratch.ran(&asking_run(record)[..8]);
        assert_eq!(status, 3, "{err}");
    };

    // Held, then resumed asking: both steps asked and answered.
    held("resumed.toml");
    let (status, out, err) = scratch.fed(
        &[
            "resume",
            "manifest.toml",
            "--record",
            "resumed.toml",
            "--answers-from-stdin",
        ],
        "one\n.\ntwo\n.\n",
    );
    assert_eq!((status, out.as_str()), (0, "two\n+c"), "{err}");
    assert_eq!(err.matches(ANSWER_ENDS).count(), 2, "{err}");

    // Held, then answered from the command line asking: the next step asked.
    held("answered.toml");
    let (status, out, err) = scratch.fed(
        &[
            "answer",
            "manifest.toml",
            "--record",
            "answered.toml",
            "--instance",
            "second",
            "--text",
            "one",
            "--answers-from-stdin",
        ],
        "two\n.\n",
    );
    assert_eq!((status, out.as_str()), (0, "two\n+c"), "{err}");
    assert!(
        err.contains("agconflo: the run asks a person for third:\n")
            && !err.contains("for second:"),
        "{err}"
    );
}

#[test]
fn input_ending_holds_the_run() {
    let scratch = Scratch::new("input_ending_holds_the_run");
    scratch.project(TWO_REVIEWS, 10);

    // Ended inside the second answer: held at that step as without asking,
    // the part read dropped, and answered later through its record file.
    let (status, out, err) = scratch.fed(&asking_run("run.toml"), "one\n.\ntwo\nmo");
    assert_eq!(status, 3, "{err}");
    assert_eq!(
        out,
        "instance: third\nproduces: note\ninput before (note):\none\n\n"
    );
    assert!(
        err.contains("agconflo: standard input ended before a whole answer for third; the part read is dropped\n"),
        "{err}"
    );
    assert!(
        err.contains(
            "agconflo: the run awaits a person for third; answer it with `agconflo answer`"
        ),
        "{err}"
    );
    let (status, out, err) = scratch.ran(&[
        "answer",
        "manifest.toml",
        "--record",
        "run.toml",
        "--instance",
        "third",
        "--text",
        "two",
    ]);
    assert_eq!((status, out.as_str()), (0, "two+c"), "{err}");

    // Ended before anything: held at the first step, nothing said dropped.
    let (status, out, err) = scratch.fed(&asking_run("empty.toml"), "");
    assert_eq!(status, 3, "{err}");
    assert!(out.starts_with("instance: second\n"), "{out}");
    assert!(
        err.contains("agconflo: standard input ended before a whole answer for second\n"),
        "{err}"
    );

    // Input that is not UTF-8 text cannot be read: held, saying so.
    let (status, out, err) = scratch.fed(&asking_run("bytes.toml"), b"one\n.\n\xff\n.\n");
    assert_eq!(status, 3, "{err}");
    assert!(out.starts_with("instance: third\n"), "{out}");
    assert!(
        err.contains(
            "agconflo: standard input ended before a whole answer for third, as it cannot be read: "
        ),
        "{err}"
    );
}

#[test]
fn model_called_after_a_slow_answer() {
    let scratch = Scratch::new("model_called_after_a_slow_answer");
    scratch.project(
        "name = \"slow\"\noutput = \"last\"\n\n[instances.first]\nnode_type = \"begin\"\n\n[instances.asked]\nnode_type = \"ask\"\nbindings = { before = \"first\" }\n\n[instances.second]\nnode_type = \"review\"\nbindings = { before = \"asked\" }\n\n[instances.last]\nnode_type = \"ask\"\nbindings = { before = \"second\" }\n",
        10,
    );
    // A failed request goes again after 5 s to a model without a price, and fails the run with one
    // that has a price.
    for (record, spend, price) in [
        ("free.toml", "", ""),
        (
            "priced.toml",
            "spend = 5\n",
            ", price = { input = 1, output = 1 }",
        ),
    ] {
        let model = keeping("helped", Duration::from_millis(200));
        scratch.write(
            "models.toml",
            format!(
                "{spend}[models]\nhelping = {{ model = \"openai::helper\", endpoint = \"{}\"{price} }}\n[roles]\nhelping = [\"helping\"]\n",
                model.base
            ),
        );
        let mut args = asking_run(record).to_vec();
        args.extend(["--models", "models.toml"]);
        let mut run = Asking::start(&mut scratch.agconflo(&args), Stdio::piped());
        run.until(ANSWER_ENDS);
        std::thread::sleep(Duration::from_millis(800));

        let answered = Instant::now();
        let mut stdin = run.child.stdin.take().expect("its standard input");
        stdin.write_all(b"ok\n.\n").expect("the answer");
        let (ended, out, err) = run.ended(Duration::from_secs(30));
        assert_eq!((ended, out.as_str()), (Ended::Status(0), "helped"), "{err}");
        assert!(answered.elapsed() < Duration::from_secs(5), "{err}");
        assert!(!err.contains("got no answer"), "{err}");
        assert_eq!(model.requests(), 2, "{err}");
    }
}

#[test]
fn input_unread_without_the_flag() {
    let scratch = Scratch::new("input_unread_without_the_flag");
    scratch.project(TWO_REVIEWS, 10);
    let input = scratch.write("input.txt", "one\n.\n");
    // The child shares the file's offset with this handle, so what it reads
    // moves the offset here.
    let read_by = |args: &[&str]| {
        let file = std::fs::File::open(&input).expect("the input");
        let status = scratch
            .agconflo(args)
            .stdin(Stdio::from(file.try_clone().expect("a second handle")))
            .output()
            .expect("the binary ran")
            .status
            .code();
        let mut handle = &file;
        let offset = std::io::Seek::stream_position(&mut handle).expect("the offset");
        (status, offset)
    };

    assert_eq!(read_by(&asking_run("run.toml")[..8]), (Some(3), 0));
    // The control: asking, the same input is read to its end.
    assert_eq!(read_by(&asking_run("asked.toml")), (Some(3), 6));
}

#[test]
fn invoked_step_answered_from_stdin() {
    let scratch = Scratch::new("invoked_step_answered_from_stdin");
    invoking(&scratch, "note", "review");
    let (status, out, err) = scratch.fed(&asking_run("run.toml"), "ok\n.\n");
    assert_eq!((status, out.as_str()), (0, "ok\n+c"), "{err}");
    assert!(
        err.contains("agconflo: the run asks a person for second/last:\ninstance: second/last\n"),
        "{err}"
    );
}

#[test]
fn tool_step_takes_no_answer() {
    needs_docker();
    let scratch = Scratch::new("tool_step_takes_no_answer");
    scratch.tool_project(
        "name = \"ran\"\noutput = \"second\"\n\n[instances.first]\nnode_type = \"say\"\n\n[instances.ran]\nnode_type = \"exec\"\nbindings = { command = \"first\" }\n\n[instances.second]\nnode_type = \"review\"\nbindings = { before = \"ran\" }\n",
        "exec = \"run\"\n",
        "\"run\"",
        "",
    );
    let (status, out, err) = scratch.fed(
        &[
            "run",
            "manifest.toml",
            "--record",
            "run.toml",
            "--grants",
            "grants.toml",
            "--arg",
            "first",
            "brief",
            "cat; echo done",
            "--answers-from-stdin",
        ],
        "answer\n.\n",
    );
    assert_eq!((status, out.as_str()), (0, "answer\n"), "{err}");
    assert!(
        err.contains("input before (note):\nexit status 0\ndone\n\n"),
        "{err}"
    );
    assert_eq!(labelled(&scratch.path("run.toml")), Vec::<String>::new());
}

#[test]
fn engine_failure_held_when_asking() {
    needs_docker();
    let scratch = Scratch::new("engine_failure_held_when_asking");
    scratch.tool_project(RUN_BRIEF, "exec = \"run\"\n", "\"run\"", "");
    let record = scratch.path("run.toml");
    let input = scratch.write("input.txt", "answer\n.\n");
    let file = std::fs::File::open(&input).expect("the input");

    let running = scratch
        .agconflo(&[
            "run",
            "manifest.toml",
            "--record",
            "run.toml",
            "--grants",
            "grants.toml",
            "--arg",
            "first",
            "brief",
            "sleep 5; echo slept",
            "--answers-from-stdin",
        ])
        .stdin(Stdio::from(file.try_clone().expect("a second handle")))
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("the run started");
    let started = Instant::now();
    let container = loop {
        if let Some(container) = labelled(&record).pop() {
            break container;
        }
        assert!(
            started.elapsed() < Duration::from_secs(10),
            "no container was made"
        );
        std::thread::sleep(Duration::from_millis(50));
    };
    std::thread::sleep(Duration::from_millis(1500));
    docker(&["rm", "-f", "-v", &container]);
    let output = running.wait_with_output().expect("the run ended");

    // Held as without asking: the step and the engine's failure told, nothing
    // asked and nothing read.
    let out = String::from_utf8(output.stdout).expect("text");
    let err = String::from_utf8(output.stderr).expect("text");
    assert_eq!(output.status.code(), Some(3), "{err}");
    assert_eq!(
        out,
        "instance: ran\nproduces: note\ninput command (note):\nsleep 5; echo slept\n"
    );
    assert!(err.contains("container engine failed"), "{err}");
    assert!(!err.contains("asks a person"), "{err}");
    let mut handle = &file;
    let offset = std::io::Seek::stream_position(&mut handle).expect("the offset");
    assert_eq!(offset, 0);
}

/// `first` says its brief, `ran` runs it in a copy of the folder `w`, and a
/// person reviews what it gave as `second`, the result.
const RUN_THEN_REVIEW: &str = "name = \"ran\"\noutput = \"second\"\n\n[instances.first]\nnode_type = \"say\"\n\n[instances.ran]\nnode_type = \"exec\"\nbindings = { command = \"first\" }\n\n[instances.second]\nnode_type = \"review\"\nbindings = { before = \"ran\" }\n";

/// The run tool working in a copy of the granted folder `w`.
const COPYING_TOOL: &str =
    "exec = { action = \"run\", container = \"w\", folders = { w = \"copy\" } }\n";

/// The grants' folder table of `w`.
const FOLDER_W: &str = "\n[folders.w]\npath = \"w\"\nwritable = true\n";

/// `run` of the tests' manifest with the grants, its record in `record` and
/// the command `brief` its tool runs, asking on standard error where `asking`.
fn copying_run<'a>(record: &'a str, brief: &'a str, asking: bool) -> Vec<&'a str> {
    let mut args = vec![
        "run",
        "manifest.toml",
        "--record",
        record,
        "--grants",
        "grants.toml",
        "--arg",
        "first",
        "brief",
        brief,
    ];
    if asking {
        args.push("--answers-from-stdin");
    }
    args
}

impl Scratch {
    /// A project whose run tool works in a copy of `w` before a person reviews
    /// what it gave.
    fn copying_project(&self) {
        self.tool_project(RUN_THEN_REVIEW, COPYING_TOOL, "\"run\"", FOLDER_W);
        self.write("w/.keep", "");
    }

    /// Each container, network and volume labelled with a record file in this
    /// directory, as its kind and the label.
    fn left(&self) -> Vec<String> {
        let root = format!("{}/", self.root.display());
        let mut left = Vec::new();
        for kind in [["ps", "-a"], ["network", "ls"], ["volume", "ls"]] {
            let mut args = kind.to_vec();
            args.extend([
                "--filter",
                "label=agconflo.record",
                "--format",
                "{{.Label \"agconflo.record\"}}",
            ]);
            left.extend(
                docker(&args)
                    .lines()
                    .filter(|label| label.starts_with(&root))
                    .map(|label| format!("{} {label}", kind[0])),
            );
        }
        left
    }

    /// Whether a step's own container runs for a record in this directory: not
    /// the helper filling a folder's copy, which bears the record's label alone.
    fn step_running(&self) -> bool {
        let root = format!("{}/", self.root.display());
        docker(&[
            "ps",
            "--filter",
            "label=agconflo.record",
            "--filter",
            "label=agconflo.container",
            "--format",
            "{{.Label \"agconflo.record\"}}",
        ])
        .lines()
        .any(|label| label.starts_with(&root))
    }

    /// Each container, network and volume labelled with a record file in this
    /// directory removed, as a later command on the record would remove them;
    /// what docker cannot do is left, without a panic.
    fn cleared(&self) {
        let root = format!("{}/", self.root.display());
        let quietly = |args: &[&str]| {
            Command::new("docker")
                .args(args)
                .output()
                .map(|output| String::from_utf8_lossy(&output.stdout).into_owned())
                .unwrap_or_default()
        };
        for (list, named, removal) in [
            (["ps", "-a"], "{{.ID}}", ["rm", "-f", "-v"]),
            (["network", "ls"], "{{.ID}}", ["network", "rm", "-f"]),
            (["volume", "ls"], "{{.Name}}", ["volume", "rm", "-f"]),
        ] {
            let format = format!("{named} {{{{.Label \"agconflo.record\"}}}}");
            let mut args = list.to_vec();
            args.extend(["--filter", "label=agconflo.record", "--format", &format]);
            let listed = quietly(&args);
            let ids: Vec<&str> = listed
                .lines()
                .filter_map(|line| line.split_once(' '))
                .filter(|(_, label)| label.starts_with(&root))
                .map(|(id, _)| id)
                .collect();
            if !ids.is_empty() {
                let mut args = removal.to_vec();
                args.extend(ids);
                quietly(&args);
            }
        }
    }
}

/// What a test made on Docker under its scratch directory, cleared when this
/// is dropped, whether the test passed or failed.
struct Cleared<'a>(&'a Scratch);

impl Drop for Cleared<'_> {
    fn drop(&mut self) {
        self.0.cleared();
    }
}

/// How a process ended.
#[derive(Debug, PartialEq, Eq)]
enum Ended {
    /// Ended by the signal of this number.
    Signal(i32),
    /// Exited with this status.
    Status(i32),
}

/// The signal that ended the process of `status`.
#[cfg(unix)]
fn signal_of(status: std::process::ExitStatus) -> Option<i32> {
    std::os::unix::process::ExitStatusExt::signal(&status)
}

/// None, as Windows ends no process by a signal.
#[cfg(not(unix))]
fn signal_of(_: std::process::ExitStatus) -> Option<i32> {
    None
}

/// How `child` ended, waited for up to `within`; killed, and the test failed,
/// when it has not ended by then.
fn ended_within(child: &mut Child, within: Duration) -> Ended {
    let started = Instant::now();
    loop {
        if let Some(status) = child.try_wait().expect("the process waited for") {
            return match signal_of(status) {
                Some(signal) => Ended::Signal(signal),
                None => Ended::Status(status.code().expect("a status")),
            };
        }
        if started.elapsed() > within {
            let _ = child.kill();
            let _ = child.wait();
            panic!("the process did not end within {within:?}");
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// `signal`, as `kill` names it, sent to the process `pid` alone.
fn send(signal: &str, pid: u32) {
    let sent = Command::new("kill")
        .args([format!("-{signal}"), pid.to_string()])
        .status()
        .expect("kill ran");
    assert!(sent.success(), "SIG{signal} was not sent");
}

/// A run of the binary asking on standard error, which is collected as it
/// comes; killed when it is dropped.
struct Asking {
    child: Child,
    err: Arc<Mutex<String>>,
}

impl Asking {
    /// `command` started with `input` as its standard input.
    fn start(command: &mut Command, input: Stdio) -> Self {
        let mut child = command
            .stdin(input)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("the run started");
        let mut stderr = child.stderr.take().expect("its standard error");
        let err = Arc::new(Mutex::new(String::new()));
        let collected = Arc::clone(&err);
        std::thread::spawn(move || {
            let mut chunk = [0u8; 4096];
            while let Ok(read) = stderr.read(&mut chunk) {
                if read == 0 {
                    break;
                }
                let text = String::from_utf8_lossy(&chunk[..read]).into_owned();
                collected.lock().expect("the text").push_str(&text);
            }
        });
        Self { child, err }
    }

    /// Waits until its standard error holds `text`, for up to thirty seconds.
    fn until(&self, text: &str) {
        let started = Instant::now();
        while !self.err.lock().expect("the text").contains(text) {
            assert!(
                started.elapsed() < Duration::from_secs(30),
                "it never said {text:?}: {}",
                self.err.lock().expect("the text")
            );
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    /// How it ended, waited for up to `within`, with its standard output and
    /// standard error.
    fn ended(&mut self, within: Duration) -> (Ended, String, String) {
        let ended = ended_within(&mut self.child, within);
        let mut out = String::new();
        if let Some(mut stdout) = self.child.stdout.take() {
            stdout
                .read_to_string(&mut out)
                .expect("text on standard output");
        }
        std::thread::sleep(Duration::from_millis(100));
        let err = self.err.lock().expect("the text").clone();
        (ended, out, err)
    }
}

impl Drop for Asking {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// What a run stopped while it asks for `instance` says on standard error.
fn stopped_by(signal: &str, instance: &str) -> String {
    format!(
        "agconflo: stopped by SIG{signal} while asking for {instance}; the run's containers are removed, and it awaits a person for {instance}; answer it with `agconflo answer`\n"
    )
}

#[test]
fn asking_run_let_go_on_a_signal() {
    needs_docker();
    let scratch = Scratch::new("asking_run_let_go_on_a_signal");
    scratch.copying_project();
    let _cleared = Cleared(&scratch);
    for (signal, number) in [("INT", 2), ("TERM", 15), ("HUP", 1)] {
        let record = format!("{signal}.toml");
        let mut asking = Asking::start(
            &mut scratch.agconflo(&copying_run(&record, "echo ran", true)),
            Stdio::piped(),
        );
        asking.until(ANSWER_ENDS);
        let left = scratch.left();
        assert!(
            left.iter().any(|left| left.starts_with("ps "))
                && left.iter().any(|left| left.starts_with("volume ")),
            "the control: its container and copy are there while it asks: {left:?}"
        );

        send(signal, asking.child.id());
        let (ended, out, err) = asking.ended(Duration::from_secs(30));
        assert_eq!(ended, Ended::Signal(number), "{err}");
        assert_eq!(out, "");
        assert!(err.ends_with(&stopped_by(signal, "second")), "{err}");
        assert_eq!(scratch.left(), Vec::<String>::new(), "{err}");

        // Its record awaits the step asked, which a later command answers.
        let (status, out, err) = scratch.ran(&[
            "answer",
            "manifest.toml",
            "--record",
            &record,
            "--grants",
            "grants.toml",
            "--instance",
            "second",
            "--text",
            "ok",
        ]);
        assert_eq!((status, out.as_str()), (0, "ok"), "{err}");
    }
}

#[test]
fn asking_run_let_go_inside_an_invoked_run() {
    needs_docker();
    let scratch = Scratch::new("asking_run_let_go_inside_an_invoked_run");
    invoking(&scratch, "note", "review");
    scratch.write("stage/types.toml", format!("{TYPES}\n{TOOL_TYPES}"));
    scratch.write(
        "stage/flow.toml",
        "name = \"stage\"\noutput = \"last\"\n\n[instances.first]\nnode_type = \"begin\"\n\n[instances.ran]\nnode_type = \"exec\"\nbindings = { command = \"first\" }\n\n[instances.last]\nnode_type = \"review\"\nbindings = { before = \"ran\" }\n",
    );
    scratch.write(
        "stage/manifest.toml",
        format!(
            "workflow = \"flow.toml\"\ntypes = [\"types.toml\"]\nbudget = 10\npersons = [\"review\"]\n\n[scripts]\nbegin = \"begin.lua\"\nadd = \"add.lua\"\n\n[tools]\n{COPYING_TOOL}"
        ),
    );
    scratch.write(
        "grants.toml",
        format!("image = \"{IMAGE}\"\nactions = [\"run\"]\n{FOLDER_W}"),
    );
    scratch.write("w/.keep", "");
    let _cleared = Cleared(&scratch);

    let mut asking = Asking::start(
        &mut scratch.agconflo(&copying_run("run.toml", "echo ran", true)),
        Stdio::piped(),
    );
    asking.until(ANSWER_ENDS);
    // The control: the workflow's one tool step is the invoked run's, whose
    // container and copy are there while it asks.
    let left = scratch.left();
    assert!(
        left.iter().any(|left| left.starts_with("ps "))
            && left.iter().any(|left| left.starts_with("volume ")),
        "{left:?}"
    );

    send("INT", asking.child.id());
    let (ended, _, err) = asking.ended(Duration::from_secs(30));
    assert_eq!(ended, Ended::Signal(2), "{err}");
    assert!(err.ends_with(&stopped_by("INT", "second/last")), "{err}");
    assert_eq!(scratch.left(), Vec::<String>::new(), "{err}");
}

#[test]
fn signal_with_the_input_ending_right_after() {
    needs_docker();
    let scratch = Scratch::new("signal_with_the_input_ending_right_after");
    scratch.copying_project();
    let _cleared = Cleared(&scratch);
    // The run's input is the standard output of a shell that sends the signal
    // and ends, closing that input right after it.
    let mut sender = Command::new("sh")
        .args(["-c", "read pid && kill -INT \"$pid\""])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("the shell started");
    let input = sender.stdout.take().expect("its standard output");

    let mut asking = Asking::start(
        &mut scratch.agconflo(&copying_run("run.toml", "echo ran", true)),
        Stdio::from(input),
    );
    asking.until(ANSWER_ENDS);
    writeln!(
        sender.stdin.take().expect("its standard input"),
        "{}",
        asking.child.id()
    )
    .expect("the process named");
    assert!(sender.wait().expect("the shell ended").success());

    let (ended, _, err) = asking.ended(Duration::from_secs(30));
    assert_eq!(ended, Ended::Signal(2), "{err}");
    assert_eq!(scratch.left(), Vec::<String>::new(), "{err}");
}

#[test]
fn second_signal_during_the_removal() {
    needs_docker();
    let scratch = Scratch::new("second_signal_during_the_removal");
    scratch.copying_project();
    let _cleared = Cleared(&scratch);
    let mut asking = Asking::start(
        &mut scratch.agconflo(&copying_run("run.toml", "echo ran", true)),
        Stdio::piped(),
    );
    asking.until(ANSWER_ENDS);

    send("INT", asking.child.id());
    send("INT", asking.child.id());
    let (ended, _, err) = asking.ended(Duration::from_secs(30));
    assert_eq!(ended, Ended::Signal(2), "{err}");
    assert!(err.ends_with(&stopped_by("INT", "second")), "{err}");
    assert_eq!(scratch.left(), Vec::<String>::new(), "{err}");
}

#[test]
fn signal_with_standard_error_gone() {
    needs_docker();
    let scratch = Scratch::new("signal_with_standard_error_gone");
    scratch.copying_project();
    let _cleared = Cleared(&scratch);
    let mut running = Running(
        scratch
            .agconflo(&copying_run("run.toml", "echo ran", true))
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()
            .expect("the run started"),
    );
    let child = &mut running.0;
    let mut stderr = std::io::BufReader::new(child.stderr.take().expect("its standard error"));
    let mut said = String::new();
    while !said.ends_with(ANSWER_ENDS) {
        let read = std::io::BufRead::read_line(&mut stderr, &mut said).expect("its standard error");
        assert!(read > 0, "it never asked: {said}");
    }
    drop(stderr);

    send("INT", child.id());
    assert_eq!(
        ended_within(child, Duration::from_secs(30)),
        Ended::Signal(2)
    );
    assert_eq!(scratch.left(), Vec::<String>::new());
}

#[test]
fn signal_during_a_step_ends_at_once() {
    needs_docker();
    let scratch = Scratch::new("signal_during_a_step_ends_at_once");
    scratch.copying_project();
    for (record, asking) in [("asking.toml", true), ("plain.toml", false)] {
        let cleared = Cleared(&scratch);
        let mut run = Asking::start(
            &mut scratch.agconflo(&copying_run(record, "sleep 30", asking)),
            Stdio::piped(),
        );
        let started = Instant::now();
        while !scratch.step_running() {
            assert!(
                started.elapsed() < Duration::from_secs(20),
                "the step never started"
            );
            std::thread::sleep(Duration::from_millis(50));
        }
        std::thread::sleep(Duration::from_millis(500));

        // Ended by the signal at once, as without asking, the step's thirty
        // seconds not waited for.
        send("TERM", run.child.id());
        let (ended, _, err) = run.ended(Duration::from_secs(10));
        assert_eq!(ended, Ended::Signal(15), "{record}: {err}");
        assert!(!err.contains("stopped by"), "{err}");

        // What it left, as a later command on its record would clear it, is
        // cleared, and nothing is left after.
        drop(cleared);
        assert_eq!(scratch.left(), Vec::<String>::new(), "{record}");
    }
}

#[test]
fn node_endings_run_through_the_binary() {
    // The shape measured for Felix-Ruh/agconflo-issues#62: `run` invokes `inner/` once for each
    // word, each run ending at `done` or, for "stop", at `early`; `after` takes the words done,
    // and the workflow ends at `all_done` with it or at `stopped`, passing `early` on.
    let scratch = Scratch::new("node_endings_run_through_the_binary");
    scratch.write(
        "inner/gate.lua",
        "local given, host = ...\nif given.x:render() == \"stop\" then host.route({ \"early\" }) else host.route({ \"done\" }) end\n",
    );
    for step in ["done", "early"] {
        scratch.write(
            &format!("inner/{step}.lua"),
            format!(
                "local given, host = ...\nreturn host.text(host.output, \"{step} \" .. given.x:render())\n"
            ),
        );
    }
    scratch.write(
        "inner/types.toml",
        "[types.gate]\nrequired = { x = \"note\" }\nroutes = true\n\n[types.done]\nrequired = { x = \"note\" }\noutput = \"note\"\n\n[types.early]\nrequired = { x = \"note\" }\noutput = \"note\"\n",
    );
    scratch.write(
        "inner/flow.toml",
        "name = \"inner\"\nendings = { done = \"done\", early = \"early\" }\n\n[instances.gate]\nnode_type = \"gate\"\nbranches = { go = [\"done\"], stop = [\"early\"] }\n\n[instances.done]\nnode_type = \"done\"\nbindings = { x = { from = \"gate\", input = \"x\" } }\n\n[instances.early]\nnode_type = \"early\"\nbindings = { x = { from = \"gate\", input = \"x\" } }\n",
    );
    scratch.write(
        "inner/manifest.toml",
        "workflow = \"flow.toml\"\ntypes = [\"types.toml\"]\n\n[scripts]\ngate = \"gate.lua\"\ndone = \"done.lua\"\nearly = \"early.lua\"\n",
    );
    scratch.write(
        "split.lua",
        "local given, host = ...\nlocal parts = {}\nfor word in given.text:render():gmatch(\"%S+\") do parts[#parts + 1] = host.text(host.output, word) end\nreturn host.compose(host.output, parts, \" \")\n",
    );
    scratch.write(
        "after.lua",
        "local given, host = ...\nreturn host.text(host.output, \"after: \" .. given.x:render())\n",
    );
    scratch.write(
        "types.toml",
        "[types.split]\nrequired = { text = \"note\" }\noutput = \"note\"\n\n[types.inner]\nrequired = { gate = \"note\" }\noutput = \"note\"\nendings = [\"done\", \"early\"]\n\n[types.after]\nrequired = { x = \"note\" }\noutput = \"note\"\n",
    );
    scratch.write(
        "flow.toml",
        "name = \"each\"\nendings = { all_done = \"after\", stopped = { from = \"run\", ending = \"early\" } }\n\n[instances.split]\nnode_type = \"split\"\n\n[instances.run]\nnode_type = \"inner\"\nbindings = { gate = { from = \"split\", each = true } }\n\n[instances.after]\nnode_type = \"after\"\nbindings = { x = { from = \"run\", ending = \"done\" } }\n",
    );
    scratch.write(
        "manifest.toml",
        "workflow = \"flow.toml\"\ntypes = [\"types.toml\"]\nbudget = 40\n\n[workflows]\ninner = \"inner/manifest.toml\"\n\n[scripts]\nsplit = \"split.lua\"\nafter = \"after.lua\"\n",
    );

    // Printed: the workflow's endings, the one passed on among them, a node type's endings, the
    // ending a binding takes, and the invoked workflow's endings.
    let (status, out, err) = scratch.ran(&["check", "manifest.toml", "--structure"]);
    assert_eq!(status, 0, "{err}");
    let printed: serde_json::Value = serde_json::from_str(&out).expect("the structure is JSON");
    assert_eq!(
        printed["endings"][1],
        serde_json::json!({ "name": "stopped", "instance": "run", "ending": "early", "branch": null, "input": null, "label": null })
    );
    assert_eq!(
        printed["instances"][1]["endings"],
        serde_json::json!(["done", "early"])
    );
    assert_eq!(
        printed["instances"][2]["bindings"][0]["sources"][0]["ending"],
        "done"
    );
    assert_eq!(
        printed["instances"][1]["invokes"]["endings"][1]["name"],
        "early"
    );

    // Every word done: gathered and ended at `all_done`. "stop" second: the list stops there, the
    // third word never invoked, and the run ends at `stopped` with what it made. Each resumes alike.
    for (words, ending, result, invoked) in [
        ("go go go", "all_done", "after: done go done go done go", 3),
        ("go stop go", "stopped", "early stop", 2),
    ] {
        let record = format!("{}.toml", words.replace(' ', "-"));
        let (status, out, err) = scratch.ran(&[
            "run",
            "manifest.toml",
            "--record",
            &record,
            "--arg",
            "split",
            "text",
            words,
        ]);
        assert_eq!((status, out.as_str()), (0, result), "{err}");
        assert!(
            err.contains(&format!("agconflo: the run ended at {ending}")),
            "{err}"
        );
        let written = std::fs::read_to_string(scratch.path(&record)).expect("the record");
        assert_eq!(top(&written, "ending"), ending);
        let runs = std::fs::read_dir(scratch.path(&format!("{record}.invoked")))
            .expect("the invoked runs' folder")
            .filter(|entry| {
                entry
                    .as_ref()
                    .is_ok_and(|entry| entry.path().extension().is_some_and(|e| e == "toml"))
            })
            .count();
        assert_eq!(runs, invoked, "{words}");
        let (status, out, err) = scratch.ran(&["resume", "manifest.toml", "--record", &record]);
        assert_eq!((status, out.as_str()), (0, result), "{err}");
        assert!(err.contains(&format!("the run ended at {ending}")), "{err}");
    }
}

/// A workflow whose `fetch` makes the `issue` that `think` reads, written before it, and which
/// invokes one in `stage/` invoking one in `stage/under/`, whose `quote` reads `rules`, which
/// nothing supplies, and that issue. The run's result is `think`'s output and `quote`'s, by `/`.
fn reading_two_deep(scratch: &Scratch) {
    let types = "[types.fetch]\nrequired = { text = \"note\" }\noutput = \"issue\"\n\n[types.think]\nglobals = [\"issue\"]\noutput = \"note\"\n\n[types.quote]\nglobals = [\"rules\", \"issue\"]\noutput = \"note\"\n\n[types.invoke]\noutput = \"note\"\n\n[types.join]\nrequired = { own = \"note\", below = \"note\" }\noutput = \"note\"\n";
    for folder in ["", "stage/", "stage/under/"] {
        scratch.write(&format!("{folder}types.toml"), types);
    }
    scratch.write(
        "manifest.toml",
        "workflow = \"flow.toml\"\ntypes = [\"types.toml\"]\nbudget = 10\n\n[scripts]\nfetch = \"fetch.lua\"\nthink = \"think.lua\"\njoin = \"join.lua\"\n\n[workflows]\ninvoke = \"stage/manifest.toml\"\n",
    );
    scratch.write(
        "flow.toml",
        "name = \"top\"\noutput = \"last\"\n\n[globals]\nissue = \"fetch\"\n\n[instances.last]\nnode_type = \"join\"\nbindings = { own = \"think\", below = \"stage\" }\n\n[instances.think]\nnode_type = \"think\"\n\n[instances.stage]\nnode_type = \"invoke\"\n\n[instances.fetch]\nnode_type = \"fetch\"\n",
    );
    scratch.write(
        "fetch.lua",
        "local given, host = ...\nreturn host.compose(host.output, {given.text}, '')\n",
    );
    scratch.write(
        "think.lua",
        "local given, host = ...\nreturn host.compose(host.output, {given.issue}, '')\n",
    );
    scratch.write(
        "join.lua",
        "local given, host = ...\nreturn host.compose(host.output, {given.own, given.below}, '/')\n",
    );
    scratch.write(
        "stage/manifest.toml",
        "workflow = \"flow.toml\"\ntypes = [\"types.toml\"]\nbudget = 10\n\n[workflows]\ninvoke = \"under/manifest.toml\"\n",
    );
    scratch.write(
        "stage/flow.toml",
        "name = \"stage\"\noutput = \"under\"\n\n[instances.under]\nnode_type = \"invoke\"\n",
    );
    scratch.write(
        "stage/under/manifest.toml",
        "workflow = \"flow.toml\"\ntypes = [\"types.toml\"]\nbudget = 10\n\n[scripts]\nquote = \"quote.lua\"\n",
    );
    scratch.write(
        "stage/under/flow.toml",
        "name = \"under\"\noutput = \"quote\"\n\n[instances.quote]\nnode_type = \"quote\"\n",
    );
    scratch.write(
        "stage/under/quote.lua",
        "local given, host = ...\nreturn host.compose(host.output, {given.issue, given.rules}, '|')\n",
    );
}

#[test]
fn globals_given_by_their_type() {
    let scratch = Scratch::new("globals_given_by_their_type");
    reading_two_deep(&scratch);
    let run = |record: &str, more: &[&str]| {
        let base = [
            "run",
            "manifest.toml",
            "--record",
            record,
            "--arg",
            "fetch",
            "text",
            "the issue",
        ];
        scratch.ran(&[&base[..], more].concat())
    };
    // As text and in a file, exactly, beside an argument of a parameter.
    let rules = " keep\r\n\tit ü\n";
    scratch.write("rules.txt", rules);
    let result = format!("the issue/the issue|{rules}");
    for (record, given) in [
        ("text.toml", ["--global", "rules", rules]),
        ("file.toml", ["--global-file", "rules", "rules.txt"]),
    ] {
        let (status, out, err) = run(record, &given);
        assert_eq!((status, out.as_str()), (0, result.as_str()), "{err}");
    }

    let refusals: [(&[&str], &str); 7] = [
        (
            &[],
            "the global rules, read by stage, is supplied by no instance and no argument gives it",
        ),
        (
            &["--global", "rules", "r", "--global", "policy", "p"],
            "the global policy was given as an argument, and nothing in this workflow reads it",
        ),
        (
            &[
                "--global",
                "rules",
                "r",
                "--global-file",
                "rules",
                "rules.txt",
            ],
            "the global rules was given more than one argument",
        ),
        (
            &["--global", "rules", "r", "--global", "issue", "i"],
            "the global issue was given as an argument, and fetch supplies it",
        ),
        (
            &["--global", "", "r"],
            "a global was given with an empty name",
        ),
        (
            &["--global-file", "rules", "gone.txt"],
            "gone.txt: cannot be read: ",
        ),
        (
            &[
                "--arg-file",
                "fetch",
                "text",
                "none.txt",
                "--global-file",
                "rules",
                "gone.txt",
            ],
            "none.txt: cannot be read: ",
        ),
    ];
    for (given, why) in refusals {
        let (status, out, err) = run("refused.toml", given);
        assert_eq!((status, out.as_str()), (4, ""), "{given:?}: {err}");
        assert!(err.contains(why), "{given:?}: {err}");
        assert!(!scratch.path("refused.toml").exists(), "{given:?}");
    }

    // A type with no text is no command.
    let (status, out, err) = run("refused.toml", &["--global", "rules"]);
    assert_eq!((status, out.as_str()), (2, ""), "{err}");
    assert!(err.contains("--global <TYPE> <TEXT>"), "{err}");
}

#[test]
fn needed_globals_named_by_check() {
    let scratch = Scratch::new("needed_globals_named_by_check");
    reading_two_deep(&scratch);
    let clean = "agconflo: nothing found that would refuse a run\n";
    let named = "agconflo: a run must be given the global rules, read by stage; give it with --global or --global-file\n";
    for flags in [
        &["check", "manifest.toml"][..],
        &["check", "manifest.toml", "--structure"],
    ] {
        let (status, _, err) = scratch.ran(flags);
        assert_eq!((status, err), (0, format!("{clean}{named}")));
    }
    // The workflow two deep supplies neither, so a run of it is given both.
    let (status, _, err) = scratch.ran(&["check", "stage/under/manifest.toml"]);
    assert_eq!(status, 0, "{err}");
    let read_by_quote = |global: &str| {
        format!(
            "agconflo: a run must be given the global {global}, read by quote; give it with --global or --global-file\n"
        )
    };
    assert_eq!(
        err,
        format!(
            "{clean}{}{}",
            read_by_quote("rules"),
            read_by_quote("issue")
        )
    );
    // One that a run would be refused for says what is wrong and no more.
    scratch.write(
        "stage/under/flow.toml",
        "name = \"under\"\noutput = \"gone\"\n\n[instances.quote]\nnode_type = \"quote\"\n",
    );
    let (status, _, err) = scratch.ran(&["check", "manifest.toml"]);
    assert_eq!(status, 4, "{err}");
    assert!(!err.contains("must be given"), "{err}");
}

#[test]
fn globals_of_each_workflow_printed() {
    let scratch = Scratch::new("globals_of_each_workflow_printed");
    reading_two_deep(&scratch);
    let (status, out, err) = scratch.ran(&["check", "manifest.toml", "--structure"]);
    assert_eq!(status, 0, "{err}");
    let printed: serde_json::Value = serde_json::from_str(&out).expect("JSON on standard output");
    // The first supplies the issue itself, and neither of the others supplies either.
    assert_eq!(
        printed["globals"],
        serde_json::json!([
            { "type": "issue", "instance": "fetch" },
            { "type": "rules", "instance": null },
        ])
    );
    let stage = &printed["instances"][2]["invokes"];
    assert_eq!(
        stage["globals"],
        serde_json::json!([
            { "type": "issue", "instance": null },
            { "type": "rules", "instance": null },
        ])
    );
    let under = &stage["instances"][0]["invokes"];
    assert_eq!(
        under["globals"],
        serde_json::json!([
            { "type": "rules", "instance": null },
            { "type": "issue", "instance": null },
        ])
    );
}

/// A workflow of scripts written in `folder` as its `manifest.toml`, `types.toml` and `flow.toml`:
/// `keys` the manifest's own beside its documents, and each script by its node type.
fn scripted(
    scratch: &Scratch,
    folder: &str,
    types: &str,
    flow: &str,
    keys: &str,
    scripts: &[(&str, &str)],
) {
    let at = |file: &str| format!("{folder}/{file}");
    scratch.write(&at("types.toml"), types);
    scratch.write(&at("flow.toml"), flow);
    let mut manifest = format!(
        "workflow = \"flow.toml\"\ntypes = [\"types.toml\"]\nbudget = 60\n{keys}\n[scripts]\n"
    );
    for (node_type, script) in scripts {
        scratch.write(&at(&format!("{node_type}.lua")), script);
        manifest.push_str(&format!("{node_type} = \"{node_type}.lua\"\n"));
    }
    scratch.write(&at("manifest.toml"), manifest);
}

/// A script giving back its name and its input `x`, or its name alone where it has none.
const SAYS: &str = "local given, host = ...\nreturn host.text(host.output, host.output .. \": \" .. (given.x and given.x:render() or \"\"))\n";

#[test]
fn an_order_after_an_ending_through_the_binary() {
    // `tests` ends at `none_failed` or `failed` as it is told; `review` comes after the first and
    // `fix` takes the second. The order's ending is printed, and refused where not declared.
    let scratch = Scratch::new("an_order_after_an_ending_through_the_binary");
    let types = "[types.tests]\nrequired = { told = \"word\" }\noutput = \"tested\"\nendings = [\"none_failed\", \"failed\"]\n\n[types.review]\noutput = \"reviewed\"\n\n[types.fix]\nrequired = { x = \"tested\" }\noutput = \"fixed\"\n";
    let flow = |ending: &str| {
        format!(
            "name = \"ordered\"\nendings = {{ reviewed = \"review\", fixed = \"fix\" }}\n\n[instances.tests]\nnode_type = \"tests\"\n\n[instances.review]\nnode_type = \"review\"\nafter = [{{ from = \"tests\", ending = \"{ending}\" }}]\n\n[instances.fix]\nnode_type = \"fix\"\nbindings = {{ x = {{ from = \"tests\", ending = \"failed\" }} }}\n"
        )
    };
    let scripts = [
        (
            "tests",
            "local given, host = ...\nreturn host.text(host.output, \"ran\"), given.told:render()\n",
        ),
        ("review", SAYS),
        ("fix", SAYS),
    ];
    scripted(&scratch, "w", types, &flow("none_failed"), "", &scripts);
    let (status, out, err) = scratch.ran(&["check", "w/manifest.toml", "--structure"]);
    assert_eq!(status, 0, "{err}");
    let printed: serde_json::Value = serde_json::from_str(&out).expect("the structure is JSON");
    assert_eq!(
        printed["instances"][1]["after"],
        serde_json::json!([{ "instance": "tests", "ending": "none_failed", "label": null }])
    );
    for (told, result, ending) in [
        ("none_failed", "reviewed: ", "reviewed"),
        ("failed", "fixed: ran", "fixed"),
    ] {
        let record = format!("{told}.toml");
        let (status, out, err) = scratch.ran(&[
            "run",
            "w/manifest.toml",
            "--record",
            &record,
            "--arg",
            "tests",
            "told",
            told,
        ]);
        assert_eq!((status, out.as_str()), (0, result), "{err}");
        assert!(err.contains(&format!("the run ended at {ending}")), "{err}");
        let ran = if told == "failed" { "fix" } else { "review" };
        assert_eq!(recorded(&scratch, &record), ["tests", ran]);
    }

    scripted(&scratch, "w", types, &flow("passed"), "", &scripts);
    let (status, out, err) = scratch.ran(&["check", "w/manifest.toml"]);
    assert_eq!((status, out.as_str()), (4, ""), "{err}");
    assert!(
        err.contains("the node 'review' comes after 'tests' ending at 'passed', which its node type does not declare"),
        "{err}"
    );
}

/// A workflow whose person `ask` is given `failed` and `q`, and stops, skips or goes on to `go`,
/// with `default` on its instance: it ends on `stop` with `failed` and on `skip` with `q`.
fn asking_workflow(scratch: &Scratch, default: &str) {
    scripted(
        scratch,
        "ask",
        "[types.ask]\nrequired = { failed = \"note\", q = \"note\" }\nroutes = true\n\n[types.go]\nrequired = { x = \"note\" }\noutput = \"note\"\n",
        &format!(
            "name = \"ask\"\nendings = {{ stopped = {{ from = \"ask\", branch = \"stop\", input = \"failed\" }}, skipped = {{ from = \"ask\", branch = \"skip\", input = \"q\", label = \"L\" }}, went = \"go\" }}\n\n[instances.ask]\nnode_type = \"ask\"\nbranches = {{ stop = [], skip = [], on = [\"go\"] }}\n{default}\n\n[instances.go]\nnode_type = \"go\"\nbindings = {{ x = {{ from = \"ask\", input = \"q\" }} }}\n"
        ),
        "persons = [\"ask\"]",
        &[("go", SAYS)],
    );
}

#[test]
fn a_workflow_ends_on_a_branch_a_person_takes() {
    let scratch = Scratch::new("a_workflow_ends_on_a_branch_a_person_takes");
    let started = |record: &str, more: &[&str], input: &str| {
        let mut args = vec!["run", "ask/manifest.toml", "--record", record];
        args.extend(["--arg", "ask", "failed", "what failed"]);
        args.extend(["--arg", "ask", "q", "which way"]);
        args.extend_from_slice(more);
        scratch.fed(&args, input)
    };

    // Printed: each ending with its branch, its input and its label.
    asking_workflow(&scratch, "");
    let (status, out, err) = scratch.ran(&["check", "ask/manifest.toml", "--structure"]);
    assert_eq!(status, 0, "{err}");
    let printed: serde_json::Value = serde_json::from_str(&out).expect("the structure is JSON");
    assert_eq!(
        printed["endings"][1],
        serde_json::json!({ "name": "skipped", "instance": "ask", "ending": null, "branch": "skip", "input": "q", "label": "L" })
    );

    // Awaited, the step is shown with the names an answer may give; answered with a branch's, the
    // run ends there with the input named, and a resume ends there again.
    let (status, out, err) = started("run.toml", &[], "");
    assert_eq!(status, 3, "{err}");
    assert!(out.contains("routes to: go stop skip\n"), "{out}");
    let answer = |route: &str| {
        let mut args = vec!["answer", "ask/manifest.toml", "--record", "run.toml"];
        args.extend(["--instance", "ask", "--route", route]);
        scratch.ran(&args)
    };
    for (route, why) in [
        (
            "",
            "ask named no instance, and more than one of its branches names none; name the branch it takes: stop, naming no instance; skip, naming no instance; on = go",
        ),
        ("halt", "ask named halt, which no edge out of it enters"),
    ] {
        let (status, out, err) = answer(route);
        assert_eq!((status, out.as_str()), (4, ""), "{err}");
        assert!(err.contains(why), "{err}");
    }
    let (status, out, err) = answer("skip");
    assert_eq!((status, out.as_str()), (0, "which way"), "{err}");
    assert!(err.contains("agconflo: the run ended at skipped"), "{err}");
    let record = std::fs::read_to_string(scratch.path("run.toml")).expect("the record");
    assert_eq!(top(&record, "ending"), "skipped");
    let (status, out, err) = scratch.ran(&["resume", "ask/manifest.toml", "--record", "run.toml"]);
    assert_eq!((status, out.as_str()), (0, "which way"), "{err}");

    // Asked on standard input: nothing named is refused and asked again, then `stop` ends the run.
    let (status, out, err) = started("fed.toml", &["--answers-from-stdin"], ".\nstop\n.\n");
    assert_eq!((status, out.as_str()), (0, "what failed"), "{err}");
    assert_eq!(
        err.matches("the run asks a person for ask").count(),
        2,
        "{err}"
    );
    assert!(err.contains("; answer again\n"), "{err}");
    assert!(err.contains("agconflo: the run ended at stopped"), "{err}");

    // Where nobody answers, the default is taken: `skip` and `stop` told apart, and `on` as ever.
    for (default, result, ending) in [
        ("skip", "which way", "skipped"),
        ("stop", "what failed", "stopped"),
        ("on", "note: which way", "went"),
    ] {
        asking_workflow(&scratch, &format!("default = \"{default}\""));
        let (status, out, err) = started(&format!("{default}.toml"), &[], "");
        assert_eq!((status, out.as_str()), (0, result), "{err}");
        assert!(
            err.contains(&format!(
                "agconflo: ask was answered with its default, {default}, as"
            )),
            "{err}"
        );
        assert!(err.contains(&format!("the run ended at {ending}")), "{err}");
    }
}

#[test]
fn a_branch_ends_a_workflow_invoked_for_each_item() {
    // `judge` is invoked for each word, ending on its router's branch `stop` with the word where
    // it is "stop"; the list stops there, and the run ends at the ending passing it on.
    let scratch = Scratch::new("a_branch_ends_a_workflow_invoked_for_each_item");
    scripted(
        &scratch,
        "judge",
        "[types.gate]\nrequired = { word = \"note\" }\nroutes = true\n\n[types.fine]\nrequired = { x = \"note\" }\noutput = \"note\"\n",
        "name = \"judge\"\nendings = { fine = \"fine\", stopped = { from = \"gate\", branch = \"stop\", input = \"word\" } }\n\n[instances.gate]\nnode_type = \"gate\"\nbranches = { stop = [], on = [\"fine\"] }\n\n[instances.fine]\nnode_type = \"fine\"\nbindings = { x = { from = \"gate\", input = \"word\" } }\n",
        "",
        &[
            (
                "gate",
                "local given, host = ...\nhost.route(given.word:render() == \"stop\" and \"stop\" or \"on\")\n",
            ),
            ("fine", SAYS),
        ],
    );
    scripted(
        &scratch,
        "top",
        "[types.split]\nrequired = { text = \"note\" }\noutput = \"note\"\n\n[types.judge]\nrequired = { gate = \"note\" }\noutput = \"note\"\nendings = [\"fine\", \"stopped\"]\n",
        "name = \"top\"\nendings = { all = { from = \"judge\", ending = \"fine\" }, halted = { from = \"judge\", ending = \"stopped\" } }\n\n[instances.split]\nnode_type = \"split\"\n\n[instances.judge]\nnode_type = \"judge\"\nbindings = { gate = { from = \"split\", each = true } }\n",
        "[workflows]\njudge = \"../judge/manifest.toml\"",
        &[("split", SPLIT)],
    );
    for (words, result, ending) in [
        ("go on", "note: go note: on", "all"),
        ("go stop on", "stop", "halted"),
    ] {
        let record = format!("{ending}.toml");
        let run = ["run", "top/manifest.toml", "--record", &record];
        let (status, out, err) =
            scratch.ran(&[&run[..], &["--arg", "split", "text", words]].concat());
        assert_eq!((status, out.as_str()), (0, result), "{err}");
        assert!(err.contains(&format!("the run ended at {ending}")), "{err}");
        let (status, out, err) = scratch.ran(&["resume", "top/manifest.toml", "--record", &record]);
        assert_eq!((status, out.as_str()), (0, result), "{err}");
    }
}

/// A script giving back each word of its input `text` as a list.
const SPLIT: &str = "local given, host = ...\nlocal parts = {}\nfor word in given.text:render():gmatch(\"%S+\") do parts[#parts + 1] = host.text(host.output, word) end\nreturn host.compose(host.output, parts, \" \")\n";

#[test]
fn every_item_judged_two_workflows_deep() {
    // `line` sorts the words of one line: each judged `no` or `yes`, all of them, unless one is
    // "stop", which halts it. The top invokes it for each line and goes on past a halted one.
    let scratch = Scratch::new("every_item_judged_two_workflows_deep");
    scripted(
        &scratch,
        "line",
        "[types.split]\nrequired = { text = \"note\" }\noutput = \"note\"\n\n[types.judge]\nrequired = { word = \"note\" }\noutput = \"note\"\nendings = [\"no\", \"yes\", \"halt\"]\n\n[types.tell]\nrequired = { no = \"note\", yes = \"note\" }\noutput = \"note\"\n",
        "name = \"line\"\nendings = { sorted = \"tell\", halted = { from = \"judge\", ending = \"halt\" } }\n\n[instances.split]\nnode_type = \"split\"\n\n[instances.judge]\nnode_type = \"judge\"\nbindings = { word = { from = \"split\", each = true, goes_on = [\"yes\"] } }\n\n[instances.tell]\nnode_type = \"tell\"\nbindings = { no = { from = \"judge\", ending = \"no\" }, yes = { from = \"judge\", ending = \"yes\" } }\n",
        "",
        &[
            ("split", SPLIT),
            (
                "judge",
                "local given, host = ...\nlocal word = given.word:render()\nlocal at = word == \"stop\" and \"halt\" or (word:find(\"!\") and \"yes\" or \"no\")\nreturn host.text(host.output, word), at\n",
            ),
            (
                "tell",
                "local given, host = ...\nreturn host.text(host.output, \"no[\" .. given.no:render() .. \"] yes[\" .. given.yes:render() .. \"]\")\n",
            ),
        ],
    );
    let flow = |goes_on: &str| {
        format!(
            "name = \"top\"\nendings = {{ told = \"tell\" }}\n\n[instances.lines]\nnode_type = \"lines\"\n\n[instances.line]\nnode_type = \"line\"\nbindings = {{ split = {{ from = \"lines\", each = true, goes_on = [\"{goes_on}\"] }} }}\n\n[instances.tell]\nnode_type = \"tell\"\nbindings = {{ no = {{ from = \"line\", ending = \"sorted\" }}, yes = {{ from = \"line\", ending = \"halted\" }} }}\n"
        )
    };
    let top = |goes_on: &str| {
        scripted(
            &scratch,
            "top",
            "[types.lines]\nrequired = { text = \"note\" }\noutput = \"note\"\n\n[types.line]\nrequired = { split = \"note\" }\noutput = \"note\"\nendings = [\"sorted\", \"halted\"]\n\n[types.tell]\nrequired = { no = \"note\", yes = \"note\" }\noutput = \"note\"\n",
            &flow(goes_on),
            "[workflows]\nline = \"../line/manifest.toml\"",
            &[
                (
                    "lines",
                    "local given, host = ...\nlocal parts = {}\nfor line in given.text:render():gmatch(\"[^/]+\") do parts[#parts + 1] = host.text(host.output, line) end\nreturn host.compose(host.output, parts, \" / \")\n",
                ),
                (
                    "tell",
                    "local given, host = ...\nreturn host.text(host.output, \"sorted \" .. given.no:render() .. \"; halted at \" .. given.yes:render())\n",
                ),
            ],
        );
    };

    // Printed: what each list goes on at. A misspelt ending is refused, saying so.
    top("halted");
    let (status, out, err) = scratch.ran(&["check", "top/manifest.toml", "--structure"]);
    assert_eq!(status, 0, "{err}");
    let printed: serde_json::Value = serde_json::from_str(&out).expect("the structure is JSON");
    let line = &printed["instances"][1];
    assert_eq!(
        line["bindings"][0]["goes_on"],
        serde_json::json!(["halted"])
    );
    assert_eq!(
        line["invokes"]["instances"][1]["bindings"][0]["goes_on"],
        serde_json::json!(["yes"])
    );
    top("halt");
    let (status, _, err) = scratch.ran(&["check", "top/manifest.toml"]);
    assert_eq!(status, 4, "{err}");
    assert!(
        err.contains("'split' of the node 'line' names the ending 'halt' its list goes on at, which its node type does not declare"),
        "{err}"
    );

    // Three lines, the second halted at its second word: every line gone through, each sorted by
    // its own words, and the halted one apart. Then one where every word is a no.
    top("halted");
    for (record, text, result) in [
        (
            "mixed.toml",
            "a b! c/d! stop e!/f!",
            "sorted no[a c] yes[b!] / no[] yes[f!]; halted at stop",
        ),
        ("none.toml", "a b", "sorted no[a b] yes[]; halted at "),
    ] {
        let run = ["run", "top/manifest.toml", "--record", record];
        let (status, out, err) =
            scratch.ran(&[&run[..], &["--arg", "lines", "text", text]].concat());
        assert_eq!((status, out.as_str()), (0, result), "{err}");
        assert!(err.contains("the run ended at told"), "{err}");
        let (status, out, err) = scratch.ran(&["resume", "top/manifest.toml", "--record", record]);
        assert_eq!((status, out.as_str()), (0, result), "{err}");
    }
}

#[test]
fn a_list_taken_short_is_told() {
    // `line` files the first two words of a line, asking a person where one is "ask"; the top
    // invokes it for the first two lines. What each list left is told once the run stops, however
    // often it does.
    let scratch = Scratch::new("a_list_taken_short_is_told");
    let inner = |most: &str| {
        scripted(
            &scratch,
            "line",
            "[types.split]\nrequired = { text = \"note\" }\noutput = \"note\"\n\n[types.file]\nrequired = { word = \"note\" }\noutput = \"note\"\n\n[types.review]\nrequired = { filed = \"note\" }\noutput = \"note\"\n",
            &format!(
                "name = \"line\"\noutput = \"review\"\n\n[instances.split]\nnode_type = \"split\"\n\n[instances.file]\nnode_type = \"file\"\nbindings = {{ word = {{ from = \"split\", each = true{most} }} }}\n\n[instances.review]\nnode_type = \"review\"\nbindings = {{ filed = \"file\" }}\n"
            ),
            "persons = [\"review\"]",
            &[
                ("split", SPLIT),
                (
                    "file",
                    "local given, host = ...\nreturn host.text(host.output, \"filed \" .. given.word:render())\n",
                ),
            ],
        );
    };
    inner(", most = 2");
    scripted(
        &scratch,
        "top",
        "[types.lines]\nrequired = { text = \"note\" }\noutput = \"note\"\n\n[types.line]\nrequired = { split = \"note\" }\noutput = \"note\"\n",
        "name = \"top\"\noutput = \"line\"\n\n[instances.lines]\nnode_type = \"lines\"\n\n[instances.line]\nnode_type = \"line\"\nbindings = { split = { from = \"lines\", each = true, most = 2 } }\n",
        "[workflows]\nline = \"../line/manifest.toml\"",
        &[(
            "lines",
            "local given, host = ...\nlocal parts = {}\nfor line in given.text:render():gmatch(\"[^/]+\") do parts[#parts + 1] = host.text(host.output, line) end\nreturn host.compose(host.output, parts, \" / \")\n",
        )],
    );

    // Printed with the structure, in both workflows.
    let (status, out, err) = scratch.ran(&["check", "top/manifest.toml", "--structure"]);
    assert_eq!(status, 0, "{err}");
    let printed: serde_json::Value = serde_json::from_str(&out).expect("the structure is JSON");
    let line = &printed["instances"][1];
    assert_eq!(line["bindings"][0]["most"], 2);
    assert_eq!(line["invokes"]["instances"][1]["bindings"][0]["most"], 2);

    // Stopped at the first line's review: that line's list is told by its path. Answered, the run
    // stops at the second's, whose list is as long as its most and has nothing told; answered
    // again it ends, the lines left told too, each once, and so on a resume.
    let told = |of: &str, taken: usize, parts: usize| {
        format!(
            "agconflo: {of} took the first {taken} of the {parts} parts of its list, the most it takes; the rest were left\n"
        )
    };
    let count = |err: &str| err.matches("of its list, the most it takes").count();
    let first = told("line/file", 2, 3);
    let lines = told("line", 2, 4);
    let mut run = vec!["run", "top/manifest.toml", "--record", "run.toml"];
    run.extend(["--arg", "lines", "text", "a b c/d e/f/g h i"]);
    let (status, _, err) = scratch.ran(&run);
    assert_eq!(status, 3, "{err}");
    assert!(err.contains(&first), "{err}");
    assert_eq!(count(&err), 1, "{err}");
    let answer = |text: &str| {
        let mut args = vec!["answer", "top/manifest.toml", "--record", "run.toml"];
        args.extend(["--instance", "line/review", "--text", text]);
        scratch.ran(&args)
    };
    let (status, _, err) = answer("one");
    assert_eq!(status, 3, "{err}");
    assert_eq!((err.contains(&first), count(&err)), (true, 1), "{err}");
    let (status, out, err) = answer("two");
    assert_eq!((status, out.as_str()), (0, "one / two"), "{err}");
    assert!(err.contains(&first) && err.contains(&lines), "{err}");
    assert_eq!(count(&err), 2, "{err}");
    let (status, out, again) =
        scratch.ran(&["resume", "top/manifest.toml", "--record", "run.toml"]);
    assert_eq!((status, out.as_str()), (0, "one / two"), "{again}");
    assert_eq!(count(&again), 2, "{again}");

    // The control: with no most in the invoked workflow its list is taken whole, and nothing of
    // it is told.
    inner("");
    run[3] = "whole.toml";
    let (status, out, err) = scratch.ran(&run);
    assert_eq!(status, 3, "{err}");
    assert!(out.contains("filed a filed b filed c"), "{out}");
    assert_eq!(count(&err), 0, "{err}");
}

#[test]
fn every_kind_of_ending_in_one_workflow() {
    // `change` judges three rules at most, going past broken ones and ending at an unreadable one,
    // reviews after them, and asks a person to stop with the broken ones or go on to `mend`; `all`
    // invokes it for each change, going past a stopped one.
    let scratch = Scratch::new("every_kind_of_ending_in_one_workflow");
    let change = |default: &str| {
        scripted(
            &scratch,
            "change",
            "[types.rules]\nrequired = { text = \"note\" }\noutput = \"note\"\n\n[types.judge]\nrequired = { rule = \"note\" }\noutput = \"note\"\nendings = [\"kept_to\", \"broken\", \"unreadable\"]\n\n[types.review]\noutput = \"note\"\n\n[types.ask]\nrequired = { broken = \"note\", review = \"note\" }\nroutes = true\n\n[types.mend]\nrequired = { broken = \"note\", review = \"note\" }\noutput = \"note\"\n",
            &format!(
                "name = \"change\"\n\n[endings]\nmended = \"mend\"\nstopped = {{ from = \"ask\", branch = \"stop\", input = \"broken\" }}\nunreadable = {{ from = \"judge\", ending = \"unreadable\" }}\n\n[instances.rules]\nnode_type = \"rules\"\n\n[instances.judge]\nnode_type = \"judge\"\nbindings = {{ rule = {{ from = \"rules\", each = true, most = 3, goes_on = [\"broken\"] }} }}\n\n[instances.review]\nnode_type = \"review\"\nafter = [{{ from = \"judge\", ending = \"kept_to\" }}]\n\n[instances.ask]\nnode_type = \"ask\"\nbindings = {{ broken = {{ from = \"judge\", ending = \"broken\" }}, review = \"review\" }}\nbranches = {{ stop = [], go_on = [\"mend\"] }}\n{default}\n\n[instances.mend]\nnode_type = \"mend\"\nbindings = {{ broken = {{ from = \"ask\", input = \"broken\" }}, review = {{ from = \"ask\", input = \"review\" }} }}\n"
            ),
            "persons = [\"ask\"]",
            &[
                ("rules", SPLIT),
                (
                    "judge",
                    "local given, host = ...\nlocal rule = given.rule:render()\nlocal at = rule:find(\"?\", 1, true) and \"unreadable\" or (rule:find(\"!\", 1, true) and \"broken\" or \"kept_to\")\nreturn host.text(host.output, rule), at\n",
                ),
                (
                    "review",
                    "local given, host = ...\nreturn host.text(host.output, \"reviewed\")\n",
                ),
                (
                    "mend",
                    "local given, host = ...\nreturn host.text(host.output, given.review:render() .. \", mended \" .. given.broken:render())\n",
                ),
            ],
        );
    };
    let started = |record: &str, rules: &str| {
        let run = ["run", "change/manifest.toml", "--record", record];
        scratch.ran(&[&run[..], &["--arg", "rules", "text", rules]].concat())
    };
    let left = |taken: usize, of: usize| {
        format!("judge took the first {taken} of the {of} parts of its list, the most it takes")
    };

    // Asked, and answered each way; where a rule could not be read nothing after it is judged,
    // nothing reviewed and nobody asked.
    change("");
    for (record, route, result, ending) in [
        ("stop.toml", "stop", "b! c!", "stopped"),
        ("mend.toml", "mend", "reviewed, mended b! c!", "mended"),
        ("go_on.toml", "go_on", "reviewed, mended b! c!", "mended"),
    ] {
        let (status, out, err) = started(record, "a b! c! d! e");
        assert_eq!(status, 3, "{err}");
        assert!(
            out.contains("routes to: mend stop\ninput broken (note):\nb! c!\n"),
            "{out}"
        );
        assert!(err.contains(&left(3, 5)), "{err}");
        let mut answer = vec!["answer", "change/manifest.toml", "--record", record];
        answer.extend(["--instance", "ask", "--route", route]);
        let (status, out, err) = scratch.ran(&answer);
        assert_eq!((status, out.as_str()), (0, result), "{err}");
        assert!(err.contains(&format!("the run ended at {ending}")), "{err}");
        assert!(err.contains(&left(3, 5)), "{err}");
        let (status, out, err) =
            scratch.ran(&["resume", "change/manifest.toml", "--record", record]);
        assert_eq!((status, out.as_str()), (0, result), "{err}");
    }
    let (status, out, err) = started("unread.toml", "a b? c!");
    assert_eq!((status, out.as_str()), (0, "b?"), "{err}");
    assert!(err.contains("the run ended at unreadable"), "{err}");
    assert_eq!(
        recorded(&scratch, "unread.toml"),
        ["rules", "judge", "judge"]
    );

    // For each of four changes, nobody answering: a stopped change is gone past and an unreadable
    // one is not.
    change("default = \"stop\"");
    scripted(
        &scratch,
        "all",
        "[types.changes]\nrequired = { text = \"note\" }\noutput = \"note\"\n\n[types.change]\nrequired = { rules = \"note\" }\noutput = \"note\"\nendings = [\"mended\", \"stopped\", \"unreadable\"]\n\n[types.report]\nrequired = { stopped = \"note\" }\noutput = \"note\"\n",
        "name = \"all\"\n\n[endings]\nreported = \"report\"\nunreadable = { from = \"change\", ending = \"unreadable\" }\n\n[instances.changes]\nnode_type = \"changes\"\n\n[instances.change]\nnode_type = \"change\"\nbindings = { rules = { from = \"changes\", each = true, goes_on = [\"stopped\"] } }\n\n[instances.report]\nnode_type = \"report\"\nbindings = { stopped = { from = \"change\", ending = \"stopped\" } }\n",
        "[workflows]\nchange = \"../change/manifest.toml\"",
        &[
            (
                "changes",
                "local given, host = ...\nlocal parts = {}\nfor change in given.text:render():gmatch(\"[^/]+\") do parts[#parts + 1] = host.text(host.output, change) end\nreturn host.compose(host.output, parts, \" / \")\n",
            ),
            (
                "report",
                "local given, host = ...\nreturn host.text(host.output, \"stopped at \" .. given.stopped:render())\n",
            ),
        ],
    );
    for (record, changes, result, ending) in [
        (
            "all.toml",
            "a!/b/c d! e f!",
            "stopped at a! /  / d!",
            "reported",
        ),
        ("one.toml", "a!/b?/c", "b?", "unreadable"),
    ] {
        let run = ["run", "all/manifest.toml", "--record", record];
        let (status, out, err) =
            scratch.ran(&[&run[..], &["--arg", "changes", "text", changes]].concat());
        assert_eq!((status, out.as_str()), (0, result), "{err}");
        assert!(err.contains(&format!("the run ended at {ending}")), "{err}");
        assert!(
            err.contains("change/ask was answered with its default, stop"),
            "{err}"
        );
        assert_eq!(
            err.contains(&format!("change/{}", left(3, 4))),
            record == "all.toml",
            "{err}"
        );
        let (status, out, err) = scratch.ran(&["resume", "all/manifest.toml", "--record", record]);
        assert_eq!((status, out.as_str()), (0, result), "{err}");
    }
}

/// Scripts, by file, for the workflows of tools whose command decides how their step comes out:
/// `say` makes the command's argument from the brief, `tell` tells what it read.
const RESULT_SCRIPTS: [(&str, &str); 2] = [
    (
        "say.lua",
        "local given, host = ...\nreturn host.text(host.output, given.brief:render())\n",
    ),
    (
        "tell.lua",
        "local given, host = ...\nreturn host.text(host.output, 'told ' .. given.what:render())\n",
    ),
];

#[test]
fn tool_results_end_to_end() {
    needs_docker();
    let scratch = Scratch::new("tool_results_end_to_end");
    for (file, text) in RESULT_SCRIPTS {
        scratch.write(file, text);
    }
    scratch.write(
        "grants.toml",
        format!("image = \"{IMAGE}\"\nactions = [\"run\"]\n\n[limits]\nseconds = 3\n"),
    );
    let types = |endings: &str| {
        format!(
            "[types.say]\nrequired = {{ brief = \"note\" }}\noutput = \"note\"\n\n[types.gate]\nrequired = {{ what = \"note\" }}\noutput = \"note\"\n{endings}\n[types.tell]\nrequired = {{ what = \"note\" }}\noutput = \"note\"\n"
        )
    };
    let manifest = |entry: &str| {
        format!(
            "workflow = \"flow.toml\"\ntypes = [\"types.toml\"]\n\n[scripts]\nsay = \"say.lua\"\ntell = \"tell.lua\"\n\n[tools]\ngate = {{ action = \"run\", command = 'echo \"asked $1\"; sh -c \"$1\"', arguments = [\"what\"]{entry} }}\n"
        )
    };
    let ran = |record: &str, brief: &str| {
        scratch.ran(&[
            "run",
            "manifest.toml",
            "--grants",
            "grants.toml",
            "--record",
            record,
            "--arg",
            "first",
            "brief",
            brief,
        ])
    };

    // One way where the command passes and another where it fails.
    scratch.write("types.toml", types("endings = [\"passed\", \"failed\"]\n"));
    scratch.write("manifest.toml", manifest(""));
    scratch.write(
        "flow.toml",
        "name = \"gated\"\nendings = { good = \"told\", bad = { from = \"gate\", ending = \"failed\" } }\n\n[instances.first]\nnode_type = \"say\"\n\n[instances.gate]\nnode_type = \"gate\"\nbindings = { what = \"first\" }\n\n[instances.told]\nnode_type = \"tell\"\nbindings = { what = { from = \"gate\", ending = \"passed\" } }\n",
    );
    let printed = |of_the_gate: &str| {
        let (status, out, err) = scratch.ran(&[
            "check",
            "manifest.toml",
            "--grants",
            "grants.toml",
            "--structure",
        ]);
        assert_eq!(status, 0, "{err}");
        let printed: serde_json::Value = serde_json::from_str(&out).expect("JSON");
        assert_eq!(printed["instances"][1]["name"], "gate");
        printed["instances"][1]
            .pointer(of_the_gate)
            .cloned()
            .expect("what is asked of the gate")
    };
    assert_eq!(printed("/endings"), serde_json::json!(["passed", "failed"]));
    assert_eq!(printed("/tool/must_succeed"), false);
    for (record, brief, ending, result) in [
        (
            "zero.toml",
            "true",
            "good",
            "told exit status 0\nasked true\n",
        ),
        (
            "three.toml",
            "exit 3",
            "bad",
            "exit status 3\nasked exit 3\n",
        ),
        (
            "own.toml",
            "exit 137",
            "bad",
            "exit status 137\nasked exit 137\n",
        ),
    ] {
        let (status, out, err) = ran(record, brief);
        assert_eq!((status, out.as_str()), (0, result), "{err}");
        assert!(err.contains(&format!("the run ended at {ending}")), "{err}");
    }
    let (status, out, err) = ran("late.toml", "sleep 30");
    assert_eq!((status, out.as_str()), (5, ""), "{err}");
    assert!(
        err.contains("the node gate failed: the command of the tool gate gave no answer: it was stopped before it came to its end, as the grants' limit of 3 seconds stops a longer one; it printed:\nasked sleep 30"),
        "{err}"
    );

    // One that has to succeed, giving back what it printed alone.
    scratch.write("types.toml", types(""));
    scratch.write("manifest.toml", manifest(", must_succeed = true"));
    scratch.write(
        "flow.toml",
        "name = \"must\"\noutput = \"told\"\n\n[instances.first]\nnode_type = \"say\"\n\n[instances.gate]\nnode_type = \"gate\"\nbindings = { what = \"first\" }\n\n[instances.told]\nnode_type = \"tell\"\nbindings = { what = \"gate\" }\n",
    );
    assert_eq!(printed("/tool/must_succeed"), true);
    let (status, out, err) = ran("ok.toml", "true");
    assert_eq!((status, out.as_str()), (0, "told asked true\n"), "{err}");
    let (status, out, err) = ran("not.toml", "echo no such remote >&2; exit 128");
    assert_eq!((status, out.as_str()), (5, ""), "{err}");
    assert!(
        err.contains("the node gate failed: the command of the tool gate has to succeed and exited with status 128; it printed:\nasked echo no such remote >&2; exit 128\nno such remote"),
        "{err}"
    );

    // What no run could do is refused by check and by a run, which leaves no record.
    scratch.write("types.toml", types("endings = [\"passed\", \"failed\"]\n"));
    for (status, out, err) in [
        scratch.ran(&["check", "manifest.toml", "--grants", "grants.toml"]),
        ran("refused.toml", "true"),
    ] {
        assert_eq!((status, out.as_str()), (4, ""), "{err}");
        assert!(
            err.contains("the tool gate has to succeed, and its node type declares endings"),
            "{err}"
        );
    }
    assert!(!scratch.path("refused.toml").exists());
}

#[test]
fn printed_list_end_to_end() {
    needs_docker();
    let scratch = Scratch::new("printed_list_end_to_end");
    for (file, text) in RESULT_SCRIPTS {
        scratch.write(file, text);
    }
    scratch.write(
        "grants.toml",
        format!("image = \"{IMAGE}\"\nactions = [\"run\"]\n\n[limits]\noutput = 200\n"),
    );
    scratch.write(
        "types.toml",
        "[types.say]\nrequired = { brief = \"note\" }\noutput = \"note\"\n\n[types.search]\nrequired = { what = \"note\" }\noutput = \"note\"\n\n[types.tell]\nrequired = { what = \"note\" }\noutput = \"note\"\n",
    );
    scratch.write(
        "flow.toml",
        "name = \"listed\"\noutput = \"told\"\n\n[instances.first]\nnode_type = \"say\"\n\n[instances.search]\nnode_type = \"search\"\nbindings = { what = \"first\" }\n\n[instances.told]\nnode_type = \"tell\"\nbindings = { what = { from = \"search\", each = true } }\n",
    );
    let manifest = |list: &str| {
        scratch.write(
            "manifest.toml",
            format!(
                "workflow = \"flow.toml\"\ntypes = [\"types.toml\"]\n\n[scripts]\nsay = \"say.lua\"\ntell = \"tell.lua\"\n\n[tools]\nsearch = {{ action = \"run\", command = 'sh -c \"$1\"', arguments = [\"what\"]{list} }}\n"
            ),
        );
    };
    let ran = |record: &str, brief: &str| {
        scratch.ran(&[
            "run",
            "manifest.toml",
            "--grants",
            "grants.toml",
            "--record",
            record,
            "--arg",
            "first",
            "brief",
            brief,
        ])
    };
    let check = [
        "check",
        "manifest.toml",
        "--grants",
        "grants.toml",
        "--structure",
    ];

    manifest(", list = \"\\n\"");
    let (status, out, err) = scratch.ran(&check);
    assert_eq!(status, 0, "{err}");
    let printed: serde_json::Value = serde_json::from_str(&out).expect("JSON");
    assert_eq!(
        printed["instances"][1]["tool"],
        serde_json::json!({ "secrets": [], "network": false, "must_succeed": true, "list": "\n" })
    );

    for (record, command, result) in [
        (
            "many.toml",
            "echo a; echo 'warning: old' >&2; echo 'b  c'; echo; echo d",
            "told a\ntold b  c\ntold d",
        ),
        ("one.toml", "printf a", "told a"),
        ("none.toml", "echo", ""),
        ("nothing-found.toml", "echo x | grep y || test $? = 1", ""),
    ] {
        let (status, out, err) = ran(record, command);
        assert_eq!((status, out.as_str()), (0, result), "{command}: {err}");
    }
    for (record, command, said) in [
        (
            "failed.toml",
            "echo a; echo 'no such folder' >&2; exit 2",
            "the node search failed: the command of the tool search has to succeed and exited with status 2; it printed:\na\nno such folder",
        ),
        (
            "cut.toml",
            "seq 1 100",
            "the node search failed: the list the tool search printed may lack items: it was cut at the 200 bytes the grants let a step give back",
        ),
    ] {
        let (status, out, err) = ran(record, command);
        assert_eq!((status, out.as_str()), (5, ""), "{err}");
        assert!(err.contains(said), "{err}");
    }

    // What a tool prints is no list unless its entry says so.
    manifest("");
    for (status, out, err) in [scratch.ran(&check), ran("refused.toml", "echo a")] {
        assert_eq!((status, out.as_str()), (4, ""), "{err}");
        assert!(
            err.contains("the instance told takes for what, part by part, what the tool search gives back, which is no list"),
            "{err}"
        );
    }
}

#[test]
fn script_calls_end_to_end() {
    needs_docker();
    let scratch = Scratch::new("script_calls_end_to_end");
    scratch.write("w/a.txt", "todo one\n");
    scratch.write("w/b.txt", "done\n");
    scratch.write("w/c d.txt", "todo two\n");
    scratch.write("key.pem", "a dummy, no key");
    scratch.write(
        "grants.toml",
        format!(
            "image = \"{IMAGE}\"\nactions = [\"run\"]\n\n[folders.w]\npath = \"w\"\nwritable = true\n\n[secrets]\nkey = \"key.pem\"\n"
        ),
    );
    scratch.write(
        "types.toml",
        "[types.mend]\nrequired = { word = \"note\" }\noutput = \"note\"\n\n[types.search]\nrequired = { word = \"note\" }\noutput = \"file\"\n\n[types.gate]\nrequired = { file = \"file\" }\noutput = \"note\"\nendings = [\"passed\", \"failed\"]\n\n[types.sign]\nrequired = { text = \"note\" }\noutput = \"note\"\n",
    );
    let flow = |uses: &str| {
        format!(
            "name = \"mending\"\noutput = \"mended\"\n\n[instances.mended]\nnode_type = \"mend\"\nuses = [{uses}]\n"
        )
    };
    let all = "\"search\", \"gate\", \"sign\"";
    scratch.write("flow.toml", flow(all));
    scratch.write(
        "mend.lua",
        "local given, host = ...\nlocal said = {}\nfor _, file in ipairs(host.call('search', given):parts()) do\n  local _, how = host.call('gate', { file = file })\n  said[#said + 1] = file:render() .. ' ' .. how\nend\nreturn host.call('sign', { text = table.concat(said, ', ') })\n",
    );
    let manifest = |persons: &str, sign: &str| {
        format!(
            "workflow = \"flow.toml\"\ntypes = [\"types.toml\"]\npersons = [{persons}]\n\n[scripts]\nmend = \"mend.lua\"\n\n[tools]\nsearch = {{ action = \"run\", command = 'cd w && grep -l -e \"$1\" -- *', arguments = [\"word\"], list = \"\\n\" }}\ngate = {{ action = \"run\", command = 'cd w && echo ran >>ran && grep -q one -- \"$1\"', arguments = [\"file\"] }}\n{sign}"
        )
    };
    let sign = "sign = { action = \"run\", command = 'echo \"$1 by $(wc -c </run/secrets/key)\"', arguments = [\"text\"], must_succeed = true, container = \"signing\", secrets = [\"key\"] }\n";
    scratch.write("manifest.toml", manifest("", sign));
    let check = [
        "check",
        "manifest.toml",
        "--grants",
        "grants.toml",
        "--structure",
    ];
    let (status, out, err) = scratch.ran(&check);
    assert_eq!(status, 0, "{err}");
    let printed: serde_json::Value = serde_json::from_str(&out).expect("JSON");
    assert_eq!(
        (
            &printed["instances"][0]["uses"],
            &printed["instances"][0]["calls"]
        ),
        (
            &serde_json::json!(["search", "gate", "sign"]),
            &serde_json::json!([])
        )
    );

    let run = |record: &str, word: &str| {
        scratch.ran(&[
            "run",
            "manifest.toml",
            "--grants",
            "grants.toml",
            "--record",
            record,
            "--arg",
            "mended",
            "word",
            word,
        ])
    };
    let result = "a.txt passed, c d.txt failed by 15\n";
    let (status, out, err) = run("run.toml", "todo");
    assert_eq!((status, out.as_str()), (0, result), "{err}");
    let record = std::fs::read_to_string(scratch.path("run.toml")).expect("the record");
    assert_eq!(record.matches("script_call = ").count(), 4);
    assert!(!record.contains("a dummy"), "{record}");
    let ran = || std::fs::read_to_string(scratch.path("w/ran")).expect("the gate's own mark");
    assert_eq!(ran(), "ran\nran\n");
    // Resumed, it comes to the same and no command is run again.
    let resume = [
        "resume",
        "manifest.toml",
        "--grants",
        "grants.toml",
        "--record",
        "run.toml",
    ];
    let (status, out, err) = scratch.ran(&resume);
    assert_eq!((status, out.as_str()), (0, result), "{err}");
    assert_eq!(ran(), "ran\nran\n");

    // Nothing found fails its search, and the step with it.
    let (status, out, err) = run("none.toml", "nowhere");
    assert_eq!((status, out.as_str()), (5, ""), "{err}");
    assert!(
        err.contains("the node mended failed: the command of the tool search has to succeed and exited with status 1, having printed nothing"),
        "{err}"
    );

    // What the script calls and its instance does not name; a name nothing declares; a person's.
    scratch.write("flow.toml", flow("\"search\", \"gate\""));
    let (status, out, err) = run("unnamed.toml", "todo");
    assert_eq!((status, out.as_str()), (5, ""), "{err}");
    assert!(
        err.contains("host.call('sign'): the step may call what its instance names under uses, which is search, gate"),
        "{err}"
    );
    scratch.write("flow.toml", flow("\"serach\", \"gate\", \"sign\""));
    let (status, _, err) = scratch.ran(&check);
    assert_eq!(status, 4, "{err}");
    assert!(
        err.contains(
            "the script of the node 'mended' uses 'serach', which this workflow does not carry"
        ),
        "{err}"
    );
    scratch.write("flow.toml", flow(all));
    scratch.write("manifest.toml", manifest("\"sign\"", ""));
    let (status, _, err) = scratch.ran(&check);
    assert_eq!(status, 4, "{err}");
    assert!(
        err.contains("sign is named as performed by a person, and the script of mended uses it"),
        "{err}"
    );
}

#[test]
fn compositions_cross_an_invocation() {
    // A list made in an invoked workflow, each item a list of its own, taken part by part by the
    // workflow that invoked it; then a sheet made there and read part by name inside.
    let scratch = Scratch::new("compositions_cross_an_invocation");
    scratch.write(
        "types.toml",
        "[types.make]\nrequired = { go = \"note\" }\noutput = \"sheet\"\n\n[types.read]\nrequired = { one = \"sheet\" }\noutput = \"note\"\n\n[types.made]\nrequired = { inner = \"note\" }\noutput = \"sheet\"\n\n[types.told]\nrequired = { inner = \"sheet\" }\noutput = \"note\"\n",
    );
    scratch.write(
        "make.lua",
        "local given, host = ...\nlocal function sheet(name, cost)\n  return host.compose(host.output, { host.text('name', name), host.text('cost', cost) }, ' ')\nend\nreturn host.compose(host.output, { sheet('a', '1'), sheet('b', '2') }, '; ')\n",
    );
    scratch.write(
        "read.lua",
        "local given, host = ...\nlocal function read(one)\n  local found = {}\n  for i, part in ipairs(one:parts()) do\n    found[i] = #part:parts() > 0 and '[' .. read(part) .. ']' or part:type() .. '=' .. part:render()\n  end\n  return table.concat(found, ', ')\nend\nreturn host.text(host.output, read(given.one))\n",
    );
    let manifest = |folder: &str, performed: &str| {
        let types = if folder.is_empty() { "" } else { "../" };
        scratch.write(
            &format!("{folder}manifest.toml"),
            format!(
                "workflow = \"flow.toml\"\ntypes = [\"{types}types.toml\"]\nbudget = 20\n\n{performed}"
            ),
        );
    };
    for (folder, node_type) in [("made", "make"), ("told", "read")] {
        scratch.write(
            &format!("{folder}/flow.toml"),
            format!("name = \"{folder}\"\noutput = \"inner\"\n\n[instances.inner]\nnode_type = \"{node_type}\"\n"),
        );
        manifest(
            &format!("{folder}/"),
            &format!("[scripts]\n{node_type} = \"../{node_type}.lua\"\n"),
        );
    }
    let run = |record: &str, argument: [&str; 3]| {
        let (status, out, err) = scratch.ran(&["check", "manifest.toml"]);
        assert_eq!(status, 0, "{out}{err}");
        let [instance, parameter, text] = argument;
        scratch.ran(&[
            "run",
            "manifest.toml",
            "--record",
            record,
            "--arg",
            instance,
            parameter,
            text,
        ])
    };

    scratch.write(
        "flow.toml",
        "name = \"outer\"\noutput = \"each\"\n\n[instances.block]\nnode_type = \"made\"\n\n[instances.each]\nnode_type = \"read\"\nbindings = { one = { from = \"block\", each = true } }\n",
    );
    manifest(
        "",
        "[scripts]\nread = \"read.lua\"\n\n[workflows]\nmade = \"made/manifest.toml\"\n",
    );
    let (status, out, err) = run("list.toml", ["block", "inner", "x"]);
    assert_eq!(
        (status, out.as_str()),
        (0, "name=a, cost=1; name=b, cost=2"),
        "{err}"
    );

    scratch.write(
        "flow.toml",
        "name = \"outer\"\noutput = \"block\"\n\n[instances.make]\nnode_type = \"make\"\n\n[instances.block]\nnode_type = \"told\"\nbindings = { inner = \"make\" }\n",
    );
    manifest(
        "",
        "[scripts]\nmake = \"make.lua\"\n\n[workflows]\ntold = \"told/manifest.toml\"\n",
    );
    let (status, out, err) = run("sheet.toml", ["make", "go", "x"]);
    assert_eq!(
        (status, out.as_str()),
        (0, "[name=a, cost=1], [name=b, cost=2]"),
        "{err}"
    );
}

#[test]
fn fills_end_to_end() {
    let scratch = Scratch::new("fills_end_to_end");
    let saying = |names: &str| {
        format!(
            "local given, host = ...\nlocal said = {{}}\nfor _, name in ipairs({{ {names} }}) do said[#said + 1] = name .. '=' .. given[name]:render() end\nreturn host.text(host.output, '(' .. table.concat(said, ' ') .. ')')\n"
        )
    };
    let edit = "[types.edit]\nrequired = { item = \"note\", approach = \"plan\", hint = \"note\" }\noutput = \"note\"\n";
    // The lowest takes three things from outside, two of them at one step.
    scratch.write(
        "low/types.toml",
        format!("{edit}\n[types.hinted]\nrequired = {{ text = \"note\" }}\noutput = \"note\"\n"),
    );
    scratch.write("low/edit.lua", saying("'item', 'approach', 'hint'"));
    scratch.write("low/hinted.lua", saying("'text'"));
    scratch.write(
        "low/flow.toml",
        "name = \"low\"\noutput = \"edit\"\n\n[instances.edit]\nnode_type = \"edit\"\nbindings = { hint = \"hinted\" }\n\n[instances.hinted]\nnode_type = \"hinted\"\n",
    );
    scratch.write(
        "low/manifest.toml",
        "workflow = \"flow.toml\"\ntypes = [\"types.toml\"]\n\n[scripts]\nedit = \"edit.lua\"\nhinted = \"hinted.lua\"\n",
    );
    // The middle one hands on what its one step is given, by names of its own.
    scratch.write(
        "mid/types.toml",
        "[types.under]\nrequired = { what = \"note\", how = \"plan\", hinted = \"note\" }\noutput = \"note\"\n",
    );
    scratch.write(
        "mid/flow.toml",
        "name = \"mid\"\noutput = \"under\"\n\n[instances.under]\nnode_type = \"under\"\n",
    );
    let under = "{ manifest = \"../low/manifest.toml\", fills = { what = \"edit.item\", how = \"edit.approach\" } }";
    let mid = |under: &str| {
        format!(
            "workflow = \"flow.toml\"\ntypes = [\"types.toml\"]\n\n[workflows]\nunder = {under}\n"
        )
    };
    scratch.write("mid/manifest.toml", mid(under));
    scratch.write(
        "types.toml",
        "[types.given]\nrequired = { text = \"note\" }\noutput = \"note\"\n\n[types.plan]\nrequired = { text = \"note\" }\noutput = \"plan\"\n\n[types.each_item]\nrequired = { item = \"note\", approach = \"plan\", hint = \"note\" }\noutput = \"note\"\n",
    );
    scratch.write("given.lua", saying("'text'"));
    scratch.write(
        "flow.toml",
        "name = \"top\"\noutput = \"each\"\n\n[instances.a]\nnode_type = \"given\"\n\n[instances.b]\nnode_type = \"plan\"\n\n[instances.each]\nnode_type = \"each_item\"\nbindings = { item = \"a\", approach = \"b\", hint = \"a\" }\n",
    );
    scratch.write(
        "manifest.toml",
        "workflow = \"flow.toml\"\ntypes = [\"types.toml\"]\n\n[scripts]\ngiven = \"given.lua\"\nplan = \"given.lua\"\n\n[workflows]\neach_item = { manifest = \"mid/manifest.toml\", fills = { item = \"under.what\", approach = \"under.how\", hint = \"under.hinted\" } }\n",
    );

    let (status, out, err) = scratch.ran(&["check", "manifest.toml", "--structure"]);
    assert_eq!(status, 0, "{err}");
    let printed: serde_json::Value = serde_json::from_str(&out).expect("JSON");
    let each = &printed["instances"][2];
    let fills = |of: &serde_json::Value| -> Vec<String> {
        let every = of["fills"].as_array().expect("what each fills").iter();
        let named = |one: &serde_json::Value, key: &str| one[key].as_str().map(str::to_owned);
        every
            .map(|one| {
                ["parameter", "instance", "its_parameter"]
                    .map(|key| named(one, key).expect("a name"))
                    .join(">")
            })
            .collect()
    };
    assert_eq!(
        fills(each),
        ["item>under>what", "approach>under>how", "hint>under>hinted"]
    );
    assert_eq!(
        fills(&each["invokes"]["instances"][0]),
        ["what>edit>item", "how>edit>approach", "hinted>hinted>text"]
    );

    let result = "(item=(text=x) approach=(text=y) hint=(text=(text=x)))";
    let run = [
        "run",
        "manifest.toml",
        "--record",
        "run.toml",
        "--arg",
        "a",
        "text",
        "x",
        "--arg",
        "b",
        "text",
        "y",
    ];
    let (status, out, err) = scratch.ran(&run);
    assert_eq!((status, out.trim_end()), (0, result), "{err}");
    let resume = ["resume", "manifest.toml", "--record", "run.toml"];
    let (status, out, err) = scratch.ran(&resume);
    assert_eq!((status, out.trim_end()), (0, result), "{err}");

    // Said amiss in the workflow below: named by check with the file and the place, and no run.
    scratch.write(
        "mid/manifest.toml",
        mid(&under.replace("edit.approach", "edit.aproach")),
    );
    std::fs::remove_file(scratch.path("run.toml")).expect("the record");
    for arguments in [&["check", "manifest.toml"][..], &run[..]] {
        let (status, _, err) = scratch.ran(arguments);
        assert_eq!(status, 4, "{err}");
        assert!(
            err.contains("mid/manifest.toml:5:82: under, performed by the workflow ../low/manifest.toml: its parameter how is said to fill edit.aproach, which is no parameter of the workflow"),
            "{err}"
        );
    }
    assert!(!scratch.path("run.toml").exists());
}

#[test]
fn inputs_of_every_kind_of_step_end_to_end() {
    // `search`, a tool, is given a text; `ask`, a person, reads what the tool was given beside what
    // it printed; `each`, a workflow run for each item of `list`, reads that on; and `told` reads of
    // `each` its whole list and the other input, where the items went amiss.
    needs_docker();
    let scratch = Scratch::new("inputs_of_every_kind_of_step_end_to_end");
    scratch.write(
        "grants.toml",
        format!("image = \"{IMAGE}\"\nactions = [\"run\"]\n"),
    );
    // The workflow within gives back at `yes` the item it was given, at `no` what it made of it.
    let judge = "local given, host = ...\nlocal item = given.item:render()\nlocal at = item:match('odd') and 'no' or 'yes'\nreturn host.text(host.output, item .. ' judged'), at\n";
    let own = "[types.given]\nrequired = { it = \"note\" }\noutput = \"note\"\n\n[types.judge]\nrequired = { item = \"note\", about = \"note\" }\noutput = \"note\"\nendings = [\"yes\", \"no\"]\n";
    let given = "local given, host = ...\nreturn host.text(host.output, given.it:render())\n";
    scripted(
        &scratch,
        "each",
        own,
        "name = \"each\"\nendings = { yes = { from = \"judge\", ending = \"yes\", input = \"item\" }, no = { from = \"judge\", ending = \"no\" } }\n\n[instances.item]\nnode_type = \"given\"\n\n[instances.about]\nnode_type = \"given\"\n\n[instances.judge]\nnode_type = \"judge\"\nbindings = { item = \"item\", about = { from = \"about\", input = \"it\" } }\n",
        "",
        &[("given", given), ("judge", judge)],
    );
    let list = "local given, host = ...\nlocal parts = {}\nfor item in given.it:render():gmatch('%S+') do parts[#parts + 1] = host.text(host.output, item) end\nreturn host.compose(host.output, parts, ' ')\n";
    let told = "local given, host = ...\nlocal said = {}\nfor _, name in ipairs({ 'items', 'about', 'amiss' }) do said[#said + 1] = #given[name]:parts() .. ':' .. given[name]:render() end\nreturn host.text(host.output, table.concat(said, '|'))\n";
    let types = |items: &str| {
        format!(
            "[types.search]\nrequired = {{ what = \"note\" }}\noutput = \"note\"\n\n[types.ask]\nrequired = {{ found = \"note\", what = \"note\" }}\noutput = \"note\"\n\n[types.list]\nrequired = {{ it = \"note\" }}\noutput = \"note\"\n\n[types.each]\nrequired = {{ item = \"note\", about = \"note\" }}\noutput = \"note\"\nendings = [\"yes\", \"no\"]\n\n[types.told]\nrequired = {{ items = \"{items}\", about = \"note\", amiss = \"note\" }}\noutput = \"note\"\n"
        )
    };
    let flow = "name = \"top\"\nendings = { told = \"told\", asked = { from = \"told\", input = \"about\" } }\n\n[instances.search]\nnode_type = \"search\"\n\n[instances.ask]\nnode_type = \"ask\"\nbindings = { found = \"search\", what = { from = \"search\", input = \"what\" } }\n\n[instances.list]\nnode_type = \"list\"\nbindings = { it = \"ask\" }\n\n[instances.each]\nnode_type = \"each\"\nbindings = { item = { from = \"list\", each = true, goes_on = [\"no\"] }, about = { from = \"ask\", input = \"what\" } }\n\n[instances.told]\nnode_type = \"told\"\n\n[instances.told.bindings]\nitems = { from = \"each\", input = \"item\", ending = \"no\" }\nabout = { from = \"each\", input = \"about\" }\namiss = { from = \"each\", ending = \"no\" }\n";
    let write = |types: &str, flow: &str| {
        scripted(
            &scratch,
            "top",
            types,
            flow,
            "persons = [\"ask\"]\n\n[tools]\nsearch = { action = \"run\", command = 'printf \"found %s\" \"$1\"', arguments = [\"what\"] }\n\n[workflows]\neach = \"../each/manifest.toml\"\n",
            &[("list", list), ("told", told)],
        );
    };
    let both = flow.replace("told = \"told\", ", "");
    write(&types("note"), &both);

    // Printed: each input a binding or an ending takes, with the ending it is taken at.
    let check = [
        "check",
        "top/manifest.toml",
        "--grants",
        "grants.toml",
        "--structure",
    ];
    let (status, out, err) = scratch.ran(&check);
    assert_eq!(status, 0, "{err}");
    let printed: serde_json::Value = serde_json::from_str(&out).expect("the structure is JSON");
    assert_eq!(
        printed["endings"][0],
        serde_json::json!({ "name": "asked", "instance": "told", "ending": null, "branch": null, "input": "about", "label": null })
    );
    assert_eq!(
        printed["instances"][4]["bindings"][0]["sources"],
        serde_json::json!([{ "instance": "each", "input": "item", "failure": false, "ending": "no" }])
    );

    // Run to the person, who is shown what the tool was given, answered, and resumed.
    let more = ["--grants", "grants.toml", "--record", "run.toml"];
    let started = |flow: &str| {
        write(&types("note"), flow);
        let _ = std::fs::remove_file(scratch.path("run.toml"));
        let _ = std::fs::remove_dir_all(scratch.path("run.toml.invoked"));
        let mut run = vec!["run", "top/manifest.toml"];
        run.extend(more);
        run.extend(["--arg", "search", "what", "a needle"]);
        let (status, out, err) = scratch.ran(&run);
        assert_eq!(status, 3, "{err}");
        assert!(
            out.contains("found a needle") && out.contains("input what (note):\na needle"),
            "{out}"
        );
        let mut answer = vec!["answer", "top/manifest.toml"];
        answer.extend(more);
        answer.extend(["--instance", "ask", "--text", "one odd two"]);
        scratch.ran(&answer)
    };
    for (flow, result) in [
        (both.as_str(), "a needle"),
        (
            &flow.replace(", asked = { from = \"told\", input = \"about\" }", ""),
            "3:one odd two|0:a needle|1:odd judged",
        ),
    ] {
        let (status, out, err) = started(flow);
        assert_eq!((status, out.trim_end()), (0, result), "{err}");
        let mut resume = vec!["resume", "top/manifest.toml"];
        resume.extend(more);
        let (status, out, err) = scratch.ran(&resume);
        assert_eq!((status, out.trim_end()), (0, result), "{err}");
    }

    // The list is of the type its items are of, and is told where read as another.
    write(&types("list"), &both);
    let (status, _, err) = scratch.ran(&check);
    assert_eq!(status, 4, "{err}");
    assert!(
        err.contains("'items' of the node 'told' is declared for 'list', and what is wired to it produces 'note'"),
        "{err}"
    );
}

#[test]
fn argument_part_by_part_end_to_end() {
    let scratch = Scratch::new("argument_part_by_part_end_to_end");
    scratch.write(
        "types.toml",
        "[types.judge]\nrequired = { rule = \"note\", work = \"note\" }\noutput = \"note\"\nendings = [\"kept\", \"broken\"]\n\n[types.tell]\nrequired = { kept = \"note\", broken = \"note\" }\noutput = \"note\"\n",
    );
    scratch.write(
        "judge.lua",
        "local given, host = ...\nlocal rule = given.rule:render()\nreturn host.text(host.output, rule .. '@' .. given.work:render()), rule:find('no') and 'broken' or 'kept'\n",
    );
    scratch.write(
        "tell.lua",
        "local given, host = ...\nreturn host.text(host.output, #given.kept:parts() .. ' kept, broken: ' .. given.broken:render())\n",
    );
    let flow = |rule: &str| {
        format!(
            "name = \"rules\"\noutput = \"tell\"\n\n[instances.judge]\nnode_type = \"judge\"\nbindings = {{ rule = {rule} }}\n\n[instances.tell]\nnode_type = \"tell\"\nbindings = {{ kept = {{ from = \"judge\", ending = \"kept\" }}, broken = {{ from = \"judge\", ending = \"broken\" }} }}\n"
        )
    };
    let each = "{ argument = true, each = true, goes_on = [\"broken\"], label = \"FLOW_RULES\" }";
    scratch.write("flow.toml", flow(each));
    scratch.write(
        "manifest.toml",
        "workflow = \"flow.toml\"\ntypes = [\"types.toml\"]\n\n[scripts]\njudge = \"judge.lua\"\ntell = \"tell.lua\"\n",
    );
    scratch.write("long.txt", "no\nend");

    let (status, out, err) = scratch.ran(&["check", "manifest.toml", "--structure"]);
    assert_eq!(status, 0, "{err}");
    let printed: serde_json::Value = serde_json::from_str(&out).expect("JSON");
    let bindings = &printed["instances"][0]["bindings"];
    assert_eq!(bindings.as_array().map(Vec::len), Some(1));
    assert_eq!(bindings[0]["argument"], true);
    assert_eq!(bindings[0]["sources"], serde_json::json!([]));
    assert_eq!(bindings[0]["each"], true);
    assert_eq!(bindings[0]["label"], "FLOW_RULES");
    assert_eq!(printed["instances"][1]["bindings"][0]["argument"], false);

    // Each text is an item, those of files after the others.
    let run = [
        "run",
        "manifest.toml",
        "--record",
        "run.toml",
        "--arg",
        "judge",
        "rule",
        "one",
        "--arg-file",
        "judge",
        "rule",
        "long.txt",
        "--arg",
        "judge",
        "work",
        "w",
        "--arg",
        "judge",
        "rule",
        "two",
    ];
    let (status, out, err) = scratch.ran(&run);
    assert_eq!(status, 0, "{err}");
    assert_eq!(out.trim_end(), "2 kept, broken: no\nend@w");
    let (status, out, _) = scratch.ran(&["resume", "manifest.toml", "--record", "run.toml"]);
    assert_eq!((status, out.trim_end()), (0, "2 kept, broken: no\nend@w"));

    // Given none, the run is refused naming what is missing, and leaves no record.
    let (status, _, err) = scratch.ran(&[
        "run",
        "manifest.toml",
        "--record",
        "none.toml",
        "--arg",
        "judge",
        "work",
        "w",
    ]);
    assert_eq!(status, 4, "{err}");
    assert!(
        err.contains("judge.rule is declared for note and no argument fills it"),
        "{err}"
    );
    assert!(!scratch.path("none.toml").exists());
    // A source beside it is refused where it is written.
    scratch.write(
        "flow.toml",
        flow("{ argument = true, each = true, from = \"tell\" }"),
    );
    let (status, _, err) = scratch.ran(&["check", "manifest.toml"]);
    assert_eq!(status, 4);
    assert!(
        err.contains(
            "flow.toml:6:53: 'instances.judge.bindings.rule.from' is not a key this table holds"
        ),
        "{err}"
    );
}

/// The writing end of a pipe whose reader has gone.
fn unread() -> std::io::PipeWriter {
    let (reader, writer) = std::io::pipe().expect("a pipe");
    drop(reader);
    writer
}

impl Scratch {
    /// As [`Scratch::fed`], with nobody reading the binary's standard error, nor its standard
    /// output where `neither`: its status and standard output.
    fn fed_unread(&self, args: &[&str], input: &str, neither: bool) -> (Ended, String) {
        let stderr = unread();
        let stdout = match neither {
            true => Stdio::from(stderr.try_clone().expect("a second handle")),
            false => Stdio::piped(),
        };
        let mut running = Running(
            self.agconflo(args)
                .stdin(Stdio::piped())
                .stdout(stdout)
                .stderr(stderr)
                .spawn()
                .expect("the binary started"),
        );
        let mut stdin = running.0.stdin.take().expect("its standard input");
        let _ = stdin.write_all(input.as_bytes());
        drop(stdin);
        let ended = ended_within(&mut running.0, Duration::from_secs(30));
        let mut out = String::new();
        if let Some(mut stdout) = running.0.stdout.take() {
            stdout
                .read_to_string(&mut out)
                .expect("text on standard output");
        }
        (ended, out)
    }
}

#[test]
fn unread_messages_keep_the_status() {
    let scratch = Scratch::new("unread_messages_keep_the_status");
    scratch.write(
        "unpriced.toml",
        "[models]\nunpriced = \"openai::m\"\n[roles]\nunpriced = [\"unpriced\"]\n",
    );
    let ending = "name = \"ends\"\nendings = { done = \"second\" }\n\n[instances.first]\nnode_type = \"begin\"\n\n[instances.second]\nnode_type = \"add\"\nbindings = { before = \"first\" }\n";
    let started = |record| {
        let mut args = asking_run(record)[..8].to_vec();
        args.extend(["--models", "unpriced.toml"]);
        args
    };
    let checked = |_| vec!["check", "manifest.toml", "--structure"];
    let paused = |_| vec!["pause", "none.toml"];
    let refused = |record| vec!["run", "manifest.toml", "--record", record];
    // How a command stops, its workflow, budget, arguments by record, and whether the record's
    // new file is blocked.
    type Stops<'a> = (
        i32,
        &'a str,
        usize,
        &'a dyn Fn(&'static str) -> Vec<&'static str>,
        bool,
    );
    let stops: [Stops; 10] = [
        (0, ending, 5, &started, false),
        (3, PERSON, 5, &started, false),
        (4, PERSON, 5, &refused, false),
        (4, PERSON, 5, &paused, false),
        (5, &chain("broken"), 5, &started, false),
        (6, &chain("add"), 1, &started, false),
        (7, STOPPED, 5, &started, false),
        (8, &chain("add"), 5, &started, true),
        (0, &chain("add"), 5, &checked, false),
        (4, &chain("absent"), 5, &checked, false),
    ];

    for (index, (status, flow, budget, args, blocked)) in stops.into_iter().enumerate() {
        scratch.project(flow, budget);
        for record in ["read.toml", "unread.toml", "neither.toml"] {
            let _ = std::fs::remove_file(scratch.path(record));
            let block = scratch.path(&format!("{record}.new"));
            let _ = std::fs::remove_dir_all(&block);
            if blocked {
                std::fs::create_dir_all(block.join("inside")).expect("the block");
            }
        }

        // The control: read, it says something on standard error.
        let (read, out, err) = scratch.ran(&args("read.toml"));
        assert_eq!(read, status, "{index}: {err}");
        assert!(err.starts_with("agconflo: "), "{index}: {err}");

        let unread = scratch.fed_unread(&args("unread.toml"), "", false);
        assert_eq!(unread, (Ended::Status(status), out), "{index}: {err}");
        let (neither, _) = scratch.fed_unread(&args("neither.toml"), "", true);
        assert_eq!(neither, Ended::Status(status), "{index}: {err}");
    }
}

#[test]
fn question_unread_still_answered() {
    let scratch = Scratch::new("question_unread_still_answered");
    scratch.project(TWO_REVIEWS, 10);

    // Its reader gone once the first question is read, the second is asked of nobody: the
    // answers still coming are taken.
    let mut running = Running(
        scratch
            .agconflo(&asking_run("left.toml"))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("the run started"),
    );
    let child = &mut running.0;
    let mut stderr = std::io::BufReader::new(child.stderr.take().expect("its standard error"));
    let mut said = String::new();
    while !said.ends_with(ANSWER_ENDS) {
        let read = std::io::BufRead::read_line(&mut stderr, &mut said).expect("its standard error");
        assert!(read > 0, "it never asked: {said}");
    }
    assert!(said.contains("for second:"), "{said}");
    drop(stderr);
    let mut stdin = child.stdin.take().expect("its standard input");
    stdin.write_all(b"one\n.\ntwo\n.\n").expect("the answers");
    drop(stdin);
    assert_eq!(
        ended_within(child, Duration::from_secs(30)),
        Ended::Status(0)
    );
    let mut out = String::new();
    let mut stdout = child.stdout.take().expect("its standard output");
    stdout.read_to_string(&mut out).expect("text");
    assert_eq!(out, "two\n+c");

    // Gone before the first question, its input ending inside the second answer: held at that
    // step, the record awaiting it.
    let held = scratch.fed_unread(&asking_run("held.toml"), "one\n.\ntw", false);
    let awaited = "instance: third\nproduces: note\ninput before (note):\none\n\n";
    assert_eq!(held, (Ended::Status(3), awaited.to_owned()));
    let answer = "answer manifest.toml --record held.toml --instance third --text two";
    let (status, out, err) = scratch.ran(&answer.split(' ').collect::<Vec<_>>());
    assert_eq!((status, out.as_str()), (0, "two+c"), "{err}");
}

#[test]
fn failed_try_unread_still_sent_again() {
    let scratch = Scratch::new("failed_try_unread_still_sent_again");
    scratch.project(&chain("ask"), 5);
    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("a loopback port");
    let base = format!("http://{}/v1/", listener.local_addr().expect("an address"));
    let requests = Arc::new(Mutex::new(0));
    let counted = Arc::clone(&requests);
    std::thread::spawn(move || {
        for mut connection in listener.incoming().flatten() {
            if read_request(&mut connection) {
                let mut count = counted.lock().expect("the count");
                *count += 1;
                if *count > 1 {
                    let _ = connection.write_all(completion("helped").as_bytes());
                }
            }
        }
    });
    let stub = Stub { base, requests };
    scratch.models("models.toml", &stub, &stub);

    // The first request dropped unanswered, which nobody can be told of.
    let mut args = asking_run("run.toml")[..8].to_vec();
    args.extend(["--models", "models.toml"]);
    let ended = scratch.fed_unread(&args, "", false);
    assert_eq!(ended, (Ended::Status(0), "helped+c".to_owned()));
    assert_eq!(stub.requests(), 2);
}
