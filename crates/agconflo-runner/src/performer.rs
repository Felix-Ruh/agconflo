//! The tool performer: one tool step performed in a container, and what it is answered
//! with - a file's text, a line naming a write, a command's status line and output apart,
//! or text saying what went wrong; the container engine's own failure is no answer.

use agconflo_core::Context;
use agconflo_lua::Supplied;

use crate::grants::{Action, Docker};
use crate::project::Fixed;
use crate::sandbox::{Done, EngineFailure, Environment, NotReady, Sandbox};

/// What a tool step's action is performed in: the sandbox, or a stand-in for
/// it.
pub trait Container {
    /// Nothing, or why `image` cannot be used.
    fn ready(&self, image: &str) -> Result<(), NotReady>;
    /// Every reason the Docker engine `docker` grants cannot be made.
    fn ready_docker(&self, docker: &Docker) -> Vec<NotReady>;
    /// The file at `path`, read in `environment`.
    fn read(&mut self, environment: Environment<'_>, path: &str) -> Result<Done, EngineFailure>;
    /// The file at `path`, replaced by `text` in `environment`.
    fn write(
        &mut self,
        environment: Environment<'_>,
        path: &str,
        text: &str,
    ) -> Result<Done, EngineFailure>;
    /// `command`, run in `environment`.
    fn run(&mut self, environment: Environment<'_>, command: &str) -> Result<Done, EngineFailure>;
    /// `command`, run in `environment` with `arguments` as its `$1` onwards.
    fn run_fixed(
        &mut self,
        environment: Environment<'_>,
        command: &str,
        arguments: &[String],
    ) -> Result<Done, EngineFailure>;
    /// Everything made for the run whose record file is `run` removed.
    fn release(&mut self, run: &std::path::Path);
}

// @The sandbox as what a step is performed in,TRACE_PERFORMER_SANDBOX,trace,[],[DEC_TESTS_NEED_DOCKER]
impl Container for Sandbox {
    fn ready(&self, image: &str) -> Result<(), NotReady> {
        Sandbox::ready_image(self, image)
    }

    fn ready_docker(&self, docker: &Docker) -> Vec<NotReady> {
        Sandbox::ready_docker(self, docker)
    }

    fn read(&mut self, environment: Environment<'_>, path: &str) -> Result<Done, EngineFailure> {
        Sandbox::read_in(self, environment, path)
    }

    fn write(
        &mut self,
        environment: Environment<'_>,
        path: &str,
        text: &str,
    ) -> Result<Done, EngineFailure> {
        Sandbox::write_in(self, environment, path, text)
    }

    fn run(&mut self, environment: Environment<'_>, command: &str) -> Result<Done, EngineFailure> {
        Sandbox::run_in(self, environment, command)
    }

    fn run_fixed(
        &mut self,
        environment: Environment<'_>,
        command: &str,
        arguments: &[String],
    ) -> Result<Done, EngineFailure> {
        Sandbox::run_fixed_in(self, environment, command, arguments)
    }

    fn release(&mut self, run: &std::path::Path) {
        Sandbox::release(self, run);
    }
}

/// The parameters `action` takes, in the order its step's inputs are read.
pub fn parameters(action: Action) -> &'static [&'static str] {
    match action {
        Action::Read => &["path"],
        Action::Write => &["path", "text"],
        Action::Run => &["command"],
    }
}

/// What a step of `action` given `inputs` by parameter is answered with, performed in
/// `container` in `environment`, or the engine's failure; a step lacking an input, or
/// given a NUL character or a path absolute or naming a parent, asks it for nothing.
// @A tool step's action performed and its answer made,IMPL_PERFORMER_PERFORM,impl,[CREQ_PERFORMER_PERFORMS_THE_ACTION, CREQ_PERFORMER_FAILURE_AS_TEXT, CREQ_PERFORMER_PASSES_ENGINE_FAILURE],[DEC_THREE_TOOL_ACTIONS, DEC_TOOL_FAILURE_IS_OUTPUT, DEC_ENGINE_FAILURE_LEAVES_THE_STEP]
pub fn perform(
    action: Action,
    environment: Environment<'_>,
    inputs: &[(String, Context)],
    container: &mut impl Container,
) -> Result<Supplied, EngineFailure> {
    let mut given = Vec::new();
    for parameter in parameters(action) {
        match inputs.iter().find(|(name, _)| name == parameter) {
            Some((_, context)) => given.push(context.render().into_owned()),
            None => {
                return Ok(Supplied::Text(format!(
                    "the {action} step was not given its {parameter}, so nothing was done"
                )));
            }
        }
    }

    if given[0].contains('\0') {
        return Ok(Supplied::Text(format!(
            "the {} {:?} holds a NUL character, which no path or command can, so nothing was done",
            parameters(action)[0],
            given[0]
        )));
    }
    if matches!(action, Action::Read | Action::Write) && refused(&given[0]) {
        return Ok(Supplied::Text(format!(
            "the path {} was refused: a path is a granted folder's name and a place inside it, and may not be absolute or name a parent folder",
            given[0]
        )));
    }

    Ok(match action {
        Action::Read => {
            let Done { status, output, .. } = container.read(environment, &given[0])?;
            Supplied::Text(if status == 0 {
                output
            } else {
                format!("the read of {} failed: {output}", given[0])
            })
        }
        Action::Write => {
            let Done { status, output, .. } = container.write(environment, &given[0], &given[1])?;
            Supplied::Text(if status == 0 {
                format!("wrote {} bytes to {}", given[1].len(), given[0])
            } else {
                format!("the write of {} failed: {output}", given[0])
            })
        }
        Action::Run => {
            let Done { status, output, .. } = container.run(environment, &given[0])?;
            status_and_output(status, output)
        }
    })
}

/// What a fixed command came to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Ran {
    /// It never ran, and why, in words.
    Never(String),
    /// It ran, and this is how.
    Done(Done),
}

impl Ran {
    /// What any run step is answered with for it: its status line and its output apart, or the
    /// text saying why it never ran.
    pub fn as_any(self) -> Supplied {
        match self {
            Self::Never(why) => Supplied::Text(why),
            Self::Done(Done { status, output, .. }) => status_and_output(status, output),
        }
    }
}

/// Runs the command `$1` with the arguments after it, its standard output alone the output where
/// it succeeds, and its standard error after it where it fails.
// @What a command writes to standard error kept from what it prints,TRACE_PERFORMER_ERRORS_APART,trace,[],[DEC_LIST_READ_FROM_STANDARD_OUTPUT]
const ERRORS_APART: &str = r#"C=$1; shift; sh -c "$C" sh "$@" 2>/tmp/errors; S=$?; [ "$S" = 0 ] || cat /tmp/errors; rm -f /tmp/errors; exit "$S""#;

/// What the command `fixed` came to given `inputs` by parameter, run in `container` in
/// `environment`, its errors apart from what it prints where `errors_apart`, or the engine's
/// failure; a step lacking an input it names, or handed a NUL character, runs nothing.
// @A fixed command run with its inputs as its arguments,IMPL_PERFORMER_FIXED,impl,[CREQ_PERFORMER_RUNS_FIXED_COMMAND, CREQ_PERFORMER_FAILURE_AS_TEXT],[DEC_RUN_COMMAND_FIXED_BY_THE_MANIFEST, DEC_ARGUMENTS_NAMED_IN_ORDER, DEC_TOOL_FAILURE_IS_OUTPUT]
pub fn run_fixed(
    fixed: &Fixed,
    errors_apart: bool,
    environment: Environment<'_>,
    inputs: &[(String, Context)],
    container: &mut impl Container,
) -> Result<Ran, EngineFailure> {
    let mut given = Vec::new();
    for parameter in &fixed.arguments {
        let Some((_, context)) = inputs.iter().find(|(name, _)| name == parameter) else {
            return Ok(Ran::Never(format!(
                "the run step was not given its {parameter}, so nothing was done"
            )));
        };
        let text = context.render().into_owned();
        if text.contains('\0') {
            return Ok(Ran::Never(format!(
                "the {parameter} {text:?} holds a NUL character, which no argument can, so nothing was done"
            )));
        }
        given.push(text);
    }
    // @A list's command run with its errors apart,IMPL_PERFORMER_ERRORS_APART,impl,[CREQ_PERFORMER_KEEPS_ERRORS_APART],[DEC_LIST_READ_FROM_STANDARD_OUTPUT]
    if errors_apart {
        given.insert(0, fixed.command.clone());
        return container
            .run_fixed(environment, ERRORS_APART, &given)
            .map(Ran::Done);
    }
    container
        .run_fixed(environment, &fixed.command, &given)
        .map(Ran::Done)
}

/// A command's answer: its status line, the words and `status`, and its `output`.
// @A command's status line and output given apart,IMPL_PERFORMER_STATUS_APART,impl,[CREQ_PERFORMER_GIVES_STATUS_APART],[DEC_RUN_STATUS_A_PART]
pub(crate) fn status_and_output(status: i32, output: String) -> Supplied {
    let line = Supplied::Composed {
        parts: vec![
            Supplied::Text("exit status".to_owned()),
            Supplied::Text(status.to_string()),
        ],
        separator: " ".to_owned(),
    };
    Supplied::Composed {
        parts: vec![line, Supplied::Text(output)],
        separator: "\n".to_owned(),
    }
}

/// Whether `path` is absolute - from a root, a drive, or either separator -
/// or has a part, split at either separator, that names a parent folder.
// @An absolute path or one naming a parent folder refused,IMPL_PERFORMER_PATH,impl,[CREQ_PERFORMER_REFUSES_PATH],[DEC_PATHS_IN_GRANTED_FOLDERS]
fn refused(path: &str) -> bool {
    let bytes = path.as_bytes();
    let rooted = path.starts_with(['/', '\\']);
    let drive = bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':';
    rooted || drive || path.split(['/', '\\']).any(|part| part == "..")
}

// --- tests -------------------------------------------------------------------
// Bare functions named after their test cases.

#[cfg(test)]
use crate::grants::CommandLimits;
#[cfg(test)]
use crate::testing::{Asked, IMAGE, Scratch, StandIn, grants, needs_docker};

/// The shared container, of the tests' image, of the run whose record file is
/// `record`.
#[cfg(test)]
fn here(record: &std::path::Path) -> Environment<'_> {
    Environment::new(crate::sandbox::SHARED, IMAGE, record)
}
#[cfg(test)]
use agconflo_core::{ContextType, IdSource};
#[cfg(test)]
use proptest::prelude::*;
#[cfg(test)]
use std::path::Path;

/// Inputs by parameter, each a note of its text, in the order given.
#[cfg(test)]
fn inputs(given: &[(&str, &str)]) -> Vec<(String, Context)> {
    let mut source = IdSource::new();
    given
        .iter()
        .map(|(parameter, text)| {
            let note = ContextType::new("note").expect("a type");
            let context = Context::text(&mut source, note, *text).expect("a context");
            ((*parameter).to_owned(), context)
        })
        .collect()
}

/// One text, as an answer.
#[cfg(test)]
fn text(text: &str) -> Supplied {
    Supplied::Text(text.to_owned())
}

/// The text of an answer that is one, or a panic naming what it was.
#[cfg(test)]
fn the_text(answer: Result<Supplied, EngineFailure>) -> String {
    match answer {
        Ok(Supplied::Text(text)) => text,
        other => panic!("expected one text, got {other:?}"),
    }
}

/// The context an answer describes, each of its contexts a note, made as the
/// script host makes one: parts first.
#[cfg(test)]
fn context_of(supplied: &Supplied, source: &mut IdSource) -> Context {
    let note = ContextType::new("note").expect("a type");
    match supplied {
        Supplied::Text(text) => Context::text(source, note, text.as_str()).expect("a context"),
        Supplied::Composed { parts, separator } => {
            let parts: Vec<Context> = parts.iter().map(|part| context_of(part, source)).collect();
            Context::compose(source, note, &parts, separator).expect("a context")
        }
    }
}

/// A sandbox for a run whose record file is in `scratch`, granted each of
/// `folders` by name, writable or not.
#[cfg(test)]
fn sandbox(scratch: &Scratch, folders: &[(&str, bool)]) -> Sandbox {
    needs_docker();
    Sandbox::new(
        &grants(scratch, folders, false, CommandLimits::default()),
        &scratch.path("run.toml"),
    )
}

#[cfg(test)]
#[test]
fn actions_performed() {
    let scratch = Scratch::new("performer_actions_performed");
    let mut sandbox = sandbox(&scratch, &[("work", true)]);
    let record = scratch.path("run.toml");

    // Declared text first, path second: taken by name, not by position.
    let written = perform(
        Action::Write,
        here(&record),
        &inputs(&[("text", "one\ntwo\n"), ("path", "work/new/dir/a.txt")]),
        &mut sandbox,
    );
    assert_eq!(written, Ok(text("wrote 8 bytes to work/new/dir/a.txt")));
    assert_eq!(
        std::fs::read_to_string(scratch.path("work/new/dir/a.txt")).expect("the file"),
        "one\ntwo\n"
    );

    let read = perform(
        Action::Read,
        here(&record),
        &inputs(&[("path", "work/new/dir/a.txt")]),
        &mut sandbox,
    );
    assert_eq!(read, Ok(text("one\ntwo\n")));

    // The status line and the output, apart.
    let ran = perform(
        Action::Run,
        here(&record),
        &inputs(&[("command", "ls work/new/dir; exit 3")]),
        &mut sandbox,
    );
    let line = Supplied::Composed {
        parts: vec![text("exit status"), text("3")],
        separator: " ".to_owned(),
    };
    let expected = Supplied::Composed {
        parts: vec![line, text("a.txt\n")],
        separator: "\n".to_owned(),
    };
    assert_eq!(ran, Ok(expected));
}

#[cfg(test)]
proptest! {
    #![proptest_config(ProptestConfig::with_cases(64))]
    /// For any status and output, a run step's answer is its status line - the
    /// words and the status - and the output, and renders as one text did.
    #[test]
    fn run_status_apart(status in any::<i32>(), output in any_text()) {
        let answered = output.clone();
        let mut stand_in = StandIn::with(move |_| Ok(Done::ended(status, answered.clone())));
        let ran = perform(Action::Run, here(Path::new("run.toml")), &inputs(&[("command", "c")]), &mut stand_in)
            .expect("an answer");

        let Supplied::Composed { parts, separator } = &ran else {
            return Err(TestCaseError::fail(format!("not composed: {ran:?}")));
        };
        prop_assert_eq!(separator.as_str(), "\n");
        let [Supplied::Composed { parts: line, separator: space }, printed] = &parts[..] else {
            return Err(TestCaseError::fail(format!("not a status line and an output: {ran:?}")));
        };
        prop_assert_eq!(space.as_str(), " ");
        prop_assert_eq!(line, &vec![text("exit status"), text(&status.to_string())]);
        prop_assert_eq!(printed, &text(&output));

        let rendered = context_of(&ran, &mut IdSource::new()).render().into_owned();
        prop_assert_eq!(rendered, format!("exit status {status}\n{output}"));
        prop_assert_eq!(stand_in.asked(), vec![Asked::Run("c".to_owned())]);
    }
}

/// Text of ASCII and wider characters, quotes, dollar signs and backticks,
/// with every kind of line ending, ending in one or not.
#[cfg(test)]
fn any_text() -> impl Strategy<Value = String> {
    let piece = prop_oneof![
        Just("\n".to_owned()),
        Just("\r\n".to_owned()),
        Just("\r".to_owned()),
        Just("\u{e9}".to_owned()),
        Just("\u{1f600}".to_owned()),
        Just("'\"$`\\".to_owned()),
        "[ -~]{0,8}",
    ];
    prop::collection::vec(piece, 0..16).prop_map(|pieces| pieces.concat())
}

#[cfg(test)]
#[test]
fn text_kept_exactly() {
    let scratch = Scratch::new("performer_text_kept_exactly");
    let sandbox = std::cell::RefCell::new(sandbox(&scratch, &[("work", true)]));
    let record = scratch.path("run.toml");
    let mut runner =
        proptest::test_runner::TestRunner::new(proptest::test_runner::Config::with_cases(8));

    let kept = runner.run(&any_text(), |text| {
        let mut sandbox = sandbox.borrow_mut();
        perform(
            Action::Write,
            here(&record),
            &inputs(&[("path", "work/t.txt"), ("text", &text)]),
            &mut *sandbox,
        )
        .expect("the write performed");
        prop_assert_eq!(
            std::fs::read(scratch.path("work/t.txt")).expect("the file"),
            text.as_bytes()
        );
        let read = perform(
            Action::Read,
            here(&record),
            &inputs(&[("path", "work/t.txt")]),
            &mut *sandbox,
        )
        .expect("the read performed");
        prop_assert_eq!(read, Supplied::Text(text));
        Ok(())
    });

    if let Err(failure) = kept {
        panic!("{failure}");
    }
}

#[cfg(test)]
#[test]
fn path_refused() {
    for action in [Action::Read, Action::Write] {
        for path in [
            "/etc/passwd",
            "\\etc",
            "C:\\x",
            "c:x",
            "work/../../etc",
            "work/..",
            "..\\x",
        ] {
            let mut stand_in = StandIn::answering("x");
            let answer = the_text(perform(
                action,
                here(Path::new("run.toml")),
                &inputs(&[("path", path), ("text", "t")]),
                &mut stand_in,
            ));
            assert!(
                answer.starts_with(&format!("the path {path} was refused")),
                "{answer}"
            );
            assert_eq!(stand_in.asked(), []);
        }

        for path in ["work/a..b", "work/.hidden"] {
            let mut stand_in = StandIn::answering("x");
            perform(
                action,
                here(Path::new("run.toml")),
                &inputs(&[("path", path), ("text", "t")]),
                &mut stand_in,
            )
            .expect("an answer");
            let expected = match action {
                Action::Read => Asked::Read(path.to_owned()),
                _ => Asked::Write(path.to_owned(), "t".to_owned()),
            };
            assert_eq!(stand_in.asked(), [expected]);
        }
    }
}

#[cfg(test)]
#[test]
fn failure_answered_as_text() {
    let scratch = Scratch::new("performer_failure_answered_as_text");
    let mut sandbox = sandbox(&scratch, &[("kept", false)]);
    let record = scratch.path("run.toml");

    let read = the_text(perform(
        Action::Read,
        here(&record),
        &inputs(&[("path", "kept/nowhere.txt")]),
        &mut sandbox,
    ));
    assert!(
        read.starts_with("the read of kept/nowhere.txt failed: ") && read.contains("nowhere.txt"),
        "{read}"
    );
    assert!(
        read.len() > "the read of kept/nowhere.txt failed: ".len(),
        "{read}"
    );

    let write = the_text(perform(
        Action::Write,
        here(&record),
        &inputs(&[("path", "kept/a.txt"), ("text", "t")]),
        &mut sandbox,
    ));
    assert!(
        write.starts_with("the write of kept/a.txt failed: ") && write.contains("Read-only"),
        "{write}"
    );

    let mut stand_in = StandIn::answering("x");
    let unbound = the_text(perform(
        Action::Read,
        here(Path::new("run.toml")),
        &inputs(&[]),
        &mut stand_in,
    ));
    assert_eq!(
        unbound,
        "the read step was not given its path, so nothing was done"
    );
    // A run whose command never ran is one text, with no status in a part of its own.
    for (action, parameter) in [(Action::Read, "path"), (Action::Run, "command")] {
        let nul = the_text(perform(
            action,
            here(Path::new("run.toml")),
            &inputs(&[(parameter, "a\u{0}b")]),
            &mut stand_in,
        ));
        assert!(nul.contains("holds a NUL character"), "{nul}");
    }
    let unbound = the_text(perform(
        Action::Run,
        here(Path::new("run.toml")),
        &inputs(&[]),
        &mut stand_in,
    ));
    assert_eq!(
        unbound,
        "the run step was not given its command, so nothing was done"
    );
    assert_eq!(stand_in.asked(), []);
}

/// What a fixed command is answered with as any run step is.
#[cfg(test)]
fn perform_fixed(
    fixed: &Fixed,
    environment: Environment<'_>,
    inputs: &[(String, Context)],
    container: &mut impl Container,
) -> Result<Supplied, EngineFailure> {
    run_fixed(fixed, false, environment, inputs, container).map(Ran::as_any)
}

/// A fixed command handed `arguments`, `$1` first.
#[cfg(test)]
fn fixed(command: &str, arguments: &[&str]) -> Fixed {
    Fixed {
        command: command.to_owned(),
        arguments: arguments.iter().map(|name| (*name).to_owned()).collect(),
    }
}

#[cfg(test)]
#[test]
fn fixed_command_performed() {
    let scratch = Scratch::new("performer_fixed_command_performed");
    let mut sandbox = sandbox(&scratch, &[("work", true)]);
    let record = scratch.path("run.toml");

    // Given folder first: handed over in the order the entry names them.
    let shown = fixed(r#"printf '[%s]\n' "$@"; exit 4"#, &["pattern", "folder"]);
    let hostile = "x\"; echo INJECTED; $(echo SUB) `echo TICK` -e";
    let ran = perform_fixed(
        &shown,
        here(&record),
        &inputs(&[("folder", "-n"), ("pattern", hostile)]),
        &mut sandbox,
    );
    let line = Supplied::Composed {
        parts: vec![text("exit status"), text("4")],
        separator: " ".to_owned(),
    };
    let expected = Supplied::Composed {
        parts: vec![line, text(&format!("[{hostile}]\n[-n]\n"))],
        separator: "\n".to_owned(),
    };
    assert_eq!(ran, Ok(expected));

    // Any text, quotes and line endings included, arrives as it was given.
    let echoed = fixed(r#"printf '%s' "$1""#, &["value"]);
    let sandbox = std::cell::RefCell::new(sandbox);
    let mut runner =
        proptest::test_runner::TestRunner::new(proptest::test_runner::Config::with_cases(8));
    let kept = runner.run(&any_text(), |value| {
        let ran = perform_fixed(
            &echoed,
            here(&record),
            &inputs(&[("value", &value)]),
            &mut *sandbox.borrow_mut(),
        )
        .expect("the command ran");
        let Supplied::Composed { parts, .. } = &ran else {
            return Err(TestCaseError::fail(format!("not composed: {ran:?}")));
        };
        prop_assert_eq!(&parts[1], &text(&value));
        Ok(())
    });
    if let Err(failure) = kept {
        panic!("{failure}");
    }
}

#[cfg(test)]
#[test]
fn fixed_command_failure_answered_as_text() {
    let grep = fixed(r#"rg -e "$1" -- "$2""#, &["pattern", "folder"]);

    let mut stand_in = StandIn::answering("x");
    let unbound = the_text(perform_fixed(
        &grep,
        here(Path::new("run.toml")),
        &inputs(&[("pattern", "a")]),
        &mut stand_in,
    ));
    assert_eq!(
        unbound,
        "the run step was not given its folder, so nothing was done"
    );
    let nul = the_text(perform_fixed(
        &grep,
        here(Path::new("run.toml")),
        &inputs(&[("pattern", "a"), ("folder", "a\u{0}b")]),
        &mut stand_in,
    ));
    assert_eq!(
        nul,
        "the folder \"a\\0b\" holds a NUL character, which no argument can, so nothing was done"
    );
    assert_eq!(stand_in.asked(), []);

    // A composed input is handed over as its whole rendering.
    let mut source = IdSource::new();
    let note = ContextType::new("note").expect("a type");
    let parts = [
        Context::text(&mut source, note.clone(), "exit status 0").expect("a part"),
        Context::text(&mut source, note.clone(), "src").expect("a part"),
    ];
    let composed = Context::compose(&mut source, note, &parts, "\n").expect("a composition");
    let mut given = inputs(&[("pattern", "a")]);
    given.push(("folder".to_owned(), composed));
    perform_fixed(&grep, here(Path::new("run.toml")), &given, &mut stand_in).expect("an answer");
    assert_eq!(
        stand_in.asked(),
        [Asked::Fixed(
            grep.command.clone(),
            vec!["a".to_owned(), "exit status 0\nsrc".to_owned()]
        )]
    );

    let mut failing = StandIn::failing("the engine is gone");
    assert_eq!(
        perform_fixed(
            &grep,
            here(Path::new("run.toml")),
            &inputs(&[("pattern", "a"), ("folder", ".")]),
            &mut failing
        ),
        Err(EngineFailure {
            message: "the engine is gone".to_owned()
        })
    );
    assert_eq!(
        failing.asked(),
        [Asked::Fixed(
            grep.command.clone(),
            vec!["a".to_owned(), ".".to_owned()]
        )]
    );
}

#[cfg(test)]
#[test]
fn engine_failure_passed() {
    for (action, given) in [
        (Action::Run, [("command", "true")]),
        (Action::Read, [("path", "work/a.txt")]),
    ] {
        let mut stand_in = StandIn::failing("the engine is gone");
        assert_eq!(
            perform(
                action,
                here(Path::new("run.toml")),
                &inputs(&given),
                &mut stand_in
            ),
            Err(EngineFailure {
                message: "the engine is gone".to_owned()
            })
        );
        assert_eq!(stand_in.asked().len(), 1);
    }
}

#[cfg(test)]
#[test]
fn errors_kept_apart() {
    let scratch = Scratch::new("performer_errors_kept_apart");
    let mut sandbox = sandbox(&scratch, &[]);
    let record = scratch.path("run.toml");
    let mut ran = |command: &str, apart: bool| {
        let ran = run_fixed(
            &fixed(command, &["value"]),
            apart,
            here(&record),
            &inputs(&[("value", "a b\"; $(echo SUB)")]),
            &mut sandbox,
        );
        match ran {
            Ok(Ran::Done(done)) => {
                assert_eq!((&done.stopped, &done.lost), (&None, &None), "{command}");
                (done.status, done.output)
            }
            other => panic!("expected the command run, got {other:?}"),
        }
    };

    // Its arguments arrive as they do without, and what it prints is there alone.
    let warning = "echo one; echo 'warning: old' >&2; printf '[%s] %s\\n' \"$1\" \"$0\"";
    let printed = "one\n[a b\"; $(echo SUB)] sh\n".to_owned();
    assert_eq!(ran(warning, true), (0, printed));
    assert!(ran(warning, false).1.contains("warning: old"));
    // Where it fails, what it wrote to standard error follows.
    assert_eq!(
        ran("echo one; echo 'fatal: no' >&2; echo two; exit 4", true),
        (4, "one\ntwo\nfatal: no\n".to_owned())
    );
    let (status, output) = ran("nosuch", true);
    assert_eq!(status, 127);
    assert!(output.contains("nosuch"), "{output}");
    // A process it leaves behind does not hold the step.
    let began = std::time::Instant::now();
    assert_eq!(ran("sleep 30 & echo done", true), (0, "done\n".to_owned()));
    assert!(began.elapsed() < std::time::Duration::from_secs(20));
    assert_eq!(
        ran("ls /tmp", true).1,
        "errors\nout\n",
        "its own files alone"
    );
}
