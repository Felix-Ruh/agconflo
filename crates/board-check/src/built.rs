//! A workflow as `agconflo check --structure` prints it, held to the needs recording its planning
//! board both ways: each element labelled with the needs it builds, each need built as it says.

use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

/// One need of the board, as the graph's query gives it.
#[derive(Debug)]
struct Need {
    kind: String,
    sort: String,
    note: bool,
    content: String,
    within: Option<String>,
    leaves: Option<String>,
    enters: Option<String>,
    asked_at: Option<String>,
    during: Option<String>,
}

/// The needs by id, each row's first `within`, `leaves`, `enters`, `asked_at` and `during`.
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
                within: first("within"),
                leaves: first("leaves"),
                enters: first("enters"),
                asked_at: first("asked_at"),
                during: first("during"),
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

struct Binding {
    instance: usize,
    parameter: String,
    sources: Vec<(String, Option<String>)>,
    each: bool,
    labels: Vec<String>,
}

struct Order {
    instance: usize,
    after: String,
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
                    .map(|source| {
                        (
                            text(source, "instance").unwrap_or_default(),
                            text(source, "ending"),
                        )
                    })
                    .collect(),
                each: binding.get("each").and_then(Value::as_bool) == Some(true),
                labels: labels(binding),
            });
        }
        for after in listed(printed, "after") {
            self.orders.push(Order {
                instance: index,
                after: text(after, "instance").unwrap_or_default(),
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
                    self.made_by(inner, &end.instance, end.ending.as_deref(), chain);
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

    // @A label naming nothing of the board refused,TRACE_BUILT_UNNAMED,trace,[],[DEC_BOARD_ELEMENTS_LABELLED_BY_THEIR_NEEDS]
    /// Each element no need names, or naming one that is no need or a note.
    fn elements(&mut self) {
        for element in self.built.all() {
            let described = self.built.describe(element);
            let ids = self.built.labels(element);
            if ids.is_empty() {
                self.said
                    .push(format!("{described}: labelled with no need of the board"));
            }
            for id in ids {
                match self.needs.get(id) {
                    None => self.said.push(format!(
                        "{described}: labelled {id}, which names no need of the board"
                    )),
                    Some(need) if need.kind == "question" => self.said.push(format!(
                        "{described}: labelled {id}, a question, which no element builds"
                    )),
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
            if !matches!(element, Element::Instance(_) | Element::Ending(_)) {
                let described = self.built.describe(element);
                self.said.push(format!(
                    "{id}: a step, built by {described}, which is no instance"
                ));
            }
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
                    "model" | "code" => instance.kind == "script",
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

    // @A model step asking its question and given its activity's rules,TRACE_BUILT_ASKS,trace,[],[DEC_BUILT_CONTENT_CHECKED_WITH_THE_STRUCTURE, DEC_BOARD_QUESTION_ASKED_WORD_FOR_WORD, DEC_BOARD_RULES_GIVEN_AS_GLOBALS]
    /// A model step's script asking a model and its one question word for word, and its node type
    /// reading the global of the question's activity; a code step's script asking no model.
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
        let ([index], true) = (instances.as_slice(), model || code) else {
            return;
        };
        let (built, needs, sort) = (self.built, self.needs, &need.sort);
        let instance = &built.instances[*index];
        let described = built.describe(Element::Instance(*index));
        let read = instance.script.as_ref().map(|file| {
            let manifest = &built.workflows[instance.workflow].manifest;
            let path = match manifest.rsplit_once('/') {
                Some((folder, _)) if instance.workflow != 0 => format!("{folder}/{file}"),
                _ => file.clone(),
            };
            ((self.script)(&path), path)
        });
        let asks_a_model =
            |script: &str| script.contains("host.complete(") || script.contains("host.decide(");
        match (&read, model) {
            (None, true) => self.said.push(format!(
                "{id}: a {sort} step, built by {described}, which names no script"
            )),
            (Some((None, path)), _) => self.said.push(format!(
                "{id}: built by {described}, whose script {path} cannot be read"
            )),
            (Some((Some(script), _)), true) if !asks_a_model(script) => self.said.push(format!(
                "{id}: a {sort} step, built by {described}, whose script asks no model"
            )),
            (Some((Some(script), _)), false) if asks_a_model(script) => self.said.push(format!(
                "{id}: a {sort} step, built by {described}, whose script asks a model"
            )),
            _ => {}
        }
        if !model {
            return;
        }
        let questions: Vec<(&String, &Need)> = needs
            .iter()
            .filter(|(_, question)| {
                question.kind == "question" && question.asked_at.as_deref() == Some(id)
            })
            .collect();
        let (question_id, question) = match questions.as_slice() {
            [one] => *one,
            [] => {
                self.said
                    .push(format!("{id}: a {sort} step no question is asked at"));
                return;
            }
            [first, second, ..] => {
                let (first, second) = (first.0, second.0);
                self.said.push(format!(
                    "{id}: asked at by two questions, {first} and {second}"
                ));
                return;
            }
        };
        let words = |text: &str| text.split_whitespace().collect::<Vec<_>>().join(" ");
        if let Some((Some(script), _)) = &read {
            if !words(script).contains(&words(&question.content)) {
                self.said.push(format!(
                    "{id}: built by {described}, whose script does not ask {question_id} word for word"
                ));
            }
        }
        if let Some(activity) = &question.during {
            let global = format!(
                "rules_{}",
                activity.trim_start_matches("ACT_").to_lowercase()
            );
            if !instance.globals.contains(&global) {
                self.said.push(format!(
                    "{id}: built by {described}, whose node type reads no global {global}"
                ));
            }
        }
    }

    // @A part built as a section or a loop's instance invoking its contents,TRACE_BUILT_PARTS,trace,[],[DEC_BOARD_PHASE_IS_A_SECTION, DEC_BOARD_LOOP_IS_AN_INVOKED_WORKFLOW]
    /// A phase or group built by exactly one section; a loop by exactly one instance invoking a
    /// workflow and taking one list part by part; what holds it compared.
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
                let invokes = self.built.instances[index].invokes.is_some();
                let each = self
                    .built
                    .bindings
                    .iter()
                    .filter(|binding| binding.instance == index && binding.each)
                    .count();
                if !invokes || each != 1 {
                    self.said.push(format!(
                        "{id}: a loop, built by {described}, which {} and takes {each} lists part by part where it takes one",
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

    // @An arrow built by elements each joining its two ends,TRACE_BUILT_ENDS,trace,[],[DEC_BUILT_ARROW_JOINS_ITS_ENDS, DEC_BOARD_ORDERING_ARROWS_STAY, DEC_BOARD_FORK_ROUTES_OR_ENDS]
    /// An arrow built by bindings, or orders where it only orders, each joining its two ends, or by
    /// an ending passing it out of its workflow; where `held`, one entering its end, an ending
    /// where that end is a text.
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
                    for (source, ending) in &binding.sources {
                        built.made_by(owner.workflow, source, ending.as_deref(), &mut made);
                    }
                    let mut given = Vec::new();
                    built.filled(owner.workflow, &owner.name, &binding.parameter, &mut given);
                    (made, Some(given))
                }
                Element::Order(index) if orders => {
                    let order = &built.orders[index];
                    let owner = &built.instances[order.instance];
                    let mut made = Vec::new();
                    built.made_by(owner.workflow, &order.after, None, &mut made);
                    (made, Some(vec![order.instance]))
                }
                Element::Ending(index) => {
                    let ending = &built.endings[index];
                    let mut made = Vec::new();
                    built.made_by(
                        ending.workflow,
                        &ending.instance,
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

    /// An element of an arrow leaving a fork taking one of the fork's routes: a branch of the
    /// router naming its instance, or an ending of the fork's the binding takes.
    fn routed(&mut self, id: &str, leaves: &str, element: Element) {
        if !self
            .need(leaves)
            .is_some_and(|need| matches!(need.sort.as_str(), "model_fork" | "code_fork" | "ask"))
        {
            return;
        }
        let forks: Vec<usize> = self
            .named
            .get(leaves)
            .map(|elements| {
                elements
                    .iter()
                    .filter_map(|element| match element {
                        Element::Instance(index) => Some(*index),
                        _ => None,
                    })
                    .collect()
            })
            .unwrap_or_default();
        let [fork] = forks.as_slice() else { return };
        let built = self.built;
        let router = &built.instances[*fork];
        let taken = match element {
            Element::Binding(index) => {
                let binding = &built.bindings[index];
                let owner = &built.instances[binding.instance];
                if router.kind.ends_with("router") {
                    router.workflow == owner.workflow && router.branches.contains(&owner.name)
                } else {
                    binding.sources.iter().any(|(source, ending)| {
                        let mut made = Vec::new();
                        built.made_by(owner.workflow, source, ending.as_deref(), &mut made);
                        ending.is_some() && made.contains(fork)
                    })
                }
            }
            Element::Order(index) => {
                let owner = &built.instances[built.orders[index].instance];
                router.kind.ends_with("router")
                    && router.workflow == owner.workflow
                    && router.branches.contains(&owner.name)
            }
            _ => true,
        };
        if !taken {
            let described = built.describe(element);
            self.said.push(format!(
                "{id}: built by {described}, which leaves the fork {leaves} by none of its routes"
            ));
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
        if need.note || need.kind == "question" {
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
    fn needs() -> Value {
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
    fn structure() -> Value {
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

    fn one(said: &[String], part: &str) {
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
            "PART_LOOP: a loop, built by manifest.toml: the instance loop, which invokes a workflow and takes 0 lists part by part where it takes one",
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
            "STEP_EACH: asked at by two questions, QUESTION_EACH and QUESTION_EACH_AGAIN",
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
}
