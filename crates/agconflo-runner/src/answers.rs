//! What a tool's step comes to by what its fixed command came to: its output as any run step's,
//! that output at an ending, or a failure saying why.

use agconflo_lua::{Supplied, Supply};

use crate::performer::{Ran, status_and_output};
use crate::project::Tool;
use crate::sandbox::Done;

/// The most characters of what a command printed that a failure of its step gives, its last ones.
// @The end of what a failed command printed given with its failure,TRACE_ANSWERS_LAST_PRINTED,trace,[],[DEC_TOOL_MUST_SUCCEED]
const LAST_PRINTED: usize = 2000;

/// How a tool's step is settled.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Answer {
    /// This is its output.
    Output(Supplied),
    /// This is its output, reaching this ending.
    At(Supplied, String),
    /// It failed, for this reason.
    Failed(String),
}

impl Answer {
    /// The answer as the script host takes it.
    pub(crate) fn supply(&self) -> Supply<'_> {
        match self {
            Self::Output(supplied) => Supply::Output(supplied),
            Self::At(supplied, ending) => Supply::OutputAt { supplied, ending },
            Self::Failed(reason) => Supply::Failed(reason),
        }
    }
}

/// Whether the step of `tool`, whose node type declares `endings`, goes on from what its command
/// came to, so that a text cannot stand for it: at an ending, or from a list.
pub(crate) fn by_its_command(tool: &Tool, endings: &[String]) -> bool {
    !endings.is_empty() || tool.list.is_some()
}

/// The items of the list `printed`: what stands between each `separator`, one at the very end or
/// else a line end there closing the last item, without those of white space alone.
// @A printed list taken apart at its separators,IMPL_ANSWERS_ITEMS,impl,[CREQ_RUNNER_GIVES_THE_ITEMS_PRINTED],[DEC_TOOL_PRINTS_A_LIST, DEC_BLANK_PIECE_NO_ITEM]
fn items(printed: &str, separator: &str) -> Vec<Supplied> {
    printed
        .strip_suffix(separator)
        .or_else(|| printed.strip_suffix('\n'))
        .unwrap_or(printed)
        .split(separator)
        .filter(|piece| !piece.trim().is_empty())
        .map(|piece| Supplied::Text(piece.to_owned()))
        .collect()
}

/// How the step of `tool`, whose node type declares `endings`, is settled by what its command
/// came to: at the first ending for status 0 and at the second for any other; with what it
/// printed, or failed, where it had to succeed; and as any run step's where neither is said.
// @A tool's step settled by what its command came to,IMPL_ANSWERS_SETTLED,impl,[CREQ_RUNNER_ENDS_A_TOOLS_STEP, CREQ_RUNNER_FAILS_A_TOOL_THAT_HAD_TO_SUCCEED, CREQ_RUNNER_GIVES_ONLY_WHAT_WAS_PRINTED, CREQ_RUNNER_FAILS_A_STEP_WITHOUT_AN_ANSWER],[DEC_TOOL_ENDS_BY_EXIT_STATUS, DEC_TOOL_MUST_SUCCEED, DEC_SUCCEEDED_GIVES_WHAT_WAS_PRINTED, DEC_COMMAND_WITHOUT_AN_ANSWER_FAILS]
pub(crate) fn settled(tool: &Tool, endings: &[String], ran: Ran) -> Answer {
    if endings.is_empty() && !tool.must_succeed {
        return Answer::Output(ran.as_any());
    }
    let named = &tool.node_type;
    let done = match ran {
        Ran::Done(done) => done,
        Ran::Never(why) => {
            return Answer::Failed(format!("the command of the tool {named} never ran: {why}"));
        }
    };
    if let Some(why) = &done.stopped {
        return Answer::Failed(format!(
            "the command of the tool {named} gave no answer: {why}{}",
            last_printed(&done.output)
        ));
    }
    // @A list not whole failing its step,IMPL_ANSWERS_LIST_NOT_WHOLE,impl,[CREQ_RUNNER_FAILS_A_LIST_NOT_WHOLE],[DEC_CUT_LIST_FAILS_ITS_STEP]
    if let (0, Some(_), Some(why)) = (done.status, &tool.list, &done.lost) {
        return Answer::Failed(format!(
            "the list the tool {named} printed may lack items: {why}"
        ));
    }
    let Done { status, output, .. } = done;
    let reached = if status == 0 {
        endings.first()
    } else {
        endings.last()
    };
    match reached {
        Some(ending) => Answer::At(status_and_output(status, output), ending.clone()),
        None if status == 0 => Answer::Output(match &tool.list {
            Some(separator) => Supplied::Composed {
                parts: items(&output, separator),
                separator: separator.clone(),
            },
            None => Supplied::Text(output),
        }),
        None => Answer::Failed(format!(
            "the command of the tool {named} has to succeed and exited with status {status}{}",
            last_printed(&output)
        )),
    }
}

/// What a failure says a command printed: its last characters after a colon and a line end, or
/// that it printed nothing.
fn last_printed(output: &str) -> String {
    let printed = output.trim_end();
    if printed.is_empty() {
        return ", having printed nothing".to_owned();
    }
    let length = printed.chars().count();
    if length <= LAST_PRINTED {
        return format!("; it printed:\n{printed}");
    }
    let last: String = printed.chars().skip(length - LAST_PRINTED).collect();
    format!("; the last {LAST_PRINTED} characters of what it printed:\n{last}")
}

// --- tests -------------------------------------------------------------------
// Bare functions named after their test cases.

#[cfg(test)]
use proptest::prelude::*;

/// The tool `gate`, fixing its command, which has to succeed where `must_succeed` says so.
#[cfg(test)]
fn gate(must_succeed: bool) -> Tool {
    Tool {
        node_type: "gate".to_owned(),
        action: crate::grants::Action::Run,
        fixed: Some(crate::project::Fixed {
            command: "true".to_owned(),
            arguments: Vec::new(),
        }),
        image: None,
        container: crate::project::SHARED_CONTAINER.to_owned(),
        folders: Default::default(),
        secrets: Vec::new(),
        network: false,
        docker: false,
        settings: Vec::new(),
        when: None,
        must_succeed,
        list: None,
    }
}

/// The endings `passed` and `failed`.
#[cfg(test)]
fn two() -> Vec<String> {
    vec!["passed".to_owned(), "failed".to_owned()]
}

/// The reason a step failed for, or a panic naming how it was settled instead.
#[cfg(test)]
fn reason(answer: Answer) -> String {
    match answer {
        Answer::Failed(reason) => reason,
        other => panic!("expected the step to fail, got {other:?}"),
    }
}

#[cfg(test)]
proptest! {
    /// For any status and output of a command that ended, a step ends at the first ending for 0
    /// and at the second for any other, its output any run step's, as is one saying neither; one
    /// that has to succeed gives what was printed alone for 0 and fails for any other.
    #[test]
    fn settled_by_the_exit_status(status in prop_oneof![Just(0), any::<i32>()], output in ".{0,40}") {
        let ran = Ran::Done(Done::ended(status, output.clone()));
        let as_any = ran.clone().as_any();
        let ending = if status == 0 { "passed" } else { "failed" };
        prop_assert_eq!(settled(&gate(false), &two(), ran.clone()), Answer::At(as_any.clone(), ending.to_owned()));
        prop_assert_eq!(settled(&gate(false), &[], ran.clone()), Answer::Output(as_any));
        let had_to = settled(&gate(true), &[], ran);
        if status == 0 {
            prop_assert_eq!(had_to, Answer::Output(Supplied::Text(output)));
        } else {
            let said = reason(had_to);
            prop_assert!(said.starts_with(&format!("the command of the tool gate has to succeed and exited with status {status}")), "{}", said);
            prop_assert!(said.ends_with(output.trim_end()), "{}", said);
        }
    }
}

#[cfg(test)]
#[test]
fn no_answer_fails_the_step() {
    let never = Ran::Never("the pattern holds a NUL character".to_owned());
    let stopped = |status: i32| {
        Ran::Done(Done {
            stopped: Some("it was stopped".to_owned()),
            ..Done::ended(status, "3 of 9 tests\n")
        })
    };
    // Whatever the status it was stopped with, 0 among them.
    for (tool, endings) in [(gate(false), two()), (gate(true), Vec::new())] {
        assert_eq!(
            reason(settled(&tool, &endings, never.clone())),
            "the command of the tool gate never ran: the pattern holds a NUL character"
        );
        for status in [0, 137] {
            assert_eq!(
                reason(settled(&tool, &endings, stopped(status))),
                "the command of the tool gate gave no answer: it was stopped; it printed:\n3 of 9 tests"
            );
        }
    }
    // A tool that goes on from neither is answered as before.
    for ran in [never, stopped(137)] {
        assert_eq!(
            settled(&gate(false), &[], ran.clone()),
            Answer::Output(ran.as_any())
        );
    }
}

#[cfg(test)]
#[test]
fn failure_gives_the_last_printed() {
    let failing = |output: &str| {
        let ran = Ran::Done(Done::ended(7, output));
        reason(settled(&gate(true), &[], ran))
    };
    let named = "the command of the tool gate has to succeed and exited with status 7";
    assert_eq!(failing(""), format!("{named}, having printed nothing"));
    assert_eq!(failing(" \n\n"), format!("{named}, having printed nothing"));
    assert_eq!(
        failing("one\ntwo\n\n"),
        format!("{named}; it printed:\none\ntwo")
    );
    // Counted in characters, a wide one among them, and cut at the start.
    let whole = "\u{e9}".repeat(LAST_PRINTED);
    assert_eq!(failing(&whole), format!("{named}; it printed:\n{whole}"));
    assert_eq!(
        failing(&format!("a{whole}\n")),
        format!("{named}; the last 2000 characters of what it printed:\n{whole}")
    );
}

/// The tool `gate`, printing a list whose items `separator` separates.
#[cfg(test)]
fn listing(separator: &str) -> Tool {
    Tool {
        list: Some(separator.to_owned()),
        ..gate(true)
    }
}

/// What the items of `printed`, separated by `separator`, came to, or a panic naming how the step
/// was settled instead.
#[cfg(test)]
fn listed(printed: &str, separator: &str) -> Vec<String> {
    let ran = Ran::Done(Done::ended(0, printed));
    match settled(&listing(separator), &[], ran) {
        Answer::Output(Supplied::Composed {
            parts,
            separator: joined_by,
        }) if joined_by == separator => parts
            .into_iter()
            .map(|part| match part {
                Supplied::Text(text) => text,
                other => panic!("expected an item a text, got {other:?}"),
            })
            .collect(),
        other => panic!("expected a list joined as printed, got {other:?}"),
    }
}

#[cfg(test)]
proptest! {
    /// Any items not blank, printed with any separator none of them holds, come back exactly and
    /// in order, whether or not a separator or a line end follows the last.
    #[test]
    fn printed_items_come_back(
        given in prop::collection::vec("[a-z\u{e9}'\" ]{0,6}[a-z\u{e9}]", 0..6),
        separator in prop_oneof![Just("\n"), Just("\u{0}"), Just("\n---\n"), Just(", "), Just("|")],
        after in prop_oneof![Just(""), Just("\n"), Just("separator")],
    ) {
        let after = if after == "separator" { separator } else { after };
        let printed = format!("{}{after}", given.join(separator));
        prop_assert_eq!(listed(&printed, separator), given);
    }
}

#[cfg(test)]
#[test]
fn blank_pieces_are_no_items() {
    let none: [&str; 0] = [];
    for printed in ["", "\n", "\n\n", " \n\t\n", "\r\n"] {
        assert_eq!(listed(printed, "\n"), none, "{printed:?}");
    }
    assert_eq!(listed("a\n\n b \n\n", "\n"), ["a", " b "]);
    // A separator of its own: only one line end closes the last item, and its own are kept.
    assert_eq!(
        listed("one\ntwo\n\n---\nthree\n\n", "\n---\n"),
        ["one\ntwo\n", "three\n"]
    );
    assert_eq!(listed("a\n---\nb\n---\n", "\n---\n"), ["a", "b"]);
    assert_eq!(listed("a", "\n---\n"), ["a"]);
}

#[cfg(test)]
#[test]
fn list_not_whole_fails_the_step() {
    let lost = |status: i32| {
        Ran::Done(Done {
            lost: Some("it was cut at the 100 bytes".to_owned()),
            ..Done::ended(status, "a\n[9 bytes cut]\nb\n")
        })
    };
    assert_eq!(
        reason(settled(&listing("\n"), &[], lost(0))),
        "the list the tool gate printed may lack items: it was cut at the 100 bytes"
    );
    // The command's own failure is told first, and what was cut is any other tool's as before.
    assert!(
        reason(settled(&listing("\n"), &[], lost(2)))
            .starts_with("the command of the tool gate has to succeed and exited with status 2")
    );
    assert_eq!(
        settled(&gate(true), &[], lost(0)),
        Answer::Output(Supplied::Text("a\n[9 bytes cut]\nb\n".to_owned()))
    );
    for ran in [
        Ran::Never("nothing".to_owned()),
        Ran::Done(Done {
            stopped: Some("it was stopped".to_owned()),
            ..Done::ended(0, "a\n")
        }),
    ] {
        reason(settled(&listing("\n"), &[], ran));
    }
}
