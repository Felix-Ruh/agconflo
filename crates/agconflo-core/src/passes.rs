//! Whole runs of workflows whose loops follow one another, are gone back to from several forks
//! and have their exits joined: what each activation is given, in any order the instances are
//! written in and from any record of the run.

use std::collections::{BTreeMap, HashMap};
use std::convert::Infallible;

use proptest::prelude::*;

use crate::clock::{sets_made, told_asking};
use crate::workflow::{context_type, definition, ending_at, ending_on, instance, node_type};
use crate::{
    Arguments, Context, ContextId, IdSource, NodeInstance, Run, RunEnding, Step,
    WorkflowDefinition, validate_wiring,
};

/// The workflow of `instances`, each of a node type of its own named as it, taking a note for each
/// parameter it binds and routing where it declares branches; its output is `end`'s.
fn wired(instances: Vec<NodeInstance>, end: &str) -> WorkflowDefinition {
    let node_types = instances
        .iter()
        .map(|instance| {
            let required: Vec<(&str, &str)> = instance
                .bindings
                .iter()
                .map(|binding| (binding.parameter.as_str(), "note"))
                .collect();
            let declared = node_type(&instance.name, &required, "note");
            if instance.branches.is_empty() {
                declared
            } else {
                declared.routing()
            }
        })
        .collect();
    definition(node_types, instances, &[end])
}

/// An instance named `name`, reading the output of each of `sources` as `a`, `b` and on.
fn step(name: &str, sources: &[&str]) -> NodeInstance {
    let bindings: Vec<(&str, &str)> = ["a", "b", "c", "d"]
        .into_iter()
        .zip(sources.iter().copied())
        .collect();
    instance(name, name, &bindings)
}

/// A router named `name` reading `source` as `v`, declaring `branches`.
fn fork(name: &str, source: &str, branches: &[(&str, &[&str])]) -> NodeInstance {
    instance(name, name, &[("v", source)]).branching(branches)
}

/// `workflow`, the node type of `name` ending at `endings`.
fn ending_in(mut workflow: WorkflowDefinition, name: &str, endings: &[&str]) -> WorkflowDefinition {
    for declared in &mut workflow.node_types {
        if declared.name == name {
            *declared = declared.clone().ending_in(endings);
        }
    }
    workflow
}

/// What a run is given to do: the branch each router takes and the ending each step with several
/// reaches on each of its passes, and the items each list step lists on each of its.
#[derive(Clone, Debug, Default)]
struct Played {
    routes: HashMap<String, Vec<usize>>,
    lists: HashMap<String, Vec<Vec<&'static str>>>,
}

impl Played {
    fn routing(routes: &[(&str, &[usize])]) -> Self {
        let routes = routes
            .iter()
            .map(|&(router, taken)| (router.to_owned(), taken.to_vec()))
            .collect();
        Self {
            routes,
            ..Self::default()
        }
    }

    fn listing(mut self, list: &str, items: &[&[&'static str]]) -> Self {
        let items = items.iter().map(|items| items.to_vec()).collect();
        self.lists.insert(list.to_owned(), items);
        self
    }
}

/// One activation or gathering of a run: its instance, which of the instance's own it is, each
/// input's identifier and text, what it made and the branch it took.
#[derive(Clone, Debug)]
struct Act {
    instance: String,
    pass: usize,
    inputs: Vec<(ContextId, String)>,
    made: Option<ContextId>,
    took: Option<usize>,
}

impl Act {
    /// The activation as a line: its instance and the texts it was given.
    fn said(&self) -> String {
        let given: Vec<&str> = self.inputs.iter().map(|(_, text)| text.as_str()).collect();
        format!("{}({})", self.instance, given.join(", "))
    }
}

/// `run` taken on to its end, each step making a text of its name and its pass, as `played` says;
/// `acts` are those done before, and `records` gets the run's record before each step.
fn go_on(
    workflow: &WorkflowDefinition,
    mut run: Run<'_, Infallible>,
    mut source: IdSource,
    played: &Played,
    mut acts: Vec<Act>,
    records: &mut Vec<String>,
) -> (Vec<Act>, RunEnding<Infallible>) {
    loop {
        records.push(run.record(&source));
        assert!(
            acts.len() < 2000,
            "a run whose routers leave their loops ends"
        );
        let step = run.step();
        let name = match &step {
            Step::Ended(_) => String::new(),
            Step::Gather(instance) => instance.clone(),
            Step::Activate(activation) => activation.instance().to_owned(),
        };
        let pass = acts.iter().filter(|act| act.instance == name).count();
        let mut act = Act {
            instance: name.clone(),
            pass,
            inputs: Vec::new(),
            made: None,
            took: None,
        };
        match step {
            Step::Ended(ending) => return (acts, ending),
            Step::Gather(_) => run.gather(&mut source).expect("due"),
            Step::Activate(activation) => {
                act.inputs = activation
                    .inputs()
                    .iter()
                    .map(|(_, given)| (given.id(), given.render().into_owned()))
                    .collect();
                if activation.output().is_none() {
                    let routes = played.routes.get(&name).map_or(&[][..], Vec::as_slice);
                    let taken = routes.get(pass).copied();
                    act.took = taken;
                    let declared = workflow.instances.iter().find(|node| node.name == name);
                    let named = declared
                        .zip(taken)
                        .map(|(node, taken)| node.branches[taken].instances.clone());
                    run.routed(named.unwrap_or_default()).expect("a branch");
                } else {
                    let made = match played.lists.get(&name) {
                        Some(lists) => {
                            let items = lists.get(pass).map_or(&[][..], Vec::as_slice);
                            let items: Vec<Context> = items
                                .iter()
                                .map(|&item| note(&mut source, item.to_owned()))
                                .collect();
                            Context::compose(&mut source, context_type("note"), &items, "+")
                                .expect("a fresh source issues")
                        }
                        None => note(&mut source, format!("{name}{pass}")),
                    };
                    act.made = Some(made.id());
                    let declared = workflow.node_types.iter().find(|node| node.name == name);
                    let endings = declared.map_or(&[][..], |declared| declared.endings.as_slice());
                    if endings.is_empty() {
                        run.produced(made).expect("of the declared type");
                    } else {
                        let reached = played.routes[&name][pass];
                        act.took = Some(reached);
                        run.produced_ending(made, &endings[reached])
                            .expect("a declared ending");
                    }
                }
            }
        }
        acts.push(act);
    }
}

/// A note of `text`.
fn note(source: &mut IdSource, text: String) -> Context {
    Context::text(source, context_type("note"), text).expect("a fresh source issues")
}

/// `workflow` run from its start as `played` says, with the record before each step; each parameter
/// taking the workflow's argument is given a list of `p` and `q`.
fn play(
    workflow: &WorkflowDefinition,
    played: &Played,
) -> (Vec<Act>, RunEnding<Infallible>, Vec<String>) {
    let mut source = IdSource::new();
    let mut arguments = Arguments::new();
    for instance in &workflow.instances {
        for binding in instance.bindings.iter().filter(|binding| binding.argument) {
            let items = ["p", "q"].map(|item| note(&mut source, item.to_owned()));
            let list = Context::compose(&mut source, context_type("note"), &items, "+")
                .expect("a fresh source issues");
            arguments = arguments.supply(&instance.name, &binding.parameter, list);
        }
    }
    let run = Run::start(workflow, arguments, None, &mut source)
        .unwrap_or_else(|refused| panic!("{refused}"));
    let mut records = Vec::new();
    let (acts, ending) = go_on(workflow, run, source, played, Vec::new(), &mut records);
    (acts, ending, records)
}

/// The activations of `acts` as lines, sorted.
fn sorted(acts: &[Act]) -> Vec<String> {
    let mut lines: Vec<String> = acts.iter().map(Act::said).collect();
    lines.sort();
    lines
}

/// `workflow` is sound, and run as `played` says activates `expected` in that order; written in the
/// reverse order each step runs on the same; and each record of the run goes on as it did.
fn holds(workflow: &WorkflowDefinition, played: &Played, expected: &[&str]) {
    assert_eq!(validate_wiring(workflow), Vec::new());
    let (acts, ending, records) = play(workflow, played);
    let lines: Vec<String> = acts.iter().map(Act::said).collect();
    assert_eq!(lines, expected);
    assert!(completed(&ending), "{ending:?}");

    let mut reversed = workflow.clone();
    reversed.instances.reverse();
    let (again, ending, _) = play(&reversed, played);
    assert_eq!(
        beside(&again, &acts),
        beside(&acts, &again),
        "written in the reverse order"
    );
    assert!(completed(&ending), "{ending:?}");

    goes_on_from_each_record(workflow, played, &acts, &records);
}

/// Whether a run ended at its output or an ending of its workflow.
fn completed(ending: &RunEnding<Infallible>) -> bool {
    matches!(
        ending,
        RunEnding::Completed(_) | RunEnding::CompletedAt { .. }
    )
}

/// The activations of `acts` as lines, sorted, of the instances that ran among `others` too: a run
/// stops at its end, before or after a step nothing on the way to it reads.
fn beside(acts: &[Act], others: &[Act]) -> Vec<String> {
    let mut both = acts.to_vec();
    both.retain(|act| others.iter().any(|other| other.instance == act.instance));
    sorted(&both)
}

/// Each of `records`, taken before each of `acts`, resumes to the rest of them.
fn goes_on_from_each_record(
    workflow: &WorkflowDefinition,
    played: &Played,
    acts: &[Act],
    records: &[String],
) {
    let lines: Vec<String> = acts.iter().map(Act::said).collect();
    for (done, record) in records.iter().enumerate() {
        let (run, source) = Run::resume(workflow, record)
            .unwrap_or_else(|refused| panic!("record {done}: {refused:?}"));
        let before = acts[..done].to_vec();
        let (resumed, _) = go_on(workflow, run, source, played, before, &mut Vec::new());
        let resumed: Vec<String> = resumed.iter().map(Act::said).collect();
        assert_eq!(resumed, lines, "resumed from record {done}");
    }
}

/// A loop of `drafter`, given `entry` and what goes round, and the router `router` sending it back
/// or on to `next`.
fn round(drafter: &str, entry: NodeInstance, router: &str, next: &[&str]) -> [NodeInstance; 2] {
    [
        entry.taking("back", router, "v").first("back", "-"),
        fork(router, drafter, &[("again", &[drafter]), ("on", next)]),
    ]
}

#[test]
fn loops_in_a_row_run() {
    // A loop of three passes, one of two entered on its exit, and a step after that one's.
    let mut instances = vec![step("last", &[]).taking("a", "r2", "v")];
    instances.extend(round("one", step("one", &[]), "r1", &["two"]));
    let two = step("two", &[]).taking("a", "r1", "v");
    instances.extend(round("two", two, "r2", &["last"]));
    holds(
        &wired(instances, "last"),
        &Played::routing(&[("r1", &[0, 0, 1]), ("r2", &[0, 1])]),
        &[
            "one(-)",
            "r1(one0)",
            "one(one0)",
            "r1(one1)",
            "one(one1)",
            "r1(one2)",
            "two(one2, -)",
            "r2(two0)",
            "two(one2, two0)",
            "r2(two1)",
            "last(two1)",
        ],
    );
}

#[test]
fn exits_of_loops_read_beside_each_other() {
    // Three loops in a row: `both` reads the first's exit and the last's, `note` the first's draft
    // of the pass it was left on, and the third loop's own drafter that draft as well.
    let mut instances = vec![
        step("both", &["note"])
            .taking("b", "r1", "v")
            .taking("c", "r3", "v"),
        step("note", &["one"]).taking("b", "r3", "v"),
    ];
    instances.extend(round("one", step("one", &[]), "r1", &["two", "both"]));
    let two = step("two", &[]).taking("a", "r1", "v");
    instances.extend(round("two", two, "r2", &["three"]));
    let three = step("three", &["one"]).taking("b", "r2", "v");
    instances.extend(round("three", three, "r3", &["both", "note"]));
    holds(
        &wired(instances, "both"),
        &Played::routing(&[("r1", &[0, 1]), ("r2", &[1]), ("r3", &[0, 1])]),
        &[
            "one(-)",
            "r1(one0)",
            "one(one0)",
            "r1(one1)",
            "two(one1, -)",
            "r2(two0)",
            "three(one1, two0, -)",
            "r3(three0)",
            "three(one1, two0, three0)",
            "r3(three1)",
            "note(one1, three1)",
            "both(note0, one1, three1)",
        ],
    );
}

#[test]
fn several_ways_back_run() {
    // An edit gone back to from two forks and from a step behind a third, `asked` standing for a
    // person's: on each pass after the first it is given what that way made.
    let workflow = wired(
        vec![
            instance("edit", "edit", &[("a", "task")])
                .either(
                    "back",
                    &[("built", Some("v")), ("review", Some("v")), ("hint", None)],
                )
                .first("back", "-"),
            step("task", &[]),
            fork("built", "edit", &[("no", &["edit"]), ("yes", &["look"])]),
            step("look", &[]).taking("a", "built", "v"),
            fork("review", "look", &[("no", &["edit"]), ("yes", &["asked"])]),
            instance("asked", "asked", &[])
                .taking("v", "review", "v")
                .branching(&[("change", &["hint"]), ("fine", &["done"])]),
            step("hint", &[]).taking("a", "asked", "v"),
            step("done", &[]).taking("a", "asked", "v"),
        ],
        "done",
    );
    holds(
        &workflow,
        &Played::routing(&[
            ("built", &[0, 1, 1, 0, 1]),
            ("review", &[0, 1, 1]),
            ("asked", &[0, 1]),
        ]),
        &[
            "task()",
            "edit(task0, -)",
            "built(edit0)",
            "edit(task0, edit0)",
            "built(edit1)",
            "look(edit1)",
            "review(look0)",
            "edit(task0, look0)",
            "built(edit2)",
            "look(edit2)",
            "review(look1)",
            "asked(look1)",
            "hint(look1)",
            "edit(task0, hint0)",
            "built(edit3)",
            "edit(task0, edit3)",
            "built(edit4)",
            "look(edit4)",
            "review(look2)",
            "asked(look2)",
            "done(look2)",
        ],
    );
}

#[test]
fn exits_joined_run() {
    // Two loops in a row, each left well or badly: `wrong` reads whichever was left badly, and
    // `report` that or the good exit of the second.
    let mut instances = vec![
        instance("report", "report", &[]).either("a", &[("wrong", None), ("r2", Some("v"))]),
        instance("wrong", "wrong", &[]).either("a", &[("r1", Some("v")), ("r2", Some("v"))]),
    ];
    instances.extend(round("one", step("one", &[]), "r1", &["two"]));
    let two = step("two", &[]).taking("a", "r1", "v");
    instances.extend(round("two", two, "r2", &["report"]));
    for instance in &mut instances {
        if !instance.branches.is_empty() {
            instance.branches.push(crate::Branch {
                name: "bad".to_owned(),
                instances: vec!["wrong".to_owned()],
            });
        }
    }
    let workflow = wired(instances, "report");
    let ways: [(&[usize], &[usize], &[&str]); 3] = [
        (
            &[0, 2],
            &[],
            &[
                "one(-)",
                "r1(one0)",
                "one(one0)",
                "r1(one1)",
                "wrong(one1)",
                "report(wrong0)",
            ],
        ),
        (
            &[1],
            &[0, 2],
            &[
                "one(-)",
                "r1(one0)",
                "two(one0, -)",
                "r2(two0)",
                "two(one0, two0)",
                "r2(two1)",
                "wrong(two1)",
                "report(wrong0)",
            ],
        ),
        (
            &[1],
            &[1],
            &[
                "one(-)",
                "r1(one0)",
                "two(one0, -)",
                "r2(two0)",
                "report(two0)",
            ],
        ),
    ];
    for (first, second, expected) in ways {
        let played = Played::routing(&[("r1", first), ("r2", second)]);
        holds(&workflow, &played, expected);
    }
}

#[test]
fn exit_met_beside_each_pass_of_its_loop() {
    // `log` reads on every pass the draft sent back or, on the last, what a step after the exit made
    // of it: it is on the loop's passes, that step's among them.
    let workflow = wired(
        vec![
            instance("log", "log", &[]).either("a", &[("r", Some("v")), ("final", None)]),
            step("one", &[]).taking("back", "r", "v").first("back", "-"),
            fork("r", "one", &[("again", &["one", "log"]), ("on", &["kept"])]),
            step("kept", &[]).taking("a", "r", "v"),
            step("final", &["kept"]),
            step("last", &["log", "final"]),
        ],
        "last",
    );
    holds(
        &workflow,
        &Played::routing(&[("r", &[0, 0, 1])]),
        &[
            "one(-)",
            "r(one0)",
            "log(one0)",
            "one(one0)",
            "r(one1)",
            "log(one1)",
            "one(one1)",
            "r(one2)",
            "kept(one2)",
            "final(kept0)",
            "log(final0)",
            "last(log2, final0)",
        ],
    );
}

#[test]
fn joined_exits_of_a_loop_go_back_round_it() {
    // `wrong` reads the bad exits of two forks of a loop's body and leads back to its head: on a
    // pass both forks were passed well it does not run, and on the next it runs again.
    let workflow = wired(
        vec![
            step("last", &[]).taking("a", "more", "v"),
            instance("wrong", "wrong", &[])
                .either("a", &[("tests", Some("v")), ("look", Some("v"))]),
            instance("edit", "edit", &[])
                .either("back", &[("wrong", None), ("more", Some("v"))])
                .first("back", "-"),
            fork("tests", "edit", &[("bad", &["wrong"]), ("good", &["look"])]),
            instance("look", "look", &[])
                .taking("v", "tests", "v")
                .branching(&[("bad", &["wrong"]), ("good", &["more"])]),
            instance("more", "more", &[])
                .taking("v", "look", "v")
                .branching(&[("again", &["edit"]), ("done", &["last"])]),
        ],
        "last",
    );
    holds(
        &workflow,
        &Played::routing(&[
            ("tests", &[1, 1, 0, 1]),
            ("look", &[0, 1, 1]),
            ("more", &[0, 1]),
        ]),
        &[
            "edit(-)",
            "tests(edit0)",
            "look(edit0)",
            "wrong(edit0)",
            "edit(wrong0)",
            "tests(edit1)",
            "look(edit1)",
            "more(edit1)",
            "edit(edit1)",
            "tests(edit2)",
            "wrong(edit2)",
            "edit(wrong1)",
            "tests(edit3)",
            "look(edit3)",
            "more(edit3)",
            "last(edit3)",
        ],
    );
}

/// A loop in rounds entered on `entry`: a list step, a step taking it in at most `cap` rounds, and
/// the way back, each named after `name`.
fn rounds(name: &str, entry: NodeInstance, cap: u64) -> [NodeInstance; 2] {
    let list = entry.name.clone();
    let mut look = instance(name, name, &[("item", &list)]).each("item");
    look.bindings[0].rounds = Some(cap);
    let mut entry = entry;
    let back = instance("", "", &[("back", name)]).first("back", "-");
    entry.bindings.extend(back.bindings);
    [entry, look]
}

#[test]
fn rounds_entered_on_a_branch_run() {
    // Rounds entered on one branch of a fork, their result met with the other branch's.
    let mut instances = vec![
        instance("record", "record", &[]).either("a", &[("look", None), ("other", None)]),
        step("ask", &[]),
        fork("way", "ask", &[("find", &["list"]), ("try", &["other"])]),
        step("other", &[]).taking("a", "way", "v"),
    ];
    instances.extend(rounds("look", step("list", &[]).taking("a", "way", "v"), 5));
    let workflow = wired(instances, "record");
    let found = Played::routing(&[("way", &[0])]).listing("list", &[&["x", "y"], &["z"]]);
    holds(
        &workflow,
        &found,
        &[
            "ask()",
            "way(ask0)",
            "list(ask0, -)",
            "look(x)",
            "look(y)",
            "look()",
            "list(ask0, look0+look1)",
            "look(z)",
            "look()",
            "list(ask0, look0+look1+look3)",
            "record(look0+look1+look3)",
        ],
    );
    let tried = Played::routing(&[("way", &[1])]);
    holds(
        &workflow,
        &tried,
        &["ask()", "way(ask0)", "other(ask0)", "record(other0)"],
    );
}

#[test]
fn rounds_beside_each_other_after_an_exit_run() {
    // Four loops in rounds side by side on a loop's exit, all read by a step itself on a loop.
    let mut instances = Vec::new();
    let lists = ["l1", "l2", "l3", "l4"];
    instances.extend(round("one", step("one", &[]), "r1", &lists));
    for (list, look) in lists.into_iter().zip(["f1", "f2", "f3", "f4"]) {
        instances.extend(rounds(look, step(list, &[]).taking("a", "r1", "v"), 3));
    }
    let two = step("two", &["f1", "f2", "f3", "f4"]);
    instances.extend(round("two", two, "r2", &["last"]));
    instances.push(step("last", &[]).taking("a", "r2", "v"));
    let mut played = Played::routing(&[("r1", &[0, 1]), ("r2", &[0, 1])]);
    for list in lists {
        played = played.listing(list, &[&["x"]]);
    }
    holds(
        &wired(instances, "last"),
        &played,
        &[
            "one(-)",
            "r1(one0)",
            "one(one0)",
            "r1(one1)",
            "l1(one1, -)",
            "f1(x)",
            "f1()",
            "l1(one1, f10)",
            "l2(one1, -)",
            "f2(x)",
            "f2()",
            "l2(one1, f20)",
            "l3(one1, -)",
            "f3(x)",
            "f3()",
            "l3(one1, f30)",
            "l4(one1, -)",
            "f4(x)",
            "f4()",
            "l4(one1, f40)",
            "two(f10, f20, f30, f40, -)",
            "r2(two0)",
            "two(f10, f20, f30, f40, two0)",
            "r2(two1)",
            "last(two1)",
        ],
    );
}

#[test]
fn list_taken_in_the_body_of_a_later_loop() {
    // The second loop's body lists items and takes them part by part, on each of its passes.
    let mut instances = Vec::new();
    instances.extend(round("one", step("one", &[]), "r1", &["list"]));
    instances.push(
        step("list", &[])
            .taking("a", "r1", "v")
            .taking("back", "r2", "v")
            .first("back", "-"),
    );
    instances.push(instance("each", "each", &[("item", "list")]).each("item"));
    instances.push(fork(
        "r2",
        "each",
        &[("again", &["list"]), ("on", &["last"])],
    ));
    instances.push(step("last", &[]).taking("a", "r2", "v"));
    holds(
        &wired(instances, "last"),
        &Played::routing(&[("r1", &[0, 1]), ("r2", &[0, 1])])
            .listing("list", &[&["x", "y"], &["z"]]),
        &[
            "one(-)",
            "r1(one0)",
            "one(one0)",
            "r1(one1)",
            "list(one1, -)",
            "each(x)",
            "each(y)",
            "each()",
            "r2(each0+each1)",
            "list(one1, each0+each1)",
            "each(z)",
            "each()",
            "r2(each3)",
            "last(each3)",
        ],
    );
}

#[test]
fn orders_across_an_exit_kept() {
    // On each pass of the second loop `two` comes after `log`, which the first loop runs on every
    // pass of its own, written first to run late: it waits for the one of that loop's last pass.
    let mut instances = Vec::new();
    let two = step("two", &[]).taking("a", "r1", "v");
    instances.extend(round("two", two.coming_after(&["log"]), "r2", &["last"]));
    instances.extend(round("one", step("one", &[]), "r1", &["two"]));
    instances.push(step("log", &["one"]));
    instances.push(step("last", &[]).taking("a", "r2", "v"));
    holds(
        &wired(instances, "last"),
        &Played::routing(&[("r1", &[0, 1]), ("r2", &[0, 1])]),
        &[
            "one(-)",
            "r1(one0)",
            "one(one0)",
            "r1(one1)",
            "log(one0)",
            "log(one1)",
            "two(one1, -)",
            "r2(two0)",
            "two(one1, two0)",
            "r2(two1)",
            "last(two1)",
        ],
    );
}

#[test]
fn exits_read_on_each_pass_of_a_later_loop() {
    // `beside`, off the second loop, reads its drafter on each pass and a fork's exit: it waits for
    // that exit, though the drafter does not.
    let mut instances = vec![
        step("beside", &["two"]).taking("b", "way", "v"),
        step("ask", &["late"]),
        step("late", &["early"]),
        step("early", &[]),
        fork("way", "ask", &[("yes", &["beside"]), ("no", &[])]),
    ];
    instances.extend(round("two", step("two", &[]), "r2", &["last"]));
    instances.push(step("last", &["beside"]).taking("b", "r2", "v"));
    let workflow = wired(instances, "last");
    assert_eq!(validate_wiring(&workflow), Vec::new());
    let played = Played::routing(&[("way", &[0]), ("r2", &[0, 0, 1])]);
    holds(
        &workflow,
        &played,
        &[
            "early()",
            "late(early0)",
            "ask(late0)",
            "way(ask0)",
            "two(-)",
            "beside(two0, ask0)",
            "r2(two0)",
            "two(two0)",
            "beside(two1, ask0)",
            "r2(two1)",
            "two(two1)",
            "beside(two2, ask0)",
            "r2(two2)",
            "last(beside2, two2)",
        ],
    );
}

#[test]
fn first_context_read_on_the_loops_first_pass_alone() {
    // `late` is on a branch the loop takes on its second pass and `after` on its exit: each reads
    // what went round before the pass it is on, neither the first context of the first pass.
    let workflow = wired(
        vec![
            step("one", &[]).taking("back", "r", "v").first("back", "-"),
            fork(
                "r",
                "one",
                &[
                    ("again", &["one", "late", "after"]),
                    ("mark", &["one", "late", "after", "seen"]),
                    ("on", &["end"]),
                ],
            ),
            step("late", &["seen"])
                .taking("b", "r", "v")
                .first("b", "-"),
            step("seen", &[]).taking("a", "r", "v"),
            step("end", &[]).taking("a", "r", "v"),
            step("after", &["end"])
                .taking("b", "r", "v")
                .first("b", "-"),
        ],
        "after",
    );
    holds(
        &workflow,
        &Played::routing(&[("r", &[0, 1, 2])]),
        &[
            "one(-)",
            "r(one0)",
            "one(one0)",
            "r(one1)",
            "one(one1)",
            "r(one2)",
            "seen(one1)",
            "late(seen0, one0)",
            "end(one2)",
            "after(end0, one1)",
        ],
    );
}

/// A loop of `one` and `r`, whose exit is read by `end`, then whatever `more` adds, ending at
/// `last`; `named` are the instances every branch of `r` names beside its own.
fn left(more: Vec<NodeInstance>, named: &[&str]) -> WorkflowDefinition {
    let again = [&["one"], named].concat();
    let on = [&["end"], named].concat();
    let mut instances = vec![
        step("one", &[]).taking("back", "r", "v").first("back", "-"),
        fork(
            "r",
            "one",
            &[("again", &again), ("on", &on), ("stop", &["stopped"])],
        ),
        step("end", &[]).taking("a", "r", "v"),
        step("stopped", &[]).taking("a", "r", "v"),
    ];
    instances.extend(more);
    wired(instances, "last")
}

#[test]
fn exit_beside_passes_its_loop_drives_refused() {
    // `history` reads every draft back, a first context before them, so it has one pass more than
    // the loop: none of them is the exit's, and `last` has no pass to read both on.
    let history = step("history", &[]).taking("a", "r", "v").first("a", "-");
    let last = step("last", &["end", "history"]);
    let workflow = left(vec![history, last], &["history"]);
    let defects = validate_wiring(&workflow);
    assert_eq!(unpaired(&workflow), ["last"]);
    assert_eq!(
        defects[0].to_string(),
        "the inputs of 'last' come on passes no one of which encloses the others, so no activation of it could be given one pass's contexts: 'a' on the passes on which 'r' takes 'on', 'b' on a first context declared, then the passes on which 'r' takes 'again' or 'on'"
    );

    // The control: read by itself, on each of its passes, the last of them as many as the drafts.
    let history = step("history", &[]).taking("a", "r", "v").first("a", "-");
    let workflow = left(vec![history, step("last", &["end"])], &["history"]);
    assert_eq!(validate_wiring(&workflow), Vec::new());
}

#[test]
fn inputs_parted_loops_further_up_refused() {
    // `last` reads the exit `stop` of the first loop beside the exit of a loop entered only where
    // that one is left the other way: no run makes both.
    let mut more = vec![
        step("last", &["stopped", "done"]),
        step("done", &[]).taking("a", "r2", "v"),
    ];
    more.extend(round("two", step("two", &["end"]), "r2", &["done"]));
    let workflow = left(more.clone(), &[]);
    assert_eq!(unpaired(&workflow), ["last"]);
    assert_eq!(
        validate_wiring(&workflow)[0].to_string(),
        "the inputs of 'last' come on passes no one of which encloses the others, so no activation of it could be given one pass's contexts: 'a' on the passes on which 'r' takes 'stop', 'b' on the passes on which 'r2' takes 'on'; no one route of 'r' leads to them all"
    );

    // The controls: either of them, and both exits the run does take.
    more[0] = instance("last", "last", &[]).either("a", &[("stopped", None), ("done", None)]);
    assert_eq!(validate_wiring(&left(more.clone(), &[])), Vec::new());
    more[0] = step("last", &["end", "done"]);
    assert_eq!(validate_wiring(&left(more, &[])), Vec::new());
}

#[test]
fn loop_inside_a_loop_refused() {
    // `two` is entered on each pass of the first loop, whose router reads what the second leaves:
    // the second would have to start again, which a first context cannot say.
    let mut instances = vec![
        step("one", &[]).taking("back", "r", "v").first("back", "-"),
        instance("r", "r", &[])
            .taking("v", "r2", "v")
            .branching(&[("again", &["one"]), ("on", &["last"])]),
        step("last", &[]).taking("a", "r", "v"),
    ];
    instances.extend(round("two", step("two", &["one"]), "r2", &["r"]));
    assert_eq!(unpaired(&wired(instances.clone(), "last")), ["two"]);

    // Gone back to by both routers as one loop, it is one.
    instances.truncate(3);
    instances.extend([
        step("two", &["one"]),
        fork("r2", "two", &[("again", &["one"]), ("on", &["r"])]),
    ]);
    instances[0] = instance("one", "one", &[])
        .either("back", &[("r", Some("v")), ("r2", Some("v"))])
        .first("back", "-");
    assert_eq!(validate_wiring(&wired(instances, "last")), Vec::new());
}

#[test]
fn ways_back_one_pass_could_both_take_refused() {
    // Two forks side by side on one draft, each going back to it: on a pass both could.
    let workflow = |second: &str| {
        wired(
            vec![
                instance("edit", "edit", &[])
                    .either("back", &[("built", Some("v")), ("read", Some("v"))])
                    .first("back", "-"),
                fork("built", "edit", &[("no", &["edit"]), ("yes", &["next"])]),
                step("next", &[]).taking("a", "built", "v"),
                fork("read", second, &[("no", &["edit"]), ("yes", &["last"])]),
                step("last", &["next"]).taking("b", "read", "v"),
            ],
            "last",
        )
    };
    let defects = validate_wiring(&workflow("edit"));
    let said: Vec<String> = defects.iter().map(ToString::to_string).collect();
    assert_eq!(
        said,
        [
            "'back' of the node 'edit' is given whichever of its sources was made on a pass, and they are not all made on branches of one router: the input 'v' of 'built' on the passes on which 'built' takes 'no', the input 'v' of 'read' on the passes on which 'read' takes 'no'"
        ]
    );
    // The control: the second fork behind the first.
    assert_eq!(validate_wiring(&workflow("next")), Vec::new());
}

#[test]
fn branch_leading_to_no_end_refused() {
    // `wrong` reads the bad exits of two forks. A third branch of the second leads to `aside`,
    // which nothing reads: a run taking it could only stop there.
    let workflow = |read: &[&str]| {
        let mut instances = vec![
            step("task", &[]),
            fork("one", "task", &[("bad", &["wrong"]), ("good", &["look"])]),
            step("look", &[]).taking("a", "one", "v"),
            fork(
                "two",
                "look",
                &[
                    ("bad", &["wrong"]),
                    ("good", &["done"]),
                    ("odd", &["aside"]),
                ],
            ),
            step("done", &[]).taking("a", "two", "v"),
            step("aside", &[]).taking("a", "two", "v"),
            instance("wrong", "wrong", &[]).either("a", &[("one", Some("v")), ("two", Some("v"))]),
        ];
        instances.extend(read.iter().map(|&reader| step(reader, &["aside"])));
        let ends: Vec<(&str, &str)> = ["done", "wrong"]
            .into_iter()
            .chain(read.iter().copied())
            .map(|end| (end, end))
            .collect();
        ending_at(wired(instances, "done"), &ends)
    };
    let said: Vec<String> = validate_wiring(&workflow(&[]))
        .iter()
        .map(ToString::to_string)
        .collect();
    assert_eq!(
        said,
        [
            "'a' of the node 'wrong' is given whichever of its sources was made on a pass, and the branch 'odd' of the router 'two' makes none of them and leads to no end of the workflow: the input 'v' of 'one' on the passes on which 'one' takes 'bad', the input 'v' of 'two' on the passes on which 'two' takes 'bad'"
        ]
    );
    // The controls: the branch leading to an end of its own; and `wrong` reading the task as well
    // and those exits otherwise, which has a pass on that branch too.
    assert_eq!(validate_wiring(&workflow(&["odd"])), Vec::new());
    let mut read_otherwise = workflow(&[]);
    let wrong = &mut read_otherwise.instances[6];
    *wrong = wrong.clone().otherwise("a", "=");
    wrong
        .bindings
        .extend(instance("", "", &[("b", "task")]).bindings);
    read_otherwise.node_types[6] = node_type("wrong", &[("a", "note"), ("b", "note")], "note");
    assert_eq!(validate_wiring(&read_otherwise), Vec::new());
    // With `wrong` no ending, its pass on that branch leads to none either.
    read_otherwise.endings.retain(|end| end.instance == "done");
    let again: Vec<String> = validate_wiring(&read_otherwise)
        .iter()
        .map(ToString::to_string)
        .collect();
    assert_eq!(again, said);
}

#[test]
fn ending_a_list_goes_on_at_no_branch_left_out() {
    // `wrong` reads what each ending `judge` stops or goes through its list at came to, or `note`.
    // What ended at `broken` came to the first: with the list going on there, nothing is left out.
    let mut wrong = instance("wrong", "wrong", &[])
        .either("a", &[("judge", None), ("judge", None), ("note", None)]);
    wrong.bindings[0].ending = Some("kept".to_owned());
    wrong.bindings[0].alternatives[0].ending = Some("unreadable".to_owned());
    let workflow = |judge: NodeInstance| {
        let instances = vec![
            step("task", &[]),
            fork("way", "task", &[("judged", &["items"]), ("not", &["note"])]),
            step("items", &[]).taking("a", "way", "v"),
            step("note", &[]).taking("a", "way", "v"),
            judge,
            wrong.clone(),
            step("aside", &[]).at_ending("a", "judge", "broken"),
        ];
        let endings = &["kept", "broken", "unreadable"];
        ending_in(wired(instances, "wrong"), "judge", endings)
    };
    let judge = instance("judge", "judge", &[("item", "items")]);
    let going_on = judge.clone().going_on("item", &["broken"]);
    assert_eq!(validate_wiring(&workflow(going_on)), Vec::new());
    // The control: a list stopped there leads to `aside` alone, which ends nothing.
    let said = validate_wiring(&workflow(judge.each("item")));
    assert_eq!(said.len(), 1);
    let named = "the branch 'broken' of the router 'judge' makes none of them and leads to no end";
    assert!(said[0].to_string().contains(named), "{}", said[0]);
}

#[test]
fn router_naming_nothing_passed_over_by_its_joined_readers() {
    // `join` reads a branch of a fork or one of a fork beneath it, which names nothing on the first
    // pass: `join` does not run on it, and runs on the next.
    let workflow = wired(
        vec![
            step("one", &[]).taking("back", "r", "v").first("back", "-"),
            instance("join", "join", &[]).either("a", &[("way", Some("v")), ("under", Some("v"))]),
            fork("way", "one", &[("yes", &["under"]), ("no", &["join"])]),
            instance("under", "under", &[])
                .taking("v", "way", "v")
                .branching(&[("yes", &["join"])]),
            step("other", &["one"]),
            fork("r", "other", &[("again", &["one"]), ("on", &["last"])]),
            step("last", &["join"]).taking("b", "r", "v"),
        ],
        "last",
    );
    assert_eq!(validate_wiring(&workflow), Vec::new());
    let played = Played::routing(&[("way", &[0, 0]), ("under", &[]), ("r", &[0, 1])]);
    let (acts, ending, _) = play(&workflow, &played);
    assert!(!acts.iter().any(|act| act.instance == "join"));
    assert!(matches!(ending, RunEnding::Quiescent { .. }), "{ending:?}");
    let played = Played::routing(&[("way", &[0, 1]), ("under", &[]), ("r", &[0, 1])]);
    holds(
        &workflow,
        &played,
        &[
            "one(-)",
            "way(one0)",
            "under(one0)",
            "other(one0)",
            "r(other0)",
            "one(other0)",
            "way(one1)",
            "join(one1)",
            "other(one1)",
            "r(other1)",
            "last(join0, other1)",
        ],
    );
}

/// The instances of `workflow` whose inputs share no pass, the only defects it may have.
fn unpaired(workflow: &WorkflowDefinition) -> Vec<String> {
    validate_wiring(workflow)
        .into_iter()
        .map(|defect| match defect {
            crate::WiringDefect::Unpaired(unpaired) => unpaired.instance,
            other => panic!("{other}"),
        })
        .collect()
}

// --- a text read where a binding's source is not made -----------------------------------

/// `edit`, gone back to by `built` for a failed build, or by a hint `asked` for once it is built:
/// the history on both ways, the hint on the second alone, `=` read on the other.
fn hinted(ask: &[&str]) -> Vec<NodeInstance> {
    vec![
        step("edit", &[])
            .taking("back", "built", "v")
            .first("back", "-"),
        fork(
            "built",
            "edit",
            &[("again", &["edit"]), ("ask", ask), ("on", &["last"])],
        ),
        step("hint", &[]).taking("a", "built", "v"),
        step("last", &[]).taking("a", "built", "v"),
    ]
}

/// `instance`, also reading `hint` as its hint: `-` first and `=` where none was made.
fn hinting(instance: NodeInstance) -> NodeInstance {
    let mut instance = instance;
    let hint = NodeInstance::first(self::instance("", "", &[("hint", "hint")]), "hint", "-");
    instance
        .bindings
        .extend(hint.otherwise("hint", "=").bindings);
    instance
}

#[test]
fn hint_read_on_the_pass_it_was_made_for() {
    let mut instances = hinted(&["edit", "hint"]);
    instances[0] = hinting(instances[0].clone());
    holds(
        &wired(instances, "last"),
        &Played::routing(&[("built", &[0, 1, 0, 1, 2])]),
        &[
            "edit(-, -)",
            "built(edit0)",
            "edit(edit0, =)",
            "built(edit1)",
            "hint(edit1)",
            "edit(edit1, hint0)",
            "built(edit2)",
            "edit(edit2, =)",
            "built(edit3)",
            "hint(edit3)",
            "edit(edit3, hint1)",
            "built(edit4)",
            "last(edit4)",
        ],
    );
}

#[test]
fn hint_beside_a_history_of_several_ways_back() {
    // Three ways back, two forks' and a person's behind a third, the hint the person's alone.
    let edit = instance("edit", "edit", &[])
        .either(
            "back",
            &[
                ("built", Some("v")),
                ("review", Some("v")),
                ("asked", Some("v")),
            ],
        )
        .first("back", "-");
    let workflow = wired(
        vec![
            hinting(edit),
            fork("built", "edit", &[("no", &["edit"]), ("yes", &["review"])]),
            instance("review", "review", &[])
                .taking("v", "built", "v")
                .branching(&[("no", &["edit"]), ("yes", &["asked"])]),
            instance("asked", "asked", &[])
                .taking("v", "review", "v")
                .branching(&[("change", &["edit", "hint"]), ("fine", &["done"])]),
            step("hint", &[]).taking("a", "asked", "v"),
            step("done", &[]).taking("a", "asked", "v"),
        ],
        "done",
    );
    holds(
        &workflow,
        &Played::routing(&[
            ("built", &[0, 1, 1, 1]),
            ("review", &[0, 1, 1]),
            ("asked", &[0, 1]),
        ]),
        &[
            "edit(-, -)",
            "built(edit0)",
            "edit(edit0, =)",
            "built(edit1)",
            "review(edit1)",
            "edit(edit1, =)",
            "built(edit2)",
            "review(edit2)",
            "asked(edit2)",
            "hint(edit2)",
            "edit(edit2, hint0)",
            "built(edit3)",
            "review(edit3)",
            "asked(edit3)",
            "done(edit3)",
        ],
    );
}

#[test]
fn every_way_back_read_otherwise() {
    // Neither binding holds the step to its passes: it goes round where either source is made.
    let mut instances = hinted(&["hint"]);
    instances[0] = hinting(instances[0].clone().otherwise("back", "~"));
    holds(
        &wired(instances, "last"),
        &Played::routing(&[("built", &[0, 1, 2])]),
        &[
            "edit(-, -)",
            "built(edit0)",
            "edit(edit0, =)",
            "built(edit1)",
            "hint(edit1)",
            "edit(~, hint0)",
            "built(edit2)",
            "last(edit2)",
        ],
    );
}

#[test]
fn text_read_on_each_pass_a_step_was_passed_by() {
    // `sum` runs on every pass, reading the note of the pass where there is one: it waits for the
    // note's fork, and for the note where it is to come, written after both.
    let workflow = wired(
        vec![
            step("sum", &["one", "note"]).otherwise("b", "="),
            step("one", &[]).taking("back", "r", "v").first("back", "-"),
            fork("way", "one", &[("side", &["note"]), ("past", &["other"])]),
            step("other", &[]).taking("a", "way", "v"),
            step("note", &[]).taking("a", "way", "v"),
            fork("r", "sum", &[("again", &["one"]), ("on", &["last"])]),
            step("last", &[]).taking("a", "r", "v"),
        ],
        "last",
    );
    holds(
        &workflow,
        &Played::routing(&[("way", &[1, 0, 1]), ("r", &[0, 0, 1])]),
        &[
            "one(-)",
            "way(one0)",
            "sum(one0, =)",
            "other(one0)",
            "r(sum0)",
            "one(sum0)",
            "way(one1)",
            "note(one1)",
            "sum(one1, note0)",
            "r(sum1)",
            "one(sum1)",
            "way(one2)",
            "sum(one2, =)",
            "other(one2)",
            "r(sum2)",
            "last(sum2)",
        ],
    );
}

#[test]
fn outcome_judged_on_both_endings_of_a_step() {
    // `ran` ends well or badly; `seen` and, after it, `shown` read a good end alone. `judged` reads
    // whichever end it was, and both of those otherwise, and goes round again or leaves the loop.
    let mut judged = instance("judged", "judged", &[("a", "try")])
        .at_ending("b", "ran", "well")
        .otherwise("b", "?");
    judged
        .bindings
        .extend(step("", &["seen", "shown"]).bindings);
    judged.bindings[1].otherwise = None;
    judged.bindings[1].alternatives = vec![crate::Source {
        instance: "ran".to_owned(),
        input: None,
        failure: false,
        ending: Some("badly".to_owned()),
    }];
    for (at, name) in [(2, "c"), (3, "d")] {
        judged.bindings[at].parameter = name.to_owned();
        judged.bindings[at].otherwise = Some("=".to_owned());
    }
    let workflow = wired(
        vec![
            judged,
            step("result", &[]).at_ending("a", "judged", "done"),
            step("try", &[])
                .at_ending("a", "judged", "again")
                .first("a", "-"),
            step("expected", &["try"]),
            step("ran", &["try"]),
            step("seen", &[]).at_ending("a", "ran", "well"),
            step("shown", &["expected", "seen"]).at_ending("c", "ran", "well"),
        ],
        "result",
    );
    let workflow = ending_in(workflow, "ran", &["well", "badly"]);
    let workflow = ending_in(workflow, "judged", &["again", "done"]);
    holds(
        &workflow,
        &Played::routing(&[("ran", &[1, 0, 1, 0]), ("judged", &[0, 0, 0, 1])]),
        &[
            "try(-)",
            "expected(try0)",
            "ran(try0)",
            "judged(try0, ran0, =, =)",
            "try(judged0)",
            "expected(try1)",
            "ran(try1)",
            "seen(ran1)",
            "shown(expected1, seen0, ran1)",
            "judged(try1, ran1, seen0, shown0)",
            "try(judged1)",
            "expected(try2)",
            "ran(try2)",
            "judged(try2, ran2, =, =)",
            "try(judged2)",
            "expected(try3)",
            "ran(try3)",
            "seen(ran3)",
            "shown(expected3, seen1, ran3)",
            "judged(try3, ran3, seen1, shown1)",
            "result(judged3)",
        ],
    );
}

#[test]
fn text_read_once_a_loop_has_ended_the_other_way() {
    // `report` reads the task and why the loop was left badly, where it was: it waits for the loop
    // to end, which the task does not tell, and for nothing where the loop is never entered.
    let workflow = wired(
        vec![
            step("report", &["task", "why"]).otherwise("b", "="),
            step("task", &[]),
            fork("way", "task", &[("in", &["one"]), ("past", &["aside"])]),
            step("aside", &[]).taking("a", "way", "v"),
            step("one", &[])
                .taking("a", "way", "v")
                .taking("back", "r", "v")
                .first("back", "-"),
            fork(
                "r",
                "one",
                &[("again", &["one"]), ("bad", &["why"]), ("on", &["fine"])],
            ),
            step("why", &[]).taking("a", "r", "v"),
            step("fine", &[]).taking("a", "r", "v"),
        ],
        "report",
    );
    let entered = [
        "task()",
        "way(task0)",
        "one(task0, -)",
        "r(one0)",
        "one(task0, one0)",
        "r(one1)",
    ];
    holds(
        &workflow,
        &Played::routing(&[("way", &[0]), ("r", &[0, 2])]),
        &[&entered[..], &["report(task0, =)"]].concat(),
    );
    holds(
        &workflow,
        &Played::routing(&[("way", &[0]), ("r", &[0, 1])]),
        &[&entered[..], &["why(one1)", "report(task0, why0)"]].concat(),
    );
    holds(
        &workflow,
        &Played::routing(&[("way", &[1])]),
        &["task()", "way(task0)", "report(task0, =)"],
    );
}

#[test]
fn text_read_where_rounds_were_never_begun() {
    let mut instances = vec![
        step("record", &["ask", "look"]).otherwise("b", "="),
        step("ask", &[]),
        fork("way", "ask", &[("find", &["list"]), ("try", &["other"])]),
        step("other", &[]).taking("a", "way", "v"),
    ];
    instances.extend(rounds("look", step("list", &[]).taking("a", "way", "v"), 5));
    let workflow = wired(instances, "record");
    holds(
        &workflow,
        &Played::routing(&[("way", &[1])]),
        &["ask()", "way(ask0)", "record(ask0, =)"],
    );
    holds(
        &workflow,
        &Played::routing(&[("way", &[0])]).listing("list", &[&["x"]]),
        &[
            "ask()",
            "way(ask0)",
            "list(ask0, -)",
            "look(x)",
            "look()",
            "list(ask0, look0)",
            "record(ask0, look0)",
        ],
    );
}

#[test]
fn endings_a_list_goes_on_at_read_otherwise_in_a_later_loop() {
    // A loop entered on another's exit judges each item of a list, the list going on past a broken
    // one and stopped by one unreadable. `sum` reads what came of each ending, or `=` on a pass
    // that did not reach it, and `log` runs after each list gone through.
    let sum = step("sum", &["list"])
        .at_ending("b", "judge", "broken")
        .otherwise("b", "=")
        .at_ending("c", "judge", "unreadable")
        .otherwise("c", "=")
        .at_ending("d", "judge", "kept")
        .otherwise("d", "=");
    let list = step("list", &[])
        .taking("a", "r1", "v")
        .taking("back", "way", "v")
        .first("back", "-");
    let mut instances = vec![
        step("last", &[]).taking("a", "way", "v"),
        step("log", &["list"]).after_ending("judge", "broken"),
        sum,
        fork("way", "sum", &[("again", &["list"]), ("on", &["last"])]),
        instance("judge", "judge", &[("item", "list")]).going_on("item", &["broken"]),
        list,
    ];
    instances.extend(round("one", step("one", &[]), "r1", &["list"]));
    let workflow = ending_in(
        wired(instances, "last"),
        "judge",
        &["kept", "broken", "unreadable"],
    );
    // By what `judge` does in turn, gatherings among it: three items, one broken; two, the second
    // unreadable; and none.
    let played = Played::routing(&[
        ("r1", &[0, 1]),
        ("judge", &[0, 1, 0, 0, 1, 2]),
        ("way", &[0, 0, 1]),
    ])
    .listing("list", &[&["r", "s", "t"], &["u", "w"], &[]]);
    holds(
        &workflow,
        &played,
        &[
            "one(-)",
            "r1(one0)",
            "one(one0)",
            "r1(one1)",
            "list(one1, -)",
            "judge(r)",
            "judge(s)",
            "judge(t)",
            "judge()",
            "log(r+s+t)",
            "sum(r+s+t, judge1, =, judge0+judge2)",
            "way(sum0)",
            "list(one1, sum0)",
            "judge(u)",
            "judge(w)",
            "sum(u+w, =, judge5, =)",
            "way(sum1)",
            "list(one1, sum1)",
            "judge()",
            "log()",
            "sum(, , =, )",
            "way(sum2)",
            "last(sum2)",
        ],
    );
}

#[test]
fn rounds_nothing_stops_after_an_exit_run() {
    // Rounds of a list going on at both its endings, entered on one branch once a loop has ended:
    // no fork, so the cycle runs in rounds. `known` reads those known, or the other branch's guess.
    let mut instances = vec![
        step("way", &[])
            .taking("v", "r1", "v")
            .branching(&[("find", &["list"]), ("try", &["guess"])]),
        step("guess", &[]).taking("a", "way", "v"),
        step("answer", &[]).at_ending("a", "look", "open"),
    ];
    let mut entered = rounds("look", step("list", &[]).taking("a", "way", "v"), 5);
    entered[0].bindings[1].source = "answer".to_owned();
    entered[1].bindings[0].goes_on = vec!["open".to_owned()];
    instances.extend(entered);
    instances.extend(round("one", step("one", &[]), "r1", &["way"]));
    let endings = &["known", "open"];
    let mut known = instance("known", "known", &[]).either("a", &[("look", None), ("guess", None)]);
    known.bindings[0].ending = Some("known".to_owned());
    let known = known.at_ending("b", "look", "open").otherwise("b", "=");
    let joined = [instances.clone(), vec![known]].concat();
    let joined = ending_in(wired(joined, "known"), "look", endings);
    // Two rounds that list something, and one that lists nothing.
    let found = Played::routing(&[("r1", &[0, 1]), ("way", &[0]), ("look", &[1, 0, 0, 0])])
        .listing("list", &[&["x", "y"], &["z"]]);
    let ran = [
        "one(-)",
        "r1(one0)",
        "one(one0)",
        "r1(one1)",
        "way(one1)",
        "list(one1, -)",
        "look(x)",
        "look(y)",
        "look()",
        "answer(look0)",
        "list(one1, answer0)",
        "look(z)",
        "look()",
        "answer(look0)",
        "list(one1, answer1)",
    ];
    holds(
        &joined,
        &found,
        &[&ran[..], &["known(look1+look3, look0)"]].concat(),
    );
    let tried = Played::routing(&[("r1", &[1]), ("way", &[1])]);
    holds(
        &joined,
        &tried,
        &[
            "one(-)",
            "r1(one0)",
            "way(one0)",
            "guess(one0)",
            "known(guess0, =)",
        ],
    );

    // Ended by what the rounds answer, the run goes through them all first.
    let unread = instance("rest", "rest", &[]).at_ending("a", "look", "known");
    let answered = [instances, vec![unread]].concat();
    let answered = ending_in(wired(answered, "answer"), "look", endings);
    let answered = ending_at(answered, &[("answered", "answer"), ("guessed", "guess")]);
    assert_eq!(validate_wiring(&answered), Vec::new());
    let (acts, ending, _) = play(&answered, &found);
    let lines: Vec<String> = acts.iter().map(Act::said).collect();
    assert_eq!(lines, ran);
    let RunEnding::CompletedAt { ending, result } = ending else {
        panic!("{ending:?}")
    };
    assert_eq!(
        (ending.as_str(), &*result.render()),
        ("answered", "answer1")
    );
}

#[test]
fn loops_left_on_a_branch_that_ends_the_run() {
    // Two loops in a row, each also left by a branch naming no instance, on which the run ends
    // with the draft; `wrong` reads what either was left badly with. The good way out leads to a
    // router alone, whose one branch ends the run too.
    let mut instances =
        vec![instance("wrong", "wrong", &[]).either("a", &[("r1", Some("v")), ("r2", Some("v"))])];
    instances.extend(round("one", step("one", &[]), "r1", &["two"]));
    let two = step("two", &[]).taking("a", "r1", "v");
    instances.extend(round("two", two, "r2", &["done"]));
    for instance in &mut instances {
        if !instance.branches.is_empty() {
            let more = [("bad", vec!["wrong".to_owned()]), ("stop", Vec::new())];
            instance
                .branches
                .extend(more.map(|(name, instances)| crate::Branch {
                    name: name.to_owned(),
                    instances,
                }));
        }
    }
    let done = step("done", &[]).taking("v", "r2", "v");
    instances.push(done.branching(&[("over", &[])]));
    let workflow = ending_at(wired(instances, "wrong"), &[("wrong", "wrong")]);
    let workflow = ending_on(workflow, "first", "r1", "stop", "v");
    let workflow = ending_on(workflow, "second", "r2", "stop", "v");
    let workflow = ending_on(workflow, "done", "done", "over", "v");
    assert_eq!(validate_wiring(&workflow), Vec::new());
    let ways: [(&[usize], &[usize], &str, &str); 5] = [
        (&[0, 3], &[], "first", "one1"),
        (&[0, 1], &[0, 3], "second", "two1"),
        (&[2], &[], "wrong", "wrong0"),
        (&[1], &[2], "wrong", "wrong0"),
        (&[1], &[0, 1], "done", "two1"),
    ];
    for (first, second, named, made) in ways {
        let played = Played::routing(&[("r1", first), ("r2", second), ("done", &[0])]);
        let (acts, ending, records) = play(&workflow, &played);
        let RunEnding::CompletedAt { ending, result } = ending else {
            panic!("{ending:?}")
        };
        assert_eq!((ending.as_str(), &*result.render()), (named, made));
        goes_on_from_each_record(&workflow, &played, &acts, &records);
    }
}

// --- inputs of a step and arguments on the passes of loops --------------------------------

#[test]
fn argument_gone_through_on_each_pass_of_a_later_loop() {
    // `two`, on a loop entered from another's exit, goes through the workflow's list on each of
    // its passes, and `every`, reading nothing else, once; `last` reads that list back whole.
    let mut instances = vec![
        step("last", &[])
            .taking("a", "r2", "v")
            .taking("b", "two", "x")
            .bound("c", "every"),
        step("every", &[]).each_argument("x"),
    ];
    instances.extend(round("one", step("one", &[]), "r1", &["two"]));
    let two = step("two", &[]).taking("a", "r1", "v").each_argument("x");
    instances.extend(round("two", two, "r2", &["last"]));
    holds(
        &wired(instances, "last"),
        &Played::routing(&[("r1", &[1]), ("r2", &[0, 1])]),
        &[
            "every(p)",
            "every(q)",
            "every()",
            "one(-)",
            "r1(one0)",
            "two(one0, p, -)",
            "two(one0, q, -)",
            "two()",
            "r2(two0+two1)",
            "two(one0, p, two0+two1)",
            "two(one0, q, two0+two1)",
            "two()",
            "r2(two3+two4)",
            "last(two3+two4, p+q, every0+every1)",
        ],
    );
}

#[test]
fn input_read_on_its_steps_own_passes_of_a_loop() {
    // `note` runs on every other pass of the loop: what it was given is read on the pass it ran
    // on, and the text on the others. `last`, off the loop, reads what `one` was given last.
    let workflow = wired(
        vec![
            step("sum", &["one"])
                .taking("b", "note", "a")
                .otherwise("b", "="),
            step("one", &[]).taking("back", "r", "v").first("back", "-"),
            fork("way", "one", &[("side", &["note"]), ("past", &["other"])]),
            step("other", &[]).taking("a", "way", "v"),
            step("note", &[]).taking("a", "way", "v"),
            fork("r", "sum", &[("again", &["one"]), ("on", &["last"])]),
            step("last", &[])
                .taking("a", "r", "v")
                .taking("b", "one", "back"),
        ],
        "last",
    );
    holds(
        &workflow,
        &Played::routing(&[("way", &[1, 0, 1, 0]), ("r", &[0, 0, 0, 1])]),
        &[
            "one(-)",
            "way(one0)",
            "sum(one0, =)",
            "other(one0)",
            "r(sum0)",
            "one(sum0)",
            "way(one1)",
            "note(one1)",
            "sum(one1, one1)",
            "r(sum1)",
            "one(sum1)",
            "way(one2)",
            "sum(one2, =)",
            "other(one2)",
            "r(sum2)",
            "one(sum2)",
            "way(one3)",
            "note(one3)",
            "sum(one3, one3)",
            "r(sum3)",
            "last(sum3, sum2)",
        ],
    );
}

#[test]
fn input_read_first_and_otherwise_round_a_loop() {
    // The history of both ways back, and on the second alone what the hint was asked about.
    let mut instances = hinted(&["edit", "hint"]);
    instances[0] = instances[0]
        .clone()
        .taking("hint", "hint", "a")
        .first("hint", "-")
        .otherwise("hint", "=");
    holds(
        &wired(instances, "last"),
        &Played::routing(&[("built", &[0, 1, 0, 1, 2])]),
        &[
            "edit(-, -)",
            "built(edit0)",
            "edit(edit0, =)",
            "built(edit1)",
            "hint(edit1)",
            "edit(edit1, edit1)",
            "built(edit2)",
            "edit(edit2, =)",
            "built(edit3)",
            "hint(edit3)",
            "edit(edit3, edit3)",
            "built(edit4)",
            "last(edit4)",
        ],
    );
}

#[test]
fn input_read_at_the_ending_of_each_pass() {
    // `ran` ends badly, then well: `mend` reads what it was given on the first alone, and `sum`,
    // on every pass, on the second alone.
    let workflow = wired(
        vec![
            step("sum", &["one"])
                .taking("b", "ran", "a")
                .input_ending("b", "good")
                .otherwise("b", "="),
            step("one", &[]).taking("back", "r", "v").first("back", "-"),
            step("ran", &["one"]),
            step("mend", &[])
                .taking("a", "ran", "a")
                .input_ending("a", "bad"),
            fork("r", "sum", &[("again", &["one"]), ("on", &["last"])]),
            step("last", &[]).taking("a", "r", "v"),
        ],
        "last",
    );
    holds(
        &ending_in(workflow, "ran", &["good", "bad"]),
        &Played::routing(&[("ran", &[1, 0]), ("r", &[0, 1])]),
        &[
            "one(-)",
            "ran(one0)",
            "sum(one0, =)",
            "mend(one0)",
            "r(sum0)",
            "one(sum0)",
            "ran(one1)",
            "sum(one1, one1)",
            "r(sum1)",
            "last(sum1)",
        ],
    );
}

#[test]
fn rounds_closed_through_an_input_run() {
    // Rounds entered from a loop's exit, whose way back is what `mid` was given and not what it
    // made; `record`, off them, reads that too, once they have ended.
    let mut look = instance("look", "look", &[("item", "list")]).each("item");
    look.bindings[0].rounds = Some(5);
    let mut instances = vec![step("record", &[]).taking("a", "mid", "a")];
    instances.extend(round("one", step("one", &[]), "r1", &["list"]));
    instances.extend([
        step("list", &[])
            .taking("a", "r1", "v")
            .taking("back", "mid", "a")
            .first("back", "-"),
        look,
        step("mid", &["look"]),
    ]);
    holds(
        &wired(instances, "record"),
        &Played::routing(&[("r1", &[1])]).listing("list", &[&["x", "y"], &["z"]]),
        &[
            "one(-)",
            "r1(one0)",
            "list(one0, -)",
            "look(x)",
            "look(y)",
            "look()",
            "mid(look0+look1)",
            "list(one0, look0+look1)",
            "look(z)",
            "look()",
            "mid(look0+look1+look3)",
            "list(one0, look0+look1+look3)",
            "record(look0+look1+look3)",
        ],
    );
}

#[test]
fn otherwise_on_the_wrong_passes_refused() {
    let said = |workflow: &WorkflowDefinition| -> Vec<String> {
        validate_wiring(workflow)
            .iter()
            .map(ToString::to_string)
            .collect()
    };
    // The way back that makes the hint does not name the step reading it: it would go unread.
    let mut instances = hinted(&["hint"]);
    instances[0] = hinting(instances[0].clone());
    assert_eq!(
        said(&wired(instances, "last")),
        [
            "what 'hint' of the node 'edit' carries is made on passes the node has none to read it on, where it would go unread: it is made on the passes on which 'built' takes 'ask', and the node runs on a first context declared, then the passes on which 'built' takes 'again'"
        ]
    );

    // A step on one branch reading what the other makes, and one off a loop what each pass makes.
    let mut instances = hinted(&["edit", "hint"]);
    instances[0] = hinting(instances[0].clone());
    instances[3] = step("last", &["hint"])
        .otherwise("a", "=")
        .taking("b", "built", "v");
    instances.push(step("once", &["hint"]).otherwise("a", "="));
    assert_eq!(
        said(&wired(instances, "last")),
        [
            "what 'a' of the node 'last' carries is made on none of the passes the node runs on, where its otherwise would always be read: it is made on the passes on which 'built' takes 'ask', and the node runs on the passes on which 'built' takes 'on'",
            "what 'a' of the node 'once' carries is made on passes the node has none to read it on, where it would go unread: it is made on the passes on which 'built' takes 'ask', and the node runs on the run's one pass"
        ]
    );
}

// --- generated chains of loops --------------------------------------------------------

/// One part of a generated workflow, entered from the one before it.
#[derive(Clone, Debug)]
enum Part {
    /// A step.
    Plain,
    /// A fork whose branches meet again, through a step on one of them.
    Meeting,
    /// A loop with this many forks going back round it, a third through a step or, by the fourth bit
    /// of the mask, with that step's hint beside it; each leaves it badly where its bit is set.
    Loop(usize, u8),
    /// A list taken in rounds.
    Rounds,
}

/// Any chain of parts, the routes and lists to run it by, and pairs of instances more steps read.
fn any_chain() -> impl Strategy<Value = (Vec<Part>, Vec<u8>, Vec<(usize, usize)>)> {
    let part = prop_oneof![
        1 => Just(Part::Plain),
        2 => Just(Part::Meeting),
        5 => (1..4usize, any::<u8>()).prop_map(|(forks, bad)| Part::Loop(forks, bad)),
        1 => Just(Part::Rounds),
    ];
    (
        prop::collection::vec(part, 1..6),
        prop::collection::vec(any::<u8>(), 1..60),
        prop::collection::vec((any::<usize>(), any::<usize>()), 0..6),
    )
}

/// A source an instance reads: the instance, and the router's input where it routes.
type Read = (String, Option<&'static str>);

/// `instances` as a workflow ending at `last`, and at `wrong` where they hold it.
fn ending(instances: &[NodeInstance]) -> WorkflowDefinition {
    let ends: Vec<(&str, &str)> = ["last", "wrong"]
        .into_iter()
        .filter(|end| instances.iter().any(|node| node.name == *end))
        .map(|end| (end, end))
        .collect();
    ending_at(wired(instances.to_vec(), "last"), &ends)
}

/// The instances of a chain of `parts`, ending at `last`; and `wrong`, on every bad exit where
/// there are two.
fn chained(parts: &[Part]) -> Vec<NodeInstance> {
    let mut instances: Vec<NodeInstance> = vec![step("start", &[])];
    let mut entry: Read = ("start".to_owned(), None);
    let mut bad: Vec<Read> = Vec::new();
    // `reader` on the branch `at` of the router read as `read`, where it is one.
    let enters = |instances: &mut Vec<NodeInstance>, read: &Read, at: usize, reader: &str| {
        let router = instances.iter_mut().find(|node| node.name == read.0);
        if let Some(router) = router.filter(|_| read.1.is_some()) {
            router.branches[at].instances.push(reader.to_owned());
        }
    };
    let reading = |name: &str, read: &Read| match read.1 {
        Some(input) => instance(name, name, &[]).taking("a", &read.0, input),
        None => instance(name, name, &[("a", &read.0)]),
    };
    let router = |name: &str, read: &Read| {
        let mut router = reading(name, read);
        router.bindings[0].parameter = "v".to_owned();
        router.branching(&[("on", &[]), ("back", &[]), ("bad", &[])])
    };
    for (at, part) in parts.iter().enumerate() {
        match part {
            Part::Plain => {
                let name = format!("p{at}");
                enters(&mut instances, &entry, 0, &name);
                instances.push(reading(&name, &entry));
                entry = (name, None);
            }
            Part::Meeting => {
                let (way, side, met) = (format!("w{at}"), format!("s{at}"), format!("m{at}"));
                enters(&mut instances, &entry, 0, &way);
                instances.push(router(&way, &entry));
                let on: Read = (way.clone(), Some("v"));
                instances.push(reading(&side, &on));
                enters(&mut instances, &on, 0, &side);
                let sources = [(side.as_str(), None), (way.as_str(), Some("v"))];
                instances.push(instance(&met, &met, &[]).either("a", &sources));
                enters(&mut instances, &on, 1, &met);
                entry = (met, None);
            }
            Part::Loop(forks, mask) => {
                let head = format!("d{at}");
                enters(&mut instances, &entry, 0, &head);
                instances.push(reading(&head, &entry));
                let place = instances.len() - 1;
                let mut backs: Vec<Read> = Vec::new();
                let mut hinted = None;
                let mut from: Read = (head.clone(), None);
                for fork in 0..*forks {
                    let name = format!("f{at}{fork}");
                    enters(&mut instances, &from, 0, &name);
                    instances.push(router(&name, &from));
                    from = (name.clone(), Some("v"));
                    if fork == 2 {
                        let hint = format!("h{at}");
                        enters(&mut instances, &from, 1, &hint);
                        instances.push(reading(&hint, &from));
                        if mask & 8 == 0 {
                            backs.push((hint, None));
                        } else {
                            enters(&mut instances, &from, 1, &head);
                            backs.push(from.clone());
                            hinted = Some(hint);
                        }
                    } else {
                        enters(&mut instances, &from, 1, &head);
                        backs.push(from.clone());
                    }
                    if mask >> fork & 1 == 1 {
                        bad.push(from.clone());
                    }
                }
                let sources: Vec<(&str, Option<&str>)> = backs
                    .iter()
                    .map(|(name, input)| (name.as_str(), *input))
                    .collect();
                let whole = instance("", "", &[]).either("back", &sources);
                let mut head = instances[place].clone();
                head.bindings.extend(whole.first("back", "-").bindings);
                if let Some(hint) = hinted {
                    let hint = instance("", "", &[("hint", &hint)]);
                    let hint = hint.first("hint", "-").otherwise("hint", "=");
                    head.bindings.extend(hint.bindings);
                }
                instances[place] = head;
                entry = from;
            }
            Part::Rounds => {
                let (list, look) = (format!("l{at}"), format!("e{at}"));
                enters(&mut instances, &entry, 0, &list);
                instances.extend(rounds(&look, reading(&list, &entry), 3));
                entry = (look, None);
            }
        }
    }
    enters(&mut instances, &entry, 0, "last");
    instances.push(reading("last", &entry));
    if bad.len() > 1 {
        let sources: Vec<(&str, Option<&str>)> = bad
            .iter()
            .map(|(name, input)| (name.as_str(), *input))
            .collect();
        instances.push(instance("wrong", "wrong", &[]).either("a", &sources));
        for read in &bad {
            enters(&mut instances, read, 2, "wrong");
        }
    }
    for instance in &mut instances {
        instance
            .branches
            .retain(|branch| !branch.instances.is_empty());
    }
    instances
}

/// The activation each input of `acts[at]` came from, by its binding, none for a text its binding
/// declares; panics where the binding's sources did not make it.
fn came_from(workflow: &WorkflowDefinition, acts: &[Act], at: usize) -> Vec<Option<usize>> {
    let act = &acts[at];
    let node = workflow
        .instances
        .iter()
        .find(|node| node.name == act.instance)
        .expect("an instance of the workflow");
    node.bindings
        .iter()
        .zip(&act.inputs)
        .map(|(binding, (id, text))| {
            let sources = binding.sources();
            let from = acts[..at].iter().rposition(|made| {
                sources
                    .iter()
                    .any(|(source, _, _, _)| *source == made.instance)
                    && (made.made == Some(*id)
                        || made.took.is_some() && made.inputs.iter().any(|(given, _)| given == id))
            });
            let declared = [&binding.first, &binding.otherwise];
            let declared = declared.iter().any(|named| named.as_ref() == Some(text));
            assert!(from.is_some() != declared, "{} given {text}", act.instance);
            from
        })
        .collect()
}

/// `acts` pair their contexts: none is made from two passes of one instance but across a first
/// context, what comes back round a loop was made from the pass before, and a text is read
/// otherwise only where nothing was.
fn paired(workflow: &WorkflowDefinition, acts: &[Act]) {
    // For each activation, the pass of each instance it is made from without a first context.
    let mut made_from: Vec<BTreeMap<&str, usize>> = Vec::new();
    for (at, act) in acts.iter().enumerate() {
        let node = workflow
            .instances
            .iter()
            .find(|node| node.name == act.instance)
            .expect("an instance of the workflow");
        let mut passes = BTreeMap::from([(act.instance.as_str(), act.pass)]);
        for (binding, from) in node.bindings.iter().zip(came_from(workflow, acts, at)) {
            let Some(from) = from else {
                if act.pass > 0 {
                    // Read otherwise: nothing its source ever made came round from the pass before.
                    assert!(
                        binding.otherwise.is_some(),
                        "{} given its first",
                        act.said()
                    );
                    let made = acts.iter().zip(&made_from).any(|(other, from)| {
                        other.instance == binding.source
                            && from.get(act.instance.as_str()) == Some(&(act.pass - 1))
                    });
                    assert!(!made, "{} read otherwise", act.said());
                }
                continue;
            };
            if binding.first.is_some() {
                let before = made_from[from].get(act.instance.as_str());
                assert_eq!(before, Some(&(act.pass - 1)), "round to {}", act.said());
                continue;
            }
            for (&instance, &pass) in &made_from[from] {
                let known = *passes.entry(instance).or_insert(pass);
                assert_eq!(known, pass, "{} from two passes of {instance}", act.said());
            }
        }
        made_from.push(passes);
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(96))]

    /// Any chain of loops, whatever ways back and out they have, is sound; a run of it whose
    /// routers leave their loops reaches one of its ends; each activation is given contexts of one
    /// pass; and it runs the same written in any order and from any record.
    #[test]
    fn chains_of_loops_paired((parts, routes, more) in any_chain()) {
        let has_rounds = parts.iter().any(|part| matches!(part, Part::Rounds));
        let mut instances = chained(&parts);
        prop_assert_eq!(validate_wiring(&ending(&instances)), Vec::new());

        // Steps reading any two outputs of it, kept where the workflow stays sound.
        let made: Vec<String> = instances
            .iter()
            .filter(|node| node.branches.is_empty())
            .map(|node| node.name.clone())
            .collect();
        for (at, (one, other)) in more.iter().enumerate() {
            let sources = [made[one % made.len()].as_str(), made[other % made.len()].as_str()];
            instances.insert(0, step(&format!("x{at}"), &sources));
            if !validate_wiring(&ending(&instances)).is_empty() {
                instances.remove(0);
            }
        }
        let workflow = ending(&instances);

        // Each router goes back at most three times, and then takes its first branch.
        let mut left = routes.iter().cycle();
        let mut played = Played::default();
        for node in &workflow.instances {
            if node.branches.is_empty() {
                continue;
            }
            let count = node.branches.len();
            let taken: Vec<usize> = (0..3).map(|_| usize::from(*left.next().unwrap_or(&0)) % count).collect();
            played.routes.insert(node.name.clone(), taken.into_iter().chain([0; 40]).collect());
        }
        for list in workflow.instances.iter().filter(|node| node.name.starts_with('l') && node.name != "last") {
            let items: &[&[&'static str]] = &[&["i", "j"], &["k"]];
            played = played.listing(&list.name, &items[usize::from(*left.next().unwrap_or(&0)) % 2..]);
        }

        let (acts, ending, records) = play(&workflow, &played);
        prop_assert!(matches!(ending, RunEnding::CompletedAt { .. }), "{:?}", ending);
        if !has_rounds {
            paired(&workflow, &acts);
        }
        // A run stops at its first end, before or after a step only reading what it made has run.
        let mut reversed = workflow.clone();
        reversed.instances.reverse();
        let (again, _, _) = play(&reversed, &played);
        let chain = |acts: &[Act]| {
            let mut lines = sorted(acts);
            lines.retain(|line| !line.starts_with('x'));
            lines
        };
        prop_assert_eq!(chain(&acts), chain(&again));
        for (done, record) in records.iter().enumerate().step_by(records.len().div_ceil(3)) {
            let (run, source) = Run::resume(&workflow, record).expect("its own record");
            let before = acts[..done].to_vec();
            let (resumed, _) = go_on(&workflow, run, source, &played, before, &mut Vec::new());
            prop_assert_eq!(sorted(&resumed), sorted(&acts), "resumed from record {}", done);
        }
    }
}

// --- the order the routers of a set are asked in ----------------------------------------

/// `readers`, each reading two forks of its own as well, one entered from `early` and one from
/// `late`, and those forks.
fn beside_forks(readers: Vec<NodeInstance>, early: &str, late: &str) -> Vec<NodeInstance> {
    let mut instances = Vec::new();
    for reader in readers {
        let forks = [format!("a_{}", reader.name), format!("b_{}", reader.name)];
        for (name, source) in forks.iter().zip([early, late]) {
            instances.push(fork(name, source, &[("yes", &[&reader.name]), ("no", &[])]));
        }
        let reader = reader.taking("c", &forks[0], "v");
        instances.push(reader.taking("d", &forks[1], "v"));
    }
    instances
}

/// A router named `name` reading `source`, with a branch to each of `readers`, named as it.
fn parting(name: &str, source: &str, readers: &[String]) -> NodeInstance {
    let entered: Vec<[&str; 1]> = readers.iter().map(|reader| [reader.as_str()]).collect();
    let branches: Vec<(&str, &[&str])> = entered.iter().map(|on| (on[0], &on[..])).collect();
    fork(name, source, &branches)
}

/// A step named `name` reading whichever of `sources` was made.
fn whichever(name: &str, sources: &[String]) -> NodeInstance {
    let sources: Vec<(&str, Option<&str>)> = sources.iter().map(|s| (s.as_str(), None)).collect();
    instance(name, name, &[]).either("a", &sources)
}

/// `n` steps named by `tag`, each on a branch of the router `pick` of that tag and beside forks of
/// its own on either side of it, and `last` reading whichever was made: the router entered from
/// `mid`, the forks from `early` and `late`.
fn picked(tag: &str, n: usize, [early, mid, late]: [&str; 3], last: &str) -> Vec<NodeInstance> {
    let names: Vec<String> = (0..n).map(|at| format!("s{at}{tag}")).collect();
    let pick = format!("pick{tag}");
    let readers = names.iter();
    let readers = readers.map(|name| instance(name, name, &[]).taking("a", &pick, "v"));
    let mut instances = beside_forks(readers.collect(), early, late);
    instances.push(parting(&pick, mid, &names));
    instances.push(whichever(last, &names));
    instances
}

/// Three steps, each reading the one before it.
fn three_steps() -> Vec<NodeInstance> {
    vec![
        step("one", &[]),
        step("two", &["one"]),
        step("three", &["two"]),
    ]
}

/// One of `n` steps picked, each beside forks of its own.
fn one_pick(n: usize) -> WorkflowDefinition {
    let mut instances = three_steps();
    instances.extend(picked("", n, ["one", "two", "three"], "last"));
    wired(instances, "last")
}

/// `n` such picks of four steps, each entered from what the one before it picked.
fn picks_in_a_row(n: usize) -> WorkflowDefinition {
    let mut instances = vec![step("last0", &[])];
    for at in 0..n {
        let (from, mid, late) = (format!("last{at}"), format!("mid{at}"), format!("late{at}"));
        instances.extend([step(&mid, &[&from]), step(&late, &[&mid])]);
        let last = format!("last{}", at + 1);
        instances.extend(picked(&format!("_{at}"), 4, [&from, &mid, &late], &last));
    }
    wired(instances, &format!("last{n}"))
}

/// One of `n` steps picked, each reading such a pick of four of its own, made on every branch.
fn picks_of_picks(n: usize) -> WorkflowDefinition {
    let mut instances = three_steps();
    let names: Vec<String> = (0..n).map(|at| format!("s{at}")).collect();
    for (at, name) in names.iter().enumerate() {
        let own = format!("own{at}");
        let tag = format!("_{at}");
        instances.extend(picked(&tag, 4, ["one", "two", "three"], &own));
        instances.push(instance(name, name, &[("a", &own)]).taking("b", "outer", "v"));
    }
    instances.push(parting("outer", "one", &names));
    instances.push(whichever("last", &names));
    wired(instances, "last")
}

/// One of the exits of `n` routers in a row read, each beside forks of its own.
fn exits_in_a_row(n: usize) -> WorkflowDefinition {
    let mut instances = vec![step("late0", &[])];
    let mut readers = Vec::new();
    for at in 0..n {
        let (router, next) = (format!("r{at}"), format!("r{}", at + 1));
        let (out, late) = (format!("s{at}"), format!("late{at}"));
        instances.push(step(&format!("late{}", at + 1), &[&late]));
        readers.push(instance(&out, &out, &[]).taking("a", &router, "v"));
        let on: &[&str] = &[&next];
        let on = if at + 1 < n { on } else { &[] };
        let entered = match at {
            0 => instance(&router, &router, &[("v", "late0")]),
            _ => instance(&router, &router, &[]).taking("v", &format!("r{}", at - 1), "v"),
        };
        instances.push(entered.branching(&[("out", &[&out]), ("on", on)]));
    }
    let names: Vec<String> = readers.iter().map(|reader| reader.name.clone()).collect();
    instances.extend(beside_forks(readers, "late0", &format!("late{n}")));
    instances.push(whichever("last", &names));
    wired(instances, "last")
}

/// A workflow of a size.
type Shape = fn(usize) -> WorkflowDefinition;

#[test]
fn picks_beside_forks_stay_small() {
    let shapes: [(&str, Shape); 4] = [
        ("one pick", one_pick),
        ("picks in a row", picks_in_a_row),
        ("picks of picks", picks_of_picks),
        ("exits in a row", exits_in_a_row),
    ];
    for (shape, made) in shapes {
        // The sets of a workflow twice as large are under eight times as many.
        let mut before = usize::MAX / 8;
        for n in [2, 4, 8] {
            let workflow = made(n);
            let sets = sets_made(&workflow);
            assert!(
                sets < 8 * before,
                "{shape} of {n}: {sets} sets, {before} of half as many"
            );
            before = sets;
            assert_eq!(validate_wiring(&workflow), Vec::new(), "{shape} of {n}");
        }
    }
}

#[test]
fn picks_sharing_a_pass_refused() {
    // The last of twelve steps on the branch of the first, their own forks telling neither apart.
    let mut workflow = one_pick(12);
    let picks = workflow.instances.iter_mut();
    let pick = picks.filter(|node| node.name == "pick").last();
    let branches = &mut pick.expect("the picking router").branches;
    branches.pop();
    branches[0].instances.push("s11".to_owned());
    let said: Vec<String> = validate_wiring(&workflow)
        .iter()
        .map(ToString::to_string)
        .collect();
    let passes = |at: usize| {
        format!(
            "the passes on which 'pick' takes 's{}' and the passes on which 'a_s{at}' takes 'yes' and the passes on which 'b_s{at}' takes 'yes'",
            at % 11
        )
    };
    let sources: Vec<String> = (0..12)
        .map(|at| format!("'s{at}' on {}", passes(at)))
        .collect();
    assert_eq!(
        said,
        [format!(
            "'a' of the node 'last' is given whichever of its sources was made on a pass, and two of them could be made on one pass: {}",
            sources.join(", ")
        )]
    );
}

/// What a generated workflow is grown by, each source told by its place among the last ones made.
#[derive(Clone, Debug)]
enum Grown {
    /// A router of this many branches and a step on each.
    Fork(usize, usize),
    /// A step reading by each binding any of these, some a text where none was made.
    Step(Vec<(Vec<usize>, bool)>),
    /// A step gone back to from this many routers after it, and one on the last's way out.
    Loop(usize, usize),
}

/// The parts of a workflow, and which of its steps it ends at.
fn any_grown() -> impl Strategy<Value = (Vec<Grown>, Vec<bool>)> {
    let binding = (
        prop::collection::vec(0..8usize, 1..4),
        prop::bool::weighted(0.1),
    );
    let part = prop_oneof![
        4 => (0..8usize, 2..4usize).prop_map(|(from, count)| Grown::Fork(from, count)),
        5 => prop::collection::vec(binding, 1..4).prop_map(Grown::Step),
        1 => (0..8usize, 1..3usize).prop_map(|(from, forks)| Grown::Loop(from, forks)),
    ];
    let ends = prop::collection::vec(prop::bool::weighted(0.8), 40);
    (prop::collection::vec(part, 2..9), ends)
}

/// The workflow `parts` make, ending at each step `ends` names.
fn grown(parts: &[Grown], ends: &[bool]) -> WorkflowDefinition {
    let mut instances = vec![step("start", &[])];
    let mut made: Vec<(String, Option<usize>)> = vec![("start".to_owned(), None)];
    // `reader` reading any of `sources` as `parameter`, on the branches they were made on.
    let read = |instances: &mut Vec<NodeInstance>,
                reader: NodeInstance,
                parameter: &str,
                sources: &[(String, Option<usize>)]| {
        for (source, branch) in sources {
            let router = instances.iter_mut().find(|node| node.name == *source);
            if let Some((router, &branch)) = router.zip(branch.as_ref()) {
                router.branches[branch].instances.push(reader.name.clone());
            }
        }
        let named = sources.iter();
        let named: Vec<(&str, Option<&str>)> = named
            .map(|(source, branch)| (source.as_str(), branch.map(|_| "v")))
            .collect();
        match named.as_slice() {
            [(source, None)] => reader.bound(parameter, source),
            [(source, Some(input))] => reader.taking(parameter, source, input),
            several => reader.either(parameter, several),
        }
    };
    for (at, part) in parts.iter().enumerate() {
        let near = |made: &[(String, Option<usize>)], from: usize| {
            made[made.len() - 1 - from % made.len()].clone()
        };
        match part {
            Grown::Fork(from, count) => {
                let name = format!("r{at}");
                let from = near(&made, *from);
                let ways: Vec<String> = (0..*count).map(|way| format!("w{way}")).collect();
                let none: &[&str] = &[];
                let ways: Vec<(&str, &[&str])> = ways.iter().map(|w| (w.as_str(), none)).collect();
                let router = instance(&name, &name, &[]).branching(&ways);
                let router = read(&mut instances, router, "v", &[from]);
                instances.push(router);
                for way in 0..*count {
                    let on = format!("t{at}{way}");
                    let source = [(name.clone(), Some(way))];
                    let reader = read(&mut instances, instance(&on, &on, &[]), "a", &source);
                    instances.push(reader);
                    made.push((on, None));
                }
                made.push((name, Some(0)));
            }
            Grown::Step(bindings) => {
                let name = format!("s{at}");
                let mut reader = instance(&name, &name, &[]);
                for ((sources, otherwise), parameter) in bindings.iter().zip(["a", "b", "c"]) {
                    let mut from: Vec<(String, Option<usize>)> = Vec::new();
                    for &source in sources {
                        let source = near(&made, source);
                        if !from.contains(&source) {
                            from.push(source);
                        }
                    }
                    reader = read(&mut instances, reader, parameter, &from);
                    if *otherwise {
                        reader = reader.otherwise(parameter, "=");
                    }
                }
                instances.push(reader);
                made.push((name, None));
            }
            Grown::Loop(from, forks) => {
                let (entry, out) = (format!("e{at}"), format!("o{at}"));
                let from = near(&made, *from);
                let reader = read(&mut instances, instance(&entry, &entry, &[]), "a", &[from]);
                let place = instances.len();
                instances.push(reader);
                let mut last = (entry.clone(), None);
                let mut backs = Vec::new();
                for fork in 0..*forks {
                    let name = format!("b{at}{fork}");
                    let router = instance(&name, &name, &[]);
                    let router = router.branching(&[("on", &[]), ("back", &[])]);
                    let router = read(&mut instances, router, "v", &[last]);
                    instances.push(router);
                    backs.push((name.clone(), Some(1)));
                    last = (name, Some(0));
                }
                let reader = instances[place].clone();
                let reader = read(&mut instances, reader, "back", &backs).first("back", "-");
                instances[place].bindings = reader.bindings;
                let reader = read(&mut instances, instance(&out, &out, &[]), "a", &[last]);
                instances.push(reader);
                made.extend([(entry, None), (out, None)]);
            }
        }
    }
    let steps = instances.iter().filter(|node| node.branches.is_empty());
    let mut ends: Vec<&str> = steps
        .zip(ends.iter().cycle())
        .filter(|(_, ends)| **ends)
        .map(|(node, _)| node.name.as_str())
        .collect();
    if ends.is_empty() {
        ends.push("start");
    }
    let named: Vec<(&str, &str)> = ends.iter().map(|&end| (end, end)).collect();
    ending_at(wired(instances.clone(), "start"), &named)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(400))]

    /// The passes of any small workflow, sound or not, and every fault of them are told in the same
    /// words whatever order the routers are asked in: their own, from the last to the first, or any.
    #[test]
    fn passes_told_alike_in_any_order((parts, ends) in any_grown(), turns in prop::collection::vec(any::<u32>(), 40)) {
        let workflow = grown(&parts, &ends);
        let told = told_asking(&workflow, |asked| asked);
        let from_the_last = told_asking(&workflow, |mut asked| {
            asked.sort_unstable_by(|one, other| other.cmp(one));
            asked
        });
        prop_assert_eq!(&told, &from_the_last);
        let any = told_asking(&workflow, |mut asked| {
            asked.sort_by_key(|&number| turns[number % turns.len()]);
            asked
        });
        prop_assert_eq!(&told, &any);
    }
}
