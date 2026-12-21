//! The passes each instance of a workflow runs on, worked out from its wiring
//! and the first contexts its bindings declare, before anything runs; and
//! every instance whose inputs come on passes no one of which encloses the
//! rest.

use std::collections::{HashMap, VecDeque};
use std::fmt;

use crate::routes::{EVERY, NONE, Routes, Taken, Went};
use crate::workflow::{Binding, NodeInstance, NodeType, WorkflowDefinition};

/// The passes an instance runs on, or a binding carries contexts on: those of the run or of one
/// loop on which its routers took some routes, once what the run makes at most once has come.
// @An instance's passes as those of a loop its routers took some routes on,TRACE_CLOCK_PASSES_AS_ROUTES,trace,[],[DEC_PASSES_ARE_A_LOOPS_ROUTES]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) struct Clock {
    /// Whose passes they are.
    pub(crate) of: Of,
    /// The routes taken on such a pass: every route on the run's one pass.
    pub(crate) taken: Taken,
    /// The routes taken last by the routers of what is made at most once and waited for.
    once: Taken,
}

/// Whose passes a clock tells.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Of {
    /// Nobody's: a cycle no declared first context starts, and whatever reads
    /// from it.
    Never,
    /// The run's, which is one.
    Run,
    /// Those a declared first context starts, by their place among the workflow's.
    Loop(usize),
}

/// No pass.
const NEVER: Clock = Clock {
    of: Of::Never,
    taken: NONE,
    once: NONE,
};

/// The run's one pass.
const RUN: Clock = Clock {
    of: Of::Run,
    taken: EVERY,
    once: EVERY,
};

/// An instance whose inputs come on passes no one of which encloses the rest,
/// so no activation of it could be given one pass's contexts.
// @An instance whose inputs cannot be paired as values,TRACE_CLOCK_UNPAIRED,trace,[],[DEC_NEVER_TOGETHER_IS_WIRING, DEC_FAILURES_NON_EXHAUSTIVE]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unpaired {
    /// The instance.
    pub instance: String,
    /// Each parameter a binding fills, with the passes its contexts come on,
    /// in the order the instance binds them.
    pub inputs: Vec<(String, String)>,
    /// Each instance it comes after, with the passes that order is kept on, in the order the
    /// instance lists them.
    // @An instance's orders named beside its inputs,TRACE_CLOCK_UNPAIRED_ORDERS,trace,[],[DEC_ORDER_WAITS_AS_A_BINDING]
    pub orders: Vec<(String, String)>,
    /// The router two of them need different branches of, where one parts them.
    // @The router parting an instance's inputs named with them,TRACE_CLOCK_UNPAIRED_PARTED,trace,[],[DEC_NEVER_TOGETHER_IS_WIRING]
    pub parted: Option<String>,
}

impl fmt::Display for Unpaired {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut named: Vec<String> = self
            .inputs
            .iter()
            .map(|(parameter, passes)| format!("'{parameter}' on {passes}"))
            .collect();
        named.extend(
            self.orders
                .iter()
                .map(|(instance, passes)| format!("after '{instance}' on {passes}")),
        );
        let what = match (self.inputs.is_empty(), self.orders.is_empty()) {
            (_, true) => "inputs",
            (true, false) => "orders",
            (false, false) => "inputs and orders",
        };
        write!(
            f,
            "the {what} of '{}' come on passes no one of which encloses the others, so no activation of it could be given one pass's contexts: {}",
            self.instance,
            named.join(", ")
        )?;
        match &self.parted {
            Some(router) => write!(f, "; no one route of '{router}' leads to them all"),
            None => Ok(()),
        }
    }
}

impl std::error::Error for Unpaired {}

/// What is wrong with the sources of a binding that names several.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum AlternativesFault {
    /// Two of them could be made on one pass.
    SharedPass,
    /// They are not all made on branches of one router.
    NoCommonRouter,
    /// A branch of a router above them makes none of them, and no end of the workflow is made
    /// once it is taken.
    BranchWithoutSource {
        /// The router.
        router: String,
        /// The branch, as the router's instance names it.
        branch: String,
    },
}

/// A binding naming several sources that could be made two on one pass, or
/// none on a pass that leads the run to no end.
// @Sources of one binding that are not alternatives as values,TRACE_CLOCK_UNSOUND_ALTERNATIVES,trace,[],[DEC_ALTERNATIVES_WHERE_THE_RUN_GOES_ON, DEC_FAILURES_NON_EXHAUSTIVE]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnsoundAlternatives {
    /// The instance the binding fills a parameter of.
    pub instance: String,
    /// The parameter.
    pub parameter: String,
    /// Each source as the binding names it, with the passes it is made on.
    pub sources: Vec<(String, String)>,
    /// What is wrong with them.
    pub fault: AlternativesFault,
}

impl fmt::Display for UnsoundAlternatives {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let fault = match &self.fault {
            AlternativesFault::SharedPass => "two of them could be made on one pass".to_owned(),
            AlternativesFault::NoCommonRouter => {
                "they are not all made on branches of one router".to_owned()
            }
            AlternativesFault::BranchWithoutSource { router, branch } => {
                format!(
                    "the branch '{branch}' of the router '{router}' makes none of them and leads to no end of the workflow"
                )
            }
        };
        let sources: Vec<String> = self
            .sources
            .iter()
            .map(|(source, passes)| format!("{source} on {passes}"))
            .collect();
        write!(
            f,
            "'{}' of the node '{}' is given whichever of its sources was made on a pass, and {fault}: {}",
            self.parameter,
            self.instance,
            sources.join(", ")
        )
    }
}

impl std::error::Error for UnsoundAlternatives {}

/// The rounds a cycle runs in: the instance taking its list in them, the parameter that list
/// fills, and the most rounds there may be.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Rounds {
    pub(crate) instance: String,
    pub(crate) parameter: String,
    pub(crate) cap: u64,
}

/// One source of a binding or an order: its instance, the branches of that instance it is made on
/// where the instance routes, and whose passes it is made on.
#[derive(Clone, Debug)]
pub(crate) struct Source {
    pub(crate) instance: String,
    pub(crate) branches: Option<Vec<usize>>,
    pub(crate) of: Of,
}

/// What a binding carries, after its first context where it declares one, or an order waits for:
/// its sources, in order, and the passes on which one of them is made; and the passes that first
/// context starts.
#[derive(Clone, Debug)]
pub(crate) struct Edge {
    pub(crate) sources: Vec<Source>,
    pub(crate) clock: Clock,
    pub(crate) starts: Option<Of>,
}

/// An instance's passes, with its bindings by the parameter each fills and its orders by the
/// instance each comes after.
#[derive(Clone, Debug)]
struct Paired {
    clock: Clock,
    inputs: Vec<(String, Edge)>,
    orders: Vec<(String, Edge)>,
}

/// The passes of every instance of one definition.
#[derive(Clone, Debug, Default)]
pub(crate) struct Clocks {
    /// Each instance's passes and edges, by name.
    paired: HashMap<String, Paired>,
    /// The sets of routes the clocks name.
    routes: Routes,
    /// Each instance by its number in those sets.
    numbered: Vec<String>,
    /// The routes on which each loop goes round again, none for passes no loop goes round.
    back: Vec<Option<Taken>>,
    /// Every instance whose inputs cannot be paired, in the definition's order.
    unpaired: Vec<Unpaired>,
    /// Every binding whose sources are not alternatives, in the definition's
    /// order.
    unsound: Vec<UnsoundAlternatives>,
    /// The rounds of each instance on a cycle run in rounds, by the instance.
    rounds: HashMap<String, Rounds>,
    /// Every binding taking its list in rounds off a cycle through that list's source that a
    /// first context starts, by its instance and parameter, in the definition's order.
    unround: Vec<(String, String)>,
    /// For each cycle more than one binding takes its list in rounds on, those bindings by their
    /// instance and parameter, in the definition's order.
    twice: Vec<Vec<(String, String)>>,
}

impl Clocks {
    /// The passes of every instance of `definition`: those all its inputs share, of one loop or the
    /// run's one, a binding's first context starting passes of its own; none on a cycle nothing
    /// starts, nor for what reads from it.
    // @Each instance's passes from its wiring,IMPL_CLOCK_PASSES,impl,[CREQ_SCHEDULER_REPORTS_UNPAIRED],[DEC_PASS_CLOCKS, DEC_FIRST_CONTEXT_DECLARED, DEC_PASSES_ARE_A_LOOPS_ROUTES]
    pub(crate) fn new(definition: &WorkflowDefinition) -> Self {
        let mut work = Work::new(definition);
        work.settle();
        work.finish()
    }

    /// The passes `instance` runs on: none for an instance the definition
    /// does not carry.
    pub(crate) fn of(&self, instance: &str) -> Clock {
        self.paired
            .get(instance)
            .map_or(NEVER, |paired| paired.clock)
    }

    /// What the binding filling `parameter` of `instance` carries.
    pub(crate) fn edge(&self, instance: &str, parameter: &str) -> Option<&Edge> {
        let paired = self.paired.get(instance)?;
        let (_, edge) = paired.inputs.iter().find(|(named, _)| named == parameter)?;
        Some(edge)
    }

    /// What the order of `instance` after `source` waits for.
    pub(crate) fn order(&self, instance: &str, source: &str) -> Option<&Edge> {
        let paired = self.paired.get(instance)?;
        let (_, edge) = paired.orders.iter().find(|(named, _)| named == source)?;
        Some(edge)
    }

    /// Whether what `went` tells each router did on a pass is among the routes `taken`; `None`
    /// while a router that has not run yet could settle it either way.
    pub(crate) fn holds(&self, taken: Taken, went: impl Fn(&str) -> Went) -> Option<bool> {
        self.routes
            .holds(taken, |router| went(&self.numbered[router]))
    }

    /// The routes on which the loop at `place` goes round again, none where nothing does.
    pub(crate) fn back(&self, place: usize) -> Option<Taken> {
        self.back.get(place).copied().flatten()
    }

    /// Every instance whose inputs cannot be paired.
    pub(crate) fn unpaired(&self) -> &[Unpaired] {
        &self.unpaired
    }

    /// Every binding whose sources are not alternatives.
    pub(crate) fn unsound(&self) -> &[UnsoundAlternatives] {
        &self.unsound
    }

    /// The rounds the cycle `instance` is on runs in, if it runs in rounds.
    pub(crate) fn rounds_of(&self, instance: &str) -> Option<&Rounds> {
        self.rounds.get(instance)
    }

    /// Every binding taking its list in rounds off a cycle a first context starts through its
    /// source, as its instance and parameter.
    pub(crate) fn unround(&self) -> &[(String, String)] {
        &self.unround
    }

    /// The bindings taking their lists in rounds on each cycle more than one does, as their
    /// instance and parameter.
    pub(crate) fn rounds_twice(&self) -> &[Vec<(String, String)>] {
        &self.twice
    }
}

/// For each of `leads.len()` nodes, `leads` naming those an edge out of it enters, the number of
/// the group it is in: of nodes reaching one another, numbered so that no edge leads to a lower.
fn groups(leads: &[Vec<usize>]) -> Vec<usize> {
    let mut comes = vec![Vec::new(); leads.len()];
    for (at, led) in leads.iter().enumerate() {
        for &to in led {
            comes[to].push(at);
        }
    }
    let mut left = Vec::new();
    let mut seen = vec![false; leads.len()];
    for start in 0..leads.len() {
        if seen[start] {
            continue;
        }
        seen[start] = true;
        let mut path = vec![(start, 0)];
        while let Some((at, next)) = path.last_mut() {
            match leads[*at].get(*next) {
                Some(&to) => {
                    *next += 1;
                    if !seen[to] {
                        seen[to] = true;
                        path.push((to, 0));
                    }
                }
                None => {
                    left.push(*at);
                    path.pop();
                }
            }
        }
    }
    let mut group = vec![usize::MAX; leads.len()];
    let mut count = 0;
    for &start in left.iter().rev() {
        if group[start] != usize::MAX {
            continue;
        }
        let mut pending = vec![start];
        while let Some(at) = pending.pop() {
            if group[at] == usize::MAX {
                group[at] = count;
                pending.extend(&comes[at]);
            }
        }
        count += 1;
    }
    group
}

/// One source an edge names: its instance's place, none where the definition lacks it, and the
/// branches of it the source is made on, none where it does not route.
type Named = (Option<usize>, Option<Vec<usize>>);

/// A binding, by the parameter it fills, or an order, by the instance it comes after.
struct Wire<'d> {
    named: &'d str,
    sources: Vec<Named>,
    /// Whether it declares a first context.
    first: bool,
    /// Whether it takes the output of one instance that does not route, as the edges of a cycle
    /// no router is on do.
    plain: bool,
}

/// An instance's edges: how many branches it routes to, if it does, and its bindings, each
/// parameter's first, before its orders.
struct Node<'d> {
    routes: Option<usize>,
    wires: Vec<Wire<'d>>,
    bindings: usize,
}

/// The clocks of one definition being worked out, an instance told by its place.
struct Work<'d> {
    definition: &'d WorkflowDefinition,
    node_types: HashMap<&'d str, &'d NodeType>,
    /// Every instance, the first of each name, with its edges at the same place in `nodes`.
    instances: Vec<&'d NodeInstance>,
    nodes: Vec<Node<'d>>,
    places: HashMap<&'d str, usize>,
    /// The group of instances reaching one another each instance is in.
    group: Vec<usize>,
    /// For each instance on a cycle no router is on, the cycle's first instance, and the place of
    /// its passes when a first context starts it.
    cycles: Vec<Option<(usize, Option<usize>)>>,
    routes: Routes,
    /// Each instance's number in `routes`, and the instance of each number.
    number: Vec<usize>,
    numbered: Vec<usize>,
    /// For the passes each first context starts, what each after the first follows: for a loop, its
    /// own routes going back round it.
    loops: Vec<Clock>,
    /// The place of the passes each binding declaring its first context starts, those of a cycle
    /// no router is on apart.
    starts: HashMap<(usize, usize), usize>,
    /// The place of the passes started before what each clock tells.
    given: HashMap<(Of, Taken, Taken), usize>,
    /// Each instance's clock, no pass until it is worked out.
    of: Vec<Clock>,
    /// The clock of what each edge carries, after its first context where it declares one.
    carried: Vec<Vec<Clock>>,
    /// Whether each instance's inputs share no pass.
    unpaired: Vec<bool>,
    /// Bindings whose sources are not alternatives, and what is wrong.
    unsound: HashMap<(usize, usize), AlternativesFault>,
    /// The rounds of each instance on a cycle run in rounds.
    rounds: HashMap<usize, Rounds>,
    /// Bindings taking their list in rounds off a cycle through its source a first starts.
    unround: Vec<(String, String)>,
    /// The bindings taking their lists in rounds on each cycle more than one does.
    twice: Vec<Vec<(String, String)>>,
}

impl<'d> Work<'d> {
    fn new(definition: &'d WorkflowDefinition) -> Self {
        let mut node_types = HashMap::new();
        for declared in &definition.node_types {
            node_types.entry(declared.name.as_str()).or_insert(declared);
        }
        let mut places = HashMap::new();
        let mut instances = Vec::new();
        for instance in &definition.instances {
            places.entry(instance.name.as_str()).or_insert_with(|| {
                instances.push(instance);
                instances.len() - 1
            });
        }
        let count = instances.len();
        let mut work = Self {
            definition,
            node_types,
            instances,
            nodes: Vec::new(),
            places,
            group: Vec::new(),
            cycles: Vec::new(),
            routes: Routes::default(),
            number: vec![0; count],
            numbered: Vec::new(),
            loops: Vec::new(),
            starts: HashMap::new(),
            given: HashMap::new(),
            of: vec![NEVER; count],
            carried: Vec::new(),
            unpaired: vec![false; count],
            unsound: HashMap::new(),
            rounds: HashMap::new(),
            unround: Vec::new(),
            twice: Vec::new(),
        };
        work.nodes = work
            .instances
            .iter()
            .map(|instance| work.node(instance))
            .collect();
        work.carried = work
            .nodes
            .iter()
            .map(|node| vec![NEVER; node.wires.len()])
            .collect();
        let mut leads = vec![Vec::new(); count];
        for (at, node) in work.nodes.iter().enumerate() {
            for (source, _) in node.wires.iter().flat_map(|wire| &wire.sources) {
                if let Some(source) = source {
                    leads[*source].push(at);
                }
            }
        }
        work.group = groups(&leads);
        work.cycles = work.find_cycles();
        work.find_rounds();
        work
    }

    /// `instance` with its edges.
    fn node(&self, instance: &'d NodeInstance) -> Node<'d> {
        let mut wires: Vec<Wire<'d>> = Vec::new();
        for binding in &instance.bindings {
            if wires.iter().any(|wire| wire.named == binding.parameter) {
                continue;
            }
            let sources: Vec<Named> = binding
                .sources()
                .into_iter()
                .map(|(source, _, failure, ending)| self.source(instance, source, failure, ending))
                .collect();
            let plain = binding.input.is_none() && matches!(sources.as_slice(), [(_, None)]);
            wires.push(Wire {
                named: &binding.parameter,
                sources,
                first: binding.first.is_some(),
                plain,
            });
        }
        let bindings = wires.len();
        // Each order is kept on the passes a binding of its instance's output would carry.
        // @An instance's orders among the edges its passes are chosen from,IMPL_CLOCK_ORDERS_PAIRED,impl,[CREQ_SCHEDULER_WAITS_FOR_ORDERS, CREQ_VALIDATOR_ORDERS_PAIRED],[DEC_ORDER_WAITS_AS_A_BINDING, DEC_PASS_CLOCKS]
        for after in &instance.after {
            if wires[bindings..]
                .iter()
                .any(|wire| wire.named == after.instance)
            {
                continue;
            }
            let source = self.source(instance, &after.instance, false, None);
            let plain = source.1.is_none();
            wires.push(Wire {
                named: &after.instance,
                sources: vec![source],
                first: false,
                plain,
            });
        }
        let routes = match (self.endings_of(instance), &instance.failed) {
            ([], Some(_)) => Some(2),
            ([], None) => self.routes(instance).then_some(instance.branches.len()),
            (endings, _) => Some(endings.len()),
        };
        Node {
            routes,
            wires,
            bindings,
        }
    }

    /// Whether the node type of `instance` is a router's.
    fn routes(&self, instance: &NodeInstance) -> bool {
        self.node_types
            .get(instance.node_type.as_str())
            .is_some_and(|declared| declared.routes())
    }

    /// The endings the node type of `instance` declares, none for one the definition does not
    /// carry.
    fn endings_of(&self, instance: &NodeInstance) -> &'d [String] {
        self.node_types
            .get(instance.node_type.as_str())
            .map_or(&[], |declared| declared.endings.as_slice())
    }

    /// The instance `source` and the branches of it on which it makes what an edge of `reader`
    /// carries: a router's naming `reader`; of one declaring its failure, its output or its
    /// failure where `failure`; of one with endings, the one named or all of them.
    // @An instance declaring its failure a router of two branches,IMPL_CLOCK_FAILURE_BRANCHES,impl,[CREQ_SCHEDULER_GIVES_PASS_FAILURE],[DEC_PASS_FAILURE_A_BRANCH]
    fn source(
        &self,
        reader: &NodeInstance,
        source: &str,
        failure: bool,
        ending: Option<&str>,
    ) -> Named {
        let Some(&place) = self.places.get(source) else {
            return (None, None);
        };
        let named = self.instances[place];
        // @An instance with endings a router of its endings,IMPL_CLOCK_ENDING_BRANCHES,impl,[CREQ_SCHEDULER_GIVES_THE_ENDING_TAKEN],[DEC_ENDING_A_BRANCH_OF_ITS_INSTANCE]
        let endings = self.endings_of(named);
        let branches = if !endings.is_empty() {
            let taken = |declared: &String| ending.is_none_or(|ending| declared == ending);
            Some(positions(endings, taken))
        } else if named.failed.is_some() {
            Some(vec![usize::from(failure)])
        } else {
            self.routes(named).then(|| {
                positions(&named.branches, |branch| {
                    branch.instances.contains(&reader.name)
                })
            })
        };
        (Some(place), branches)
    }

    /// The cycles no router is on: each set of instances reaching one another through edges from
    /// instances that do not route, one reading its own output among them, with passes of its own
    /// where a binding within it declares its first context.
    // @Cycles no router is on found,IMPL_CLOCK_CYCLES,impl,[CREQ_SCHEDULER_REPORTS_UNPAIRED, CREQ_SCHEDULER_WAITS_FOR_ORDERS],[DEC_PASS_CLOCKS, DEC_ORDER_WAITS_AS_A_BINDING]
    fn find_cycles(&mut self) -> Vec<Option<(usize, Option<usize>)>> {
        let mut leads = vec![Vec::new(); self.nodes.len()];
        for (at, node) in self.nodes.iter().enumerate() {
            for wire in node.wires.iter().filter(|wire| wire.plain) {
                if let [(Some(source), _)] = wire.sources.as_slice() {
                    leads[*source].push(at);
                }
            }
        }
        let group = groups(&leads);
        let mut firsts: HashMap<usize, usize> = HashMap::new();
        let mut started: HashMap<usize, bool> = HashMap::new();
        for (at, node) in self.nodes.iter().enumerate() {
            firsts.entry(group[at]).or_insert(at);
            for wire in node.wires.iter().filter(|wire| wire.plain) {
                if let [(Some(source), _)] = wire.sources.as_slice() {
                    if group[*source] == group[at] {
                        *started.entry(group[at]).or_default() |= wire.first;
                    }
                }
            }
        }
        let mut places: HashMap<usize, usize> = HashMap::new();
        (0..self.nodes.len())
            .map(|at| {
                let started = *started.get(&group[at])?;
                let place = started.then(|| {
                    *places.entry(group[at]).or_insert_with(|| {
                        let place = self.loops.len();
                        self.loops.push(Clock {
                            of: Of::Loop(place),
                            ..RUN
                        });
                        place
                    })
                });
                Some((firsts[&group[at]], place))
            })
            .collect()
    }

    /// The cycles run in rounds: for each binding taking its list part by part in rounds, every
    /// instance of the cycle a first context starts through it and its source, or the binding
    /// kept as off such a cycle; and the bindings of each cycle more than one goes round.
    // @The cycle through a list taken in rounds found,IMPL_CLOCK_ROUNDS,impl,[CREQ_VALIDATOR_ROUNDS_ON_A_CYCLE, CREQ_VALIDATOR_ROUNDS_ONCE_ON_A_CYCLE, CREQ_SCHEDULER_ENDS_THE_ROUNDS],[DEC_ROUNDS_DECLARED_ON_THE_EACH_BINDING]
    fn find_rounds(&mut self) {
        let mut on: Vec<(usize, Vec<(String, String)>)> = Vec::new();
        for (at, instance) in self.instances.iter().enumerate() {
            for binding in &instance.bindings {
                let (true, Some(cap)) = (binding.each, binding.rounds) else {
                    continue;
                };
                let named = (instance.name.clone(), binding.parameter.clone());
                let Some(cycle) = self.started_cycle(at, binding) else {
                    self.unround.push(named);
                    continue;
                };
                match on.iter_mut().find(|(known, _)| *known == cycle) {
                    Some((_, bindings)) => bindings.push(named),
                    None => on.push((cycle, vec![named])),
                }
                let members = (0..self.nodes.len())
                    .filter(|&member| self.cycles[member].is_some_and(|(first, _)| first == cycle));
                for member in members {
                    self.rounds.insert(
                        member,
                        Rounds {
                            instance: instance.name.clone(),
                            parameter: binding.parameter.clone(),
                            cap,
                        },
                    );
                }
            }
        }
        self.twice = on
            .into_iter()
            .filter(|(_, bindings)| bindings.len() > 1)
            .map(|(_, bindings)| bindings)
            .collect();
    }

    /// The first instance of the cycle no router is on that a first context starts and both `at`
    /// and the source of its `binding` are on, if there is one.
    fn started_cycle(&self, at: usize, binding: &Binding) -> Option<usize> {
        let started = |place: usize| match self.cycles[place] {
            Some((first, Some(_))) => Some(first),
            _ => None,
        };
        let source = *self.places.get(binding.source.as_str())?;
        started(at).filter(|&first| started(source) == Some(first))
    }

    /// Whether the edge `wire` of `at` is within a cycle no router is on.
    fn within_a_cycle(&self, at: usize, wire: usize) -> bool {
        let wire = &self.nodes[at].wires[wire];
        match (self.cycles[at], wire.sources.as_slice()) {
            (Some((first, _)), [(Some(source), _)]) => {
                wire.plain && self.cycles[*source].is_some_and(|(theirs, _)| theirs == first)
            }
            _ => false,
        }
    }

    /// The instances of each group, each after every one of it that it reads from but through a
    /// binding declaring its first context; those of a cycle no such binding is on, and what
    /// reads from them there, left out.
    fn ordered(&self) -> Vec<Vec<usize>> {
        let mut waits = vec![0; self.nodes.len()];
        let mut readers = vec![Vec::new(); self.nodes.len()];
        for (at, node) in self.nodes.iter().enumerate() {
            for wire in node.wires.iter().filter(|wire| !wire.first) {
                for &(source, _) in &wire.sources {
                    if let Some(source) = source.filter(|&s| self.group[s] == self.group[at]) {
                        waits[at] += 1;
                        readers[source].push(at);
                    }
                }
            }
        }
        let count = self.group.iter().max().map_or(0, |last| last + 1);
        let mut ordered = vec![Vec::new(); count];
        let mut ready: VecDeque<usize> =
            (0..self.nodes.len()).filter(|&at| waits[at] == 0).collect();
        while let Some(at) = ready.pop_front() {
            ordered[self.group[at]].push(at);
            for &reader in &readers[at] {
                waits[reader] -= 1;
                if waits[reader] == 0 {
                    ready.push_back(reader);
                }
            }
        }
        ordered
    }

    /// Every instance's clock, group by group. The bindings going back round a group are first
    /// taken to start the same passes, and told apart until those that do carry contexts on the
    /// same routes.
    // @Loops told apart by the routes that go back round them,IMPL_CLOCK_LOOPS_TOLD_APART,impl,[CREQ_SCHEDULER_REPORTS_UNPAIRED],[DEC_PASSES_ARE_A_LOOPS_ROUTES]
    fn settle(&mut self) {
        let ordered = self.ordered();
        for &at in ordered.iter().flatten() {
            self.number[at] = self.numbered.len();
            self.numbered.push(at);
        }
        for members in ordered {
            let mut back = Vec::new();
            let mut cycling = Vec::new();
            for &at in &members {
                for wire in 0..self.nodes[at].wires.len() {
                    if self.within_a_cycle(at, wire) {
                        cycling.push((at, wire));
                    } else if self.goes_back(at, wire) {
                        back.push((at, wire));
                    }
                }
            }
            let mut told: Vec<usize> = vec![0; back.len()];
            loop {
                let base = self.loops.len();
                let count = told.iter().max().map_or(0, |last| last + 1);
                self.loops.extend((0..count).map(|_| NEVER));
                for (&edge, class) in back.iter().zip(&told) {
                    self.starts.insert(edge, base + class);
                }
                for &member in &members {
                    self.run(member);
                }
                let carried: Vec<Clock> = back
                    .iter()
                    .map(|&(at, wire)| self.carry(at, wire))
                    .collect();
                let mut kinds: Vec<(usize, (Of, Taken, Taken))> = Vec::new();
                let next: Vec<usize> = told
                    .iter()
                    .zip(&carried)
                    .map(|(&class, &clock)| {
                        let kind = (class, passes(clock));
                        kinds
                            .iter()
                            .position(|known| *known == kind)
                            .unwrap_or_else(|| {
                                kinds.push(kind);
                                kinds.len() - 1
                            })
                    })
                    .collect();
                if kinds.len() == count {
                    for (class, clock) in told.iter().zip(&carried) {
                        self.loops[base + class] = *clock;
                        self.given.insert(passes(*clock), base + class);
                    }
                    break;
                }
                told = next;
            }
            for (at, wire) in cycling {
                self.carry(at, wire);
            }
        }
    }

    /// Whether the edge `wire` of `at` declares its first context and is read back from an
    /// instance `at` reaches.
    fn goes_back(&self, at: usize, wire: usize) -> bool {
        let wire = &self.nodes[at].wires[wire];
        let within = |&(source, _): &Named| source.is_some_and(|s| self.group[s] == self.group[at]);
        wire.first && wire.sources.iter().any(within)
    }

    /// Work out the clock of `at` from those of what it reads.
    fn run(&mut self, at: usize) {
        let edges: Vec<Clock> = (0..self.nodes[at].wires.len())
            .map(|wire| self.edge(at, wire))
            .collect();
        self.unpaired[at] = false;
        self.of[at] = if edges.iter().any(|edge| edge.of == Of::Never) {
            NEVER
        } else if let Some(clock) = self.shared(&edges) {
            clock
        } else {
            // Refused when the run starts: the first input's passes
            // keep what reads it from stalling and hiding the refusal.
            self.unpaired[at] = true;
            edges
                .iter()
                .filter(|&&edge| edge != RUN)
                .find_map(|&edge| self.shared(&[edge]))
                .unwrap_or(RUN)
        };
    }

    /// The place of the passes the edge `wire` of `at` starts with its first context, once known.
    fn started(&self, at: usize, wire: usize) -> Option<usize> {
        if !self.nodes[at].wires[wire].first {
            return None;
        }
        if self.within_a_cycle(at, wire) {
            return self.cycles[at].and_then(|(_, place)| place);
        }
        self.starts.get(&(at, wire)).copied()
    }

    /// The passes the edge `wire` of `at` gives something on: its first context on the first,
    /// where it declares one.
    fn edge(&mut self, at: usize, wire: usize) -> Clock {
        let place = match self.started(at, wire) {
            Some(place) => place,
            None => {
                let carried = self.carry(at, wire);
                let unresolved = |(source, _): &Named| source.is_none();
                let wired = &self.nodes[at].wires[wire];
                if !wired.first || wired.sources.iter().any(unresolved) {
                    return carried;
                }
                let next = self.loops.len();
                let place = *self.given.entry(passes(carried)).or_insert(next);
                if place == next {
                    self.loops.push(carried);
                }
                self.starts.insert((at, wire), place);
                place
            }
        };
        Clock {
            of: Of::Loop(place),
            ..RUN
        }
    }

    /// The passes on which one of the sources of the edge `wire` of `at` is made, kept with it;
    /// for sources that are not alternatives, the first one's, the edge kept with what is wrong.
    // @Sources of one binding taken as alternatives or refused,IMPL_CLOCK_ALTERNATIVES,impl,[CREQ_VALIDATOR_REPORTS_SHARED_SOURCES, CREQ_SCHEDULER_GIVES_WHICHEVER],[DEC_ALTERNATIVES_WHERE_THE_RUN_GOES_ON, DEC_PASSES_ARE_A_LOOPS_ROUTES]
    fn carry(&mut self, at: usize, wire: usize) -> Clock {
        self.unsound.remove(&(at, wire));
        let clock = match self.alternatives(at, wire) {
            Ok(sources) => sources.into_iter().reduce(|one, other| Clock {
                of: one.of,
                taken: self.routes.either(one.taken, other.taken),
                once: self.routes.either(one.once, other.once),
            }),
            Err((first, fault)) => {
                self.unsound.insert((at, wire), fault);
                Some(first)
            }
        };
        let clock = clock.unwrap_or(NEVER);
        self.carried[at][wire] = clock;
        clock
    }

    /// The passes each source of the edge `wire` of `at` is made on, told as those of one loop or
    /// of the run; or the first one's and what is wrong with them as alternatives. No pass for
    /// all where one has none.
    fn alternatives(
        &mut self,
        at: usize,
        wire: usize,
    ) -> Result<Vec<Clock>, (Clock, AlternativesFault)> {
        let named = self.nodes[at].wires[wire].sources.clone();
        let mut made: Vec<Clock> = named
            .iter()
            .map(|source| self.made(Some(at), source))
            .collect();
        if made.iter().any(|clock| clock.of == Of::Never) {
            return Ok(vec![NEVER]);
        }
        let first = made[0];
        if made.iter().any(|clock| clock.of != first.of) {
            for clock in &mut made {
                match self.at_most_once(*clock) {
                    Some(once) => *clock = once,
                    None => return Err((first, AlternativesFault::NoCommonRouter)),
                }
            }
        }
        let mut fault = None;
        for (place, one) in made.iter().enumerate() {
            for other in &made[place + 1..] {
                if self.exclusive(*one, *other) {
                    continue;
                }
                if !self.under_one_router(*one, *other) {
                    return Err((first, AlternativesFault::NoCommonRouter));
                }
                fault = Some(AlternativesFault::SharedPass);
            }
        }
        match fault {
            Some(fault) => Err((first, fault)),
            None => Ok(made),
        }
    }

    /// Whether what is made on `one` and what is made on `other`, passes of one loop or of the
    /// run, could never both be made on one pass: no routes lead to both.
    // @Two sources apart where no routes make both,IMPL_CLOCK_EXCLUSIVE,impl,[CREQ_VALIDATOR_REPORTS_SHARED_SOURCES],[DEC_ALTERNATIVES_WHERE_THE_RUN_GOES_ON, DEC_ROUTES_AS_DECISION_DIAGRAMS]
    fn exclusive(&mut self, one: Clock, other: Clock) -> bool {
        self.routes.both(one.taken, other.taken) == NONE
            || self.routes.both(one.once, other.once) == NONE
    }

    /// Whether one router's routes tell when each of `one` and `other` is made.
    fn under_one_router(&self, one: Clock, other: Clock) -> bool {
        let routers = |clock: Clock| {
            let mut routers = self.routes.routers(clock.taken);
            routers.extend(self.routes.routers(clock.once));
            routers
        };
        !routers(one).is_disjoint(&routers(other))
    }

    /// The passes `source` is made on, read by `reader` or by what ends the run.
    fn made(&mut self, reader: Option<usize>, source: &Named) -> Clock {
        let (Some(place), branches) = source else {
            return NEVER;
        };
        let own = self.of[*place];
        if own.of == Of::Never {
            return NEVER;
        }
        // From off a cycle run in rounds, its source is read once they have ended: once, where
        // what the cycle waits for has come.
        // @What reads rounds from off their cycle given them once,IMPL_CLOCK_ROUNDS_READ_ONCE,impl,[CREQ_SCHEDULER_READS_ROUNDS_ONCE_ENDED],[DEC_ROUNDS_READ_ONCE_ENDED, DEC_PASS_CLOCKS]
        if self.off_rounds(reader, *place) {
            return Clock {
                once: own.once,
                ..RUN
            };
        }
        match branches {
            Some(branches) => self.taking(*place, branches),
            None => own,
        }
    }

    /// The passes on which `router` takes one of `branches`.
    fn taking(&mut self, router: usize, branches: &[usize]) -> Clock {
        let own = self.of[router];
        let count = self.nodes[router].routes.unwrap_or(0);
        let on = self.routes.on(self.number[router], count, branches);
        if own.of == Of::Run {
            Clock {
                once: self.routes.both(own.once, on),
                ..own
            }
        } else {
            Clock {
                taken: self.routes.both(own.taken, on),
                ..own
            }
        }
    }

    /// Whether `source` is on a cycle run in rounds and `reader` off it.
    fn off_rounds(&self, reader: Option<usize>, source: usize) -> bool {
        self.rounds.get(&source).is_some_and(|rounds| {
            reader
                .and_then(|reader| self.rounds.get(&reader))
                .is_none_or(|own| own.instance != rounds.instance)
        })
    }

    /// The passes every one of `edges` comes on: those of the one loop still going round, of the
    /// one loop they leave where none is, and the run's otherwise; `None` where two loops go round,
    /// or no routes make them all.
    // @The passes the inputs of an instance share,IMPL_CLOCK_SHARED,impl,[CREQ_SCHEDULER_REPORTS_UNPAIRED],[DEC_PASS_CLOCKS, DEC_LOOP_EXIT_COMES_ONCE, DEC_PASSES_ARE_A_LOOPS_ROUTES]
    fn shared(&mut self, edges: &[Clock]) -> Option<Clock> {
        let mut once = EVERY;
        let mut going: Vec<(usize, Taken)> = Vec::new();
        for edge in edges {
            once = self.routes.both(once, edge.once);
            if let Of::Loop(place) = edge.of {
                match going.iter_mut().find(|(known, _)| *known == place) {
                    Some((_, taken)) => *taken = self.routes.both(*taken, edge.taken),
                    None => going.push((place, edge.taken)),
                }
            }
        }
        // Loops that ended before what is waited for came, then those the edges themselves leave.
        while let Some(ended) = (0..going.len()).find(|&at| self.ended(going[at].0, once)) {
            let (_, taken) = going.remove(ended);
            once = self.routes.both(once, taken);
        }
        let left: Vec<bool> = going
            .iter()
            .map(|&(place, taken)| self.ended(place, taken))
            .collect();
        if going.len() > 1 {
            for (&(_, taken), _) in going.iter().zip(&left).filter(|(_, left)| **left) {
                once = self.routes.both(once, taken);
            }
            let mut left = left.into_iter();
            going.retain(|_| left.next() == Some(false));
        }
        let clock = match going.as_slice() {
            [] => Clock { once, ..RUN },
            &[(place, _)] if self.outlasts(place, once) => return None,
            &[(place, taken)] => Clock {
                of: Of::Loop(place),
                taken,
                once,
            },
            _ => return None,
        };
        (clock.taken != NONE && clock.once != NONE).then_some(clock)
    }

    /// `clock` as the run's one pass, waiting for what it tells, or `None` where that may come more
    /// than once.
    fn at_most_once(&mut self, clock: Clock) -> Option<Clock> {
        match clock.of {
            Of::Never => None,
            Of::Run => Some(clock),
            Of::Loop(place) => self.ended(place, clock.taken).then(|| Clock {
                once: self.routes.both(clock.once, clock.taken),
                ..RUN
            }),
        }
    }

    /// Whether the loop at `place` has ended once the routes `taken` are: they are none of those
    /// going back round it, which are not known while its own instances are worked out.
    // @A loop ended by the routes that do not go back round it,IMPL_CLOCK_LOOP_ENDED,impl,[CREQ_SCHEDULER_READS_ENDED_LOOP],[DEC_LOOP_EXIT_COMES_ONCE]
    fn ended(&mut self, place: usize, taken: Taken) -> bool {
        self.back(place)
            .is_some_and(|back| self.routes.both(taken, back) == NONE)
    }

    /// The routes on which the loop at `place` goes round again, none for passes that follow
    /// something else.
    fn back(&self, place: usize) -> Option<Taken> {
        let after = self.loops[place];
        (after.of == Of::Loop(place)).then_some(after.taken)
    }

    /// Whether the passes at `place` each follow one of a loop that has ended once `once` has
    /// come, so that no one of them is that loop's last.
    // @An ended loop's exit read on passes that loop drives refused,IMPL_CLOCK_DRIVEN_PASSES,impl,[CREQ_SCHEDULER_REPORTS_UNPAIRED],[DEC_LOOP_EXIT_COMES_ONCE]
    fn outlasts(&mut self, place: usize, once: Taken) -> bool {
        let mut seen = vec![place];
        while let Of::Loop(driving) = self.loops[seen[seen.len() - 1]].of {
            if seen.contains(&driving) {
                return false;
            }
            let back = self.back(driving);
            if back.is_some_and(|back| self.routes.both(once, back) == NONE) {
                return true;
            }
            seen.push(driving);
        }
        false
    }

    /// The passes on which each end of the workflow is made: its designated outputs and endings.
    fn ends(&mut self) -> Vec<Clock> {
        let definition = self.definition;
        let designated = definition
            .designated_outputs
            .iter()
            .map(|name| (name, None));
        let endings = definition
            .endings
            .iter()
            .map(|ending| (&ending.instance, ending.ending.as_deref()));
        let ends: Vec<Named> = designated
            .chain(endings)
            .map(|(name, ending)| match self.places.get(name.as_str()) {
                Some(&place) => self.source(self.instances[place], name, false, ending),
                None => (None, None),
            })
            .collect();
        ends.iter().map(|end| self.made(None, end)).collect()
    }

    /// The first router and branch, beneath where the sources of the edge `wire` of `at` part,
    /// that makes none of them and is followed neither by another pass nor by any of `ends`.
    // @Every branch beneath the sources' router making one of them or leading to an end,IMPL_CLOCK_ALTERNATIVES_COVER,impl,[CREQ_VALIDATOR_REPORTS_SHARED_SOURCES],[DEC_ALTERNATIVES_WHERE_THE_RUN_GOES_ON]
    fn uncovered(&mut self, at: usize, wire: usize, ends: &[Clock]) -> Option<(String, String)> {
        let sources = self.alternatives(at, wire).ok()?;
        let merged = self.carried[at][wire];
        let told = |clock: Clock| match clock.of {
            Of::Run => clock.once,
            _ => clock.taken,
        };
        let routers: Vec<usize> = self.routes.routers(told(merged)).into_iter().collect();
        let sources: Vec<Taken> = sources.into_iter().map(told).collect();
        let parted = routers
            .iter()
            .position(|&router| self.part(router, &sources))?;
        for &number in &routers[parted.max(1)..] {
            let router = self.numbered[number];
            for branch in 0..self.nodes[router].routes.unwrap_or(0) {
                if self.names_nothing(router, branch) {
                    continue;
                }
                let taken = self.taking(router, &[branch]);
                if self.at_most_once(taken).is_none() {
                    continue;
                }
                let mut goes_on = ends.iter().chain([&merged]);
                if goes_on.any(|&on| self.shared(&[taken, on]).is_some()) {
                    continue;
                }
                let name = self.branch_name(router, branch);
                return Some((self.instances[router].name.clone(), name));
            }
        }
        None
    }

    /// The router two of the edges of `at` need different branches of, if there is one: the first
    /// of those above both.
    fn parted(&mut self, at: usize) -> Option<String> {
        let told: Vec<Taken> = (0..self.nodes[at].wires.len())
            .map(|wire| {
                let edge = self.edge(at, wire);
                self.routes.both(edge.taken, edge.once)
            })
            .collect();
        for (place, &one) in told.iter().enumerate() {
            for &other in &told[place + 1..] {
                if self.routes.both(one, other) != NONE {
                    continue;
                }
                let above = self.routes.routers(other);
                let mut both = self.routes.routers(one);
                both.retain(|router| above.contains(router));
                if let Some(router) = both.into_iter().find(|&r| self.part(r, &[one, other])) {
                    let router = self.numbered[router];
                    return Some(self.instances[router].name.clone());
                }
            }
        }
        None
    }

    /// Whether two of `sources` need different branches of the router numbered `number`.
    fn part(&mut self, number: usize, sources: &[Taken]) -> bool {
        let count = self.nodes[self.numbered[number]].routes.unwrap_or(0);
        let open: Vec<Vec<bool>> = sources
            .iter()
            .map(|&source| {
                (0..count)
                    .map(|branch| {
                        let on = self.routes.on(number, count, &[branch]);
                        self.routes.both(source, on) != NONE
                    })
                    .collect()
            })
            .collect();
        open.iter().enumerate().any(|(at, one)| {
            open[at + 1..]
                .iter()
                .any(|other| !one.iter().zip(other).any(|(&one, &other)| one && other))
        })
    }

    /// Whether the branch at `branch` of `router` is a router's naming no instance.
    fn names_nothing(&self, router: usize, branch: usize) -> bool {
        let instance = self.instances[router];
        self.endings_of(instance).is_empty()
            && instance.failed.is_none()
            && instance
                .branches
                .get(branch)
                .is_none_or(|declared| declared.instances.is_empty())
    }

    /// The branch at `branch` of `router` as its declaration names it.
    fn branch_name(&self, router: usize, branch: usize) -> String {
        let instance = self.instances[router];
        match self.endings_of(instance) {
            [] if instance.failed.is_some() => ["output", "failure"][branch.min(1)].to_owned(),
            [] => instance
                .branches
                .get(branch)
                .map_or_else(String::new, |declared| declared.name.clone()),
            endings => endings.get(branch).cloned().unwrap_or_default(),
        }
    }

    /// The clocks worked out, each instance whose inputs cannot be paired and
    /// each binding whose sources are not alternatives, in the definition's order.
    fn finish(mut self) -> Clocks {
        let ends = self.ends();
        let mut unpaired = Vec::new();
        let mut unsound = Vec::new();
        for at in 0..self.nodes.len() {
            let name = self.instances[at].name.clone();
            if self.unpaired[at] {
                let mut named: Vec<(String, String)> = (0..self.nodes[at].wires.len())
                    .map(|wire| {
                        let said = self.describe_edge(at, wire, &mut Vec::new());
                        (self.nodes[at].wires[wire].named.to_owned(), said)
                    })
                    .collect();
                let orders = named.split_off(self.nodes[at].bindings);
                unpaired.push(Unpaired {
                    instance: name.clone(),
                    inputs: named,
                    orders,
                    parted: self.parted(at),
                });
            }
            for wire in 0..self.nodes[at].bindings {
                if self.nodes[at].wires[wire].sources.len() < 2 || self.of[at].of == Of::Never {
                    continue;
                }
                let fault = self.unsound.get(&(at, wire)).cloned().or_else(|| {
                    let (router, branch) = self.uncovered(at, wire, &ends)?;
                    Some(AlternativesFault::BranchWithoutSource { router, branch })
                });
                if let Some(fault) = fault {
                    unsound.push(UnsoundAlternatives {
                        instance: name.clone(),
                        parameter: self.nodes[at].wires[wire].named.to_owned(),
                        sources: self.described_sources(at, wire),
                        fault,
                    });
                }
            }
        }
        let paired = (0..self.nodes.len())
            .map(|at| (self.instances[at].name.clone(), self.paired(at)))
            .collect();
        let name = |place: &usize| self.instances[*place].name.clone();
        Clocks {
            paired,
            numbered: self.numbered.iter().map(name).collect(),
            back: (0..self.loops.len())
                .map(|place| self.back(place))
                .collect(),
            unpaired,
            unsound,
            rounds: self
                .rounds
                .iter()
                .map(|(member, rounds)| (name(member), rounds.clone()))
                .collect(),
            routes: self.routes,
            unround: self.unround,
            twice: self.twice,
        }
    }

    /// The clock and the edges of `at`.
    fn paired(&self, at: usize) -> Paired {
        let node = &self.nodes[at];
        let mut edges: Vec<(String, Edge)> = node
            .wires
            .iter()
            .zip(&self.carried[at])
            .enumerate()
            .map(|(place, (wire, &clock))| {
                let starts = self.started(at, place).map(Of::Loop);
                let sources = wire
                    .sources
                    .iter()
                    .filter_map(|(place, branches)| {
                        let place = (*place)?;
                        Some(Source {
                            instance: self.instances[place].name.clone(),
                            branches: branches.clone(),
                            of: self.of[place].of,
                        })
                    })
                    .collect();
                let edge = Edge {
                    sources,
                    clock,
                    starts,
                };
                (wire.named.to_owned(), edge)
            })
            .collect();
        let orders = edges.split_off(node.bindings);
        Paired {
            clock: self.of[at],
            inputs: edges,
            orders,
        }
    }

    /// Each source of the binding `wire` of `at` as the definition names it, with its passes.
    fn described_sources(&mut self, at: usize, wire: usize) -> Vec<(String, String)> {
        let named = self.nodes[at].wires[wire].named;
        let sources = self.nodes[at].wires[wire].sources.clone();
        let binding = self.instances[at]
            .bindings
            .iter()
            .find(|binding| binding.parameter == named);
        let names: Vec<String> = binding
            .map_or_else(Vec::new, Binding::sources)
            .into_iter()
            .map(|(source, input, failure, ending)| match (input, ending) {
                (Some(input), _) => format!("the input '{input}' of '{source}'"),
                (None, Some(ending)) => format!("the ending '{ending}' of '{source}'"),
                (None, None) if failure => format!("the failure of '{source}'"),
                (None, None) => format!("'{source}'"),
            })
            .collect();
        names
            .into_iter()
            .zip(sources)
            .map(|(name, source)| (name, self.describe_source(at, &source, &mut Vec::new())))
            .collect()
    }

    /// The passes of `at` in words, naming instances and branches as the definition does: those
    /// of its inputs no other of them already tells; `seen` holds the instances being described.
    fn describe(&mut self, at: usize, seen: &mut Vec<usize>) -> String {
        if self.of[at].of == Of::Never {
            return "no pass".to_owned();
        }
        if let (Some(cycle), EVERY) = (self.describe_cycle(at), self.of[at].taken) {
            return cycle;
        }
        if seen.contains(&at) {
            return format!("the passes of '{}'", self.instances[at].name);
        }
        seen.push(at);
        let mut telling: Vec<(usize, Clock)> = Vec::new();
        for wire in 0..self.nodes[at].wires.len() {
            let edge = self.edge(at, wire);
            let Some(alone) = self.shared(&[edge]) else {
                continue;
            };
            if alone == RUN || telling.iter().any(|&(_, told)| self.tells(told, alone)) {
                continue;
            }
            telling.retain(|&(_, told)| !self.tells(alone, told));
            telling.push((wire, alone));
            if self.unpaired[at] {
                break;
            }
        }
        let said: Vec<String> = telling
            .into_iter()
            .map(|(wire, _)| self.describe_edge(at, wire, seen))
            .collect();
        seen.pop();
        if said.is_empty() {
            return "the run's one pass".to_owned();
        }
        said.join(" and ")
    }

    /// The passes of the cycle no router is on that `at` is on, in words, if it is on one.
    fn describe_cycle(&self, at: usize) -> Option<String> {
        let (first, _) = self.cycles[at]?;
        let first = &self.instances[first].name;
        Some(format!("the passes of the cycle through '{first}'"))
    }

    /// Whether every pass of `one` is one of `other`, or lies within one.
    fn tells(&mut self, one: Clock, other: Clock) -> bool {
        self.shared(&[one, other]) == Some(one)
    }

    /// The passes the edge `wire` of `at` gives something on, in words.
    fn describe_edge(&mut self, at: usize, wire: usize, seen: &mut Vec<usize>) -> String {
        let first = self.nodes[at].wires[wire].first;
        if let (true, Some(cycle)) = (
            first && self.within_a_cycle(at, wire),
            self.describe_cycle(at),
        ) {
            return cycle;
        }
        let sources = self.nodes[at].wires[wire].sources.clone();
        let mut said: Vec<String> = Vec::new();
        for source in &sources {
            let source = self.describe_source(at, source, seen);
            if !said.contains(&source) {
                said.push(source);
            }
        }
        let said = said.join(" or ");
        if first {
            format!("a first context declared, then {said}")
        } else {
            said
        }
    }

    /// The passes `source` is made on for `reader`, in words.
    fn describe_source(&mut self, reader: usize, source: &Named, seen: &mut Vec<usize>) -> String {
        let (Some(place), branches) = source else {
            return "no pass".to_owned();
        };
        if self.off_rounds(Some(reader), *place) {
            return "the run's one pass".to_owned();
        }
        let Some(branches) = branches else {
            return self.describe(*place, seen);
        };
        let router = self.instances[*place];
        let named: Vec<String> = branches
            .iter()
            .map(|&branch| format!("'{}'", self.branch_name(*place, branch)))
            .collect();
        let (name, named) = (&router.name, named.join(" or "));
        if !self.endings_of(router).is_empty() {
            return format!("the passes on which '{name}' ended at {named}");
        }
        if router.failed.is_none() {
            return format!("the passes on which '{name}' takes {named}");
        }
        match branches.as_slice() {
            [0] => format!("the passes on which '{name}' made its output"),
            [1] => format!("the passes on which '{name}' failed"),
            _ => format!("every pass of '{name}'"),
        }
    }
}

/// What tells whether two clocks name the same passes: a loop's by the routes taken on them, the
/// run's by what it waits for.
fn passes(clock: Clock) -> (Of, Taken, Taken) {
    let once = match clock.of {
        Of::Run => clock.once,
        _ => EVERY,
    };
    (clock.of, clock.taken, once)
}

/// The positions of the `items` that `wanted` holds of.
fn positions<T>(items: &[T], wanted: impl Fn(&T) -> bool) -> Vec<usize> {
    items
        .iter()
        .enumerate()
        .filter(|(_, item)| wanted(item))
        .map(|(position, _)| position)
        .collect()
}

/// The passes `instance` of `workflow` runs on, in words.
#[cfg(test)]
pub(crate) fn said(workflow: &WorkflowDefinition, instance: &str) -> String {
    let mut work = Work::new(workflow);
    work.settle();
    let at = work.places[instance];
    work.describe(at, &mut Vec::new())
}

#[cfg(test)]
#[test]
fn failing_step_in_a_plain_cycle_is_a_branch() {
    use crate::workflow::{definition, instance, node_type};
    // A cycle no router is on: `x` declares its failure, `y` reads its output and `x` reads
    // `y` back, its first context starting the cycle; `m` takes `x`'s failure.
    let workflow = definition(
        vec![
            node_type("work", &[("input", "note")], "note"),
            node_type("mend", &[("input", "lost")], "note"),
        ],
        vec![
            instance("x", "work", &[("input", "y")])
                .first("input", "")
                .failed_as("lost"),
            instance("y", "work", &[("input", "x")]),
            instance("m", "mend", &[]).taking_failures("input", &[("x", true)]),
        ],
        &["y"],
    );
    assert_eq!(
        said(&workflow, "y"),
        "the passes on which 'x' made its output"
    );
    assert_eq!(said(&workflow, "m"), "the passes on which 'x' failed");
    assert!(Clocks::new(&workflow).unpaired().is_empty());
}
