//! What the runs of a built workflow took of its board: each step performed, each arrow that handed
//! something on, each text a run ended at, read from the records the engine kept.

use super::{Built, Checking, Element, Source, needs_of};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use toml_edit::{Document, Item, TableLike};

/// A run's record as text, and those of the runs it invoked, each by the instance invoking it.
pub struct Run {
    /// Where the record was read, for a message.
    pub place: String,
    /// The record.
    pub record: String,
    /// The invoking instance's name and the run it invoked, one for each time.
    pub invoked: Vec<(String, Run)>,
}

/// One activation: its instance, the ending it was made at, and its inputs' ids.
struct Activation {
    instance: String,
    way: Option<String>,
    inputs: BTreeMap<String, String>,
}

/// Where a context was made: at the ending named, none for a step naming none, or as the list of the parts
/// that ended at the list's own ending, which a record tells from the endings named beside it alone.
#[derive(PartialEq)]
enum Way {
    At(Option<String>),
    Besides(Vec<String>),
}

impl Way {
    /// Whether a binding taking `ending`, or any, is given what was made here.
    fn gives(&self, ending: Option<&String>) -> bool {
        ending.is_none_or(|ending| match self {
            Self::At(way) => way.as_ref() == Some(ending),
            Self::Besides(others) => !others.contains(ending),
        })
    }
}

/// A record as far as this needs it.
#[derive(Default)]
struct Read {
    ending: Option<String>,
    activations: Vec<Activation>,
    /// What each instance made, where it was made beside it: outputs and gatherings.
    made: Vec<(String, Way, String)>,
    /// The parts of each composition, and whether each context's text holds anything.
    parts: BTreeMap<String, Vec<String>>,
    full: BTreeSet<String>,
}

fn word(table: &dyn TableLike, key: &str) -> Option<String> {
    table.get(key).and_then(Item::as_str).map(str::to_owned)
}

/// The keys of the table under `key` with their texts; none without it.
fn words(table: &dyn TableLike, key: &str) -> BTreeMap<String, String> {
    table
        .get(key)
        .and_then(Item::as_table_like)
        .into_iter()
        .flat_map(TableLike::iter)
        .filter_map(|(name, item)| Some((name.to_owned(), item.as_str()?.to_owned())))
        .collect()
}

impl Read {
    // @A run's record read for what it took,TRACE_TAKEN_READ,trace,[],[DEC_RUNS_HELD_TO_THE_BOARD]
    /// What `record` holds of activations, outputs, gatherings and contexts.
    fn of(run: &Run) -> Result<Self, String> {
        let document = Document::parse(run.record.as_str())
            .map_err(|fault| format!("{}: {}", run.place, fault.message()))?;
        let mut read = Self {
            ending: word(document.as_table(), "ending"),
            ..Self::default()
        };
        let contexts = document.get("context").and_then(Item::as_table_like);
        for (id, context) in contexts.into_iter().flat_map(TableLike::iter) {
            let Some(context) = context.as_table_like() else {
                continue;
            };
            if word(context, "text").is_some_and(|text| !text.trim().is_empty()) {
                read.full.insert(id.to_owned());
            }
            let parts = context.get("parts").and_then(Item::as_array);
            let parts = parts.into_iter().flatten().filter_map(|part| part.as_str());
            let parts: Vec<String> = parts.map(str::to_owned).collect();
            if !parts.is_empty() {
                read.parts.insert(id.to_owned(), parts);
            }
        }
        let events = document.get("event").and_then(Item::as_array_of_tables);
        for event in events.into_iter().flatten() {
            let Some(instance) = word(event, "instance") else {
                continue;
            };
            if let Some(gathered) = word(event, "gathered") {
                let others = words(event, "going_on");
                let own = Way::Besides(others.keys().cloned().collect());
                read.made.push((instance.clone(), own, gathered));
                for (ending, made) in others {
                    let way = Way::At(Some(ending));
                    read.made.push((instance.clone(), way, made));
                }
                continue;
            }
            let output = word(event, "output");
            let routed = event.contains_key("route");
            if event.contains_key("performing") || (output.is_none() && !routed) {
                continue;
            }
            let way = word(event, "ending");
            if let Some(output) = output {
                let made = (instance.clone(), Way::At(way.clone()), output);
                read.made.push(made);
            }
            read.activations.push(Activation {
                instance,
                way,
                inputs: words(event, "inputs"),
            });
        }
        Ok(read)
    }

    /// Whether the context `id` renders as anything but blanks.
    fn holds(&self, id: &str) -> bool {
        self.full.contains(id)
            || self
                .parts
                .get(id)
                .is_some_and(|parts| parts.iter().any(|part| self.holds(part)))
    }

    /// Whether `id` is `of` or one of its parts.
    fn is_of(&self, id: &str, of: &str) -> bool {
        id == of
            || self
                .parts
                .get(of)
                .is_some_and(|parts| parts.iter().any(|part| part == id))
    }

    /// Whether the context `id` is what `source` reads: what its instance made, at the ending it
    /// names, or was given for the input it names.
    fn comes_from(&self, id: &str, source: &Source) -> bool {
        match &source.input {
            None => self.made.iter().any(|(instance, way, made)| {
                *instance == source.instance
                    && way.gives(source.ending.as_ref())
                    && self.is_of(id, made)
            }),
            Some(input) => self.activations.iter().any(|activation| {
                activation.instance == source.instance
                    && (source.ending.is_none() || activation.way == source.ending)
                    && activation
                        .inputs
                        .get(input)
                        .is_some_and(|given| self.is_of(id, given))
            }),
        }
    }
}

/// What the runs took of the structure's elements.
#[derive(Default)]
struct Taken {
    elements: BTreeSet<Element>,
    /// Each binding with the place of the source that gave it something.
    sources: BTreeSet<(usize, usize)>,
}

impl Taken {
    // @What each run took added up over the workflows it invoked,TRACE_TAKEN_RUNS,trace,[],[DEC_RUNS_HELD_TO_THE_BOARD]
    /// Adds what `run`, of the workflow at `workflow`, took, and each run it invoked.
    fn add(&mut self, built: &Built, workflow: usize, run: &Run) -> Result<(), String> {
        let read = Read::of(run)?;
        for (name, invoked) in &run.invoked {
            let inner = built
                .instance_in(workflow, name)
                .and_then(|index| built.instances[index].invokes)
                .ok_or(format!(
                    "{}: {name} invokes no workflow in the structure given",
                    invoked.place
                ))?;
            self.add(built, inner, invoked)?;
        }
        for activation in &read.activations {
            let index = built
                .instance_in(workflow, &activation.instance)
                .ok_or(format!(
                    "{}: {} is no instance in the structure given",
                    run.place, activation.instance
                ))?;
            self.elements.insert(Element::Instance(index));
            for (at, binding) in built.bindings.iter().enumerate() {
                let Some(given) = activation.inputs.get(&binding.parameter) else {
                    continue;
                };
                if binding.instance != index || !read.holds(given) {
                    continue;
                }
                if binding.sources.is_empty() {
                    self.elements.insert(Element::Binding(at));
                }
                for (place, source) in binding.sources.iter().enumerate() {
                    if read.comes_from(given, source) {
                        self.elements.insert(Element::Binding(at));
                        self.sources.insert((at, place));
                    }
                }
            }
            for (at, order) in built.orders.iter().enumerate() {
                let so = Way::At(order.ending.clone());
                let made = |name: &str, way: &Way| {
                    *name == order.after && (order.ending.is_none() || *way == so)
                };
                let routed = |activation: &Activation| {
                    activation.instance == order.after
                        && (order.ending.is_none() || activation.way == order.ending)
                };
                let kept = read.made.iter().any(|(name, way, _)| made(name, way))
                    || read.activations.iter().any(routed);
                if order.instance == index && kept {
                    self.elements.insert(Element::Order(at));
                }
            }
        }
        for (at, ending) in built.endings.iter().enumerate() {
            if ending.workflow == workflow && read.ending.as_ref() == Some(&ending.name) {
                self.elements.insert(Element::Ending(at));
            }
        }
        Ok(())
    }
}

// @The needs of a board no run took named,TRACE_TAKEN_COMPARE,trace,[],[DEC_RUNS_HELD_TO_THE_BOARD]
/// Each need of the board the graph's query gives that none of `runs` of the workflow `structure`
/// prints took, one sentence each, in order; or why they cannot be compared.
pub fn compare_taken(
    query: &Value,
    structure: &Value,
    runs: &[Run],
) -> Result<Vec<String>, String> {
    let needs = needs_of(query)?;
    let built = Built::read(structure)?;
    if built.workflows.is_empty() {
        return Err("the structure holds no workflow".to_owned());
    }
    let mut taken = Taken::default();
    for run in runs {
        taken.add(&built, 0, run)?;
    }
    let mut named: BTreeMap<&str, Vec<Element>> = BTreeMap::new();
    for element in built.all() {
        for id in built.labels(element) {
            if needs.contains_key(id) {
                named.entry(id.as_str()).or_default().push(element);
            }
        }
    }
    let checking = Checking {
        needs: &needs,
        built: &built,
        named,
        script: &|_| None,
        said: Vec::new(),
    };
    let mut said = Vec::new();
    for (id, need) in &needs {
        if need.note || need.held_not_built() {
            continue;
        }
        let elements = checking.named.get(id.as_str()).into_iter().flatten();
        let mut elements = elements.filter(|element| taken.elements.contains(element));
        let was = match (need.kind.as_str(), &need.leaves, &need.enters) {
            ("step", ..) => elements.any(|element| matches!(element, Element::Instance(_))),
            ("flow", Some(leaves), Some(enters)) => {
                elements.any(|element| checking.took(leaves, enters, *element, &taken))
            }
            ("part" | "mark", ..) => {
                need.kind == "part" && !need.sort.contains("each") || elements.next().is_some()
            }
            _ => true,
        };
        if !was {
            said.push(match need.kind.as_str() {
                "step" => format!("{id}: no run performed this step"),
                "flow" => format!("{id}: no run handed anything on by this arrow"),
                "part" => format!("{id}: no run went through this loop"),
                _ => format!("{id}: no run came to this text"),
            });
        }
    }
    Ok(said)
}

impl Checking<'_> {
    /// Whether what the runs took of `element` is the arrow from `leaves` to `enters` itself: a step given
    /// by it what its source made, not something further back, or a run ended where it ends at a text.
    fn took(&self, leaves: &str, enters: &str, element: Element, taken: &Taken) -> bool {
        let built = self.built;
        let index = match element {
            Element::Binding(index) => index,
            Element::Order(_) => return true,
            _ => return self.need(enters).is_some_and(|end| end.kind == "mark"),
        };
        let binding = &built.bindings[index];
        let owner = &built.instances[binding.instance];
        let mut given = Vec::new();
        built.filled(owner.workflow, &owner.name, &binding.parameter, &mut given);
        if !self.joins(enters, &given) {
            return false;
        }
        if binding.sources.is_empty() {
            let mut made = Vec::new();
            built.sources_of(binding, &mut made);
            return self.joins(leaves, &made);
        }
        binding.sources.iter().enumerate().any(|(place, source)| {
            let mut made = Vec::new();
            built.read_of(
                owner.workflow,
                &source.instance,
                source.input.as_deref(),
                source.ending.as_deref(),
                &mut made,
            );
            taken.sources.contains(&(index, place)) && self.joins(leaves, &made)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::{needs, one, structure};
    use super::*;

    /// A record ending at `ending` of `events`, a line each as `instance way output | parameter=id ...`,
    /// `-` where there is no way or no output, over contexts 1 to 9, texts all but the empty 8 and the
    /// composition 9 of 4 and 5.
    fn record(ending: &str, events: &[&str]) -> String {
        let mut text = format!("version = \"15\"\nending = \"{ending}\"\n");
        for event in events {
            let (made, inputs) = event.split_once('|').expect("made | inputs");
            let made: Vec<&str> = made.split_whitespace().collect();
            let [instance, way, output] = made[..] else {
                panic!("{event}")
            };
            text += &format!("\n[[event]]\ninstance = \"{instance}\"\n");
            match (way, output) {
                ("gathered", id) => {
                    text += &format!("gathered = \"{id}\"\ngoing_on = {{ wrong = \"5\" }}\n")
                }
                ("-", "-") => text += "route = [\"x\"]\n",
                ("called", id) => {
                    text += &format!("performing = \"call-1\"\noutput = \"{id}\"\n");
                }
                (branch, "-") => text += &format!("route = []\nbranch = \"{branch}\"\n"),
                ("-", id) => text += &format!("output = \"{id}\"\n"),
                (ending, id) => text += &format!("output = \"{id}\"\nending = \"{ending}\"\n"),
            }
            let inputs: Vec<String> = inputs
                .split_whitespace()
                .map(|input| {
                    let (parameter, id) = input.split_once('=').expect("parameter=id");
                    format!("{parameter} = \"{id}\"")
                })
                .collect();
            text += &format!("inputs = {{ {} }}\n", inputs.join(", "));
        }
        for id in 1..=7 {
            text += &format!("\n[context.{id}]\ntype = \"t\"\ntext = \"text {id}\"\n");
        }
        text + "\n[context.8]\ntype = \"t\"\ntext = \" \"\n\n[context.9]\ntype = \"t\"\nparts = [\"4\", \"5\"]\nseparator = \"\"\n"
    }

    fn run(ending: &str, events: &[&str], invoked: Vec<(&str, Run)>) -> Run {
        Run {
            place: format!("{ending}.toml"),
            record: record(ending, events),
            invoked: invoked
                .into_iter()
                .map(|(name, run)| (name.to_owned(), run))
                .collect(),
        }
    }

    const START: [&str; 3] = ["read - 1 |", "think - 2 | issue=1", "fork - - | thought=2"];

    /// The sample's loop ending at `ending`.
    fn looped(ending: &str) -> Run {
        let judge = format!("judge {ending} 3 | answer=2");
        run(ending, &["each - 2 | item=1", &judge], Vec::new())
    }

    /// The four runs that together take all of the sample: the loop ending each way, the hint, the stop.
    fn all() -> Vec<Run> {
        let start = |more: &[&'static str]| [&START, more].concat();
        vec![
            run(
                "done",
                &start(&["loop fine 3 | item=2", "run - 4 | results=3 facts=2"]),
                vec![("loop", looped("fine"))],
            ),
            run(
                "done",
                &start(&["loop wrong 3 | item=2", "run - 4 | wrong=3 facts=2"]),
                vec![("loop", looped("wrong"))],
            ),
            run(
                "none",
                &start(&["ask - - | why=2", "hint - 3 | why=2"]),
                Vec::new(),
            ),
            run(
                "stopped",
                &start(&["ask stop - | why=2", "stopped - 3 |"]),
                Vec::new(),
            ),
        ]
    }

    fn said(runs: &[Run]) -> Vec<String> {
        compare_taken(&needs(), &structure(), runs).expect("they compare")
    }

    #[test]
    fn runs_taking_all_leave_nothing() {
        assert_eq!(said(&all()), Vec::<String>::new());
    }

    #[test]
    fn what_no_run_took_is_named() {
        let without = |at: usize| {
            let mut runs = all();
            runs.remove(at);
            said(&runs)
        };
        assert_eq!(
            without(0),
            ["FLOW_LOOP_RUN: no run handed anything on by this arrow"]
        );
        assert_eq!(
            without(1),
            ["FLOW_JUDGE_RUN: no run handed anything on by this arrow"]
        );
        assert_eq!(
            without(2),
            [
                "FLOW_ASK_HINT: no run handed anything on by this arrow",
                "STEP_HINT: no run performed this step",
            ]
        );
        assert_eq!(without(3), ["MARK_STOP: no run came to this text"]);
        let none = said(&[]);
        one(&none, "PART_LOOP: no run went through this loop");
        one(
            &none,
            "FLOW_READ_RUN: no run handed anything on by this arrow",
        );
        assert!(
            !none
                .iter()
                .any(|line| line.contains("PART_ONE") || line.contains("MARK_NET")),
            "{none:?}"
        );
    }

    #[test]
    fn a_context_from_elsewhere_or_of_nothing_is_no_arrow_taken() {
        // Handed an empty text, a declared first text, or what another instance made.
        for (given, made) in [("8", "8"), ("7", "2"), ("1", "2")] {
            let mut runs = all();
            for run in &mut runs {
                run.record = run
                    .record
                    .replace("thought = \"2\"", &format!("thought = \"{given}\""));
                run.record = run.record.replace(
                    "output = \"2\"\ninputs = { issue",
                    &format!("output = \"{made}\"\ninputs = {{ issue"),
                );
            }
            one(
                &said(&runs),
                "FLOW_THINK_FORK: no run handed anything on by this arrow",
            );
        }
    }

    #[test]
    fn a_part_of_a_list_and_a_gathering_are_what_their_step_made() {
        let mut runs = all();
        // think makes the composition 9 of 4 and 5, the loop is given 4; it ends in a gathering whose
        // parts went on past an ending are 5.
        runs[0].record = record(
            "done",
            &[
                "read - 1 |",
                "think - 9 | issue=1",
                "fork - - | thought=9",
                "loop fine 3 | item=4",
                "loop gathered 3 |",
                "run - 6 | results=3 wrong=5 facts=9",
            ],
        );
        runs.remove(1);
        assert_eq!(said(&runs), Vec::<String>::new());
    }

    #[test]
    fn a_list_of_the_parts_at_its_own_ending_is_given_to_what_takes_that_ending() {
        let mut runs = all();
        // The list 7 of the parts ending fine, which no part made; 5 is the list of those that went on.
        let events = ["loop fine 3 | item=2", "loop gathered 7 |"];
        let taken = |runs: &mut Vec<Run>, given: &str| {
            runs[0].record = record("done", &[&START[..], &events, &[given]].concat());
            said(runs)
        };
        assert_eq!(
            taken(&mut runs, "run - 6 | results=7 facts=2"),
            Vec::<String>::new()
        );
        runs.remove(1);
        one(
            &taken(&mut runs, "run - 6 | results=5 wrong=7 facts=2"),
            "FLOW_LOOP_RUN: no run handed anything on by this arrow",
        );
        one(
            &taken(&mut runs, "run - 6 | results=5 wrong=7 facts=2"),
            "FLOW_JUDGE_RUN: no run handed anything on by this arrow",
        );
    }

    #[test]
    fn an_order_is_kept_only_once_what_it_follows_ended_so() {
        let mut structure = structure();
        structure["instances"][7]["after"] =
            serde_json::json!([{"instance": "loop", "ending": "wrong", "label": "FLOW_READ_RUN"}]);
        let only = |at: usize| {
            let runs = vec![all().remove(at)];
            compare_taken(&needs(), &structure, &runs).expect("they compare")
        };
        one(
            &only(0),
            "FLOW_READ_RUN: no run handed anything on by this arrow",
        );
        assert!(!only(1).iter().any(|line| line.contains("FLOW_READ_RUN")));
    }

    #[test]
    fn an_order_after_a_router_is_kept_once_it_routed() {
        let mut structure = structure();
        structure["instances"][7]["after"] =
            serde_json::json!([{"instance": "fork", "label": "FLOW_READ_RUN"}]);
        let after = |events: &[&str]| {
            let runs = [run("none", events, Vec::new())];
            compare_taken(&needs(), &structure, &runs).expect("they compare")
        };
        let kept = after(&[&START[..], &["run - 4 | facts=2"]].concat());
        assert!(
            !kept.iter().any(|line| line.contains("FLOW_READ_RUN")),
            "{kept:?}"
        );
        one(
            &after(&["think - 2 | issue=1", "run - 4 | facts=2"]),
            "FLOW_READ_RUN",
        );
    }

    #[test]
    fn what_was_made_at_another_ending_or_by_a_called_step_is_no_arrow_taken() {
        let mut runs = all();
        runs[0] = run(
            "done",
            &[
                &START[..],
                &["loop wrong 3 | item=2", "run - 4 | results=3 facts=2"],
            ]
            .concat(),
            vec![("loop", looped("wrong"))],
        );
        one(
            &said(&runs),
            "FLOW_LOOP_RUN: no run handed anything on by this arrow",
        );
        let called = [
            "read - 1 |",
            "think called 5 | query=1",
            "think - 2 | issue=1",
            "fork - - | thought=5",
        ];
        one(
            &said(&[run("none", &called, Vec::new())]),
            "FLOW_THINK_FORK: no run",
        );
    }

    #[test]
    fn each_source_of_alternatives_is_an_arrow_of_its_own() {
        let mut structure = structure();
        let bindings = &mut structure["instances"][7]["bindings"];
        bindings[0]["sources"] = serde_json::json!([
            {"instance": "loop", "ending": "fine"}, {"instance": "think"}
        ]);
        bindings[0]["label"] = serde_json::json!("FLOW_LOOP_RUN FLOW_THINK_RUN");
        let mut needs = needs();
        needs
            .as_array_mut()
            .expect("needs")
            .push(serde_json::json!({
                "id": "FLOW_THINK_RUN", "type": "flow", "flow_kind": "hands_on",
                "leaves": ["STEP_THINK"], "enters": ["STEP_RUN"]
            }));
        let given = |results: &str| {
            let events = [&START[..], &["loop fine 3 | item=2", results]].concat();
            let runs = [run("none", &events, vec![("loop", looped("fine"))])];
            compare_taken(&needs, &structure, &runs).expect("they compare")
        };
        let (of_loop, of_think) = (given("run - 4 | results=3"), given("run - 4 | results=2"));
        let named = |said: &[String], id: &str| said.iter().any(|line| line.starts_with(id));
        assert!(!named(&of_loop, "FLOW_LOOP_RUN") && named(&of_loop, "FLOW_THINK_RUN"));
        assert!(named(&of_think, "FLOW_LOOP_RUN") && !named(&of_think, "FLOW_THINK_RUN"));
    }

    #[test]
    fn a_context_handed_along_an_arrow_does_not_take_it() {
        let mut structure = structure();
        structure["instances"][7]["bindings"][2]["label"] =
            serde_json::json!("FLOW_THINK_FORK FLOW_FORK_EACH FLOW_EACH_JUDGE FLOW_JUDGE_RUN");
        let events = [
            "read - 1 |",
            "think - 2 | issue=1",
            "fork - - | thought=8",
            "run - 4 | facts=2",
        ];
        let runs = [run("none", &events, Vec::new())];
        let said = compare_taken(&needs(), &structure, &runs).expect("they compare");
        one(&said, "FLOW_THINK_FORK: no run");
        one(&said, "FLOW_JUDGE_RUN: no run");
    }

    #[test]
    fn records_of_another_workflow_are_refused() {
        let refused =
            |runs: Vec<Run>| compare_taken(&needs(), &structure(), &runs).expect_err("refused");
        let other = run("done", &["nobody - 1 |"], Vec::new());
        assert_eq!(
            refused(vec![other]),
            "done.toml: nobody is no instance in the structure given"
        );
        let inside = run("done", &START, vec![("think", looped("fine"))]);
        assert_eq!(
            refused(vec![inside]),
            "fine.toml: think invokes no workflow in the structure given"
        );
        let mut broken = looped("fine");
        broken.record = "version = ".to_owned();
        assert!(refused(vec![broken]).starts_with("fine.toml: "));
        let nothing = compare_taken(&needs(), &serde_json::json!({}), &[]);
        assert_eq!(nothing, Err("the structure holds no workflow".to_owned()));
    }
}
