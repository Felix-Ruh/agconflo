//! The passes each instance of a workflow runs on, worked out from its wiring
//! and the first contexts its bindings declare, before anything runs; and
//! every instance whose inputs come on passes no one of which encloses the
//! rest.

use std::collections::{HashMap, HashSet};
use std::fmt;

use crate::workflow::{Binding, NodeInstance, WorkflowDefinition};

/// The passes an instance runs on, or a binding carries contexts on.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Clock {
    /// The run's one pass.
    Once,
    /// No pass: a cycle no declared first context starts, and whatever reads
    /// from it.
    Never,
    /// The passes of `router` on which it takes one of `branches`, by their
    /// position among the branches its instance declares, in ascending order.
    Branch {
        router: String,
        branches: Vec<usize>,
    },
    /// Pass 0 the first context a binding declares, then each pass of the
    /// clock inside.
    Given(Box<Clock>),
    /// The passes of a cycle no router is on, named by its first instance in
    /// the definition's order.
    Cycle(String),
}

/// An instance whose inputs come on passes no one of which encloses the rest,
/// so no activation of it could be given one pass's contexts.
// @An instance whose inputs cannot be paired as values,TRACE_CLOCK_UNPAIRED,trace,[],[DEC_UNPAIRED_IS_WIRING, DEC_FAILURES_NON_EXHAUSTIVE]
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
        )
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
    /// The binding declares a first context, which one naming several does not.
    FirstDeclared,
    /// A branch of a router above them makes none of them.
    BranchWithoutSource {
        /// The router.
        router: String,
        /// The branch, as the router's instance names it.
        branch: String,
    },
}

/// A binding naming several sources that could be made two on one pass, or
/// none on a pass the binding is read on.
// @Sources of one binding that are not alternatives as values,TRACE_CLOCK_UNSOUND_ALTERNATIVES,trace,[],[DEC_ALTERNATIVES_IN_ONE_BINDING, DEC_FAILURES_NON_EXHAUSTIVE]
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
            AlternativesFault::FirstDeclared => {
                "it declares a first context, which a binding naming several does not".to_owned()
            }
            AlternativesFault::BranchWithoutSource { router, branch } => {
                format!("the branch '{branch}' of the router '{router}' makes none of them")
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

/// The routers a source's passes lie under, the outermost first, each with the
/// set of its branches they lie on.
type Path = Vec<(String, Vec<usize>)>;

/// Each source of a binding as named, with its passes.
type Named = Vec<(String, Clock)>;

/// Each binding of an instance by the parameter it fills, or each order by the instance it comes
/// after, with its passes.
type Edges = Vec<(String, Clock)>;

/// The rounds a cycle runs in: the instance taking its list in them, the parameter that list
/// fills, and the most rounds there may be.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Rounds {
    pub(crate) instance: String,
    pub(crate) parameter: String,
    pub(crate) cap: u64,
}

/// The passes of every instance of one definition.
#[derive(Clone, Debug, Default)]
pub(crate) struct Clocks {
    /// Each instance's passes, by name.
    of: HashMap<String, Clock>,
    /// The passes each binding carries contexts on, by its instance and the
    /// parameter it fills.
    edges: HashMap<(String, String), Clock>,
    /// The passes each order is kept on, by its instance and the instance it comes after.
    orders: HashMap<(String, String), Clock>,
    /// Every instance whose inputs cannot be paired, in the definition's order.
    unpaired: Vec<Unpaired>,
    /// The path of each source of a binding naming several, in the binding's
    /// order, by its instance and the parameter it fills.
    paths: HashMap<(String, String), Vec<Path>>,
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
    /// The passes, in words, of each instance supplying a global that are not the run's one pass.
    repeated: HashMap<String, String>,
}

impl Clocks {
    /// The passes of every instance of `definition`.
    ///
    /// An instance runs on the passes of the input that comes most often,
    /// every other input coming on passes enclosing those, and one with no
    /// input a binding fills runs once. A binding declaring its first context
    /// has it on pass 0 and what it carries after. Instances on a cycle no
    /// router is on share the cycle's passes when a binding on it declares its
    /// first context, and have none otherwise; so does whatever reads from an
    /// instance that has none.
    // @Each instance's passes from its wiring,IMPL_CLOCK_PASSES,impl,[CREQ_SCHEDULER_REPORTS_UNPAIRED],[DEC_PASS_CLOCKS, DEC_FIRST_CONTEXT_DECLARED]
    pub(crate) fn new(definition: &WorkflowDefinition) -> Self {
        let mut work = Work::new(definition);
        for instance in &definition.instances {
            work.clock(&instance.name);
        }
        work.settle();
        work.finish()
    }

    /// The passes `instance` runs on: none for an instance the definition
    /// does not carry.
    pub(crate) fn of(&self, instance: &str) -> &Clock {
        self.of.get(instance).unwrap_or(&Clock::Never)
    }

    /// The passes the binding filling `parameter` of `instance` carries
    /// contexts on.
    pub(crate) fn edge(&self, instance: &str, parameter: &str) -> &Clock {
        self.edges
            .get(&(instance.to_owned(), parameter.to_owned()))
            .unwrap_or(&Clock::Never)
    }

    /// The passes the order of `instance` after `source` is kept on: none for an order the
    /// definition does not carry.
    pub(crate) fn order(&self, instance: &str, source: &str) -> &Clock {
        self.orders
            .get(&(instance.to_owned(), source.to_owned()))
            .unwrap_or(&Clock::Never)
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

    /// The passes, in words, that `instance`, named to supply a global, runs on, or none where it
    /// runs on the run's one pass.
    pub(crate) fn repeated(&self, instance: &str) -> Option<&str> {
        self.repeated.get(instance).map(String::as_str)
    }

    /// The path of each source of the binding filling `parameter` of
    /// `instance`, in the binding's order, or none for a binding naming one.
    pub(crate) fn paths(&self, instance: &str, parameter: &str) -> &[Path] {
        self.paths
            .get(&(instance.to_owned(), parameter.to_owned()))
            .map_or(&[], Vec::as_slice)
    }
}

/// Whether no pass could make both the source of path `one` and that of `other`:
/// they part on disjoint branches of one router before either ends.
// @Two sources apart where their routers' branches part,IMPL_CLOCK_EXCLUSIVE,impl,[CREQ_VALIDATOR_REPORTS_SHARED_SOURCES],[DEC_ALTERNATIVES_IN_ONE_BINDING]
fn exclusive(one: &[(String, Vec<usize>)], other: &[(String, Vec<usize>)]) -> bool {
    for ((router, branches), (other_router, other_branches)) in one.iter().zip(other) {
        if router != other_router {
            return false;
        }
        if !branches
            .iter()
            .any(|branch| other_branches.contains(branch))
        {
            return true;
        }
    }
    false
}

/// The clocks of one definition being worked out.
struct Work<'d> {
    definition: &'d WorkflowDefinition,
    /// The instances whose node type routes.
    routers: HashSet<&'d str>,
    /// For each instance on a cycle no router is on, the cycle's first
    /// instance and its passes.
    cycles: HashMap<&'d str, (&'d str, Clock)>,
    /// Each instance's clock, once worked out.
    of: HashMap<String, Clock>,
    /// Each binding's clock, once its instance's is worked out.
    edges: HashMap<(String, String), Clock>,
    /// Each order's clock, once its instance's is worked out.
    orders: HashMap<(String, String), Clock>,
    /// The instances being worked out, innermost last.
    visiting: Vec<String>,
    /// The outermost of those reached again while being worked out: what is
    /// worked out beneath it until it is done is provisional.
    reached_again: Option<usize>,
    /// Instances whose inputs cannot be paired, with each binding's passes and each order's.
    unpaired: HashMap<String, (Edges, Edges)>,
    /// The path of each source of each binding naming several.
    paths: HashMap<(String, String), Vec<Path>>,
    /// Bindings whose sources are not alternatives, with each source as named
    /// and its passes, and what is wrong.
    unsound: HashMap<(String, String), (Named, AlternativesFault)>,
    /// The rounds of each instance on a cycle run in rounds.
    rounds: HashMap<&'d str, Rounds>,
    /// Bindings taking their list in rounds off a cycle through its source a first starts.
    unround: Vec<(String, String)>,
    /// The bindings taking their lists in rounds on each cycle more than one does.
    twice: Vec<Vec<(String, String)>>,
}

impl<'d> Work<'d> {
    fn new(definition: &'d WorkflowDefinition) -> Self {
        let routers = definition
            .instances
            .iter()
            .filter(|instance| {
                instance.failed.is_some()
                    || definition.node_types.iter().any(|declared| {
                        // @A list no ending stops left out of the forks,IMPL_CLOCK_NEVER_STOPS,impl,[CREQ_SCHEDULER_LIST_NEVER_STOPS],[DEC_LIST_NEVER_STOPPING_IS_NO_FORK]
                        let forks = !declared.endings.is_empty() && !instance.never_stops(declared);
                        declared.name == instance.node_type && (declared.routes() || forks)
                    })
            })
            .map(|instance| instance.name.as_str())
            .collect();
        let mut work = Self {
            definition,
            routers,
            cycles: HashMap::new(),
            of: HashMap::new(),
            edges: HashMap::new(),
            orders: HashMap::new(),
            visiting: Vec::new(),
            reached_again: None,
            unpaired: HashMap::new(),
            paths: HashMap::new(),
            unsound: HashMap::new(),
            rounds: HashMap::new(),
            unround: Vec::new(),
            twice: Vec::new(),
        };
        work.cycles = work.find_cycles();
        work.find_rounds();
        work
    }

    /// The cycles run in rounds: for each binding taking its list part by part in rounds, every
    /// instance of the cycle a first context starts through it and its source, or the binding
    /// kept as off such a cycle; and the bindings of each cycle more than one goes round.
    // @The cycle through a list taken in rounds found,IMPL_CLOCK_ROUNDS,impl,[CREQ_VALIDATOR_ROUNDS_ON_A_CYCLE, CREQ_VALIDATOR_ROUNDS_ONCE_ON_A_CYCLE, CREQ_SCHEDULER_ENDS_THE_ROUNDS],[DEC_ROUNDS_DECLARED_ON_THE_EACH_BINDING]
    fn find_rounds(&mut self) {
        let mut on: Vec<(&'d str, Vec<(String, String)>)> = Vec::new();
        for instance in &self.definition.instances {
            for binding in &instance.bindings {
                let (true, Some(cap)) = (binding.each, binding.rounds) else {
                    continue;
                };
                let started = |name: &str| {
                    self.cycles
                        .get(name)
                        .filter(|(_, clock)| matches!(clock, Clock::Cycle(_)))
                        .map(|(first, _)| *first)
                };
                let first = started(&instance.name)
                    .filter(|first| started(&binding.source) == Some(*first));
                let named = (instance.name.clone(), binding.parameter.clone());
                let Some(first) = first else {
                    self.unround.push(named);
                    continue;
                };
                match on.iter_mut().find(|(cycle, _)| *cycle == first) {
                    Some((_, bindings)) => bindings.push(named),
                    None => on.push((first, vec![named])),
                }
                let members: Vec<&'d str> = self
                    .cycles
                    .iter()
                    .filter(|(_, (theirs, _))| *theirs == first)
                    .map(|(member, _)| *member)
                    .collect();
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

    /// Whether `instance` is off the cycle run in the rounds `of`.
    fn off(&self, instance: &str, of: &Rounds) -> bool {
        self.rounds
            .get(instance)
            .is_none_or(|own| own.instance != of.instance)
    }

    /// The instance carrying `name`, the first when several do.
    fn instance(&self, name: &str) -> Option<&'d NodeInstance> {
        self.definition.instances.iter().find(|i| i.name == name)
    }

    /// The endings the node type of the instance `name` declares, none for an instance or node
    /// type the definition does not carry.
    fn endings_of(&self, name: &str) -> &'d [String] {
        self.instance(name)
            .and_then(|instance| {
                self.definition
                    .node_types
                    .iter()
                    .find(|declared| declared.name == instance.node_type)
            })
            .map_or(&[], |declared| declared.endings.as_slice())
    }

    /// The branches the passes of the instance `name`, one with endings, lie on: each ending's
    /// position, but for those its list goes on at, which lie on the first's.
    // @The endings a list goes on at on the passes of the first,IMPL_CLOCK_GOES_ON,impl,[CREQ_SCHEDULER_GIVES_ENDINGS_GONE_ON],[DEC_LIST_GONE_THROUGH_ENDS_TOGETHER, DEC_PASS_CLOCKS]
    fn forks_of(&self, name: &str) -> Vec<usize> {
        let goes_on = self.instance(name).map_or(&[][..], NodeInstance::goes_on);
        let endings = self.endings_of(name).iter().enumerate();
        endings
            .filter(|(_, ending)| !goes_on.contains(ending))
            .map(|(position, _)| position)
            .collect()
    }

    /// Whether `binding` takes what an instance that does not route made or
    /// was given: a binding a cycle no router is on can be made of.
    /// A binding naming several sources is on a router's branches, and is not.
    // @An input of an instance that does not route on a cycle as its output is,IMPL_CLOCK_INPUT_IN_CYCLES,impl,[CREQ_SCHEDULER_GIVES_AN_INPUT],[DEC_INPUT_OF_ANY_STEP]
    fn plain(&self, binding: &Binding) -> bool {
        !binding.argument
            && binding.alternatives.is_empty()
            && !self.routers.contains(binding.source.as_str())
    }

    /// Every instance `from` reaches through such bindings, and through orders after
    /// an instance that does not route.
    // @Cycles followed through orders as through bindings,IMPL_CLOCK_ORDERS_IN_CYCLES,impl,[CREQ_SCHEDULER_WAITS_FOR_ORDERS],[DEC_ORDER_WAITS_AS_A_BINDING]
    fn reach(&self, from: &str) -> HashSet<&'d str> {
        let mut reached = HashSet::new();
        let mut pending = vec![from.to_owned()];
        while let Some(at) = pending.pop() {
            for consumer in &self.definition.instances {
                let ordered = consumer.after.iter().any(|after| {
                    after.instance == at && !self.routers.contains(after.instance.as_str())
                });
                if (ordered
                    || consumer
                        .bindings
                        .iter()
                        .any(|b| self.plain(b) && b.source == at))
                    && reached.insert(consumer.name.as_str())
                {
                    pending.push(consumer.name.clone());
                }
            }
        }
        reached
    }

    /// The cycles no router is on: each set of instances reaching one another
    /// through bindings from instances that do not route, one instance reading
    /// its own output among them. A cycle has passes of its own when a binding
    /// between two of its instances declares its first context, and none
    /// otherwise.
    // @Cycles no router is on found,IMPL_CLOCK_CYCLES,impl,[CREQ_SCHEDULER_REPORTS_UNPAIRED],[DEC_PASS_CLOCKS]
    fn find_cycles(&self) -> HashMap<&'d str, (&'d str, Clock)> {
        let mut cycles: HashMap<&'d str, (&'d str, Clock)> = HashMap::new();
        for first in &self.definition.instances {
            let first = first.name.as_str();
            if cycles.contains_key(first) {
                continue;
            }
            let reached = self.reach(first);
            if !reached.contains(first) {
                continue;
            }
            let members: Vec<&'d str> = self
                .definition
                .instances
                .iter()
                .map(|i| i.name.as_str())
                .filter(|&member| reached.contains(member) && self.reach(member).contains(first))
                .collect();
            let given = members.iter().any(|&member| {
                self.instance(member).is_some_and(|instance| {
                    instance.bindings.iter().any(|b| {
                        self.plain(b) && members.contains(&b.source.as_str()) && b.first.is_some()
                    })
                })
            });
            let clock = if given {
                Clock::Cycle(first.to_owned())
            } else {
                Clock::Never
            };
            for member in members {
                cycles.insert(member, (first, clock.clone()));
            }
        }
        cycles
    }

    /// The passes the binding filling `parameter` of `instance` carries
    /// contexts on.
    fn edge(&mut self, instance: &NodeInstance, parameter: &str) -> Clock {
        let Some(binding) = instance.bindings.iter().find(|b| b.parameter == parameter) else {
            return Clock::Once;
        };
        if !binding.alternatives.is_empty() {
            return self.merged(instance, binding);
        }
        let source = binding.source.as_str();
        if self.instance(source).is_none() {
            return Clock::Never;
        }
        if self.plain(binding)
            && let (Some((mine, clock)), Some((theirs, _))) = (
                self.cycles.get(instance.name.as_str()),
                self.cycles.get(source),
            )
            && mine == theirs
        {
            // A binding within the cycle carries the cycle's passes, its
            // first context among them.
            return clock.clone();
        }
        let inner = self.source_clock(instance, source, binding.failure, binding.ending.as_deref());
        if binding.first.is_some() {
            Clock::Given(Box::new(inner))
        } else {
            inner
        }
    }

    /// The passes on which `source`, named by a binding of `instance`, makes what it carries: a
    /// router's taking a branch naming `instance`; one declaring its failure, those it made its
    /// output on, or failed on where `failure`; any other's own; none for no instance.
    // @An instance declaring its failure a router of two branches,IMPL_CLOCK_FAILURE_BRANCHES,impl,[CREQ_SCHEDULER_GIVES_PASS_FAILURE],[DEC_PASS_FAILURE_A_BRANCH]
    fn source_clock(
        &mut self,
        instance: &NodeInstance,
        source: &str,
        failure: bool,
        ending: Option<&str>,
    ) -> Clock {
        let Some(named) = self.instance(source) else {
            return Clock::Never;
        };
        // From off a cycle run in rounds, its source is read once they have ended, on the passes
        // enclosing the cycle's.
        // @What reads rounds from off their cycle on its enclosing passes,IMPL_CLOCK_ROUNDS_READ_ONCE,impl,[CREQ_SCHEDULER_READS_ROUNDS_ONCE_ENDED],[DEC_ROUNDS_READ_ONCE_ENDED, DEC_PASS_CLOCKS]
        if let Some(rounds) = self.rounds.get(source)
            && self.off(&instance.name, rounds)
        {
            return Clock::Once;
        }
        // An instance whose node type declares endings routes to the one it reaches: a binding
        // naming one lies on its passes, and one naming none on every pass.
        // @An instance with endings a router of its endings,IMPL_CLOCK_ENDING_BRANCHES,impl,[CREQ_SCHEDULER_GIVES_THE_ENDING_TAKEN],[DEC_ENDING_A_BRANCH_OF_ITS_INSTANCE]
        let endings = if self.routers.contains(source) {
            self.endings_of(source)
        } else {
            &[]
        };
        if !endings.is_empty() {
            let forks = self.forks_of(source);
            let branches = match ending {
                Some(taken) => {
                    let position = endings.iter().position(|declared| declared == taken);
                    position
                        .map(|at| if forks.contains(&at) { at } else { 0 })
                        .into_iter()
                        .collect()
                }
                None => forks,
            };
            return Clock::Branch {
                router: source.to_owned(),
                branches,
            };
        }
        if named.failed.is_some() {
            return Clock::Branch {
                router: source.to_owned(),
                branches: vec![usize::from(failure)],
            };
        }
        if self.routers.contains(source) {
            let branches = self.instance(source).map_or_else(Vec::new, |router| {
                router
                    .branches
                    .iter()
                    .enumerate()
                    .filter(|(_, branch)| branch.instances.contains(&instance.name))
                    .map(|(position, _)| position)
                    .collect()
            });
            Clock::Branch {
                router: source.to_owned(),
                branches,
            }
        } else {
            self.clock(source)
        }
    }

    /// The passes a binding of `instance` naming several sources carries contexts on: those of
    /// the router their paths start from, on the branches they start on; for sources that are
    /// not alternatives, the first one's, the binding kept with what is wrong.
    // @Sources of one binding taken as alternatives or refused,IMPL_CLOCK_ALTERNATIVES,impl,[CREQ_VALIDATOR_REPORTS_SHARED_SOURCES, CREQ_SCHEDULER_GIVES_WHICHEVER],[DEC_ALTERNATIVES_IN_ONE_BINDING]
    fn merged(&mut self, instance: &NodeInstance, binding: &Binding) -> Clock {
        let key = (instance.name.clone(), binding.parameter.clone());
        self.unsound.remove(&key);
        let mut named = Vec::new();
        let mut clocks = Vec::new();
        for (source, input, failure, ending) in binding.sources() {
            named.push(match (input, ending) {
                (Some(input), None) => format!("the input '{input}' of '{source}'"),
                (Some(input), Some(ending)) => {
                    format!("the input '{input}' of '{source}' ending at '{ending}'")
                }
                (None, Some(ending)) => format!("the ending '{ending}' of '{source}'"),
                (None, None) if failure => format!("the failure of '{source}'"),
                (None, None) => format!("'{source}'"),
            });
            clocks.push(self.source_clock(instance, source, failure, ending));
        }
        if clocks.contains(&Clock::Never) {
            return Clock::Never;
        }
        let paths: Vec<Path> = clocks.iter().map(|clock| self.path(clock)).collect();
        self.paths.insert(key.clone(), paths.clone());
        let fault = match binding.first {
            Some(_) => Some(AlternativesFault::FirstDeclared),
            None => self.fault(&paths),
        };
        match fault {
            None => {
                let mut union: Vec<usize> = paths
                    .iter()
                    .flat_map(|path| path[0].1.iter().copied())
                    .collect();
                union.sort_unstable();
                union.dedup();
                Clock::Branch {
                    router: paths[0][0].0.clone(),
                    branches: union,
                }
            }
            Some(fault) => {
                let first = clocks[0].clone();
                self.unsound
                    .insert(key, (named.into_iter().zip(clocks).collect(), fault));
                first
            }
        }
    }

    /// The routers `clock`'s passes lie under and the branches of each they lie
    /// on, the outermost first, as far up as the passes are a router's.
    fn path(&mut self, clock: &Clock) -> Path {
        let mut path = Vec::new();
        let mut at = clock.clone();
        while let Clock::Branch { router, branches } = at {
            if path.iter().any(|(seen, _)| *seen == router) {
                break;
            }
            path.push((router.clone(), branches));
            at = self.clock(&router);
        }
        path.reverse();
        path
    }

    /// What is wrong with sources on `paths`, or nothing when they are
    /// alternatives: all under one router, no two on one pass, and every
    /// branch beneath that router that names an instance making one of them.
    fn fault(&self, paths: &[Path]) -> Option<AlternativesFault> {
        let top = paths
            .first()
            .and_then(|path| path.first())
            .map(|(router, _)| router);
        let one_router = top.is_some()
            && paths.iter().all(|path| {
                path.first().map(|(router, _)| router) == top
                    && path.iter().all(|(_, branches)| !branches.is_empty())
            });
        if !one_router {
            return Some(AlternativesFault::NoCommonRouter);
        }
        for (at, path) in paths.iter().enumerate() {
            if paths[at + 1..].iter().any(|other| !exclusive(path, other)) {
                return Some(AlternativesFault::SharedPass);
            }
        }
        let all: Vec<&Path> = paths.iter().collect();
        let mut top_branches: Vec<usize> =
            paths.iter().flat_map(|path| path[0].1.clone()).collect();
        top_branches.sort_unstable();
        top_branches.dedup();
        self.uncovered(&all, 0, &top_branches)
            .map(|(router, branch)| AlternativesFault::BranchWithoutSource { router, branch })
    }

    /// The first router and branch, among `wanted` of the router `paths` share
    /// at `depth` and every branch naming an instance of each router beneath,
    /// on which none of `paths` lies; `paths` are exclusive.
    // @Every branch beneath the sources' router making one of them,IMPL_CLOCK_ALTERNATIVES_COVER,impl,[CREQ_VALIDATOR_REPORTS_SHARED_SOURCES],[DEC_ALTERNATIVES_IN_ONE_BINDING]
    fn uncovered(
        &self,
        paths: &[&Path],
        depth: usize,
        wanted: &[usize],
    ) -> Option<(String, String)> {
        for &branch in wanted {
            let under: Vec<&Path> = paths
                .iter()
                .copied()
                .filter(|path| path[depth].1.contains(&branch))
                .collect();
            if under.is_empty() {
                let router = paths[0][depth].0.clone();
                let endings = self.endings_of(&router);
                let name = match self.instance(&router) {
                    Some(_) if !endings.is_empty() => {
                        endings.get(branch).cloned().unwrap_or_default()
                    }
                    Some(declared) if declared.failed.is_some() => {
                        ["output", "failure"][branch.min(1)].to_owned()
                    }
                    Some(declared) => declared
                        .branches
                        .get(branch)
                        .map_or_else(String::new, |declared| declared.name.clone()),
                    None => String::new(),
                };
                return Some((router, name));
            }
            if under.iter().any(|path| path.len() == depth + 1) {
                continue;
            }
            let next = &under[0][depth + 1].0;
            let endings = self.forks_of(next);
            let every: Vec<usize> = self.instance(next).map_or_else(Vec::new, |router| {
                if !endings.is_empty() {
                    return endings;
                }
                if router.failed.is_some() {
                    return vec![0, 1];
                }
                router
                    .branches
                    .iter()
                    .enumerate()
                    .filter(|(_, declared)| !declared.instances.is_empty())
                    .map(|(position, _)| position)
                    .collect()
            });
            if let Some(found) = self.uncovered(&under, depth + 1, &every) {
                return Some(found);
            }
        }
        None
    }

    /// The passes `name` runs on, worked out on first asking.
    fn clock(&mut self, name: &str) -> Clock {
        if let Some(clock) = self.of.get(name) {
            return clock.clone();
        }
        let Some(instance) = self.instance(name) else {
            return Clock::Never;
        };
        if let Some(depth) = self.visiting.iter().position(|visiting| visiting == name) {
            // Reached again while its own passes are being worked out, through
            // a router whose passes are its own: no pass of it can be part of
            // its own, and what was worked out on the way here is provisional.
            self.reached_again = Some(self.reached_again.map_or(depth, |at| at.min(depth)));
            return Clock::Never;
        }
        let depth = self.visiting.len();
        self.visiting.push(name.to_owned());

        let mut inputs: Vec<(String, Clock)> = Vec::new();
        // @An argument pairing with every pass,IMPL_CLOCK_ARGUMENT,impl,[CREQ_SCHEDULER_GIVES_ARGUMENT_PARTS],[DEC_ARGUMENT_TAKEN_PART_BY_PART]
        for binding in instance.bindings.iter().filter(|b| !b.argument) {
            if inputs
                .iter()
                .any(|(parameter, _)| *parameter == binding.parameter)
            {
                continue;
            }
            let clock = self.edge(instance, &binding.parameter);
            inputs.push((binding.parameter.clone(), clock));
        }
        // Each order is kept on the passes a binding of its instance's output, or of the ending it
        // names, would carry.
        // @An instance's orders among the edges its passes are chosen from,IMPL_CLOCK_ORDERS_PAIRED,impl,[CREQ_SCHEDULER_WAITS_FOR_ORDERS, CREQ_VALIDATOR_ORDERS_PAIRED],[DEC_ORDER_WAITS_AS_A_BINDING, DEC_PASS_CLOCKS]
        let mut orders: Vec<(String, Clock)> = Vec::new();
        for after in &instance.after {
            if orders.iter().any(|(named, _)| *named == after.instance) {
                continue;
            }
            // @An order kept on the passes of the ending it names,IMPL_CLOCK_ORDER_ENDING,impl,[CREQ_SCHEDULER_KEEPS_ORDERS_AT_ENDINGS],[DEC_ORDER_AFTER_AN_ENDING]
            let clock =
                self.source_clock(instance, &after.instance, false, after.ending.as_deref());
            orders.push((after.instance.clone(), clock));
        }
        let every: Vec<(String, Clock)> = inputs.iter().chain(&orders).cloned().collect();

        let clock = if every.is_empty() {
            Clock::Once
        } else if every.iter().any(|(_, clock)| *clock == Clock::Never) {
            Clock::Never
        } else {
            let mut found = None;
            for (_, candidate) in &every {
                let mut all = true;
                for (_, other) in &every {
                    if !self.encloses(other, candidate) {
                        all = false;
                        break;
                    }
                }
                if all {
                    found = Some(candidate.clone());
                    break;
                }
            }
            let found = match found {
                Some(clock) => Some(clock),
                None => self.shared(&every),
            };
            match found {
                Some(clock) => clock,
                None => {
                    // Refused when the run starts: the first input's passes
                    // keep what reads it from stalling and hiding the refusal.
                    if self.reached_again.is_none_or(|at| at >= depth) {
                        self.unpaired
                            .insert(name.to_owned(), (inputs.clone(), orders.clone()));
                    }
                    every
                        .iter()
                        .map(|(_, clock)| clock.clone())
                        .find(|clock| *clock != Clock::Once)
                        .unwrap_or(Clock::Once)
                }
            }
        };

        self.visiting.pop();
        match self.reached_again {
            Some(at) if at < depth => return clock,
            Some(at) if at == depth => self.reached_again = None,
            _ => {}
        }
        self.of.insert(name.to_owned(), clock.clone());
        for (parameter, edge) in inputs {
            self.edges.insert((name.to_owned(), parameter), edge);
        }
        for (source, order) in orders {
            self.orders.insert((name.to_owned(), source), order);
        }
        clock
    }

    /// The passes every one of `inputs` comes on, where no input's passes
    /// enclose all the others': the passes on which one router takes a branch
    /// in every set of its branches the inputs name, when there is such a
    /// branch and every input's passes enclose those.
    // @The passes inputs from one router's branches share,IMPL_CLOCK_SHARED,impl,[CREQ_SCHEDULER_REPORTS_UNPAIRED],[DEC_PASS_CLOCKS]
    fn shared(&mut self, inputs: &[(String, Clock)]) -> Option<Clock> {
        let mut routers: Vec<(&str, Vec<usize>)> = Vec::new();
        for (_, clock) in inputs {
            if let Clock::Branch { router, branches } = clock {
                match routers.iter_mut().find(|(r, _)| *r == router) {
                    Some((_, common)) => common.retain(|branch| branches.contains(branch)),
                    None => routers.push((router, branches.clone())),
                }
            }
        }
        let [(router, common)] = routers.as_slice() else {
            return None;
        };
        if common.is_empty() {
            return None;
        }
        let candidate = Clock::Branch {
            router: (*router).to_owned(),
            branches: common.clone(),
        };
        for (_, clock) in inputs {
            if !self.encloses(clock, &candidate) {
                return None;
            }
        }
        Some(candidate)
    }

    /// The clock each pass of `clock` is part of a pass of, or `None` for the
    /// run's one pass and for no pass.
    fn parent(&mut self, clock: &Clock) -> Option<Clock> {
        match clock {
            Clock::Once | Clock::Never => None,
            Clock::Given(_) | Clock::Cycle(_) => Some(Clock::Once),
            Clock::Branch { router, .. } => {
                let router = router.clone();
                Some(self.clock(&router))
            }
        }
    }

    /// Whether every pass of `inner` is part of a pass of `outer`: the run's
    /// one pass encloses every other, a router's passes its branches', and a
    /// set of a router's branches each set it is part of.
    fn encloses(&mut self, outer: &Clock, inner: &Clock) -> bool {
        if *inner == Clock::Never {
            return false;
        }
        if *outer == Clock::Once {
            return true;
        }
        let mut seen: Vec<Clock> = Vec::new();
        let mut at = inner.clone();
        loop {
            if at == *outer {
                return true;
            }
            if let (
                Clock::Branch {
                    router: inside,
                    branches: some,
                },
                Clock::Branch {
                    router: outside,
                    branches: more,
                },
            ) = (&at, outer)
                && inside == outside
                && some.iter().all(|branch| more.contains(branch))
            {
                return true;
            }
            if seen.contains(&at) {
                return false;
            }
            seen.push(at.clone());
            match self.parent(&at) {
                Some(parent) => at = parent,
                None => return false,
            }
        }
    }

    /// Whether `clock` has a first pass: whether following the passes each of
    /// its passes is part of reaches the run's one pass.
    fn starts(&self, clock: &Clock) -> bool {
        let mut seen: Vec<&str> = Vec::new();
        let mut at = clock;
        loop {
            match at {
                Clock::Once | Clock::Given(_) | Clock::Cycle(_) => return true,
                Clock::Never => return false,
                Clock::Branch { router, .. } => {
                    if seen.contains(&router.as_str()) {
                        return false;
                    }
                    seen.push(router);
                    at = self.of.get(router).unwrap_or(&Clock::Never);
                }
            }
        }
    }

    /// No passes for every instance whose own passes never start, or that
    /// reads through a binding whose passes never start, until nothing
    /// changes.
    fn settle(&mut self) {
        loop {
            let stalled: Vec<String> = self
                .of
                .iter()
                .filter(|(name, clock)| {
                    **clock != Clock::Never
                        && (!self.starts(clock)
                            || self
                                .edges
                                .iter()
                                .any(|((at, _), edge)| at == *name && !self.starts(edge)))
                })
                .map(|(name, _)| name.clone())
                .collect();
            if stalled.is_empty() {
                return;
            }
            for name in stalled {
                self.of.insert(name, Clock::Never);
            }
        }
    }

    /// The clocks worked out, each instance whose inputs cannot be paired and
    /// each binding whose sources are not alternatives, all of whose passes have
    /// a first pass, in the definition's order.
    fn finish(self) -> Clocks {
        let mut unpaired = Vec::new();
        for instance in &self.definition.instances {
            let Some((inputs, orders)) = self.unpaired.get(&instance.name) else {
                continue;
            };
            if !inputs
                .iter()
                .chain(orders)
                .all(|(_, clock)| self.starts(clock))
            {
                continue;
            }
            let described = |named: &[(String, Clock)]| -> Vec<(String, String)> {
                named
                    .iter()
                    .map(|(name, clock)| (name.clone(), self.describe(clock)))
                    .collect()
            };
            unpaired.push(Unpaired {
                instance: instance.name.clone(),
                inputs: described(inputs),
                orders: described(orders),
            });
        }
        let mut unsound = Vec::new();
        for instance in &self.definition.instances {
            for binding in &instance.bindings {
                let key = (instance.name.clone(), binding.parameter.clone());
                let Some((sources, fault)) = self.unsound.get(&key) else {
                    continue;
                };
                if !sources.iter().all(|(_, clock)| self.starts(clock)) {
                    continue;
                }
                unsound.push(UnsoundAlternatives {
                    instance: instance.name.clone(),
                    parameter: binding.parameter.clone(),
                    sources: sources
                        .iter()
                        .map(|(source, clock)| (source.clone(), self.describe(clock)))
                        .collect(),
                    fault: fault.clone(),
                });
            }
        }
        // @A supplier off the run's one pass told in words,IMPL_CLOCK_SUPPLIERS,impl,[CREQ_VALIDATOR_GLOBAL_MADE_ONCE],[DEC_GLOBAL_ONE_CONTEXT_A_RUN, DEC_PASS_CLOCKS]
        let repeated = self
            .definition
            .globals
            .iter()
            .filter_map(|global| self.of.get_key_value(&global.instance))
            .filter(|(_, clock)| **clock != Clock::Once)
            .map(|(instance, clock)| (instance.clone(), self.describe(clock)))
            .collect();
        Clocks {
            of: self.of,
            edges: self.edges,
            orders: self.orders,
            unpaired,
            paths: self.paths,
            unsound,
            rounds: self
                .rounds
                .into_iter()
                .map(|(member, rounds)| (member.to_owned(), rounds))
                .collect(),
            unround: self.unround,
            twice: self.twice,
            repeated,
        }
    }

    /// `clock` in words, naming instances and branches as the definition does.
    fn describe(&self, clock: &Clock) -> String {
        match clock {
            Clock::Once => "the run's one pass".to_owned(),
            Clock::Never => "no pass".to_owned(),
            Clock::Given(inner) => {
                format!("a first context declared, then {}", self.describe(inner))
            }
            Clock::Cycle(first) => format!("the passes of the cycle through '{first}'"),
            Clock::Branch { router, branches } if !self.endings_of(router).is_empty() => {
                let endings = self.endings_of(router);
                let forks = self.forks_of(router);
                // The endings made on the passes of the one at `position`: with the first, every
                // one a list goes on at.
                let made = |position: usize| -> String {
                    let on = (0..endings.len())
                        .filter(|at| *at == position || (position == 0 && !forks.contains(at)));
                    let named: Vec<String> = on.map(|at| format!("'{}'", endings[at])).collect();
                    named.join(" and ")
                };
                let named: Vec<String> = branches
                    .iter()
                    .filter(|&&position| position < endings.len())
                    .map(|&position| made(position))
                    .collect();
                format!(
                    "the passes on which '{router}' ended at {}",
                    named.join(" or ")
                )
            }
            Clock::Branch { router, branches }
                if self
                    .instance(router)
                    .is_some_and(|declared| declared.failed.is_some()) =>
            {
                match branches.as_slice() {
                    [0] => format!("the passes on which '{router}' made its output"),
                    [1] => format!("the passes on which '{router}' failed"),
                    _ => format!("every pass of '{router}'"),
                }
            }
            Clock::Branch { router, branches } => {
                let named: Vec<String> = self.instance(router).map_or_else(Vec::new, |router| {
                    branches
                        .iter()
                        .filter_map(|&position| router.branches.get(position))
                        .map(|branch| format!("'{}'", branch.name))
                        .collect()
                });
                format!(
                    "the passes on which '{router}' takes {}",
                    named.join(" or ")
                )
            }
        }
    }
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
    let clocks = Clocks::new(&workflow);
    let branch = |branches: Vec<usize>| Clock::Branch {
        router: "x".to_owned(),
        branches,
    };
    assert_eq!(clocks.of("y"), &branch(vec![0]), "y reads x's output alone");
    assert_eq!(
        clocks.of("m"),
        &branch(vec![1]),
        "m reads x's failure alone"
    );
    assert!(clocks.unpaired().is_empty());
}
