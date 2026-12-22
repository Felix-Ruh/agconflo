//! A workflow as `agconflo check --structure` prints it, held to the needs recording its planning
//! board both ways: each element labelled with the needs it builds, each need built as it says.

use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

pub mod taken;

/// One need of the board, as the graph's query gives it.
#[derive(Debug)]
struct Need {
    kind: String,
    sort: String,
    note: bool,
    content: String,
    statement: String,
    within: Option<String>,
    leaves: Option<String>,
    enters: Option<String>,
    asked_at: Vec<String>,
    during: Option<String>,
    bounds: Vec<String>,
    value: Option<String>,
}

impl Need {
    /// Whether it is a question or a decision, which the build holds and nothing builds.
    fn held_not_built(&self) -> bool {
        self.kind == "question" || self.kind == "dec"
    }
}

/// The needs by id, each row's first `within`, `leaves`, `enters` and `during`, and every
/// `asked_at` and `bounds`, each once.
fn needs_of(query: &Value) -> Result<BTreeMap<String, Need>, String> {
    let rows = query.as_array().ok_or("the needs are no JSON array")?;
    let mut needs = BTreeMap::new();
    for row in rows {
        let text = |name: &str| row.get(name).and_then(Value::as_str).map(str::to_owned);
        let first = |name: &str| {
            row.get(name)
                .and_then(Value::as_array)
                .and_then(|ids| ids.iter().find_map(Value::as_str))
                .map(str::to_owned)
        };
        let every = |name: &str| {
            let ids: BTreeSet<String> = listed(row, name)
                .iter()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect();
            ids.into_iter().collect()
        };
        let id = text("id").ok_or("a need without an id")?;
        let kind = text("type").unwrap_or_default();
        let sort = ["step_kind", "part_kind", "flow_kind"]
            .iter()
            .find_map(|name| text(name))
            .unwrap_or_default();
        let note =
            kind == "mark" && text("content").is_some_and(|text| text.starts_with("**Net:**"));
        needs.insert(
            id,
            Need {
                kind,
                sort,
                note,
                content: text("content").unwrap_or_default(),
                statement: text("statement").unwrap_or_default(),
                within: first("within"),
                leaves: first("leaves"),
                enters: first("enters"),
                asked_at: every("asked_at"),
                during: first("during"),
                bounds: every("bounds"),
                value: text("value"),
            },
        );
    }
    Ok(needs)
}

#[derive(Default)]
struct Workflow {
    manifest: String,
    invoked_by: Option<usize>,
    output: Option<String>,
    modules: Vec<(String, String)>,
    instances: BTreeMap<String, usize>,
    sections: BTreeMap<String, usize>,
    endings: BTreeMap<String, usize>,
}

struct Instance {
    workflow: usize,
    name: String,
    labels: Vec<String>,
    kind: String,
    endings: bool,
    default: bool,
    secrets: bool,
    globals: Vec<String>,
    script: Option<String>,
    section: Option<String>,
    branches: Vec<String>,
    invokes: Option<usize>,
    fills: Vec<(String, String, String)>,
}

/// What a binding reads: an instance's output or the ending of it named, or what it was given
/// for an input.
struct Source {
    instance: String,
    input: Option<String>,
    ending: Option<String>,
}

struct Binding {
    instance: usize,
    parameter: String,
    /// None where the binding takes the workflow's argument.
    sources: Vec<Source>,
    each: bool,
    caps: Vec<(&'static str, String)>,
    labels: Vec<String>,
}

struct Order {
    instance: usize,
    after: String,
    ending: Option<String>,
    labels: Vec<String>,
}

struct Section {
    workflow: usize,
    name: String,
    within: Option<String>,
    labels: Vec<String>,
}

struct Ending {
    workflow: usize,
    name: String,
    instance: String,
    ending: Option<String>,
    input: Option<String>,
    labels: Vec<String>,
}

/// An element of the structure that a label may name needs on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Element {
    Instance(usize),
    Binding(usize),
    Order(usize),
    Section(usize),
    Ending(usize),
}

fn text(value: &Value, name: &str) -> Option<String> {
    value.get(name).and_then(Value::as_str).map(str::to_owned)
}

fn listed<'v>(value: &'v Value, name: &str) -> &'v [Value] {
    value
        .get(name)
        .and_then(Value::as_array)
        .map_or(&[], Vec::as_slice)
}

// @A label read as the ids of the needs its element builds,TRACE_BUILT_LABELS,trace,[],[DEC_BOARD_ELEMENTS_LABELLED_BY_THEIR_NEEDS]
/// The ids a `label` names, split at blanks; none for no label.
fn labels(value: &Value) -> Vec<String> {
    text(value, "label")
        .map(|label| label.split_whitespace().map(str::to_owned).collect())
        .unwrap_or_default()
}

/// The structure printed, every workflow in it flattened into its elements.
#[derive(Default)]
struct Built {
    workflows: Vec<Workflow>,
    instances: Vec<Instance>,
    bindings: Vec<Binding>,
    orders: Vec<Order>,
    sections: Vec<Section>,
    endings: Vec<Ending>,
}

impl Built {
    // @The structure printed read into its elements,TRACE_BUILT_READ,trace,[],[DEC_BUILT_CHECKED_BY_THE_BOARD_TOOL, DEC_STRUCTURE_PRINTED_BY_CHECK]
    /// The structure `printed`, nothing where it is empty; fails where it is no structure.
    fn read(printed: &Value) -> Result<Built, String> {
        let mut built = Built::default();
        let empty =
            printed.is_null() || printed.as_object().is_some_and(|fields| fields.is_empty());
        if !empty {
            built.workflow(printed, None)?;
        }
        Ok(built)
    }

    fn workflow(&mut self, printed: &Value, invoked_by: Option<usize>) -> Result<usize, String> {
        let manifest = text(printed, "manifest").ok_or("a workflow without its manifest")?;
        let index = self.workflows.len();
        self.workflows.push(Workflow {
            manifest,
            invoked_by,
            output: text(printed, "output"),
            modules: listed(printed, "modules")
                .iter()
                .filter_map(|module| Some((text(module, "name")?, text(module, "file")?)))
                .collect(),
            ..Workflow::default()
        });
        if printed.get("again").and_then(Value::as_bool) == Some(true) {
            return Ok(index);
        }
        for section in listed(printed, "sections") {
            let name = text(section, "name").ok_or("a section without a name")?;
            self.workflows[index]
                .sections
                .insert(name.clone(), self.sections.len());
            self.sections.push(Section {
                workflow: index,
                name,
                within: text(section, "within"),
                labels: labels(section),
            });
        }
        for ending in listed(printed, "endings") {
            let name = text(ending, "name").ok_or("an ending without a name")?;
            self.workflows[index]
                .endings
                .insert(name.clone(), self.endings.len());
            self.endings.push(Ending {
                workflow: index,
                name,
                instance: text(ending, "instance").unwrap_or_default(),
                ending: text(ending, "ending"),
                input: text(ending, "input"),
                labels: labels(ending),
            });
        }
        for instance in listed(printed, "instances") {
            self.instance(index, instance)?;
        }
        Ok(index)
    }

    fn instance(&mut self, workflow: usize, printed: &Value) -> Result<(), String> {
        let name = text(printed, "name").ok_or("an instance without a name")?;
        let index = self.instances.len();
        self.workflows[workflow]
            .instances
            .insert(name.clone(), index);
        let fills = listed(printed, "fills")
            .iter()
            .map(|fill| {
                (
                    text(fill, "parameter").unwrap_or_default(),
                    text(fill, "instance").unwrap_or_default(),
                    text(fill, "its_parameter").unwrap_or_default(),
                )
            })
            .collect();
        let branches = listed(printed, "branches")
            .iter()
            .flat_map(|branch| listed(branch, "instances"))
            .filter_map(Value::as_str)
            .map(str::to_owned)
            .collect();
        self.instances.push(Instance {
            workflow,
            name,
            labels: labels(printed),
            kind: text(printed, "kind").unwrap_or_default(),
            endings: !listed(printed, "endings").is_empty(),
            default: text(printed, "default").is_some(),
            secrets: !listed(&printed["tool"], "secrets").is_empty(),
            globals: listed(printed, "globals")
                .iter()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect(),
            script: text(printed, "script"),
            section: text(printed, "section"),
            branches,
            invokes: None,
            fills,
        });
        for binding in listed(printed, "bindings") {
            self.bindings.push(Binding {
                instance: index,
                parameter: text(binding, "parameter").unwrap_or_default(),
                sources: listed(binding, "sources")
                    .iter()
                    .map(|source| Source {
                        instance: text(source, "instance").unwrap_or_default(),
                        input: text(source, "input"),
                        ending: text(source, "ending"),
                    })
                    .collect(),
                each: binding.get("each").and_then(Value::as_bool) == Some(true),
                caps: ["rounds", "most"]
                    .into_iter()
                    .filter_map(|cap| Some((cap, binding.get(cap)?.as_u64()?.to_string())))
                    .collect(),
                labels: labels(binding),
            });
        }
        for after in listed(printed, "after") {
            self.orders.push(Order {
                instance: index,
                after: text(after, "instance").unwrap_or_default(),
                ending: text(after, "ending"),
                labels: labels(after),
            });
        }
        if let Some(invoked) = printed.get("invokes").filter(|invoked| invoked.is_object()) {
            let inner = self.workflow(invoked, Some(index))?;
            self.instances[index].invokes = Some(inner);
        }
        Ok(())
    }

    fn all(&self) -> Vec<Element> {
        let mut all = Vec::new();
        all.extend((0..self.instances.len()).map(Element::Instance));
        all.extend((0..self.bindings.len()).map(Element::Binding));
        all.extend((0..self.orders.len()).map(Element::Order));
        all.extend((0..self.sections.len()).map(Element::Section));
        all.extend((0..self.endings.len()).map(Element::Ending));
        all
    }

    fn labels(&self, element: Element) -> &[String] {
        match element {
            Element::Instance(index) => &self.instances[index].labels,
            Element::Binding(index) => &self.bindings[index].labels,
            Element::Order(index) => &self.orders[index].labels,
            Element::Section(index) => &self.sections[index].labels,
            Element::Ending(index) => &self.endings[index].labels,
        }
    }

    /// The workflow holding an element.
    fn workflow_of(&self, element: Element) -> usize {
        match element {
            Element::Instance(index) => self.instances[index].workflow,
            Element::Binding(index) => self.instances[self.bindings[index].instance].workflow,
            Element::Order(index) => self.instances[self.orders[index].instance].workflow,
            Element::Section(index) => self.sections[index].workflow,
            Element::Ending(index) => self.endings[index].workflow,
        }
    }

    /// An element as a person finds it: its workflow's manifest, then what and where it is.
    fn describe(&self, element: Element) -> String {
        let owner = |index: usize| &self.instances[index];
        let (workflow, what) = match element {
            Element::Instance(index) => (
                owner(index).workflow,
                format!("the instance {}", owner(index).name),
            ),
            Element::Binding(index) => {
                let binding = &self.bindings[index];
                let instance = owner(binding.instance);
                (
                    instance.workflow,
                    format!("{}'s binding {}", instance.name, binding.parameter),
                )
            }
            Element::Order(index) => {
                let order = &self.orders[index];
                let instance = owner(order.instance);
                (
                    instance.workflow,
                    format!("{}'s order after {}", instance.name, order.after),
                )
            }
            Element::Section(index) => (
                self.sections[index].workflow,
                format!("the section {}", self.sections[index].name),
            ),
            Element::Ending(index) => (
                self.endings[index].workflow,
                format!("the ending {}", self.endings[index].name),
            ),
        };
        format!("{}: {what}", self.workflows[workflow].manifest)
    }

    fn instance_in(&self, workflow: usize, name: &str) -> Option<usize> {
        self.workflows[workflow].instances.get(name).copied()
    }

    /// The section or the instance invoking its workflow that holds `element`, if any.
    fn container(&self, element: Element) -> Option<Element> {
        let (workflow, section) = match element {
            Element::Instance(index) => (
                self.instances[index].workflow,
                &self.instances[index].section,
            ),
            Element::Section(index) => {
                (self.sections[index].workflow, &self.sections[index].within)
            }
            _ => return None,
        };
        match section {
            Some(name) => self.workflows[workflow]
                .sections
                .get(name)
                .map(|&index| Element::Section(index)),
            None => self.workflows[workflow].invoked_by.map(Element::Instance),
        }
    }

    /// The instances that make what `binding` reads, each source's in turn.
    fn sources_of(&self, binding: &Binding, chain: &mut Vec<usize>) {
        let workflow = self.instances[binding.instance].workflow;
        if binding.sources.is_empty() {
            self.argument_of(binding.instance, &binding.parameter, chain);
        }
        for source in &binding.sources {
            let ending = source.ending.as_deref();
            self.read_of(
                workflow,
                &source.instance,
                source.input.as_deref(),
                ending,
                chain,
            );
        }
    }

    /// The instances that make what is read of `name`: what it was given for `input`, or its
    /// output or its `ending`.
    fn read_of(
        &self,
        workflow: usize,
        name: &str,
        input: Option<&str>,
        ending: Option<&str>,
        chain: &mut Vec<usize>,
    ) {
        let Some(input) = input else {
            self.made_by(workflow, name, ending, chain);
            return;
        };
        if let Some(index) = self.instance_in(workflow, name) {
            if !chain.contains(&index) {
                chain.push(index);
                self.given_to(index, input, chain);
            }
        }
    }

    // @An input a binding reads followed to what made it,TRACE_BUILT_INPUTS,trace,[],[DEC_BOARD_CONTEXT_HANDED_ALONG_ITS_ARROWS, DEC_BUILT_ARROW_JOINS_ITS_ENDS]
    /// The instances that make what the instance `index` is given for `parameter`: its binding's,
    /// or where nothing binds it, those of the invoking instance's parameter filling it.
    fn given_to(&self, index: usize, parameter: &str, chain: &mut Vec<usize>) {
        if let Some(binding) = self
            .bindings
            .iter()
            .find(|binding| binding.instance == index && binding.parameter == parameter)
        {
            self.sources_of(binding, chain);
            return;
        }
        self.argument_of(index, parameter, chain);
    }

    /// The instances that make what the invoking instance gives for `parameter` of the instance
    /// `index`; none in the top workflow.
    fn argument_of(&self, index: usize, parameter: &str, chain: &mut Vec<usize>) {
        let instance = &self.instances[index];
        let Some(outer) = self.workflows[instance.workflow].invoked_by else {
            return;
        };
        for (filled, inside, its) in &self.instances[outer].fills {
            if *inside == instance.name && its == parameter {
                self.given_to(outer, filled, chain);
            }
        }
    }

    /// The instances that make what a binding of `name` taking `ending` reads, through every
    /// invoked workflow's output or ending; each instance once.
    fn made_by(&self, workflow: usize, name: &str, ending: Option<&str>, chain: &mut Vec<usize>) {
        let Some(index) = self.instance_in(workflow, name) else {
            return;
        };
        if chain.contains(&index) {
            return;
        }
        chain.push(index);
        let Some(inner) = self.instances[index].invokes else {
            return;
        };
        let invoked = &self.workflows[inner];
        match ending {
            Some(ending) => {
                if let Some(&at) = invoked.endings.get(ending) {
                    let end = &self.endings[at];
                    let (input, ending) = (end.input.as_deref(), end.ending.as_deref());
                    self.read_of(inner, &end.instance, input, ending, chain);
                }
            }
            None => {
                if let Some(output) = &invoked.output {
                    self.made_by(inner, output, None, chain);
                }
            }
        }
    }

    /// The instances `parameter` of `name` is given to, through every invoked workflow it fills.
    fn filled(&self, workflow: usize, name: &str, parameter: &str, chain: &mut Vec<usize>) {
        let Some(index) = self.instance_in(workflow, name) else {
            return;
        };
        if chain.contains(&index) {
            return;
        }
        chain.push(index);
        let Some(inner) = self.instances[index].invokes else {
            return;
        };
        for (filled, inside, its) in &self.instances[index].fills {
            if filled == parameter {
                self.filled(inner, inside, its, chain);
            }
        }
    }
}

/// The path of `file` as the manifest `manifest` writes it, from the top manifest's folder, `top`
/// where that manifest is the top one, each `..` in it resolved.
fn beside(manifest: &str, file: &str, top: bool) -> String {
    let folder = match manifest.rsplit_once('/') {
        Some((folder, _)) if !top => folder,
        _ => "",
    };
    let mut path: Vec<&str> = Vec::new();
    for part in folder.split('/').chain(file.split('/')) {
        match part {
            "" | "." => {}
            ".." if path.last().is_some_and(|last| *last != "..") => {
                path.pop();
            }
            _ => path.push(part),
        }
    }
    path.join("/")
}

/// Whether `script` requires the module `name`.
fn requires(script: &str, name: &str) -> bool {
    ['\'', '"'].iter().any(|quote| {
        ["require(", "require ", "require"]
            .iter()
            .any(|call| script.contains(&format!("{call}{quote}{name}{quote}")))
    })
}

/// The numbers `text` writes in figures, each a word of its own but for the signs around it.
fn numbers(text: &str) -> Vec<&str> {
    text.split_whitespace()
        .map(|word| word.trim_matches(|sign: char| !sign.is_alphanumeric()))
        .filter(|word| !word.is_empty() && word.chars().all(|digit| digit.is_ascii_digit()))
        .collect()
}

/// The limit `text` writes, "3 tries", "2 no's", "3 at most" or "top N", as it stands there.
fn limit_in(text: &str) -> Option<String> {
    let words: Vec<&str> = text
        .split_whitespace()
        .map(|word| word.trim_matches(|sign: char| !sign.is_alphanumeric()))
        .collect();
    (0..words.len()).find_map(|at| {
        let figure = !words[at].is_empty() && words[at].chars().all(|sign| sign.is_ascii_digit());
        let more = match &words[at + 1..] {
            [unit, ..] if figure && ["tries", "times", "no's"].contains(unit) => 1,
            ["at", "most", ..] if figure => 2,
            ["N", ..] if words[at] == "top" => 1,
            _ => return None,
        };
        Some(words[at..=at + more].join(" "))
    })
}

/// The model steps `text` counts, "3 model steps", if it counts any.
fn model_steps_in(text: &str) -> Option<usize> {
    let words: Vec<&str> = text.split_whitespace().collect();
    words.windows(3).find_map(|three| {
        let steps = three[2].trim_end_matches(|sign: char| !sign.is_alphanumeric());
        (three[1] == "model" && steps.starts_with("step"))
            .then(|| three[0].parse().ok())
            .flatten()
    })
}

/// What `line` sets where it names the decision `id` in a comment: the number after its last `=`
/// before the comment, nothing where it sets none; `None` for a line not naming it.
fn set_by(line: &str, id: &str) -> Option<Option<String>> {
    let (code, comment) = line.split_once("--")?;
    let named = comment
        .split(|sign: char| !(sign.is_ascii_alphanumeric() || sign == '_'))
        .any(|word| word == id);
    named.then(|| {
        let value = code.rsplit_once('=')?.1.trim();
        let number = !value.is_empty() && value.chars().all(|digit| digit.is_ascii_digit());
        number.then(|| value.to_owned())
    })
}

/// The needs, the structure, the elements naming each need, and what the checks found.
struct Checking<'a> {
    needs: &'a BTreeMap<String, Need>,
    built: &'a Built,
    named: BTreeMap<&'a str, Vec<Element>>,
    script: &'a dyn Fn(&str) -> Option<String>,
    said: Vec<String>,
}

impl Checking<'_> {
    fn need(&self, id: &str) -> Option<&Need> {
        self.needs.get(id)
    }

    /// The step or part an element builds, its first such id.
    fn builds(&self, element: Element) -> Option<&str> {
        self.built
            .labels(element)
            .iter()
            .map(String::as_str)
            .find(|id| {
                self.need(id)
                    .is_some_and(|need| need.kind == "step" || need.kind == "part")
            })
    }

    /// The steps and parts holding `element`, innermost first, as the structure places it.
    fn held_by(&self, element: Element) -> Vec<&str> {
        let mut held = Vec::new();
        let mut at = self.built.container(element);
        while let Some(container) = at {
            if let Some(id) = self.builds(container) {
                held.push(id);
            }
            at = self.built.container(container);
        }
        held
    }

    /// Whether one of `chain`'s instances is the end `id` names, or lies within it.
    fn joins(&self, id: &str, chain: &[usize]) -> bool {
        let Some(end) = self.need(id) else {
            return false;
        };
        chain.iter().any(|&index| {
            let element = Element::Instance(index);
            self.built.labels(element).iter().any(|label| label == id)
                || (end.kind == "part" && self.held_by(element).contains(&id))
        })
    }

    // @A label naming nothing of the board refused,TRACE_BUILT_UNNAMED,trace,[],[DEC_BOARD_ELEMENTS_LABELLED_BY_THEIR_NEEDS, DEC_BOARD_BLOCK_DRAWN_CLOSED]
    /// Each element no need names, or naming one that is no need or a note; within a block, which
    /// the board draws closed, each naming anything but a question asked at its step.
    fn elements(&mut self) {
        for element in self.built.all() {
            let described = self.built.describe(element);
            let ids = self.built.labels(element);
            if let Some((step, _)) = self.block_of(self.built.workflow_of(element)) {
                let stray: Vec<String> = ids
                    .iter()
                    .filter(|id| {
                        !matches!(element, Element::Instance(_))
                            || !self
                                .need(id)
                                .is_some_and(|need| need.asked_at.iter().any(|at| at == step))
                    })
                    .map(|id| {
                        format!("{described}: labelled {id} inside {step}, where only an instance is, by a question asked there")
                    })
                    .collect();
                self.said.extend(stray);
                continue;
            }
            if ids.is_empty() {
                self.said
                    .push(format!("{described}: labelled with no need of the board"));
            }
            for id in ids {
                match self.needs.get(id) {
                    None => self.said.push(format!(
                        "{described}: labelled {id}, which names no need of the board"
                    )),
                    Some(need) if need.held_not_built() => {
                        let what = if need.kind == "dec" {
                            "decision"
                        } else {
                            "question"
                        };
                        self.said.push(format!(
                            "{described}: labelled {id}, a {what}, which no element builds"
                        ));
                    }
                    Some(need) if need.note => self.said.push(format!(
                        "{described}: labelled {id}, a note, which nothing builds"
                    )),
                    Some(_) => {}
                }
            }
        }
    }

    // @A step built as one instance of the kind its block draws,TRACE_BUILT_KINDS,trace,[],[DEC_BOARD_FORK_ROUTES_OR_ENDS, DEC_BOARD_GITHUB_STEP_HOLDS_A_SECRET, DEC_DEFAULT_ROUTE_WHERE_NOBODY_ANSWERS]
    /// A step built by exactly one instance, of the kind its block draws, an ending beside it
    /// where its text names one; what holds it compared.
    fn step(&mut self, id: &str, need: &Need, elements: &[Element]) {
        let instances: Vec<usize> = elements
            .iter()
            .filter_map(|element| match element {
                Element::Instance(index) => Some(*index),
                _ => None,
            })
            .collect();
        for &element in elements {
            if matches!(element, Element::Instance(_) | Element::Ending(_))
                || self.route_in_text(id, need, element)
            {
                continue;
            }
            let described = self.built.describe(element);
            self.said.push(format!(
                "{id}: a step, built by {described}, which is no instance"
            ));
        }
        match instances.as_slice() {
            [] => self
                .said
                .push(format!("{id}: a step, built by no instance")),
            [index] => {
                let instance = &self.built.instances[*index];
                let fork = instance.kind == "router"
                    || (instance.endings && !instance.kind.starts_with("person"));
                let fits = match need.sort.as_str() {
                    "model" | "code" => instance.kind == "script" || instance.kind == "workflow",
                    "tool" => instance.kind == "tool" && !instance.secrets,
                    "github" => instance.kind == "tool" && instance.secrets,
                    "person" => instance.kind == "person",
                    "model_fork" | "code_fork" => fork,
                    "ask" => instance.kind == "person_router" && instance.default,
                    _ => false,
                };
                if !fits {
                    let secrets = if instance.secrets {
                        " naming a secret"
                    } else {
                        ""
                    };
                    let default = if instance.kind == "person_router" && !instance.default {
                        " with no default"
                    } else {
                        ""
                    };
                    let endings = if instance.endings {
                        " with endings"
                    } else {
                        ""
                    };
                    let described = self.built.describe(Element::Instance(*index));
                    let article = if need.sort.starts_with('a') {
                        "an"
                    } else {
                        "a"
                    };
                    self.said.push(format!(
                        "{id}: {article} {} step, built by {described}, a {}{secrets}{default}{endings}",
                        need.sort, instance.kind
                    ));
                }
                self.placed(id, need, Element::Instance(*index));
            }
            [first, second, ..] => {
                let (first, second) = (
                    self.built.describe(Element::Instance(*first)),
                    self.built.describe(Element::Instance(*second)),
                );
                self.said.push(format!(
                    "{id}: a step, built twice, by {first} and {second}"
                ));
            }
        }
    }

    // @A route only a fork's text names taken by a binding labelled with the fork,TRACE_BUILT_ROUTE_IN_TEXT,trace,[],[DEC_BOARD_ROUTE_IN_A_STEPS_TEXT]
    /// Whether `element` is a binding leaving the fork `id` where no arrow of the board is drawn
    /// from the fork to what it gives to; its route then held as an arrow's is.
    fn route_in_text(&mut self, id: &str, need: &Need, element: Element) -> bool {
        let (Element::Binding(index), true) = (
            element,
            need.sort == "model_fork" || need.sort == "code_fork",
        ) else {
            return false;
        };
        let (built, needs) = (self.built, self.needs);
        let binding = &built.bindings[index];
        let owner = &built.instances[binding.instance];
        let leaves = binding.sources.iter().any(|source| {
            built
                .instance_in(owner.workflow, &source.instance)
                .is_some_and(|fork| built.instances[fork].labels.iter().any(|label| label == id))
        });
        if !leaves {
            return false;
        }
        let mut given = Vec::new();
        built.filled(owner.workflow, &owner.name, &binding.parameter, &mut given);
        let drawn = needs.iter().find(|(_, flow)| {
            flow.leaves.as_deref() == Some(id)
                && flow
                    .enters
                    .as_deref()
                    .is_some_and(|enters| self.joins(enters, &given))
        });
        match drawn {
            Some((flow, _)) => {
                let described = built.describe(element);
                self.said.push(format!(
                    "{id}: a route built by {described}, labelled with the fork where the board draws {flow}"
                ));
            }
            None => self.routed(id, id, element),
        }
        true
    }

    // @A script read with the modules it requires,TRACE_BUILT_MODULES,trace,[],[DEC_BUILT_SCRIPT_READ_WITH_ITS_MODULES]
    /// The script of the instance `index` and every module it requires, directly or through
    /// another, each its path and its text, nothing for a path that cannot be read; none for an
    /// instance naming no script.
    fn texts(&self, index: usize) -> Vec<(String, Option<String>)> {
        let instance = &self.built.instances[index];
        let workflow = &self.built.workflows[instance.workflow];
        let path = |file: &str| beside(&workflow.manifest, file, instance.workflow == 0);
        let mut texts: Vec<(String, Option<String>)> = Vec::new();
        let mut pending: Vec<String> = instance.script.iter().map(|file| path(file)).collect();
        while let Some(at) = pending.pop() {
            if texts.iter().any(|(read, _)| *read == at) {
                continue;
            }
            let text = (self.script)(&at);
            let required = workflow
                .modules
                .iter()
                .filter(|(name, _)| text.as_deref().is_some_and(|text| requires(text, name)));
            pending.extend(required.map(|(_, file)| path(file)));
            texts.push((at, text));
        }
        texts
    }

    /// The step whose instance invokes the workflow `at`, itself or through another inside it, with
    /// that instance; none for a workflow the board opens.
    fn block_of(&self, mut at: usize) -> Option<(&str, usize)> {
        while let Some(invoking) = self.built.workflows[at].invoked_by {
            let step = self.built.instances[invoking]
                .labels
                .iter()
                .find(|label| self.need(label).is_some_and(|need| need.kind == "step"));
            if let Some(step) = step {
                return Some((step, invoking));
            }
            at = self.built.instances[invoking].workflow;
        }
        None
    }

    // @A model step asking its questions and given its activity's rules,TRACE_BUILT_ASKS,trace,[],[DEC_BUILT_CONTENT_CHECKED_WITH_THE_STRUCTURE, DEC_BOARD_QUESTION_ASKED_WORD_FOR_WORD, DEC_BOARD_RULES_GIVEN_AS_GLOBALS, DEC_BOARD_BLOCK_OF_SEVERAL_QUESTIONS, DEC_BOARD_QUESTION_SHARED]
    /// A model step asking its one question by its script, or each of its questions, as many as its
    /// text counts, by one instance of the workflow it invokes; each asked word for word by a node
    /// type reading its activity's rules. A code step asking no model.
    fn asks(&mut self, id: &str, need: &Need, elements: &[Element]) {
        let model = matches!(need.sort.as_str(), "model" | "model_fork");
        let code = matches!(need.sort.as_str(), "code" | "code_fork");
        let instances: Vec<usize> = elements
            .iter()
            .filter_map(|element| match element {
                Element::Instance(index) => Some(*index),
                _ => None,
            })
            .collect();
        let ([step], true) = (instances.as_slice(), model || code) else {
            return;
        };
        let (built, needs, sort) = (self.built, self.needs, &need.sort);
        let described = built.describe(Element::Instance(*step));
        let opened = built.instances[*step].invokes.is_some();
        let inside: Vec<usize> = (0..built.instances.len())
            .filter(|&at| {
                at == *step
                    || self
                        .block_of(built.instances[at].workflow)
                        .is_some_and(|(_, invoking)| invoking == *step)
            })
            .collect();
        let mut asking: Vec<(usize, Vec<String>)> = Vec::new();
        let mut whole = true;
        for &at in &inside {
            let texts = self.texts(at);
            let within = built.describe(Element::Instance(at));
            for (path, _) in texts.iter().filter(|(_, text)| text.is_none()) {
                whole = false;
                self.said.push(format!(
                    "{id}: built by {within}, whose script {path} cannot be read"
                ));
            }
            let texts: Vec<String> = texts.into_iter().filter_map(|(_, text)| text).collect();
            if texts
                .iter()
                .any(|text| text.contains("host.complete(") || text.contains("host.decide("))
            {
                asking.push((at, texts));
            }
        }
        if code {
            for (at, _) in &asking {
                let within = built.describe(Element::Instance(*at));
                self.said.push(format!(
                    "{id}: a {sort} step, built by {within}, whose script asks a model"
                ));
            }
            return;
        }
        if !opened && built.instances[*step].script.is_none() {
            self.said.push(format!(
                "{id}: a {sort} step, built by {described}, which names no script"
            ));
        } else if asking.is_empty() && whole {
            self.said.push(format!(
                "{id}: a {sort} step, built by {described}, whose script asks no model"
            ));
        }

        let questions: Vec<(&String, &Need)> = needs
            .iter()
            .filter(|(_, question)| {
                question.kind == "question" && question.asked_at.iter().any(|at| at == id)
            })
            .collect();
        if questions.is_empty() {
            self.said
                .push(format!("{id}: a {sort} step no question is asked at"));
        }
        if let Some(counted) = model_steps_in(&need.content) {
            if !questions.is_empty() && questions.len() != counted {
                self.said.push(format!(
                    "{id}: questions asked at it: {}, where its text on the board counts {counted} model steps",
                    questions.len()
                ));
            }
        }
        if !opened && questions.len() > 1 {
            self.said.push(format!(
                "{id}: questions asked at it: {}, by {described}, which invokes no workflow asking each in a step of its own",
                questions.len()
            ));
        }
        for (at, _) in asking.iter().filter(|_| opened) {
            let labels = &built.instances[*at].labels;
            if !labels
                .iter()
                .any(|label| questions.iter().any(|(id, _)| *id == label))
            {
                let within = built.describe(Element::Instance(*at));
                self.said.push(format!(
                    "{id}: {within} asks a model and is labelled with no question asked at the step"
                ));
            }
        }
        for (question_id, question) in questions {
            let by: Vec<&(usize, Vec<String>)> = asking
                .iter()
                .filter(|(at, _)| !opened || built.instances[*at].labels.contains(question_id))
                .collect();
            match by.as_slice() {
                [(at, texts)] => self.asked(id, (question_id, question), *at, texts, whole),
                [] if whole && !asking.is_empty() => self.said.push(format!(
                    "{id}: built by {described}, inside which no step asking a model is labelled {question_id}"
                )),
                [] => {}
                [(first, _), (second, _), ..] => {
                    let first = built.describe(Element::Instance(*first));
                    let second = built.describe(Element::Instance(*second));
                    self.said.push(format!(
                        "{id}: {question_id} asked twice, by {first} and {second}"
                    ));
                }
            }
        }
    }

    /// The question asked word for word in one of `texts`, those of the instance `at`, whose node
    /// type reads the global of the question's activity; the words not held where a text is missing.
    fn asked(
        &mut self,
        id: &str,
        (question_id, question): (&str, &Need),
        at: usize,
        texts: &[String],
        whole: bool,
    ) {
        let described = self.built.describe(Element::Instance(at));
        let words = |text: &str| text.split_whitespace().collect::<Vec<_>>().join(" ");
        let asked = words(&question.content);
        if whole && !texts.iter().any(|text| words(text).contains(&asked)) {
            self.said.push(format!(
                "{id}: built by {described}, whose script does not ask {question_id} word for word"
            ));
        }
        let Some(activity) = &question.during else {
            return;
        };
        let global = format!(
            "rules_{}",
            activity.trim_start_matches("ACT_").to_lowercase()
        );
        if !self.built.instances[at].globals.contains(&global) {
            self.said.push(format!(
                "{id}: built by {described}, whose node type reads no global {global}"
            ));
        }
    }

    /// The parts holding the need `id`, itself first, outwards.
    fn around<'n>(&'n self, id: &'n str) -> Vec<&'n str> {
        let mut around = vec![id];
        while let Some(outer) = around
            .last()
            .and_then(|last| self.need(last))
            .and_then(|need| need.within.as_deref())
        {
            if around.contains(&outer) {
                break;
            }
            around.push(outer);
        }
        around
    }

    // @Each limit held to the value its decision sets,TRACE_BUILT_LIMITS,trace,[],[DEC_BUILT_LIMIT_HELD_TO_ITS_DECISION, DEC_LIMIT_VALUE_ON_ITS_DECISION]
    /// Each decision bounding a step or part built held to the build and to the board's text, each
    /// cap a loop takes to the nearest decision bounding a part around it, and each text writing a
    /// limit to having a decision.
    fn limits(&mut self) {
        let (built, needs) = (self.built, self.needs);
        let limits: Vec<(&String, &Need, &str)> = needs
            .iter()
            .filter(|(_, need)| need.kind == "dec")
            .filter_map(|(id, need)| Some((id, need, need.value.as_deref()?)))
            .collect();
        let bounding = |id: &str| {
            limits
                .iter()
                .find(|(_, dec, _)| dec.bounds.iter().any(|b| b == id))
        };
        let mut said = Vec::new();

        let mut governed: BTreeSet<(String, String)> = BTreeSet::new();
        for (index, binding) in built.bindings.iter().enumerate() {
            let Some(looped) = self
                .block_of(built.instances[binding.instance].workflow)
                .map(|(step, _)| step)
                .or_else(|| self.builds(Element::Instance(binding.instance)))
            else {
                continue;
            };
            let nearest = self
                .around(looped)
                .into_iter()
                .find_map(|part| Some((part, bounding(part)?)));
            for (cap, taken) in &binding.caps {
                let described = built.describe(Element::Binding(index));
                match nearest {
                    None => said.push(format!(
                        "{looped}: {described} takes {cap} = {taken}, which no decision sets"
                    )),
                    Some((part, (id, _, value))) => {
                        governed.insert(((*id).clone(), part.to_owned()));
                        if taken != value {
                            said.push(format!(
                                "{looped}: {described} takes {cap} = {taken}, where {id} sets {value}"
                            ));
                        }
                    }
                }
            }
        }

        let mut scripts: BTreeMap<String, String> = BTreeMap::new();
        for index in 0..built.instances.len() {
            for (path, text) in self.texts(index) {
                scripts.extend(text.map(|text| (path, text)));
            }
        }
        for (id, dec, value) in &limits {
            if !numbers(&dec.statement).contains(value) {
                said.push(format!(
                    "{id}: sets {value}, which its statement does not write"
                ));
            }
            for bounded in dec
                .bounds
                .iter()
                .filter(|bounded| self.named.contains_key(bounded.as_str()))
            {
                let Some(need) = self.need(bounded) else {
                    continue;
                };
                let written = numbers(&need.content);
                if !written.is_empty() && !written.contains(value) {
                    said.push(format!(
                        "{bounded}: {id} sets {value}, which its text on the board does not write"
                    ));
                }
                let taken = governed.contains(&((*id).clone(), bounded.clone()));
                if taken || need.kind == "part" {
                    if !taken {
                        said.push(format!(
                            "{bounded}: {id} sets {value}, which no loop built in it takes as rounds or most"
                        ));
                    }
                    continue;
                }
                let set: Vec<(&String, Option<String>)> = scripts
                    .iter()
                    .flat_map(|(path, text)| text.lines().map(move |line| (path, line)))
                    .filter_map(|(path, line)| Some((path, set_by(line, id)?)))
                    .collect();
                match set.as_slice() {
                    [(_, Some(found))] if found == value => {}
                    [(path, found)] => said.push(format!(
                        "{bounded}: {path} sets {}, where {id} sets {value}",
                        found.as_deref().unwrap_or("no number")
                    )),
                    [] => said.push(format!(
                        "{bounded}: {id} sets {value}, which no line of a script names"
                    )),
                    [(first, _), (second, _), ..] => said.push(format!(
                        "{bounded}: {id} is named by two lines, in {first} and {second}"
                    )),
                }
            }
        }

        for (id, need) in needs {
            let counts = need.kind == "step" || need.kind == "part";
            if !counts || !self.named.contains_key(id.as_str()) || bounding(id).is_some() {
                continue;
            }
            if let Some(limit) =
                limit_in(&need.content).filter(|limit| need.kind == "step" || limit != "top N")
            {
                said.push(format!(
                    "{id}: its text on the board limits it, \"{limit}\", and no decision sets it"
                ));
            }
        }
        self.said.append(&mut said);
    }

    // @A part built as a section or a loop's instance invoking its contents,TRACE_BUILT_PARTS,trace,[],[DEC_BOARD_PHASE_IS_A_SECTION, DEC_BOARD_LOOP_BY_A_LIST_OR_AN_ENDING]
    /// A phase or group built by exactly one section; a loop by exactly one instance invoking a
    /// workflow and taking one list part by part, or going round by one of its own endings; what
    /// holds it compared.
    fn part(&mut self, id: &str, need: &Need, elements: &[Element]) {
        let looped = need.sort == "for_each" || need.sort == "suggested_for_each";
        let element = match elements {
            [element] => *element,
            [] => return,
            [first, second, ..] => {
                let (first, second) = (self.built.describe(*first), self.built.describe(*second));
                self.said.push(format!(
                    "{id}: a part, built twice, by {first} and {second}"
                ));
                return;
            }
        };
        let described = self.built.describe(element);
        match (looped, element) {
            (false, Element::Section(_)) => {}
            (true, Element::Instance(index)) => {
                let looped = &self.built.instances[index];
                let bindings = || {
                    self.built
                        .bindings
                        .iter()
                        .filter(|binding| binding.instance == index)
                };
                let each = bindings().filter(|binding| binding.each).count();
                let round = bindings()
                    .filter(|binding| {
                        binding
                            .sources
                            .iter()
                            .any(|source| source.instance == looped.name && source.ending.is_some())
                    })
                    .count();
                let invokes = looped.invokes.is_some();
                if !invokes || (each, round) != (1, 0) && (each, round) != (0, 1) {
                    self.said.push(format!(
                        "{id}: a loop, built by {described}, which {}, takes {each} lists part by part and goes round by {round} of its own endings, where it does one of the two once",
                        if invokes { "invokes a workflow" } else { "invokes no workflow" }
                    ));
                }
            }
            (false, _) => self.said.push(format!(
                "{id}: a {}, built by {described}, which is no section",
                need.sort
            )),
            (true, _) => self.said.push(format!(
                "{id}: a loop, built by {described}, which is no instance"
            )),
        }
        self.placed(id, need, element);
    }

    /// What holds a step's or a part's element, held to the part the board draws it within.
    fn placed(&mut self, id: &str, need: &Need, element: Element) {
        let held = self.held_by(element).first().map(|id| (*id).to_owned());
        if held != need.within {
            let name = |part: &Option<String>| part.clone().unwrap_or_else(|| "nothing".to_owned());
            self.said.push(format!(
                "{id}: within {} where the board draws it within {}",
                name(&held),
                name(&need.within)
            ));
        }
    }

    // @A binding handing a context along a path of arrows,TRACE_BUILT_PATHS,trace,[],[DEC_BOARD_CONTEXT_HANDED_ALONG_ITS_ARROWS, DEC_BUILT_ARROW_JOINS_ITS_ENDS]
    /// Whether the arrow `id` lies on a path of two or more of the arrows `labels` names from where
    /// `made` is made to where `given` is given: each starts where the one before ends, in it or
    /// around it, and none only orders.
    fn on_path(&self, id: &str, labels: &[String], made: &[usize], given: &[usize]) -> bool {
        let arrows: Vec<(&str, &str, &str)> = labels
            .iter()
            .filter_map(|label| {
                let need = self.need(label)?;
                (need.kind == "flow" && need.sort != "orders").then_some(())?;
                Some((
                    label.as_str(),
                    need.leaves.as_deref()?,
                    need.enters.as_deref()?,
                ))
            })
            .collect();
        let meet = |one: &str, other: &str| {
            self.around(one).contains(&other) || self.around(other).contains(&one)
        };
        let spread = |mut reached: Vec<usize>, forwards: bool| {
            let mut at = 0;
            while let Some(&from) = reached.get(at) {
                for next in 0..arrows.len() {
                    let (before, after) = if forwards { (from, next) } else { (next, from) };
                    if !reached.contains(&next) && meet(arrows[before].2, arrows[after].1) {
                        reached.push(next);
                    }
                }
                at += 1;
            }
            reached
        };
        let starts = (0..arrows.len())
            .filter(|&at| self.joins(arrows[at].1, made))
            .collect();
        let ends = (0..arrows.len())
            .filter(|&at| self.joins(arrows[at].2, given))
            .collect();
        let (from_start, to_end) = (spread(starts, true), spread(ends, false));
        let on = |at: usize| from_start.contains(&at) && to_end.contains(&at);
        arrows
            .iter()
            .position(|(label, ..)| *label == id)
            .is_some_and(|at| {
                on(at)
                    && (0..arrows.len()).any(|other| {
                        other != at
                            && on(other)
                            && (meet(arrows[at].2, arrows[other].1)
                                || meet(arrows[other].2, arrows[at].1))
                    })
            })
    }

    // @An arrow built by elements each joining its two ends,TRACE_BUILT_ENDS,trace,[],[DEC_BUILT_ARROW_JOINS_ITS_ENDS, DEC_BOARD_ORDERING_ARROWS_STAY, DEC_BOARD_FORK_ROUTES_OR_ENDS]
    /// An arrow built by bindings, or orders where it only orders, each joining its two ends or the
    /// ends of a path it lies on, or by an ending passing it out of its workflow; where `held`, one
    /// joining its own two ends, an ending where its end is a text.
    fn flow(&mut self, id: &str, need: &Need, elements: &[Element], held: bool) {
        let (Some(leaves), Some(enters)) = (need.leaves.clone(), need.enters.clone()) else {
            self.said
                .push(format!("{id}: an arrow the graph gives no two ends"));
            return;
        };
        let into_mark = self.need(&enters).is_some_and(|end| end.kind == "mark");
        let orders = need.sort == "orders";
        let mut entering = false;
        for &element in elements {
            let described = self.built.describe(element);
            let built = self.built;
            let (made, given) = match element {
                Element::Binding(index) if !orders => {
                    let binding = &built.bindings[index];
                    let owner = &built.instances[binding.instance];
                    let mut made = Vec::new();
                    built.sources_of(binding, &mut made);
                    let mut given = Vec::new();
                    built.filled(owner.workflow, &owner.name, &binding.parameter, &mut given);
                    let direct = self.joins(&leaves, &made)
                        && self.joins(&enters, &given)
                        && self.takes_a_route(&leaves, element);
                    if !direct && self.on_path(id, &binding.labels, &made, &given) {
                        continue;
                    }
                    (made, Some(given))
                }
                Element::Order(index) if orders => {
                    let order = &built.orders[index];
                    let owner = &built.instances[order.instance];
                    let mut made = Vec::new();
                    let ending = order.ending.as_deref();
                    built.made_by(owner.workflow, &order.after, ending, &mut made);
                    let looped = self.builds(Element::Instance(order.instance));
                    if looped.is_some_and(|part| self.around(&enters).contains(&part)) {
                        entering = true;
                        if !self.joins(&leaves, &made) {
                            self.said.push(format!(
                                "{id}: built by {described}, which does not leave {leaves}"
                            ));
                        }
                        self.routed(id, &leaves, element);
                        continue;
                    }
                    (made, Some(vec![order.instance]))
                }
                Element::Ending(index) => {
                    let ending = &built.endings[index];
                    let mut made = Vec::new();
                    built.read_of(
                        ending.workflow,
                        &ending.instance,
                        ending.input.as_deref(),
                        ending.ending.as_deref(),
                        &mut made,
                    );
                    if into_mark && !ending.labels.contains(&enters) {
                        self.said.push(format!("{id}: built by {described}, which does not name {enters}, the text it ends at"));
                    }
                    (made, None)
                }
                _ => {
                    let wanted = if orders { "an order" } else { "a binding" };
                    self.said.push(format!(
                        "{id}: an arrow that {} built by {described}, which is not {wanted}",
                        if orders {
                            "only orders,"
                        } else {
                            "hands something on,"
                        }
                    ));
                    continue;
                }
            };
            if !self.joins(&leaves, &made) {
                self.said.push(format!(
                    "{id}: built by {described}, which does not leave {leaves}"
                ));
            }
            if let Some(given) = given {
                entering = true;
                if !self.joins(&enters, &given) {
                    self.said.push(format!(
                        "{id}: built by {described}, which does not enter {enters}"
                    ));
                } else {
                    self.routed(id, &leaves, element);
                }
            }
        }
        if held && !entering && !into_mark {
            self.said
                .push(format!("{id}: built by no element entering {enters}"));
        }
        if held
            && into_mark
            && !elements
                .iter()
                .any(|element| matches!(element, Element::Ending(_)))
        {
            self.said.push(format!(
                "{id}: built by no ending, where it ends at the text {enters}"
            ));
        }
    }

    /// An element of an arrow leaving a fork by none of its routes.
    fn routed(&mut self, id: &str, leaves: &str, element: Element) {
        if !self.takes_a_route(leaves, element) {
            let described = self.built.describe(element);
            self.said.push(format!(
                "{id}: built by {described}, which leaves the fork {leaves} by none of its routes"
            ));
        }
    }

    /// Whether `element` takes one of the routes of the fork `leaves`, as anything does of what is
    /// no fork: a branch of the router naming its instance, or an ending the fork reaches or a
    /// branch of it is passed on by; a binding of an argument the route the outer one takes.
    fn takes_a_route(&self, leaves: &str, element: Element) -> bool {
        if !self
            .need(leaves)
            .is_some_and(|need| matches!(need.sort.as_str(), "model_fork" | "code_fork" | "ask"))
        {
            return true;
        }
        let forks: Vec<usize> = self
            .named
            .get(leaves)
            .into_iter()
            .flatten()
            .filter_map(|element| match element {
                Element::Instance(index) => Some(*index),
                _ => None,
            })
            .collect();
        let [fork] = forks.as_slice() else {
            return true;
        };
        let built = self.built;
        let router = &built.instances[*fork];
        let named = |owner: &Instance| {
            router.kind.ends_with("router")
                && router.workflow == owner.workflow
                && router.branches.contains(&owner.name)
        };
        let reached = |workflow: usize, name: &str, ending: Option<&str>| {
            let mut made = Vec::new();
            built.made_by(workflow, name, ending, &mut made);
            ending.is_some() && made.contains(fork)
        };
        match element {
            Element::Binding(index) => {
                let binding = &built.bindings[index];
                let owner = &built.instances[binding.instance];
                named(owner)
                    || binding.sources.is_empty()
                    || binding.sources.iter().any(|source| {
                        reached(owner.workflow, &source.instance, source.ending.as_deref())
                    })
            }
            Element::Order(index) => {
                let order = &built.orders[index];
                let owner = &built.instances[order.instance];
                named(owner) || reached(owner.workflow, &order.after, order.ending.as_deref())
            }
            _ => true,
        }
    }
}

/// What one comparison found: what is refused, and the phases whose needs wait for their section.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Report {
    /// Each need built otherwise than it says or not at all where it is held, and each element no
    /// need names, one sentence each, in order.
    pub refused: Vec<String>,
    /// Each phase not built yet, with how many of the board's needs wait for its section.
    pub waiting: Vec<String>,
}

// @A built workflow and its board's needs compared both ways,TRACE_BUILT_COMPARE,trace,[],[DEC_BUILT_CHECKED_BY_THE_BOARD_TOOL, DEC_BUILT_CHECKED_PHASE_BY_PHASE, NOTE_BUILT_CHECK_EXPECTED]
/// The needs the graph's query gives set against the structure `check --structure` printed:
/// every need of a phase whose section is declared held, every need with `complete`.
pub fn compare_built(
    query: &Value,
    structure: &Value,
    complete: bool,
    script: &dyn Fn(&str) -> Option<String>,
) -> Result<Report, String> {
    let needs = needs_of(query)?;
    let built = Built::read(structure)?;
    let mut named: BTreeMap<&str, Vec<Element>> = BTreeMap::new();
    for element in built.all() {
        for id in built.labels(element) {
            if needs.contains_key(id) {
                named.entry(id.as_str()).or_default().push(element);
            }
        }
    }
    let mut checking = Checking {
        needs: &needs,
        built: &built,
        named,
        script,
        said: Vec::new(),
    };
    checking.elements();
    let phase_of = |id: &str| {
        let mut at = Some(id.to_owned());
        while let Some(current) = at {
            let need = needs.get(&current)?;
            if need.kind == "part" && need.sort == "phase" {
                return Some(current);
            }
            at = need.within.clone();
        }
        None
    };
    let built_phases: BTreeSet<String> = needs
        .iter()
        .filter(|(id, need)| {
            need.sort == "phase"
                && checking.named.get(id.as_str()).is_some_and(|elements| {
                    elements
                        .iter()
                        .any(|element| matches!(element, Element::Section(_)))
                })
        })
        .map(|(id, _)| id.clone())
        .collect();
    let mut waiting: BTreeMap<String, usize> = BTreeMap::new();
    for (id, need) in &needs {
        if need.note || need.held_not_built() {
            continue;
        }
        let elements = checking.named.get(id.as_str()).cloned().unwrap_or_default();
        let phases: Vec<Option<String>> = if need.kind == "flow" {
            vec![
                need.leaves.as_deref().and_then(phase_of),
                need.enters.as_deref().and_then(phase_of),
            ]
        } else {
            vec![phase_of(id)]
        };
        let unbuilt = phases
            .into_iter()
            .flatten()
            .find(|phase| !built_phases.contains(phase))
            .filter(|_| !complete);
        if elements.is_empty() {
            match unbuilt {
                Some(phase) => *waiting.entry(phase).or_default() += 1,
                None => checking
                    .said
                    .push(format!("{id}: nothing builds this {}", need.kind)),
            }
            continue;
        }
        match need.kind.as_str() {
            "step" => {
                checking.step(id, need, &elements);
                checking.asks(id, need, &elements);
            }
            "part" => checking.part(id, need, &elements),
            "flow" => checking.flow(id, need, &elements, unbuilt.is_none()),
            _ => {}
        }
    }
    checking.limits();
    let mut refused = checking.said;
    refused.sort();
    refused.dedup();
    Ok(Report {
        refused,
        waiting: waiting
            .into_iter()
            .map(|(phase, count)| {
                format!("{phase}: not built yet, {count} needs of the board wait for its section")
            })
            .collect(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn need(id: &str, kind: &str, sort: &str, within: &str) -> Value {
        let sort_key = match kind {
            "step" => "step_kind",
            "part" => "part_kind",
            _ => "flow_kind",
        };
        let within: Vec<&str> = [within].into_iter().filter(|id| !id.is_empty()).collect();
        json!({"id": id, "type": kind, sort_key: sort, "content": id, "within": within, "leaves": [], "enters": []})
    }

    fn flow(id: &str, sort: &str, leaves: &str, enters: &str) -> Value {
        json!({"id": id, "type": "flow", "flow_kind": sort, "within": [], "leaves": [leaves], "enters": [enters]})
    }

    fn mark(id: &str, content: &str, within: &str) -> Value {
        json!({"id": id, "type": "mark", "content": content, "within": [within], "leaves": [], "enters": []})
    }

    /// Two phases, a group in the second, a GitHub step, a model step, a model fork routing into a
    /// loop of a model step and a code fork with endings, an ask, a person's step, a tool, marks
    /// for two endings and a note, and arrows of every kind.
    pub(super) fn needs() -> Value {
        json!([
            need("PART_ONE", "part", "phase", ""),
            need("PART_TWO", "part", "phase", ""),
            need("PART_GROUP", "part", "group", "PART_TWO"),
            need("PART_LOOP", "part", "for_each", "PART_ONE"),
            need("STEP_READ", "step", "github", "PART_ONE"),
            need("STEP_THINK", "step", "model", "PART_ONE"),
            need("STEP_FORK", "step", "model_fork", "PART_ONE"),
            need("STEP_ASK", "step", "ask", "PART_ONE"),
            need("STEP_HINT", "step", "person", "PART_ONE"),
            need("STEP_EACH", "step", "model", "PART_LOOP"),
            need("STEP_JUDGE", "step", "code_fork", "PART_LOOP"),
            need("STEP_RUN", "step", "tool", "PART_GROUP"),
            mark("MARK_STOP", "stop: ends 3", "PART_ONE"),
            mark(
                "MARK_NET",
                "**Net:** a later branch catches it",
                "PART_LOOP"
            ),
            mark("MARK_DONE", "ends 0: done", "PART_TWO"),
            flow("FLOW_READ_THINK", "hands_on", "STEP_READ", "STEP_THINK"),
            flow("FLOW_THINK_FORK", "hands_on", "STEP_THINK", "STEP_FORK"),
            flow("FLOW_FORK_EACH", "hands_on", "STEP_FORK", "STEP_EACH"),
            flow("FLOW_FORK_ASK", "asks", "STEP_FORK", "STEP_ASK"),
            flow("FLOW_ASK_HINT", "asks", "STEP_ASK", "STEP_HINT"),
            flow("FLOW_EACH_JUDGE", "hands_on", "STEP_EACH", "STEP_JUDGE"),
            flow("FLOW_JUDGE_RUN", "hands_on", "STEP_JUDGE", "STEP_RUN"),
            flow("FLOW_LOOP_RUN", "hands_on", "PART_LOOP", "STEP_RUN"),
            flow("FLOW_ONE_TWO", "from_back", "PART_ONE", "PART_TWO"),
            flow("FLOW_READ_RUN", "orders", "STEP_READ", "STEP_RUN"),
            flow("FLOW_RUN_DONE", "orders", "STEP_RUN", "MARK_DONE"),
            question(
                "QUESTION_THINK",
                "Which edit makes the change?",
                "STEP_THINK",
                "ACT_IMPLEMENT"
            ),
            question(
                "QUESTION_FORK",
                "Does the change go on to its items?",
                "STEP_FORK",
                "ACT_REVIEW"
            ),
            question(
                "QUESTION_EACH",
                "What in this item matters for the task?",
                "STEP_EACH",
                "ACT_GATHER"
            ),
        ])
    }

    fn question(id: &str, content: &str, asked_at: &str, during: &str) -> Value {
        json!({"id": id, "type": "question", "content": content, "asked_at": [asked_at], "during": [during]})
    }

    /// The sample's scripts by their path from the top manifest's folder: the model steps' asking
    /// their questions, one wrapped otherwise than its need, and the code fork's asking no model.
    fn scripts() -> BTreeMap<String, String> {
        [
            ("think.lua", "local given, host = ...\nlocal asked = [[Which edit makes\n  the change?]]\nreturn host.complete('implementing', host.text(host.output, asked))\n"),
            ("fork.lua", "local given, host = ...\nreturn host.decide('reviewing', 'Does the change go on to its items?', host.branches)\n"),
            ("stopped.lua", "local given, host = ...\nreturn host.text(host.output, 'stopped')\n"),
            ("loop/each.lua", "local given, host = ...\nreturn host.complete('gathering', host.text(host.output, 'What in this item matters for the task?'))\n"),
            ("loop/judge.lua", "local given, host = ...\nreturn host.text(host.output, 'fine'), 'fine'\n"),
        ]
        .into_iter()
        .map(|(path, text)| (path.to_owned(), text.to_owned()))
        .collect()
    }

    /// The comparison of `needs` and `structure`, each script read from `scripts`.
    fn check_with(
        needs: &Value,
        structure: &Value,
        complete: bool,
        scripts: &BTreeMap<String, String>,
    ) -> Result<Report, String> {
        compare_built(needs, structure, complete, &|path| {
            scripts.get(path).cloned()
        })
    }

    fn check(needs: &Value, structure: &Value, complete: bool) -> Result<Report, String> {
        check_with(needs, structure, complete, &scripts())
    }

    fn source(instance: &str) -> Value {
        json!({"instance": instance, "input": null, "failure": false, "ending": null})
    }

    fn binding(parameter: &str, sources: Value, label: &str) -> Value {
        json!({"parameter": parameter, "sources": sources, "first": null, "each": false, "rounds": null, "failed": null, "label": label})
    }

    fn instance(name: &str, kind: &str, label: &str, section: &str) -> Value {
        let section = if section.is_empty() {
            Value::Null
        } else {
            json!(section)
        };
        json!({"name": name, "node_type": name, "kind": kind, "endings": [], "label": label, "section": section,
            "bindings": [], "branches": [], "calls": [], "failed": null, "default": null, "after": []})
    }

    /// The workflow the sample needs above are built as, sound in every respect.
    pub(super) fn structure() -> Value {
        let mut read = instance("read", "tool", "STEP_READ", "one");
        read["tool"] = json!({"secrets": ["github"], "network": true});
        let mut think = instance("think", "script", "STEP_THINK", "one");
        think["script"] = json!("think.lua");
        think["globals"] = json!(["issue", "rules_implement"]);
        think["bindings"] = json!([binding("issue", json!([source("read")]), "FLOW_READ_THINK")]);
        let mut fork = instance("fork", "router", "STEP_FORK", "one");
        fork["script"] = json!("fork.lua");
        fork["globals"] = json!(["rules_review"]);
        fork["bindings"] = json!([binding(
            "thought",
            json!([source("think")]),
            "FLOW_THINK_FORK"
        )]);
        fork["branches"] =
            json!([{"name": "go", "instances": ["loop"]}, {"name": "why", "instances": ["ask"]}]);
        let routed = |input: &str, from: &str| json!([{"instance": from, "input": input, "failure": false, "ending": null}]);
        let mut ask = instance("ask", "person_router", "STEP_ASK", "one");
        ask["bindings"] = json!([binding("why", routed("thought", "fork"), "FLOW_FORK_ASK")]);
        ask["branches"] = json!([{"name": "hint", "instances": ["hint"]}, {"name": "stop", "instances": ["stopped"]}]);
        ask["default"] = json!("stop");
        let mut hint = instance("hint", "person", "STEP_HINT", "one");
        hint["bindings"] = json!([binding("why", routed("why", "ask"), "FLOW_ASK_HINT")]);
        let mut stopped = instance("stopped", "script", "MARK_STOP", "one");
        stopped["script"] = json!("stopped.lua");
        stopped["after"] = json!([{"instance": "ask", "label": "MARK_STOP"}]);
        let mut each = instance("each", "script", "STEP_EACH", "");
        each["script"] = json!("each.lua");
        each["globals"] = json!(["rules_gather"]);
        each["bindings"] = json!([]);
        let mut judge = instance("judge", "script", "STEP_JUDGE", "");
        judge["script"] = json!("judge.lua");
        judge["endings"] = json!(["fine", "wrong"]);
        judge["bindings"] = json!([binding(
            "answer",
            json!([source("each")]),
            "FLOW_EACH_JUDGE"
        )]);
        let mut looped = instance("loop", "workflow", "PART_LOOP", "one");
        let mut each_item = binding("item", routed("thought", "fork"), "FLOW_FORK_EACH");
        each_item["each"] = json!(true);
        looped["bindings"] = json!([each_item]);
        looped["fills"] =
            json!([{"parameter": "item", "instance": "each", "its_parameter": "item"}]);
        looped["invokes"] = json!({
            "manifest": "loop/manifest.toml", "workflow": "loop", "output": null, "sections": [],
            "endings": [
                {"name": "fine", "instance": "judge", "ending": "fine", "label": "FLOW_LOOP_RUN"},
                {"name": "wrong", "instance": "judge", "ending": "wrong", "label": "FLOW_JUDGE_RUN"},
            ],
            "instances": [each, judge],
        });
        let ended = |ending: &str| json!([{"instance": "loop", "input": null, "failure": false, "ending": ending}]);
        let mut run = instance("run", "tool", "STEP_RUN", "group");
        run["tool"] = json!({"secrets": [], "network": false});
        run["bindings"] = json!([
            binding("results", ended("fine"), "FLOW_LOOP_RUN"),
            binding("wrong", ended("wrong"), "FLOW_JUDGE_RUN"),
            binding("facts", json!([source("think")]), "FLOW_ONE_TWO"),
        ]);
        run["after"] = json!([{"instance": "read", "label": "FLOW_READ_RUN"}]);
        json!({
            "manifest": "manifest.toml", "workflow": "top", "output": null,
            "endings": [
                {"name": "done", "instance": "run", "ending": null, "label": "MARK_DONE FLOW_RUN_DONE"},
                {"name": "stopped", "instance": "stopped", "ending": null, "label": "MARK_STOP"},
            ],
            "sections": [
                {"name": "one", "title": "1", "within": null, "label": "PART_ONE"},
                {"name": "two", "title": "2", "within": null, "label": "PART_TWO"},
                {"name": "group", "title": "g", "within": "two", "label": "PART_GROUP"},
            ],
            "instances": [read, think, fork, ask, hint, stopped, looped, run],
        })
    }

    /// The instance `name` of the sample's top workflow, or of its loop's.
    fn at<'v>(structure: &'v mut Value, name: &str) -> &'v mut Value {
        let looped = structure["instances"]
            .as_array()
            .expect("instances")
            .iter()
            .position(|instance| instance["name"] == "loop")
            .expect("the loop");
        if ["each", "judge"].contains(&name) {
            let inner = structure["instances"][looped]["invokes"]["instances"]
                .as_array_mut()
                .expect("inner instances");
            return inner
                .iter_mut()
                .find(|instance| instance["name"] == name)
                .expect("an inner instance");
        }
        structure["instances"]
            .as_array_mut()
            .expect("instances")
            .iter_mut()
            .find(|instance| instance["name"] == name)
            .expect("an instance")
    }

    fn refused(structure: &Value) -> Vec<String> {
        check(&needs(), structure, false)
            .expect("the inputs read")
            .refused
    }

    /// The sample damaged by `change`, and what the check refuses of it.
    fn damaged(change: impl Fn(&mut Value)) -> Vec<String> {
        let mut structure = structure();
        change(&mut structure);
        refused(&structure)
    }

    pub(super) fn one(said: &[String], part: &str) {
        assert!(
            said.iter().any(|line| line.contains(part)),
            "{part:?} not in {said:#?}"
        );
    }

    #[test]
    fn a_sound_build_compares_clean() {
        assert_eq!(check(&needs(), &structure(), false), Ok(Report::default()));
        assert_eq!(check(&needs(), &structure(), true), Ok(Report::default()));
    }

    #[test]
    fn nothing_built_waits_and_fails_only_complete() {
        let empty = check(&needs(), &json!({}), false).expect("it reads");
        assert_eq!(empty.refused, Vec::<String>::new());
        assert_eq!(
            empty.waiting,
            [
                "PART_ONE: not built yet, 20 needs of the board wait for its section",
                "PART_TWO: not built yet, 5 needs of the board wait for its section",
            ]
        );
        let complete = check(&needs(), &Value::Null, true).expect("it reads");
        assert_eq!(complete.refused.len(), 25, "{:#?}", complete.refused);
        one(&complete.refused, "STEP_RUN: nothing builds this step");
        one(&complete.refused, "FLOW_RUN_DONE: nothing builds this flow");
        assert!(
            !complete
                .refused
                .iter()
                .any(|line| line.contains("MARK_NET"))
        );
    }

    #[test]
    fn a_phase_not_built_waits_while_the_built_one_is_held() {
        let mut partial = structure();
        let instances = partial["instances"].as_array_mut().expect("instances");
        instances.retain(|instance| instance["name"] != "run");
        partial["sections"]
            .as_array_mut()
            .expect("sections")
            .truncate(1);
        partial["endings"]
            .as_array_mut()
            .expect("endings")
            .remove(0);
        let report = check(&needs(), &partial, false).expect("it reads");
        assert_eq!(report.refused, Vec::<String>::new());
        assert_eq!(
            report.waiting,
            ["PART_TWO: not built yet, 7 needs of the board wait for its section"]
        );
        let complete = check(&needs(), &partial, true).expect("it reads");
        one(&complete.refused, "STEP_RUN: nothing builds this step");
        one(
            &complete.refused,
            "FLOW_JUDGE_RUN: built by no element entering STEP_RUN",
        );

        // A step taken out of a built phase is refused, its phase's section declared.
        let said = damaged(|structure| {
            structure["instances"]
                .as_array_mut()
                .expect("instances")
                .retain(|instance| instance["name"] != "hint");
        });
        one(&said, "STEP_HINT: nothing builds this step");
        one(&said, "FLOW_ASK_HINT: nothing builds this flow");
    }

    #[test]
    fn an_element_no_need_names_is_refused() {
        let said = damaged(|structure| at(structure, "hint")["label"] = Value::Null);
        one(
            &said,
            "manifest.toml: the instance hint: labelled with no need of the board",
        );
        let said = damaged(|structure| at(structure, "hint")["label"] = json!("STEP_HINTS"));
        one(
            &said,
            "manifest.toml: the instance hint: labelled STEP_HINTS, which names no need of the board",
        );
        let said =
            damaged(|structure| at(structure, "judge")["label"] = json!("STEP_JUDGE MARK_NET"));
        one(
            &said,
            "loop/manifest.toml: the instance judge: labelled MARK_NET, a note, which nothing builds",
        );
        let said = damaged(|structure| structure["sections"][2]["label"] = Value::Null);
        one(
            &said,
            "manifest.toml: the section group: labelled with no need of the board",
        );
    }

    #[test]
    fn a_step_built_twice_or_by_no_instance_is_refused() {
        let said = damaged(|structure| at(structure, "stopped")["label"] = json!("STEP_THINK"));
        one(
            &said,
            "STEP_THINK: a step, built twice, by manifest.toml: the instance think and manifest.toml: the instance stopped",
        );
        let said =
            damaged(|structure| structure["sections"][0]["label"] = json!("PART_ONE STEP_HINT"));
        one(
            &said,
            "STEP_HINT: a step, built by manifest.toml: the section one, which is no instance",
        );
        let said = damaged(|structure| {
            at(structure, "run")["label"] = Value::Null;
            structure["endings"][0]["label"] = json!("MARK_DONE FLOW_RUN_DONE STEP_RUN");
        });
        one(&said, "STEP_RUN: a step, built by no instance");
    }

    #[test]
    fn a_step_of_another_kind_is_refused() {
        let said = damaged(|structure| at(structure, "think")["kind"] = json!("tool"));
        one(
            &said,
            "STEP_THINK: a model step, built by manifest.toml: the instance think, a tool",
        );
        let said = damaged(|structure| at(structure, "read")["tool"]["secrets"] = json!([]));
        one(
            &said,
            "STEP_READ: a github step, built by manifest.toml: the instance read, a tool",
        );
        let said = damaged(|structure| at(structure, "run")["tool"]["secrets"] = json!(["github"]));
        one(
            &said,
            "STEP_RUN: a tool step, built by manifest.toml: the instance run, a tool naming a secret",
        );
        let said = damaged(|structure| at(structure, "ask")["default"] = Value::Null);
        one(
            &said,
            "STEP_ASK: an ask step, built by manifest.toml: the instance ask, a person_router with no default",
        );
        let said = damaged(|structure| at(structure, "hint")["kind"] = json!("person_router"));
        one(&said, "STEP_HINT: a person step");
        let said = damaged(|structure| at(structure, "fork")["kind"] = json!("script"));
        one(
            &said,
            "STEP_FORK: a model_fork step, built by manifest.toml: the instance fork, a script",
        );
        let said = damaged(|structure| at(structure, "judge")["endings"] = json!([]));
        one(
            &said,
            "STEP_JUDGE: a code_fork step, built by loop/manifest.toml: the instance judge, a script",
        );
    }

    #[test]
    fn a_step_or_part_held_elsewhere_is_refused() {
        let said = damaged(|structure| at(structure, "hint")["section"] = json!("two"));
        one(
            &said,
            "STEP_HINT: within PART_TWO where the board draws it within PART_ONE",
        );
        let said = damaged(|structure| structure["sections"][2]["within"] = Value::Null);
        one(
            &said,
            "PART_GROUP: within nothing where the board draws it within PART_TWO",
        );
        let said = damaged(|structure| at(structure, "run")["section"] = json!("one"));
        one(
            &said,
            "STEP_RUN: within PART_ONE where the board draws it within PART_GROUP",
        );
    }

    #[test]
    fn a_part_of_another_form_is_refused() {
        let said =
            damaged(|structure| structure["sections"][2]["label"] = json!("PART_GROUP PART_TWO"));
        one(
            &said,
            "PART_TWO: a part, built twice, by manifest.toml: the section two and manifest.toml: the section group",
        );
        let said = damaged(|structure| {
            structure["sections"][2]["label"] = json!("PART_LOOP");
            at(structure, "loop")["label"] = json!("PART_GROUP");
        });
        one(
            &said,
            "PART_LOOP: a loop, built by manifest.toml: the section group, which is no instance",
        );
        one(
            &said,
            "PART_GROUP: a group, built by manifest.toml: the instance loop, which is no section",
        );
        let said = damaged(|structure| at(structure, "loop")["bindings"][0]["each"] = json!(false));
        one(
            &said,
            "PART_LOOP: a loop, built by manifest.toml: the instance loop, which invokes a workflow, takes 0 lists part by part and goes round by 0 of its own endings, where it does one of the two once",
        );
        let round =
            json!([{"instance": "loop", "input": null, "failure": false, "ending": "wrong"}]);
        let said = damaged(|structure| {
            let looped = at(structure, "loop")["bindings"].as_array_mut();
            looped
                .expect("bindings")
                .push(binding("again", round.clone(), "FLOW_FORK_EACH"));
        });
        one(
            &said,
            "PART_LOOP: a loop, built by manifest.toml: the instance loop, which invokes a workflow, takes 1 lists part by part and goes round by 1 of its own endings, where it does one of the two once",
        );
        let said = damaged(|structure| {
            let looped = at(structure, "loop");
            looped["invokes"] = Value::Null;
            looped["fills"] = json!([]);
        });
        one(
            &said,
            "PART_LOOP: a loop, built by manifest.toml: the instance loop, which invokes no workflow",
        );
    }

    #[test]
    fn a_loop_going_round_by_its_own_ending_is_one() {
        let round = |ending: Value| {
            damaged(|structure| {
                let taken = &mut at(structure, "loop")["bindings"][0];
                taken["each"] = json!(false);
                taken["sources"] = json!([
                    {"instance": "fork", "input": "thought", "failure": false, "ending": null},
                    {"instance": "loop", "input": null, "failure": false, "ending": ending},
                ]);
            })
        };
        let loops = |said: &[String]| {
            said.iter()
                .any(|line| line.starts_with("PART_LOOP: a loop"))
        };
        assert!(!loops(&round(json!("wrong"))));
        assert!(
            loops(&round(Value::Null)),
            "what it made, by no ending, is no way round"
        );
    }

    #[test]
    fn an_arrow_built_otherwise_is_refused() {
        let said =
            damaged(|structure| at(structure, "think")["bindings"][0]["label"] = Value::Null);
        one(&said, "FLOW_READ_THINK: nothing builds this flow");
        let said = damaged(|structure| {
            at(structure, "think")["bindings"][0]["label"] = json!("FLOW_THINK_FORK");
            at(structure, "fork")["bindings"][0]["label"] = json!("FLOW_READ_THINK");
        });
        one(
            &said,
            "FLOW_READ_THINK: built by manifest.toml: fork's binding thought, which does not leave STEP_READ",
        );
        one(
            &said,
            "FLOW_READ_THINK: built by manifest.toml: fork's binding thought, which does not enter STEP_THINK",
        );
        let said =
            damaged(|structure| at(structure, "fork")["branches"][0]["instances"] = json!([]));
        one(
            &said,
            "FLOW_FORK_EACH: built by manifest.toml: loop's binding item, which leaves the fork STEP_FORK by none of its routes",
        );
        let said = damaged(|structure| {
            at(structure, "run")["bindings"][1]["sources"][0]["ending"] = Value::Null
        });
        one(
            &said,
            "FLOW_JUDGE_RUN: built by manifest.toml: run's binding wrong, which does not leave STEP_JUDGE",
        );
        let said = damaged(|structure| {
            at(structure, "run")["after"][0]["label"] = Value::Null;
            at(structure, "run")["bindings"][2]["label"] = json!("FLOW_ONE_TWO FLOW_READ_RUN");
        });
        one(
            &said,
            "FLOW_READ_RUN: an arrow that only orders, built by manifest.toml: run's binding facts, which is not an order",
        );
        let said = damaged(|structure| at(structure, "loop")["fills"] = json!([]));
        one(
            &said,
            "FLOW_FORK_EACH: built by manifest.toml: loop's binding item, which does not enter STEP_EACH",
        );
    }

    #[test]
    fn a_text_built_by_nothing_or_ended_at_unnamed_is_refused() {
        let said = damaged(|structure| {
            at(structure, "stopped")["label"] = json!("STEP_HINT");
            at(structure, "stopped")["after"][0]["label"] = json!("FLOW_ASK_HINT");
            structure["endings"][1]["label"] = json!("STEP_HINT");
        });
        one(&said, "MARK_STOP: nothing builds this mark");
        let said = damaged(|structure| structure["endings"][0]["label"] = json!("FLOW_RUN_DONE"));
        one(&said, "MARK_DONE: nothing builds this mark");
        one(
            &said,
            "FLOW_RUN_DONE: built by manifest.toml: the ending done, which does not name MARK_DONE, the text it ends at",
        );
        let said = damaged(|structure| structure["endings"][0]["label"] = json!("MARK_DONE"));
        one(&said, "FLOW_RUN_DONE: nothing builds this flow");
    }

    #[test]
    fn inputs_that_are_none_are_refused() {
        assert!(
            check(&json!({}), &structure(), false)
                .expect_err("no array")
                .contains("no JSON array")
        );
        assert!(
            check(&json!([{"type": "step"}]), &structure(), false)
                .expect_err("no id")
                .contains("without an id")
        );
        assert!(
            check(&needs(), &json!({"workflow": "top"}), false)
                .expect_err("no manifest")
                .contains("without its manifest")
        );
    }

    #[test]
    fn an_instance_labelled_with_an_arrow_or_invoking_itself_is_refused() {
        let said = damaged(|structure| {
            at(structure, "hint")["label"] = json!("STEP_HINT FLOW_READ_THINK")
        });
        one(
            &said,
            "FLOW_READ_THINK: an arrow that hands something on, built by manifest.toml: the instance hint, which is not a binding",
        );
        let said = damaged(|structure| {
            at(structure, "loop")["invokes"] =
                json!({"manifest": "manifest.toml", "workflow": "top", "again": true});
        });
        one(&said, "STEP_EACH: nothing builds this step");
        one(
            &said,
            "FLOW_FORK_EACH: built by manifest.toml: loop's binding item, which does not enter STEP_EACH",
        );
    }

    #[test]
    fn a_model_step_asking_otherwise_than_its_question_is_refused() {
        let mut reworded = scripts();
        reworded.insert(
            "think.lua".to_owned(),
            "local given, host = ...\nreturn host.complete('implementing', host.text(host.output, 'Which edit makes a change?'))\n".to_owned(),
        );
        let said = check_with(&needs(), &structure(), false, &reworded)
            .expect("it reads")
            .refused;
        one(
            &said,
            "STEP_THINK: built by manifest.toml: the instance think, whose script does not ask QUESTION_THINK word for word",
        );

        let mut asked_nothing = needs();
        asked_nothing
            .as_array_mut()
            .expect("needs")
            .retain(|need| need["id"] != "QUESTION_EACH");
        let said = check(&asked_nothing, &structure(), false)
            .expect("it reads")
            .refused;
        one(&said, "STEP_EACH: a model step no question is asked at");

        let mut asked_twice = needs();
        asked_twice.as_array_mut().expect("needs").push(question(
            "QUESTION_EACH_AGAIN",
            "What matters?",
            "STEP_EACH",
            "ACT_GATHER",
        ));
        let said = check(&asked_twice, &structure(), false)
            .expect("it reads")
            .refused;
        one(
            &said,
            "STEP_EACH: built by loop/manifest.toml: the instance each, whose script does not ask QUESTION_EACH_AGAIN word for word",
        );

        let said = damaged(|structure| {
            at(structure, "think")["label"] = json!("STEP_THINK QUESTION_THINK")
        });
        one(
            &said,
            "manifest.toml: the instance think: labelled QUESTION_THINK, a question, which no element builds",
        );
    }

    #[test]
    fn a_top_manifest_named_with_its_folder_has_its_scripts_at_the_root() {
        let mut structure = structure();
        structure["manifest"] = json!("workflows/top/manifest.toml");
        assert_eq!(check(&needs(), &structure, false), Ok(Report::default()));
    }

    #[test]
    fn a_model_step_given_no_rules_of_its_activity_is_refused() {
        let said = damaged(|structure| at(structure, "think")["globals"] = json!(["issue"]));
        one(
            &said,
            "STEP_THINK: built by manifest.toml: the instance think, whose node type reads no global rules_implement",
        );
        let said =
            damaged(|structure| at(structure, "fork")["globals"] = json!(["rules_implement"]));
        one(
            &said,
            "STEP_FORK: built by manifest.toml: the instance fork, whose node type reads no global rules_review",
        );
    }

    #[test]
    fn a_script_asking_a_model_against_its_kind_or_unread_is_refused() {
        let mut swapped = scripts();
        swapped.insert(
            "loop/each.lua".to_owned(),
            "local given, host = ...\nreturn host.text(host.output, 'What in this item matters for the task?')\n".to_owned(),
        );
        swapped.insert(
            "loop/judge.lua".to_owned(),
            "local given, host = ...\nreturn host.decide('judging', 'fine?', host.branches)\n"
                .to_owned(),
        );
        let said = check_with(&needs(), &structure(), false, &swapped)
            .expect("it reads")
            .refused;
        one(
            &said,
            "STEP_EACH: a model step, built by loop/manifest.toml: the instance each, whose script asks no model",
        );
        one(
            &said,
            "STEP_JUDGE: a code_fork step, built by loop/manifest.toml: the instance judge, whose script asks a model",
        );

        let said = damaged(|structure| at(structure, "each")["script"] = json!("gone.lua"));
        one(
            &said,
            "STEP_EACH: built by loop/manifest.toml: the instance each, whose script loop/gone.lua cannot be read",
        );
        let said = damaged(|structure| at(structure, "think")["script"] = Value::Null);
        one(
            &said,
            "STEP_THINK: a model step, built by manifest.toml: the instance think, which names no script",
        );
    }

    #[test]
    fn an_invoked_workflow_is_followed_to_what_makes_its_output() {
        let mut structure = structure();
        at(&mut structure, "loop")["invokes"]["output"] = json!("each");
        let built = Built::read(&structure).expect("it reads");
        let names = |chain: Vec<usize>| -> Vec<String> {
            chain
                .into_iter()
                .map(|index| built.instances[index].name.clone())
                .collect()
        };
        let mut chain = Vec::new();
        built.made_by(0, "loop", None, &mut chain);
        assert_eq!(names(chain), ["loop", "each"]);
        let mut chain = Vec::new();
        built.made_by(0, "loop", Some("wrong"), &mut chain);
        assert_eq!(names(chain), ["loop", "judge"]);
        let mut chain = Vec::new();
        built.filled(0, "loop", "item", &mut chain);
        assert_eq!(names(chain), ["loop", "each"]);
    }

    /// `needs` with the need `id` changed by `change`.
    fn altered(mut needs: Value, id: &str, change: impl Fn(&mut Value)) -> Value {
        let need = needs
            .as_array_mut()
            .expect("needs")
            .iter_mut()
            .find(|need| need["id"] == id)
            .expect("the need");
        change(need);
        needs
    }

    /// `needs` with `more` beside them.
    fn beside_them(mut needs: Value, more: &[Value]) -> Value {
        needs
            .as_array_mut()
            .expect("needs")
            .extend(more.iter().cloned());
        needs
    }

    /// The sample's scripts, those at the paths of `changed` in their place or beside them.
    fn scripts_with(changed: &[(&str, &str)]) -> BTreeMap<String, String> {
        let mut scripts = scripts();
        for (path, text) in changed {
            scripts.insert((*path).to_owned(), (*text).to_owned());
        }
        scripts
    }

    fn said(needs: &Value, structure: &Value, scripts: &BTreeMap<String, String>) -> Vec<String> {
        check_with(needs, structure, false, scripts)
            .expect("the inputs read")
            .refused
    }

    /// The sample with STEP_THINK counting two model steps, built as a workflow asking its two
    /// questions in a step each and joining the answers by one that asks no model.
    fn block() -> (Value, Value, BTreeMap<String, String>) {
        let needs = altered(needs(), "STEP_THINK", |step| {
            step["content"] = json!("think\n2 model steps: the edit, why")
        });
        let needs = beside_them(
            needs,
            &[question(
                "QUESTION_THINK_WHY",
                "Why does the edit make it?",
                "STEP_THINK",
                "ACT_IMPLEMENT",
            )],
        );
        let mut built = structure();
        let asking = |name: &str, label: &str| {
            let mut asking = instance(name, "script", label, "");
            asking["script"] = json!(format!("{name}.lua"));
            asking["globals"] = json!(["rules_implement"]);
            asking
        };
        let mut join = instance("join", "script", "", "");
        join["label"] = Value::Null;
        join["script"] = json!("join.lua");
        join["bindings"] = json!([
            {"parameter": "edit", "sources": [source("edit")], "label": null},
            {"parameter": "why", "sources": [source("why")], "label": null},
        ]);
        let think = at(&mut built, "think");
        think["kind"] = json!("workflow");
        think["script"] = Value::Null;
        think["globals"] = json!([]);
        think["invokes"] = json!({
            "manifest": "think/manifest.toml", "workflow": "think", "output": "join",
            "endings": [], "sections": [],
            "instances": [asking("edit", "QUESTION_THINK"), asking("why", "QUESTION_THINK_WHY"), join],
        });
        let scripts = scripts_with(&[
            (
                "think/edit.lua",
                "return host.complete('r', 'Which edit makes the change?')\n",
            ),
            (
                "think/why.lua",
                "return host.complete('r', 'Why does the edit make it?')\n",
            ),
            (
                "think/join.lua",
                "return host.compose(host.output, { given.edit, given.why })\n",
            ),
        ]);
        (needs, built, scripts)
    }

    /// The instance at `at` of the workflow STEP_THINK's instance invokes.
    fn inside(built: &mut Value, at_: usize) -> &mut Value {
        &mut at(built, "think")["invokes"]["instances"][at_]
    }

    #[test]
    fn a_block_of_several_questions_asks_each_in_a_step_of_its_own() {
        let (needs, built, scripts) = block();
        assert_eq!(said(&needs, &built, &scripts), Vec::<String>::new());

        // Fewer or more questions than its text counts.
        let three = altered(needs.clone(), "STEP_THINK", |step| {
            step["content"] = json!("think\n3 model steps: the edit, why, how")
        });
        assert_eq!(
            said(&three, &built, &scripts),
            [
                "STEP_THINK: questions asked at it: 2, where its text on the board counts 3 model steps"
            ]
        );
        // Two questions asked by one script.
        let one_script = scripts_with(&[(
            "think.lua",
            "host.complete('r', 'Which edit makes the change?')\nhost.complete('r', 'Why does the edit make it?')\n",
        )]);
        assert_eq!(
            said(&needs, &structure(), &one_script),
            [
                "STEP_THINK: questions asked at it: 2, by manifest.toml: the instance think, which invokes no workflow asking each in a step of its own"
            ]
        );
    }

    #[test]
    fn a_question_asked_wrongly_inside_a_block_is_refused() {
        let (needs, built, scripts) = block();
        let changed = |change: &dyn Fn(&mut Value)| {
            let mut changed = built.clone();
            change(&mut changed);
            said(&needs, &changed, &scripts)
        };
        assert_eq!(
            changed(&|built| inside(built, 1)["label"] = Value::Null),
            [
                "STEP_THINK: built by manifest.toml: the instance think, inside which no step asking a model is labelled QUESTION_THINK_WHY",
                "STEP_THINK: think/manifest.toml: the instance why asks a model and is labelled with no question asked at the step",
            ]
        );
        assert_eq!(
            changed(&|built| inside(built, 1)["label"] = json!("QUESTION_THINK")),
            [
                "STEP_THINK: QUESTION_THINK asked twice, by think/manifest.toml: the instance edit and think/manifest.toml: the instance why",
                "STEP_THINK: built by manifest.toml: the instance think, inside which no step asking a model is labelled QUESTION_THINK_WHY",
            ]
        );
        assert_eq!(
            changed(&|built| inside(built, 1)["globals"] = json!(["rules_review"])),
            [
                "STEP_THINK: built by think/manifest.toml: the instance why, whose node type reads no global rules_implement"
            ]
        );
        let mut reworded = scripts.clone();
        reworded.insert(
            "think/why.lua".to_owned(),
            "return host.complete('r', 'Why does this edit make it?')\n".to_owned(),
        );
        assert_eq!(
            said(&needs, &built, &reworded),
            [
                "STEP_THINK: built by think/manifest.toml: the instance why, whose script does not ask QUESTION_THINK_WHY word for word"
            ]
        );
        // What the board draws closed names nothing of the board but its questions.
        let stray = "inside STEP_THINK, where only an instance is, by a question asked there";
        assert_eq!(
            changed(&|built| inside(built, 2)["label"] = json!("STEP_FORK")),
            [
                "STEP_FORK: a step, built twice, by think/manifest.toml: the instance join and manifest.toml: the instance fork".to_owned(),
                format!("think/manifest.toml: the instance join: labelled STEP_FORK {stray}"),
            ]
        );
        assert_eq!(
            changed(&|built| inside(built, 2)["bindings"][0]["label"] = json!("QUESTION_THINK")),
            [format!(
                "think/manifest.toml: join's binding edit: labelled QUESTION_THINK {stray}"
            )]
        );
        assert_eq!(
            changed(&|built| inside(built, 2)["label"] = json!("QUESTION_EACH")),
            [format!(
                "think/manifest.toml: the instance join: labelled QUESTION_EACH {stray}"
            )]
        );
        // A cap inside a block is set by a decision as any is.
        assert_eq!(
            changed(&|built| inside(built, 2)["bindings"][0]["rounds"] = json!(3)),
            [
                "STEP_THINK: think/manifest.toml: join's binding edit takes rounds = 3, which no decision sets"
            ]
        );
    }

    #[test]
    fn a_code_block_asks_no_model_anywhere_inside() {
        let mut built = structure();
        let judge = at(&mut built, "judge");
        judge["kind"] = json!("workflow");
        judge["script"] = Value::Null;
        let mut search = instance("search", "tool", "", "");
        search["label"] = Value::Null;
        let mut read = instance("read", "script", "", "");
        read["label"] = Value::Null;
        read["script"] = json!("read.lua");
        judge["invokes"] = json!({
            "manifest": "judge/manifest.toml", "workflow": "judge", "output": "read",
            "endings": [], "sections": [], "instances": [search, read],
        });
        let with = |read: &str| said(&needs(), &built, &scripts_with(&[("judge/read.lua", read)]));
        assert_eq!(
            with("return host.text(host.output, 'found'), 'fine'\n"),
            Vec::<String>::new()
        );
        assert_eq!(
            with("return host.complete('r', 'fine?')\n"),
            [
                "STEP_JUDGE: a code_fork step, built by judge/manifest.toml: the instance read, whose script asks a model"
            ]
        );
    }

    #[test]
    fn a_question_several_steps_ask_is_held_at_each() {
        let mut shared = altered(needs(), "QUESTION_THINK", |question| {
            question["asked_at"] = json!(["STEP_THINK", "STEP_EACH", "STEP_THINK"]);
            question["during"] = json!(["ACT_GATHER"]);
        });
        shared
            .as_array_mut()
            .expect("needs")
            .retain(|need| need["id"] != "QUESTION_EACH");
        let mut built = structure();
        at(&mut built, "think")["globals"] = json!(["rules_gather"]);
        assert_eq!(
            said(&shared, &built, &scripts()),
            [
                "STEP_EACH: built by loop/manifest.toml: the instance each, whose script does not ask QUESTION_THINK word for word"
            ]
        );
        let asked = scripts_with(&[(
            "loop/each.lua",
            "host.complete('r', 'Of this item: Which edit makes the change?')\n",
        )]);
        assert_eq!(said(&shared, &built, &asked), Vec::<String>::new());
    }

    #[test]
    fn a_script_is_read_with_the_modules_it_requires() {
        let mut built = structure();
        built["modules"] = json!([
            {"name": "ask", "file": "lib/ask.lua"},
            {"name": "words", "file": "lib/words.lua"},
        ]);
        at(&mut built, "loop")["invokes"]["modules"] =
            json!([{"name": "ask", "file": "../lib/ask.lua"}]);
        let moved = |ask: &'static str| {
            scripts_with(&[
                (
                    "think.lua",
                    "local ask = require('ask')\nreturn ask.step(host)\n",
                ),
                (
                    "loop/each.lua",
                    "return require \"ask\".step(host, 'What in this item matters for the task?')\n",
                ),
                ("lib/ask.lua", ask),
                (
                    "lib/words.lua",
                    "return { edit = 'Which edit makes the change?' }\n",
                ),
            ])
        };
        let asking = "local words = require(\"words\")\nreturn { step = function(host, text) return host.complete('r', text or words.edit) end }\n";
        // The loop's manifest names no module words, so its step is held to its own question only.
        assert_eq!(said(&needs(), &built, &moved(asking)), Vec::<String>::new());
        let silent = "return { step = function(host, text) return text end }\n";
        let refused = said(&needs(), &built, &moved(silent));
        one(
            &refused,
            "STEP_EACH: a model step, built by loop/manifest.toml: the instance each, whose script asks no model",
        );
        one(
            &refused,
            "STEP_THINK: a model step, built by manifest.toml: the instance think, whose script asks no model",
        );
        let other = "local words = require('words')\nreturn { step = function(host, text) return host.complete('r', text or words.other) end }\n";
        let mut unasked = moved(other);
        unasked.insert(
            "lib/words.lua".to_owned(),
            "return { other = 'What now?' }\n".to_owned(),
        );
        assert_eq!(
            said(&needs(), &built, &unasked),
            [
                "STEP_THINK: built by manifest.toml: the instance think, whose script does not ask QUESTION_THINK word for word"
            ]
        );

        let mut gone = moved(asking);
        gone.remove("lib/words.lua");
        assert_eq!(
            said(&needs(), &built, &gone),
            [
                "STEP_THINK: built by manifest.toml: the instance think, whose script lib/words.lua cannot be read"
            ]
        );

        // A code step requiring a module that asks a model asks one.
        let mut asked = moved(asking);
        asked.insert(
            "loop/judge.lua".to_owned(),
            "require('ask')\nreturn host.text(host.output, 'fine'), 'fine'\n".to_owned(),
        );
        assert_eq!(
            said(&needs(), &built, &asked),
            [
                "STEP_JUDGE: a code_fork step, built by loop/manifest.toml: the instance judge, whose script asks a model"
            ]
        );
    }

    /// The sample with the thought handed to the run step past the loop, its binding labelled
    /// `label` and reading `source`.
    fn handed_on(label: &str, source: Value) -> Value {
        let mut built = structure();
        at(&mut built, "run")["bindings"]
            .as_array_mut()
            .expect("bindings")
            .push(binding("thought", json!([source]), label));
        built
    }

    #[test]
    fn a_context_is_handed_on_along_a_path_of_arrows() {
        let path = "FLOW_THINK_FORK FLOW_FORK_EACH FLOW_EACH_JUDGE FLOW_JUDGE_RUN";
        let sound = |built: &Value| said(&needs(), built, &scripts());
        assert_eq!(
            sound(&handed_on(path, source("think"))),
            Vec::<String>::new()
        );
        // Around the loop as a whole, whose own arrow leaves the part its step lies in.
        assert_eq!(
            sound(&handed_on(
                "FLOW_THINK_FORK FLOW_FORK_EACH FLOW_LOOP_RUN",
                source("think")
            )),
            Vec::<String>::new()
        );

        // A binding reading whichever of two was made is labelled with both arrows, each joined.
        let either = beside_them(
            needs(),
            &[
                flow("FLOW_THINK_RUN", "hands_on", "STEP_THINK", "STEP_RUN"),
                flow("FLOW_ASK_RUN", "asks", "STEP_HINT", "STEP_RUN"),
            ],
        );
        let mut whichever = handed_on("FLOW_THINK_RUN FLOW_ASK_RUN", source("think"));
        let last = at(&mut whichever, "run")["bindings"]
            .as_array_mut()
            .and_then(|bindings| bindings.last_mut())
            .expect("the binding");
        last["sources"] = json!([source("think"), source("hint")]);
        assert_eq!(said(&either, &whichever, &scripts()), Vec::<String>::new());

        // A gap: no arrow starts where the second one ends.
        let gap = sound(&handed_on(
            "FLOW_THINK_FORK FLOW_FORK_EACH FLOW_JUDGE_RUN",
            source("think"),
        ));
        for arrow in ["FLOW_THINK_FORK", "FLOW_FORK_EACH"] {
            one(
                &gap,
                &format!(
                    "{arrow}: built by manifest.toml: run's binding thought, which does not enter"
                ),
            );
        }
        one(
            &gap,
            "FLOW_JUDGE_RUN: built by manifest.toml: run's binding thought, which does not leave STEP_JUDGE",
        );

        // A context made elsewhere than where the path starts.
        let elsewhere = sound(&handed_on(path, source("read")));
        one(
            &elsewhere,
            "FLOW_THINK_FORK: built by manifest.toml: run's binding thought, which does not leave STEP_THINK",
        );

        // An arrow that only orders hands nothing on.
        let ordered = sound(&handed_on("FLOW_READ_RUN", source("read")));
        one(
            &ordered,
            "FLOW_READ_RUN: an arrow that only orders, built by manifest.toml: run's binding thought, which is not an order",
        );

        // Nor does it carry a path from one arrow on to the next.
        let bridged = beside_them(
            needs(),
            &[flow("FLOW_FORK_JUDGE", "orders", "STEP_FORK", "STEP_JUDGE")],
        );
        one(
            &said(
                &bridged,
                &handed_on(
                    "FLOW_THINK_FORK FLOW_FORK_JUDGE FLOW_JUDGE_RUN",
                    source("think"),
                ),
                &scripts(),
            ),
            "FLOW_THINK_FORK: built by manifest.toml: run's binding thought, which does not enter STEP_FORK",
        );

        // Each arrow of the path still needs an element joining its own two ends.
        let mut alone = handed_on(path, source("think"));
        at(&mut alone, "judge")["bindings"][0]["label"] = json!("FLOW_FORK_EACH");
        one(
            &sound(&alone),
            "FLOW_EACH_JUDGE: built by no element entering STEP_JUDGE",
        );
    }

    #[test]
    fn an_input_read_is_followed_to_what_made_it() {
        let mut built = structure();
        at(&mut built, "judge")["bindings"]
            .as_array_mut()
            .expect("bindings")
            .push(binding(
                "item",
                json!([{"instance": "each", "input": "item", "failure": false, "ending": null}]),
                "FLOW_THINK_FORK FLOW_FORK_EACH FLOW_EACH_JUDGE",
            ));
        assert_eq!(
            said(&needs(), &built, &scripts()),
            Vec::<String>::new(),
            "the item judged is the thought, handed on from outside the loop"
        );
        let read = Built::read(&built).expect("it reads");
        let names = |name: &str, parameter: &str| -> Vec<String> {
            let binding = read
                .bindings
                .iter()
                .find(|binding| {
                    read.instances[binding.instance].name == name && binding.parameter == parameter
                })
                .expect("the binding");
            let mut chain = Vec::new();
            read.sources_of(binding, &mut chain);
            chain
                .into_iter()
                .map(|index| read.instances[index].name.clone())
                .collect()
        };
        assert_eq!(names("hint", "why"), ["ask", "fork", "think"]);
        assert_eq!(names("judge", "item"), ["each", "fork", "think"]);
        assert_eq!(names("judge", "answer"), ["each"]);
    }

    #[test]
    fn a_route_only_a_forks_text_names_is_labelled_with_the_fork() {
        let back = |ending: Value, label: &str| {
            let mut built = structure();
            at(&mut built, "each")["bindings"] = json!([binding(
                "again",
                json!([{"instance": "judge", "input": null, "failure": false, "ending": ending}]),
                label
            )]);
            said(&needs(), &built, &scripts())
        };
        assert_eq!(back(json!("wrong"), "STEP_JUDGE"), Vec::<String>::new());
        assert_eq!(
            back(Value::Null, "STEP_JUDGE"),
            [
                "STEP_JUDGE: built by loop/manifest.toml: each's binding again, which leaves the fork STEP_JUDGE by none of its routes"
            ]
        );
        // A step that is no fork has no route of its own.
        assert_eq!(
            back(json!("wrong"), "STEP_EACH"),
            [
                "STEP_EACH: a step, built by loop/manifest.toml: each's binding again, which is no instance"
            ]
        );
        assert_eq!(
            said(
                &needs(),
                &handed_on("STEP_THINK", source("think")),
                &scripts()
            ),
            [
                "STEP_THINK: a step, built by manifest.toml: run's binding thought, which is no instance"
            ]
        );
        // A binding of another step's output takes no route of the fork.
        let mut other = structure();
        at(&mut other, "think")["bindings"][0]["label"] = json!("FLOW_READ_THINK STEP_FORK");
        one(
            &said(&needs(), &other, &scripts()),
            "STEP_FORK: a step, built by manifest.toml: think's binding issue, which is no instance",
        );
        // Where the board draws the route, its arrow is the label.
        let mut drawn = structure();
        at(&mut drawn, "loop")["bindings"][0]["label"] = json!("FLOW_FORK_EACH STEP_FORK");
        assert_eq!(
            said(&needs(), &drawn, &scripts()),
            [
                "STEP_FORK: a route built by manifest.toml: loop's binding item, labelled with the fork where the board draws FLOW_FORK_EACH"
            ]
        );
    }

    fn limit(id: &str, value: &str, bounds: &str) -> Value {
        json!({"id": id, "type": "dec", "value": value, "bounds": [bounds],
            "statement": format!("The workflow shall do it at most {value} times.")})
    }

    /// The sample with a cap on its loop and a fork counting tries, each set by a decision.
    fn limited() -> (Value, Value, BTreeMap<String, String>) {
        let needs = altered(needs(), "STEP_JUDGE", |step| {
            step["content"] = json!("**fine?**\nor again, 3 tries")
        });
        let needs = beside_them(
            needs,
            &[
                limit("DEC_ROUNDS", "4", "PART_LOOP"),
                limit("DEC_TRIES", "3", "STEP_JUDGE"),
            ],
        );
        let mut built = structure();
        at(&mut built, "loop")["bindings"][0]["rounds"] = json!(4);
        let scripts = scripts_with(&[(
            "loop/judge.lua",
            "local tries = 3 -- DEC_TRIES\nreturn host.text(host.output, 'fine'), 'fine'\n",
        )]);
        (needs, built, scripts)
    }

    #[test]
    fn a_limit_is_built_at_the_value_its_decision_sets() {
        let (needs, built, scripts) = limited();
        assert_eq!(said(&needs, &built, &scripts), Vec::<String>::new());

        let mut other = built.clone();
        at(&mut other, "loop")["bindings"][0]["rounds"] = json!(5);
        assert_eq!(
            said(&needs, &other, &scripts),
            [
                "PART_LOOP: manifest.toml: loop's binding item takes rounds = 5, where DEC_ROUNDS sets 4"
            ]
        );
        let mut uncapped = built.clone();
        at(&mut uncapped, "loop")["bindings"][0]["rounds"] = Value::Null;
        assert_eq!(
            said(&needs, &uncapped, &scripts),
            ["PART_LOOP: DEC_ROUNDS sets 4, which no loop built in it takes as rounds or most"]
        );

        let line = |text: &str| {
            let mut changed = scripts.clone();
            changed.insert("loop/judge.lua".to_owned(), text.to_owned());
            said(&needs, &built, &changed)
        };
        // A module two workflows share is one file, whose line counts once.
        let mut shared = built.clone();
        shared["modules"] = json!([{"name": "caps", "file": "lib/caps.lua"}]);
        at(&mut shared, "loop")["invokes"]["modules"] =
            json!([{"name": "caps", "file": "../lib/caps.lua"}]);
        let mut required = scripts.clone();
        required.insert(
            "lib/caps.lua".to_owned(),
            "return { tries = 3 } -- the tries\nlocal tries = 3 -- DEC_TRIES\n".to_owned(),
        );
        let judge = "local caps = require('caps')\nreturn host.text(host.output, 'fine'), 'fine'\n";
        required.insert("loop/judge.lua".to_owned(), judge.to_owned());
        required.insert("stopped.lua".to_owned(), judge.to_owned());
        assert_eq!(said(&needs, &shared, &required), Vec::<String>::new());

        assert_eq!(
            line("local tries = 2 -- DEC_TRIES\n"),
            ["STEP_JUDGE: loop/judge.lua sets 2, where DEC_TRIES sets 3"]
        );
        assert_eq!(
            line("-- local tries = 3, DEC_TRIES\nlocal tries = 9\n"),
            ["STEP_JUDGE: loop/judge.lua sets no number, where DEC_TRIES sets 3"]
        );
        assert_eq!(
            line("local tries = 3 -- DEC_TRIES_ELSEWHERE\n"),
            ["STEP_JUDGE: DEC_TRIES sets 3, which no line of a script names"]
        );
        assert_eq!(
            line("local tries = 3 -- DEC_TRIES\nlocal more = 3 -- DEC_TRIES\n"),
            ["STEP_JUDGE: DEC_TRIES is named by two lines, in loop/judge.lua and loop/judge.lua"]
        );
    }

    #[test]
    fn a_limit_no_decision_sets_is_refused() {
        let (needs, built, scripts) = limited();
        let without = |id: &str| {
            let mut fewer = needs.clone();
            fewer
                .as_array_mut()
                .expect("needs")
                .retain(|need| need["id"] != id);
            fewer
        };
        assert_eq!(
            said(&without("DEC_ROUNDS"), &built, &scripts),
            [
                "PART_LOOP: manifest.toml: loop's binding item takes rounds = 4, which no decision sets"
            ]
        );
        assert_eq!(
            said(&without("DEC_TRIES"), &built, &scripts),
            ["STEP_JUDGE: its text on the board limits it, \"3 tries\", and no decision sets it"]
        );

        // A phase's limit governs a loop in it that no nearer decision bounds.
        let most = |value: &str| {
            let phased = altered(without("DEC_ROUNDS"), "PART_ONE", |part| {
                part["content"] = json!("5 · Findings: each filed; 2 at most")
            });
            let mut taken = built.clone();
            at(&mut taken, "loop")["bindings"][0]["rounds"] = Value::Null;
            at(&mut taken, "loop")["bindings"][0]["most"] = json!(2);
            said(
                &beside_them(phased, &[limit("DEC_MOST", value, "PART_ONE")]),
                &taken,
                &scripts,
            )
        };
        assert_eq!(most("2"), Vec::<String>::new());
        // With a decision on the loop and one on its phase, the loop's own governs its cap.
        assert_eq!(
            said(
                &beside_them(needs.clone(), &[limit("DEC_MOST", "2", "PART_ONE")]),
                &built,
                &scripts
            ),
            ["PART_ONE: DEC_MOST sets 2, which no loop built in it takes as rounds or most"]
        );
        assert_eq!(
            most("3"),
            [
                "PART_LOOP: manifest.toml: loop's binding item takes most = 2, where DEC_MOST sets 3",
                "PART_ONE: DEC_MOST sets 3, which its text on the board does not write"
            ]
        );
    }

    #[test]
    fn a_decision_and_its_statement_set_one_value() {
        let (needs, built, scripts) = limited();
        let said_of = |statement: &'static str| {
            let changed = altered(needs.clone(), "DEC_TRIES", move |dec| {
                dec["statement"] = json!(statement)
            });
            said(&changed, &built, &scripts)
        };
        assert_eq!(
            said_of("The workflow shall make an edit at most 2 times."),
            ["DEC_TRIES: sets 3, which its statement does not write"]
        );
        assert_eq!(
            said_of("The workflow shall make an edit at most 3 times."),
            Vec::<String>::new()
        );
        // Before its phase is built a limit waits with it.
        let waiting = check_with(&needs, &json!({}), true, &scripts).expect("it reads");
        assert!(
            !waiting.refused.iter().any(|line| line.contains("DEC_")),
            "{:#?}",
            waiting.refused
        );
    }

    #[test]
    fn a_limit_is_read_out_of_a_text_and_a_line() {
        for (text, limit) in [
            ("**passed?**\nor again, 3 tries", Some("3 tries")),
            ("yes, or after 2 no's: a commit", Some("2 no's")),
            ("no: fix it, 2 times", Some("2 times")),
            ("then filed; 3 at most", Some("3 at most")),
            ("looked at 3 at a time", None),
            ("a generous top N go on", Some("top N")),
            ("2 model steps: a title", None),
            ("the plan's claims and counts, listed", None),
        ] {
            assert_eq!(limit_in(text).as_deref(), limit, "{text}");
        }
        for (text, steps) in [
            ("3 model steps: subject", Some(3)),
            ("1 model step for each part", Some(1)),
            ("model steps: approach", None),
            ("model: one edit to one file", None),
        ] {
            assert_eq!(model_steps_in(text), steps, "{text}");
        }
        for (line, set) in [
            ("local n = 3 -- DEC_N", Some(Some("3"))),
            ("local n = 3 -- the tries, DEC_N.", Some(Some("3"))),
            ("local n = m -- DEC_N", Some(None)),
            ("host.go() -- DEC_N", Some(None)),
            ("local n = 3 -- DEC_NEVER", None),
            ("local n = 3", None),
        ] {
            assert_eq!(
                set_by(line, "DEC_N"),
                set.map(|value: Option<&str>| value.map(str::to_owned)),
                "{line}"
            );
        }
        assert_eq!(
            beside("a/manifest.toml", "../lib/x.lua", false),
            "lib/x.lua"
        );
        assert_eq!(beside("a/manifest.toml", "x.lua", true), "x.lua");
        assert_eq!(beside("a/b/manifest.toml", "./x.lua", false), "a/b/x.lua");
    }

    #[test]
    fn an_order_after_an_ending_or_into_a_loop_is_followed() {
        let ordered = beside_them(
            needs(),
            &[
                flow("FLOW_JUDGE_BEFORE_RUN", "orders", "STEP_JUDGE", "STEP_RUN"),
                flow("FLOW_READ_BEFORE_EACH", "orders", "STEP_READ", "STEP_EACH"),
            ],
        );
        let with = |ending: Value, before: &str| {
            let mut built = structure();
            at(&mut built, "run")["after"]
                .as_array_mut()
                .expect("orders")
                .push(
                    json!({"instance": "loop", "ending": ending, "label": "FLOW_JUDGE_BEFORE_RUN"}),
                );
            at(&mut built, "loop")["after"] =
                json!([{"instance": before, "ending": null, "label": "FLOW_READ_BEFORE_EACH"}]);
            said(&ordered, &built, &scripts())
        };
        assert_eq!(with(json!("wrong"), "read"), Vec::<String>::new());
        assert_eq!(
            with(Value::Null, "read"),
            [
                "FLOW_JUDGE_BEFORE_RUN: built by manifest.toml: run's order after loop, which does not leave STEP_JUDGE",
                "FLOW_JUDGE_BEFORE_RUN: built by manifest.toml: run's order after loop, which leaves the fork STEP_JUDGE by none of its routes",
            ]
        );
        assert_eq!(
            with(json!("wrong"), "think"),
            [
                "FLOW_READ_BEFORE_EACH: built by manifest.toml: loop's order after think, which does not leave STEP_READ"
            ]
        );
    }

    #[test]
    fn a_workflow_ending_on_a_branch_passes_on_what_the_router_was_given() {
        // The ask's stop ends the run with why it asked, which the fork handed it.
        let ending = |input: Value| {
            let mut built = structure();
            built["instances"]
                .as_array_mut()
                .expect("instances")
                .retain(|instance| instance["name"] != "stopped");
            built["endings"][1] = json!({"name": "stopped", "instance": "ask", "ending": null,
                "branch": "stop", "input": input, "label": "MARK_STOP FLOW_FORK_STOP"});
            said(
                &beside_them(
                    needs(),
                    &[flow("FLOW_FORK_STOP", "hands_on", "STEP_FORK", "MARK_STOP")],
                ),
                &built,
                &scripts(),
            )
        };
        assert_eq!(ending(json!("why")), Vec::<String>::new());
        assert_eq!(
            ending(json!("nothing")),
            [
                "FLOW_FORK_STOP: built by manifest.toml: the ending stopped, which does not leave STEP_FORK"
            ]
        );
    }

    #[test]
    fn an_argument_taken_inside_a_loop_is_followed_out_of_it() {
        let mut built = structure();
        at(&mut built, "each")["bindings"] = json!([{"parameter": "item", "sources": [],
            "argument": true, "each": true, "label": "FLOW_FORK_EACH"}]);
        assert_eq!(said(&needs(), &built, &scripts()), Vec::<String>::new());
        at(&mut built, "each")["bindings"][0]["label"] = json!("FLOW_READ_THINK");
        let refused = said(&needs(), &built, &scripts());
        one(
            &refused,
            "FLOW_READ_THINK: built by loop/manifest.toml: each's binding item, which does not leave STEP_READ",
        );
    }

    #[test]
    fn what_a_fork_was_given_is_handed_on_whichever_route_is_taken() {
        // The run step reads what the judge was given, which the loop's own result came from.
        let judged = |label: &str| {
            let mut built = structure();
            at(&mut built, "each")["bindings"] = json!([binding(
                "again",
                json!([{"instance": "judge", "input": "answer", "failure": false, "ending": null}]),
                label,
            )]);
            built
        };
        let needs = beside_them(
            needs(),
            &[flow(
                "FLOW_JUDGE_EACH",
                "hands_on",
                "STEP_JUDGE",
                "STEP_EACH",
            )],
        );
        let routed = |label: &str| {
            let mut built = judged(label);
            let extra = binding(
                "verdict",
                json!([{"instance": "judge", "input": null, "failure": false, "ending": "wrong"}]),
                "FLOW_JUDGE_EACH",
            );
            at(&mut built, "each")["bindings"]
                .as_array_mut()
                .expect("bindings")
                .push(extra);
            said(&needs, &built, &scripts())
        };
        assert_eq!(
            routed("FLOW_EACH_JUDGE FLOW_JUDGE_EACH"),
            Vec::<String>::new()
        );
        assert_eq!(
            routed("FLOW_JUDGE_EACH"),
            [
                "FLOW_JUDGE_EACH: built by loop/manifest.toml: each's binding again, which leaves the fork STEP_JUDGE by none of its routes"
            ]
        );
    }
}
