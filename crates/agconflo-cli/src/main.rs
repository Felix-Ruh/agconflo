//! `agconflo`: checks, runs, pauses, resumes and answers a workflow from the documents that describe it. A completed run's
//! result, or the step a run awaits, goes to standard output and all else to standard error; each way a run stops has an
//! exit status of its own, listed with the usage of `agconflo` in the requirements graph.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use agconflo_cli::asking::{Given, Waiting};
use agconflo_core::{Activation, RunEnding};
use agconflo_lua::{Outcome, ScriptedRefusal};
use agconflo_runner::{Argument, Finding, Live, Refusal, Sources, Stopped};
use clap::{Args, Parser, Subcommand};

/// Checks, runs, pauses, resumes and answers a workflow from the documents that
/// describe it.
#[derive(Parser)]
#[command(name = "agconflo", version)]
struct Line {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Reports whatever would refuse a run of the manifest's workflow, and runs
    /// nothing.
    Check {
        /// The manifest naming the workflow's documents.
        manifest: PathBuf,
        /// The model mapping, for a workflow whose scripts call models.
        #[arg(long)]
        models: Option<PathBuf>,
        /// The grants file, for a workflow whose manifest names tools.
        #[arg(long)]
        grants: Option<PathBuf>,
        /// Print the structure a run would follow as JSON, where nothing would refuse it.
        #[arg(long)]
        structure: bool,
    },
    /// Starts a new run, keeping its record in a file that must not exist yet.
    Run {
        #[command(flatten)]
        files: Files,
        /// Text for an instance's parameter that nothing binds.
        #[arg(long = "arg", num_args = 3, value_names = ["INSTANCE", "PARAMETER", "TEXT"])]
        arguments: Vec<String>,
        /// A file whose text is for an instance's parameter that nothing binds.
        #[arg(long = "arg-file", num_args = 3, value_names = ["INSTANCE", "PARAMETER", "FILE"])]
        argument_files: Vec<String>,
        /// Text for a global context that no instance supplies.
        #[arg(long = "global", num_args = 2, value_names = ["TYPE", "TEXT"])]
        globals: Vec<String>,
        /// A file whose text is for a global context that no instance supplies.
        #[arg(long = "global-file", num_args = 2, value_names = ["TYPE", "FILE"])]
        global_files: Vec<String>,
        #[command(flatten)]
        asking: Asking,
    },
    /// Asks the run going on whose record a file holds to pause: it finishes the step it performs,
    /// begins no other and stops, to be resumed.
    Pause {
        /// The file the run's record is kept in.
        record: PathBuf,
    },
    /// Resumes the run whose record a file holds.
    Resume {
        #[command(flatten)]
        files: Files,
        #[command(flatten)]
        asking: Asking,
        /// Begin the step the run was stopped in anew where it fails again on the answers its
        /// record holds, so that its model is asked again; what they cost stays counted.
        #[arg(long)]
        anew: bool,
    },
    /// Answers the step the run whose record a file holds awaits a person for.
    Answer {
        #[command(flatten)]
        files: Files,
        #[command(flatten)]
        asking: Asking,
        /// The instance whose step is answered, as the awaited step was
        /// printed: for a step inside an invoked workflow, its path.
        #[arg(long)]
        instance: String,
        #[command(flatten)]
        text: Text,
        /// For a router's step, an instance its run goes on to; once for each,
        /// and `--route ""` for none. Or once, the name of the branch it takes.
        #[arg(long = "route", value_name = "INSTANCE")]
        route: Vec<String>,
    },
}

/// The files every run is read from and kept in.
#[derive(Args)]
struct Files {
    /// The manifest naming the workflow's documents.
    manifest: PathBuf,
    /// The file the run's record is kept in.
    #[arg(long)]
    record: PathBuf,
    /// The model mapping, for a workflow whose scripts call models.
    #[arg(long)]
    models: Option<PathBuf>,
    /// The grants file, for a workflow whose manifest names tools.
    #[arg(long)]
    grants: Option<PathBuf>,
}

impl Files {
    fn sources(&self) -> Sources<'_> {
        Sources {
            manifest: &self.manifest,
            models: self.models.as_deref(),
            grants: self.grants.as_deref(),
        }
    }
}

/// Whether the steps a person performs are asked for on standard error and
/// answered from standard input, the run going on in this process.
#[derive(Args)]
struct Asking {
    /// Ask on standard error for each step a person performs and read its answer from standard
    /// input up to a line holding only `.`; a line beginning with `.` is written with one more.
    /// A router's step takes one instance a line, or the name of a branch.
    #[arg(long)]
    answers_from_stdin: bool,
}

/// The answer's text, given on the command line or in a file - or neither, for
/// a router's step answered with `--route`.
#[derive(Args)]
#[group(required = false, multiple = false)]
struct Text {
    /// The answer.
    #[arg(long)]
    text: Option<String>,
    /// A file holding the answer.
    #[arg(long)]
    text_file: Option<PathBuf>,
}

// @A command line that cannot be read refused with its usage,IMPL_MAIN_MISUSE,impl,[CREQ_COMMAND_MISUSE],[DEC_COMMAND_LINE_THROUGH_CLAP]
fn main() -> ExitCode {
    let line = match Line::try_parse() {
        Ok(line) => line,
        Err(error) => error.exit(),
    };
    let runtime = match tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
    {
        Ok(runtime) => runtime,
        Err(error) => {
            tell(&format!("no runtime to run on: {error}"));
            return ExitCode::from(REFUSED);
        }
    };
    ExitCode::from(runtime.block_on(perform(line.command)))
}

const COMPLETED: u8 = 0;
const AWAITING: u8 = 3;
const REFUSED: u8 = 4;
const NODE_FAILED: u8 = 5;
const BUDGET_EXCEEDED: u8 = 6;
const STUCK: u8 = 7;
const NOT_KEPT: u8 = 8;
const PAUSED: u8 = 9;

/// `command` asked of the runner, reported, and the status to exit with.
// @Each command asked of the runner with what was typed,IMPL_MAIN_COMMANDS,impl,[CREQ_COMMAND_READS_THE_COMMAND, CREQ_COMMAND_READS_GRANTS],[DEC_COMMAND_LINE_THROUGH_CLAP, DEC_RUNNER_ON_ONE_THREAD, DEC_GRANTS_IN_A_FILE_OF_THEIR_OWN]
async fn perform(command: Command) -> u8 {
    let stopped = match command {
        Command::Check {
            manifest,
            models,
            grants,
            structure,
        } => {
            return checked(
                Sources {
                    manifest: &manifest,
                    models: models.as_deref(),
                    grants: grants.as_deref(),
                },
                structure,
            );
        }
        Command::Run {
            files,
            arguments,
            argument_files,
            globals,
            global_files,
            asking,
        } => {
            let parameters = given(&arguments, &argument_files);
            let globals = globals_given(&globals, &global_files);
            let arguments = match (parameters, globals) {
                (Ok(parameters), Ok(globals)) => [parameters, globals].concat(),
                (Err(message), _) | (_, Err(message)) => return refused(&message),
            };
            if asking.answers_from_stdin {
                let waiting = match waiting() {
                    Ok(waiting) => waiting,
                    Err(status) => return status,
                };
                let handed =
                    agconflo_runner::start_live(files.sources(), &files.record, &arguments).await;
                return asked(handed, &waiting).await;
            }
            agconflo_runner::start(files.sources(), &files.record, &arguments).await
        }
        Command::Pause { record } => return paused(&record),
        // @A resume told to begin a failed step anew,IMPL_MAIN_ANEW,impl,[CREQ_COMMAND_RESUMES_ANEW],[DEC_ANEW_TOLD_BY_THE_REPLAY]
        Command::Resume {
            files,
            asking,
            anew,
        } => {
            let (sources, record) = (files.sources(), &files.record);
            if asking.answers_from_stdin {
                let waiting = match waiting() {
                    Ok(waiting) => waiting,
                    Err(status) => return status,
                };
                let handed = match anew {
                    true => agconflo_runner::resume_anew_live(sources, record).await,
                    false => agconflo_runner::resume_live(sources, record).await,
                };
                return asked(handed, &waiting).await;
            }
            match anew {
                true => agconflo_runner::resume_anew(sources, record).await,
                false => agconflo_runner::resume(sources, record).await,
            }
        }
        Command::Answer {
            files,
            asking,
            instance,
            text,
            route,
        } => {
            let route = named(&route);
            let text = match (text.text, text.text_file) {
                (Some(text), _) => Some(text),
                (None, Some(file)) => match read(&file) {
                    Ok(text) => Some(text),
                    Err(message) => return refused(&message),
                },
                (None, None) if route.is_some() => None,
                (None, None) => {
                    use clap::CommandFactory;
                    Line::command()
                        .error(
                            clap::error::ErrorKind::MissingRequiredArgument,
                            "an answer needs --text or --text-file, or --route for a router's step",
                        )
                        .exit()
                }
            };
            if asking.answers_from_stdin {
                let waiting = match waiting() {
                    Ok(waiting) => waiting,
                    Err(status) => return status,
                };
                let handed = agconflo_runner::answer_live(
                    files.sources(),
                    &files.record,
                    &instance,
                    text.as_deref(),
                    route.as_deref(),
                )
                .await;
                return asked(handed, &waiting).await;
            }
            agconflo_runner::answer(
                files.sources(),
                &files.record,
                &instance,
                text.as_deref(),
                route.as_deref(),
            )
            .await
        }
    };
    match stopped {
        Ok(stopped) => report(&stopped),
        Err(refusal) => refused_run(&refusal),
    }
}

/// The run whose record `record` holds asked to pause, and the status.
// @A run asked to pause from the command line,IMPL_MAIN_PAUSE,impl,[CREQ_COMMAND_ASKS_A_RUN_TO_PAUSE],[DEC_PAUSE_ASKED_BESIDE_THE_RECORD]
fn paused(record: &Path) -> u8 {
    match agconflo_runner::ask_to_pause(record) {
        Ok(()) => {
            tell(
                "asked; the run stops once the step it performs is done, and `agconflo resume` goes on with it",
            );
            COMPLETED
        }
        Err(refusal) => refused(&refusal.to_string()),
    }
}

/// The runner's refusal reported, and its status.
fn refused_run(refusal: &Refusal) -> u8 {
    match refusal {
        Refusal::NoGrants => refused(&format!("{refusal}; name it with --grants")),
        _ => refused(&refusal.to_string()),
    }
}

/// The run `handed` holds, each step a person performs in it asked for on
/// standard error and answered from standard input until it stops another way
/// or the input ends first; then reported as [`report`] does, and its status.
// @Each step a person performs asked for and answered from standard input,IMPL_MAIN_ASKED,impl,[CREQ_COMMAND_ANSWERS_FROM_STDIN, CREQ_COMMAND_ASKS_AGAIN_AFTER_A_REFUSAL, CREQ_COMMAND_HOLDS_THE_RUN_WHERE_INPUT_ENDS],[DEC_PERSON_ANSWERED_FROM_STANDARD_INPUT, DEC_UNANSWERED_STEP_HOLDS_THE_RUN, DEC_PERSON_ROUTE_IS_THE_ANSWER]
async fn asked(handed: Result<(Stopped, Live), Refusal>, waiting: &Waiting) -> u8 {
    let (mut stopped, mut live) = match handed {
        Ok(handed) => handed,
        Err(refusal) => return refused_run(&refusal),
    };
    while let (Outcome::Awaiting(activation), None) = (&stopped.outcome, &stopped.engine) {
        let instance = path_of(&stopped.path, activation);
        let routes = stopped.routes.as_deref();
        let given = match waiting.answer(
            || ask(&instance, activation, routes),
            || answer_read(&mut std::io::stdin().lock()),
        ) {
            Ok(given) => given,
            Err(signal) => return let_go(live, &instance, signal),
        };
        let answer = match given {
            Given::Answer(answer) => answer,
            Given::Ended { part, why } => {
                let why =
                    why.map_or_else(String::new, |why| format!(", as it cannot be read: {why}"));
                let dropped = if part {
                    "; the part read is dropped"
                } else {
                    ""
                };
                tell(&format!(
                    "standard input ended before a whole answer for {instance}{why}{dropped}"
                ));
                break;
            }
        };
        let names: Option<Vec<String>> = routes.map(|_| {
            answer
                .lines()
                .map(str::trim)
                .filter(|name| !name.is_empty())
                .map(str::to_owned)
                .collect()
        });
        let text = names.is_none().then_some(answer.as_str());
        match live.answer(&instance, text, names.as_deref()).await {
            Ok(next) => stopped = next,
            Err(Refusal::Run(refusal)) if refused_answer(&refusal) => {
                tell(&format!("refused: {refusal}; answer again"));
            }
            Err(refusal) => return refused_run(&refusal),
        }
    }
    drop(live);
    report(&stopped)
}

/// Whether `refusal` is of the answer given rather than of the run.
fn refused_answer(refusal: &ScriptedRefusal) -> bool {
    matches!(
        refusal,
        ScriptedRefusal::NotAwaited { .. }
            | ScriptedRefusal::RouteMissing { .. }
            | ScriptedRefusal::RouteNotTaken { .. }
            | ScriptedRefusal::TextForRouter { .. }
            | ScriptedRefusal::TextMissing { .. }
            | ScriptedRefusal::RouteRefused(_)
    )
}

/// The step a person performs for `instance` asked for on standard error: the
/// line naming it, the step as [`awaited`] shows it, and the line saying how
/// its answer is written and ends.
// @A person's step asked for on standard error between its name and how its answer ends,IMPL_MAIN_ASK,impl,[CREQ_COMMAND_ANSWERS_FROM_STDIN],[DEC_ANSWER_ENDS_AT_A_DOT, DEC_RESULT_ON_STANDARD_OUTPUT]
fn ask(instance: &str, activation: &Activation, routes: Option<&[String]>) {
    let how = match routes {
        Some(_) => " with one name a line of those it routes to, or none,",
        None => ",",
    };
    tell(&format!(
        "the run asks a person for {instance}:\n{}agconflo: answer on standard input{how} ending with a line holding only .",
        awaited(instance, activation, routes)
    ));
}

/// A [`Waiting`] with each signal that stops an asking run registered, or the
/// status of the refusal told when one cannot be.
fn waiting() -> Result<Waiting, u8> {
    Waiting::registered().map_err(|error| {
        refused(&format!(
            "the signals that stop a run asking on standard input cannot be caught: {error}"
        ))
    })
}

/// The run `live` holds let go once `signal` stopped it asking for `instance`,
/// a line told on standard error and the process ended by `signal`; the
/// status returned only if that signal cannot end it.
// @An asking run let go and the process ended by the signal that stopped it,IMPL_MAIN_LET_GO,impl,[CREQ_COMMAND_LETS_THE_RUN_GO_ON_A_SIGNAL],[DEC_SIGNAL_WHILE_ASKING_LETS_THE_RUN_GO, DEC_ASKING_PROCESS_ENDS_BY_ITS_SIGNAL]
fn let_go(live: Live, instance: &str, signal: i32) -> u8 {
    drop(live);
    let name = signal_hook::low_level::signal_name(signal).unwrap_or("a signal");
    tell(&format!(
        "stopped by {name} while asking for {instance}; the run's containers are removed, and it awaits a person for {instance}; answer it with `agconflo answer`"
    ));
    let _ = signal_hook::low_level::emulate_default_handler(signal);
    AWAITING
}

/// One answer read from `input`: its lines up to one holding only `.`, each
/// with its line ending as given and one leading `.` taken off.
// @An answer read to the line holding only a dot,IMPL_MAIN_ANSWER_READ,impl,[CREQ_COMMAND_READS_THE_ANSWER_TO_ITS_DOT, CREQ_COMMAND_HOLDS_THE_RUN_WHERE_INPUT_ENDS],[DEC_ANSWER_ENDS_AT_A_DOT, DEC_UNANSWERED_STEP_HOLDS_THE_RUN]
fn answer_read(input: &mut impl std::io::BufRead) -> Given {
    let mut answer = String::new();
    loop {
        let mut line = String::new();
        let read = input.read_line(&mut line);
        let part = !answer.is_empty() || !line.is_empty();
        match read {
            Err(error) => {
                return Given::Ended {
                    part,
                    why: Some(error.to_string()),
                };
            }
            Ok(0) => return Given::Ended { part, why: None },
            Ok(_) => {}
        }
        let content = line.strip_suffix('\n').unwrap_or(&line);
        if content.strip_suffix('\r').unwrap_or(content) == "." {
            return Given::Answer(answer);
        }
        if !line.ends_with('\n') {
            return Given::Ended { part, why: None };
        }
        answer.push_str(line.strip_prefix('.').unwrap_or(&line));
    }
}

/// The route `--route` gave: none when it was not given, and the names given
/// otherwise, an empty one naming nothing so that `--route ""` is a route to
/// nowhere.
// @A person's route read from the command,IMPL_MAIN_ROUTE,impl,[CREQ_COMMAND_READS_ROUTE],[DEC_PERSON_ROUTE_IS_THE_ANSWER]
fn named(route: &[String]) -> Option<Vec<String>> {
    (!route.is_empty()).then(|| {
        route
            .iter()
            .filter(|name| !name.is_empty())
            .cloned()
            .collect()
    })
}

/// The arguments given as text and in files, in that order, or why a file
/// could not be read.
fn given(texts: &[String], files: &[String]) -> Result<Vec<Argument>, String> {
    let argument = |triple: &[String], text: String| Argument::Parameter {
        instance: triple[0].clone(),
        parameter: triple[1].clone(),
        text,
    };
    let mut arguments: Vec<Argument> = texts
        .chunks(3)
        .map(|triple| argument(triple, triple[2].clone()))
        .collect();
    for triple in files.chunks(3) {
        arguments.push(argument(triple, read(Path::new(&triple[2]))?));
    }
    Ok(arguments)
}

/// The globals given as text and in files, in that order, or why a file could not be read.
// @Each global given by its type as text or in a file,IMPL_MAIN_GLOBALS,impl,[CREQ_COMMAND_READS_GLOBALS],[DEC_GLOBAL_GIVEN_BY_ITS_TYPE]
fn globals_given(texts: &[String], files: &[String]) -> Result<Vec<Argument>, String> {
    let argument = |pair: &[String], text: String| Argument::Global {
        global: pair[0].clone(),
        text,
    };
    let mut globals: Vec<Argument> = texts
        .chunks(2)
        .map(|pair| argument(pair, pair[1].clone()))
        .collect();
    for pair in files.chunks(2) {
        globals.push(argument(pair, read(Path::new(&pair[1]))?));
    }
    Ok(globals)
}

/// The text of the file at `path`, exactly, or why it cannot be read.
fn read(path: &Path) -> Result<String, String> {
    let bytes = std::fs::read(path)
        .map_err(|error| format!("{}: cannot be read: {error}", path.display()))?;
    String::from_utf8(bytes).map_err(|_| format!("{}: is not UTF-8 text", path.display()))
}

/// What a check found reported, and its status; where nothing was found, each global a run must
/// be given named as well and, with `structure`, the structure a run would follow printed on
/// standard output.
// @A check reported and the structure printed where it passed,IMPL_MAIN_CHECKED,impl,[CREQ_COMMAND_PRINTS_STRUCTURE, CREQ_COMMAND_STRUCTURE_ONLY_WHERE_CHECKED, CREQ_COMMAND_NAMES_NEEDED_GLOBALS],[DEC_STRUCTURE_PRINTED_BY_CHECK, DEC_GLOBAL_NEEDS_TOLD_BY_CHECK]
fn checked(sources: Sources<'_>, structure: bool) -> u8 {
    let findings = agconflo_runner::check(sources);
    for finding in &findings {
        match finding {
            Finding::NoGrants => tell(&format!("{finding}; name it with --grants")),
            _ => tell(&finding.to_string()),
        }
    }
    if !findings.is_empty() {
        return REFUSED;
    }
    let projects = match agconflo_runner::read_projects(sources.manifest) {
        Ok(projects) => projects,
        Err(fault) => {
            tell(&fault.to_string());
            return REFUSED;
        }
    };
    if structure {
        match agconflo_cli::structure::printed(&projects) {
            Ok(printed) => print(&format!("{printed}\n")),
            Err(fault) => {
                tell(&fault.to_string());
                return REFUSED;
            }
        }
    }
    tell("nothing found that would refuse a run");
    for global in projects.root().definition().globals_needed() {
        tell(&format!(
            "a run must be given {global}; give it with --global or --global-file"
        ));
    }
    COMPLETED
}

/// A refusal reported, and its status.
fn refused(message: &str) -> u8 {
    tell(&format!("refused: {message}"));
    REFUSED
}

/// How a run stopped reported - its result or the step it awaits on standard
/// output, anything else on standard error - and the status for it. A tool's
/// step the container engine could not perform is reported as the step the
/// run awaits, with the engine's failure.
// @The result or the awaited step alone on standard output,IMPL_MAIN_REPORT,impl,[CREQ_COMMAND_RESULT_ON_STDOUT, CREQ_COMMAND_FAILURE_ON_STDERR, CREQ_COMMAND_UNKEPT_RECORD_TOLD, CREQ_COMMAND_TELLS_ENGINE_FAILURE],[DEC_RESULT_ON_STANDARD_OUTPUT, DEC_ENGINE_FAILURE_LEAVES_THE_STEP]
fn report(stopped: &Stopped) -> u8 {
    // @Each default taken told on standard error,IMPL_MAIN_DEFAULTS_TOLD,impl,[CREQ_COMMAND_TELLS_THE_DEFAULTS],[DEC_DEFAULT_ROUTE_WHERE_NOBODY_ANSWERS]
    for (step, branch) in &stopped.defaults_taken {
        tell(&format!(
            "{step} was answered with its default, {branch}, as the run does not answer from standard input"
        ));
    }
    // @Each list taken short told on standard error,IMPL_MAIN_SHORT_LISTS_TOLD,impl,[CREQ_COMMAND_TELLS_LISTS_TAKEN_SHORT],[DEC_SHORT_LIST_TOLD_WHERE_THE_RUN_STOPS]
    for list in &stopped.short {
        tell(&format!(
            "{} took the first {} of the {} parts of its list, the most it takes; the rest were left",
            list.instance, list.taken, list.of
        ));
    }
    match &stopped.outcome {
        Outcome::Ended(RunEnding::Completed(result)) => print(&result.render()),
        // @The ending reached told beside the result,IMPL_MAIN_ENDING_TOLD,impl,[CREQ_COMMAND_TELLS_THE_ENDING],[DEC_ENDING_NAMED_BESIDE_THE_RESULT]
        Outcome::Ended(RunEnding::CompletedAt { ending, result }) => {
            print(&result.render());
            tell(&format!("the run ended at {ending}"));
        }
        Outcome::Awaiting(activation) => {
            let instance = path_of(&stopped.path, activation);
            print(&awaited(&instance, activation, stopped.routes.as_deref()));
            match &stopped.engine {
                Some(failure) => tell(&format!(
                    "the tool step for {instance} was not performed - {failure}; `agconflo resume` performs it again once the engine is back, or answer it with `agconflo answer`"
                )),
                None => tell(&format!(
                    "the run awaits a person for {instance}; answer it with `agconflo answer`"
                )),
            }
        }
        // @A paused run told with the step it goes on with,IMPL_MAIN_PAUSED_TOLD,impl,[CREQ_COMMAND_TELLS_WHERE_IT_PAUSED],[DEC_PAUSE_BETWEEN_TWO_STEPS]
        Outcome::Paused(activation) => {
            let instance = path_of(&stopped.path, activation);
            tell(&format!(
                "the run is paused before {instance}; `agconflo resume` goes on with it"
            ));
        }
        Outcome::Ended(RunEnding::NodeFailed { instance, failure }) => {
            tell(&format!("the node {instance} failed: {failure}"));
        }
        Outcome::Ended(RunEnding::BudgetExceeded { budget }) => {
            tell(&format!(
                "the run stopped at its budget of {budget} activations"
            ));
        }
        Outcome::Ended(RunEnding::Quiescent { waiting }) => {
            tell(&format!(
                "no node can make further progress; nothing came from {}",
                waiting.join(", ")
            ));
        }
    }
    if let Some(unkept) = &stopped.unkept {
        tell(&format!("the record was not kept: {unkept}"));
    }
    status(stopped)
}

/// The status to exit with for how a run stopped.
// @A status of its own for each way a run stops,IMPL_MAIN_EXIT_STATUS,impl,[CREQ_COMMAND_EXIT_STATUS],[DEC_EXIT_STATUS_PER_ENDING]
fn status(stopped: &Stopped) -> u8 {
    if stopped.unkept.is_some() {
        return NOT_KEPT;
    }
    match &stopped.outcome {
        Outcome::Ended(RunEnding::Completed(_) | RunEnding::CompletedAt { .. }) => COMPLETED,
        Outcome::Awaiting(_) => AWAITING,
        Outcome::Paused(_) => PAUSED,
        Outcome::Ended(RunEnding::NodeFailed { .. }) => NODE_FAILED,
        Outcome::Ended(RunEnding::BudgetExceeded { .. }) => BUDGET_EXCEEDED,
        Outcome::Ended(RunEnding::Quiescent { .. }) => STUCK,
    }
}

/// The instance an awaited step is named by: its own, after the instance of
/// each invoking step above it when it is awaited inside an invoked run, all
/// joined by `/`.
// @A step inside an invoked run named by its path,IMPL_MAIN_PATH_OF,impl,[CREQ_COMMAND_NAMES_INVOKED_STEP],[DEC_INVOKED_ENDING_SETTLES_THE_STEP]
fn path_of(path: &[String], activation: &Activation) -> String {
    path.iter()
        .map(String::as_str)
        .chain(std::iter::once(activation.instance()))
        .collect::<Vec<_>>()
        .join("/")
}

/// The step a run awaits, as a person is shown it: its path as `instance` gives it, the type of
/// context it produces, or for a router's step the instances and branches it may name, and each
/// input by parameter with its rendering.
// @A router's choices printed with its awaited step,IMPL_MAIN_ROUTES_SHOWN,impl,[CREQ_COMMAND_READS_ROUTE],[DEC_PERSON_ROUTE_IS_THE_ANSWER]
fn awaited(instance: &str, activation: &Activation, routes: Option<&[String]>) -> String {
    let mut shown = format!("instance: {instance}\n");
    if let Some(declared) = activation.output() {
        shown.push_str(&format!("produces: {}\n", declared.as_str()));
    }
    if let Some(routes) = routes {
        shown.push_str(&format!("routes to: {}\n", routes.join(" ")));
    }
    for (parameter, context) in activation.inputs() {
        shown.push_str(&format!(
            "input {parameter} ({}):\n{}\n",
            context.declared_type().as_str(),
            context.render()
        ));
    }
    shown
}

/// `message` said on standard error in one write, behind the program's name, and lost where it
/// cannot be written.
// @A message standard error does not take lost and the run gone on with,IMPL_MAIN_TELL,impl,[CREQ_COMMAND_GOES_ON_WITHOUT_STANDARD_ERROR],[DEC_MESSAGE_LOST_NOT_THE_RUN, DEC_QUESTION_UNREAD_STILL_ANSWERED]
fn tell(message: &str) {
    let _ = std::io::stderr().write_all(format!("agconflo: {message}\n").as_bytes());
}

/// `text` printed to standard output exactly.
fn print(text: &str) {
    let mut out = std::io::stdout().lock();
    if let Err(error) = out.write_all(text.as_bytes()).and_then(|()| out.flush()) {
        tell(&format!("cannot write to standard output: {error}"));
    }
}
