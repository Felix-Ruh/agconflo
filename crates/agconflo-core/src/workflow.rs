//! What a workflow is made of: the node types it names, the instances wired
//! into them, and the outputs it designates.
//!
//! Data, with every field public and nothing checked on the way in: a
//! definition holds every malformed shape, and the validator reports them.

use std::fmt;

use crate::ContextType;

/// One parameter a node type declares: its name, and the context type it is
/// declared for.
// @A parameter declared by name and type,TRACE_WORKFLOW_PARAMETER,trace,[],[DEC_EVERY_INPUT_REQUIRED]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Parameter {
    /// The name a binding uses to reach this parameter.
    pub name: String,
    /// The context type a value arriving here is declared to be.
    pub context_type: ContextType,
}

/// What one kind of node consumes and produces, declared once and instantiated
/// as often as a workflow likes: the parameters it requires, the global context
/// types it reads by declaration, and one typed output.
// @A node type declared once,TRACE_WORKFLOW_NODE_TYPE,trace,[],[DEC_TWO_LAYERS, DEC_EVERY_INPUT_REQUIRED]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NodeType {
    /// The name an instance names to reach this declaration.
    pub name: String,
    /// What a node of this type does, in the words of its declaration, or empty
    /// when it gives none.
    // @A node type's description,TRACE_WORKFLOW_DESCRIPTION,trace,[],[DEC_TOOLS_OFFERED_AS_CONTEXTS]
    pub description: String,
    /// Parameters a node of this type cannot run without, which are all of
    /// its parameters.
    pub required: Vec<Parameter>,
    /// Context types read by declaration rather than through a binding.
    pub globals: Vec<ContextType>,
    /// What a node of this type produces for each activation.
    pub produces: Produces,
    /// The endings a node of this type reaches, one on each activation with its output, in the
    /// order declared; none for one that ends one way.
    // @A node type's endings declared beside its output,TRACE_WORKFLOW_NODE_ENDINGS,trace,[],[DEC_ENDING_A_BRANCH_OF_ITS_INSTANCE]
    pub endings: Vec<String>,
}

/// What a node of one type produces for each activation: one output of a
/// declared context type, or, for a router, the instances its run goes on to
/// and no context.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Produces {
    /// One output, of this context type.
    Output(ContextType),
    /// A route: the type is a router's, and declares no output.
    // @A router declared on the node type with no output,TRACE_WORKFLOW_ROUTES,trace,[],[DEC_ROUTER_DECLARED, DEC_ROUTER_DECLARES_NO_OUTPUT]
    Route,
}

impl NodeType {
    /// The context type of the one output a node of this type produces, or
    /// none for a router's.
    pub fn output(&self) -> Option<&ContextType> {
        match &self.produces {
            Produces::Output(declared) => Some(declared),
            Produces::Route => None,
        }
    }

    /// Whether a node of this type is a router.
    pub fn routes(&self) -> bool {
        self.produces == Produces::Route
    }
}

/// One parameter of one instance, wired to the output of a named instance: both
/// ends are names the definition carries.
// @A binding by names,TRACE_WORKFLOW_BINDING,trace,[],[DEC_BINDING_BY_PORT, NOTE_WORKFLOW_SHAPE]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Binding {
    /// The parameter of the consuming instance this binding fills.
    pub parameter: String,
    /// Whether it takes the workflow's argument for the parameter, and no source: a parameter
    /// nothing binds, said in words, or one whose argument is taken part by part.
    // @A binding taking the workflow's argument,TRACE_WORKFLOW_ARGUMENT,trace,[],[DEC_ARGUMENT_TAKEN_PART_BY_PART]
    pub argument: bool,
    /// The instance whose output is wired to it, or whose input when `input`
    /// names one; empty where it takes the workflow's argument.
    pub source: String,
    /// The input of that instance the binding carries, when it takes what the
    /// instance was given rather than its output.
    // @A binding taking an input of an instance,TRACE_WORKFLOW_ROUTED_INPUT,trace,[],[DEC_ROUTED_INPUT_BOUND_BY_TABLE, DEC_ROUTER_PASSES_ON_ITS_INPUTS, DEC_INPUT_OF_ANY_STEP]
    pub input: Option<String>,
    /// The text of the first context this binding gives its instance, before
    /// any it carries, when it declares one.
    // @A binding's first context declared as a text,TRACE_WORKFLOW_FIRST,trace,[],[DEC_FIRST_CONTEXT_DECLARED]
    pub first: Option<String>,
    /// The text read on a pass on which the routes taken make nothing the binding carries, when it
    /// declares one.
    // @A text read where a binding's source is not made,TRACE_WORKFLOW_OTHERWISE,trace,[],[DEC_OTHERWISE_DECLARED_ON_THE_BINDING]
    pub otherwise: Option<String>,
    /// Whether the binding gives its instance what it carries one part at a
    /// time, the instance running once for each part.
    // @A binding taking what it carries part by part,TRACE_WORKFLOW_EACH,trace,[],[DEC_EACH_DECLARED_ON_THE_BINDING]
    pub each: bool,
    /// The type a part whose activation failed is given as in what the instance gives back, when
    /// the binding takes its parts and an item's failure is that item's result; `None` otherwise.
    // @A binding taking an item's failure as its result,TRACE_WORKFLOW_FAILED,trace,[],[DEC_ITEM_FAILURE_DECLARED_ON_THE_BINDING]
    pub failed: Option<ContextType>,
    /// Whether the binding carries `source`'s failure, on the passes it failed, rather than
    /// its output.
    // @A binding taking an instance's failure,TRACE_WORKFLOW_FAILURE_SOURCE,trace,[],[DEC_PASS_FAILURE_DECLARED_ON_THE_INSTANCE]
    pub failure: bool,
    /// The sources after the first, `source` and `input`, when the binding names
    /// several and carries whichever of them was made on a pass; empty otherwise.
    // @A binding naming alternative sources,TRACE_WORKFLOW_ALTERNATIVES,trace,[],[DEC_ALTERNATIVES_WHERE_THE_RUN_GOES_ON]
    pub alternatives: Vec<Source>,
    /// The text labelling the binding with what it was built from, when it has one; nothing
    /// the engine does depends on it.
    // @A binding's label kept and run by nothing,TRACE_WORKFLOW_BINDING_LABEL,trace,[],[DEC_LABEL_ON_INSTANCES_AND_BINDINGS]
    pub label: Option<String>,
    /// The most rounds the cycle through the instance and the list it takes part by part may
    /// run, when the binding takes that list in rounds; `None` otherwise.
    // @A binding taking its list in rounds with their cap,TRACE_WORKFLOW_ROUNDS,trace,[],[DEC_ROUNDS_DECLARED_ON_THE_EACH_BINDING]
    pub rounds: Option<u64>,
    /// The most parts of the list it takes part by part that it takes, its first ones; `None`
    /// where it takes them all.
    // @A binding naming the most parts of its list it takes,TRACE_WORKFLOW_MOST,trace,[],[DEC_LIST_TAKEN_SHORT_BY_ITS_BINDING]
    pub most: Option<u64>,
    /// The endings of its instance's node type at which the list it takes part by part goes on,
    /// beside the first, which every list does; empty where every other ending stops it.
    // @A binding naming the endings its list goes on at,TRACE_WORKFLOW_GOES_ON,trace,[],[DEC_LIST_GOES_ON_AT_NAMED_ENDINGS]
    pub goes_on: Vec<String>,
    /// The ending of `source` on whose passes it carries that instance's output or input, where
    /// its node type declares endings; `None` for an input whichever was reached, and otherwise.
    // @A binding naming the ending of its source it takes,TRACE_WORKFLOW_BINDING_ENDING,trace,[],[DEC_ENDING_A_BRANCH_OF_ITS_INSTANCE]
    pub ending: Option<String>,
}

/// One source a binding names among several: an instance whose output it carries,
/// or whose input when `input` names one, or whose failure when `failure` is set.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Source {
    /// The instance.
    pub instance: String,
    /// The input of that instance it carries, when it takes what the instance was given rather
    /// than its output.
    pub input: Option<String>,
    /// Whether it carries the instance's failure rather than its output.
    pub failure: bool,
    /// The ending of that instance on whose passes it carries its output or input, where the
    /// instance's node type declares endings.
    pub ending: Option<String>,
}

impl Binding {
    /// Every source the binding names, each an instance, the input of it taken, if any, whether
    /// its failure is taken, and the ending it is taken at: `source` first, then the
    /// alternatives in order; none for one taking the workflow's argument.
    pub fn sources(&self) -> Vec<(&str, Option<&str>, bool, Option<&str>)> {
        if self.argument {
            return Vec::new();
        }
        std::iter::once((
            self.source.as_str(),
            self.input.as_deref(),
            self.failure,
            self.ending.as_deref(),
        ))
        .chain(self.alternatives.iter().map(|alternative| {
            (
                alternative.instance.as_str(),
                alternative.input.as_deref(),
                alternative.failure,
                alternative.ending.as_deref(),
            )
        }))
        .collect()
    }
}

/// One instance another comes after: the instance it names, and what labels the order.
// @An order naming the instance it comes after,TRACE_WORKFLOW_AFTER,trace,[],[DEC_ORDER_WRITTEN_AS_AFTER]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct After {
    /// The instance it comes after.
    pub instance: String,
    /// The ending of that instance the order is kept on, or `None` for one kept on its every pass.
    // @An order naming the ending it is kept on,TRACE_WORKFLOW_ORDER_ENDING,trace,[],[DEC_ORDER_AFTER_AN_ENDING]
    pub ending: Option<String>,
    /// The text labelling the order with what it was built from, when it has one; nothing the
    /// engine does depends on it.
    pub label: Option<String>,
}

/// One way a workflow ends: its name, the instance whose output ends a run there, and what
/// labels it.
// @An ending naming the instance whose output ends a run there,TRACE_WORKFLOW_ENDING,trace,[],[DEC_ENDINGS_DECLARED_BY_THE_WORKFLOW]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ending {
    /// The name the workflow gives the ending.
    pub name: String,
    /// The instance whose output ends a run there.
    pub instance: String,
    /// The ending of that instance whose output ends a run there, where its node type declares
    /// endings: an ending passed on.
    pub ending: Option<String>,
    /// The branch of that instance a run ends on, where the instance is a router; `None` where
    /// its output ends the run.
    pub branch: Option<EndingBranch>,
    /// The input of that instance the run ends with, where it is no router and what it was given
    /// is the result; `None` where its output is.
    // @An ending giving an input of its instance,TRACE_WORKFLOW_ENDING_INPUT,trace,[],[DEC_ENDING_GIVES_AN_INPUT]
    pub input: Option<String>,
    /// The text labelling the ending with what it was built from, when it has one; nothing the
    /// engine does depends on it.
    pub label: Option<String>,
}

/// The branch of a router a workflow ends on, and which of the router's inputs the run ends with.
// @A branch a workflow ends on with the router's input that is its result,TRACE_WORKFLOW_ENDING_BRANCH,trace,[],[DEC_WORKFLOW_ENDS_ON_A_BRANCH]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EndingBranch {
    /// The branch, as the router's instance names it.
    pub branch: String,
    /// The input of the router whose context is the run's result.
    pub input: String,
}

/// One branch a router's instance declares: its name, and the instances a
/// route taking it names, as the workflow lists them.
// @A router's branch named with the instances it takes,TRACE_WORKFLOW_BRANCH,trace,[],[DEC_ROUTER_BRANCHES_DECLARED]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Branch {
    /// The name the workflow gives the branch.
    pub name: String,
    /// The instances a route taking this branch names.
    pub instances: Vec<String>,
}

/// One node in a workflow: its name, the type it instantiates, and what is
/// wired into it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NodeInstance {
    /// What bindings elsewhere name to reach this instance.
    pub name: String,
    /// The node type this is an instance of.
    pub node_type: String,
    /// The bindings that fill this instance's parameters.
    pub bindings: Vec<Binding>,
    /// The node types a model performing this instance may call, in the order
    /// the workflow lists them, a name listed twice kept twice.
    // @Calls declared on the instance,TRACE_WORKFLOW_CALLS,trace,[],[DEC_CALLS_DECLARED_ON_THE_INSTANCE]
    pub calls: Vec<String>,
    /// The node types this instance's script may call itself, in the order the workflow lists
    /// them, a name listed twice kept twice.
    // @What a script calls declared apart from what a model may,TRACE_WORKFLOW_USES,trace,[],[DEC_USES_APART_FROM_CALLS]
    pub uses: Vec<String>,
    /// The node types the workflow lists under calls or uses and a run does not provide, taken
    /// out of both; what they read is still read by the instance.
    // @Calls a run does not provide kept apart,TRACE_WORKFLOW_WITHHELD,trace,[],[DEC_GLOBAL_WAITED_FOR, DEC_TOOL_PROVIDED_WHEN_ITS_SETTING_IS_SET]
    pub withheld: Vec<String>,
    /// The branches a router's instance declares, in the order the workflow
    /// lists them, or none.
    pub branches: Vec<Branch>,
    /// The type of this instance's failure when a failure of its activation is the result of
    /// its pass, handed to the bindings taking it; `None` when a failure ends the run.
    // @An instance's failure as its pass's result,TRACE_WORKFLOW_INSTANCE_FAILED,trace,[],[DEC_PASS_FAILURE_DECLARED_ON_THE_INSTANCE]
    pub failed: Option<ContextType>,
    /// The text labelling the instance with what it was built from, when it has one; nothing
    /// the engine does depends on it.
    // @An instance's label kept and run by nothing,TRACE_WORKFLOW_INSTANCE_LABEL,trace,[],[DEC_LABEL_ON_INSTANCES_AND_BINDINGS]
    pub label: Option<String>,
    /// The branch a person's router takes where its run is not answered from standard input,
    /// when its instance declares one.
    // @A router's default branch kept with its instance,TRACE_WORKFLOW_DEFAULT,trace,[],[DEC_DEFAULT_ROUTE_WHERE_NOBODY_ANSWERS]
    pub default: Option<String>,
    /// The instances this one comes after, in the order the workflow lists them, each waited for
    /// as a binding of its output would be and handing on nothing.
    // @An instance's orders held apart from its bindings,TRACE_WORKFLOW_ORDERS,trace,[],[DEC_ORDER_WRITTEN_AS_AFTER, DEC_ORDER_WAITS_AS_A_BINDING]
    pub after: Vec<After>,
}

impl NodeInstance {
    /// The endings at which the list this instance takes part by part goes on beside its node
    /// type's first, as its binding names them; none for one taking no list.
    pub(crate) fn goes_on(&self) -> &[String] {
        let each = self.bindings.iter().find(|binding| binding.each);
        each.map_or(&[], |binding| binding.goes_on.as_slice())
    }

    /// Whether this instance, of the node type `declared`, takes a list that no part of it can
    /// stop: its node type declares endings, and the list goes on at every one of them.
    // @A list no ending stops told from one that may be,TRACE_WORKFLOW_NEVER_STOPS,trace,[],[DEC_LIST_NEVER_STOPPING_IS_NO_FORK]
    pub(crate) fn never_stops(&self, declared: &NodeType) -> bool {
        let goes_on = self.goes_on();
        !declared.endings.is_empty()
            && self.bindings.iter().any(|binding| binding.each)
            && declared.endings[1..]
                .iter()
                .all(|ending| goes_on.contains(ending))
    }

    /// The binding filling `parameter`, or `None` for one the workflow's argument fills, whether
    /// no binding names it or one says so.
    // @A parameter taking the workflow's argument bound by nothing,TRACE_WORKFLOW_WIRED,trace,[],[DEC_ARGUMENT_TAKEN_PART_BY_PART, DEC_SIGNATURE_WITH_ENDINGS]
    pub fn wired(&self, parameter: &str) -> Option<&Binding> {
        let mut bindings = self.bindings.iter();
        bindings.find(|binding| binding.parameter == parameter && !binding.argument)
    }

    /// Whether a binding of this instance names `source` among its sources, or the instance
    /// comes after it: an edge from `source` enters it.
    // @An edge from any source a binding names or an order,TRACE_WORKFLOW_READS_FROM,trace,[],[DEC_ALTERNATIVES_WHERE_THE_RUN_GOES_ON, DEC_ORDER_WAITS_AS_A_BINDING]
    pub fn reads_from(&self, source: &str) -> bool {
        self.after.iter().any(|after| after.instance == source)
            || self.bindings.iter().any(|binding| {
                binding
                    .sources()
                    .iter()
                    .any(|(named, _, _, _)| *named == source)
            })
    }
}

/// A workflow definition: the node types it carries, the instances wired into
/// it, and the outputs it designates - as many as it was given, naming
/// instances or not.
// @A definition holding every malformed shape,TRACE_WORKFLOW_DEFINITION,trace,[],[NOTE_WORKFLOW_SHAPE]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorkflowDefinition {
    /// What this definition is called, which is the place a signature defect
    /// concerns.
    pub name: String,
    /// The declarations this definition's instances are checked against.
    pub node_types: Vec<NodeType>,
    /// The nodes wired into this workflow, in the order it carries them.
    pub instances: Vec<NodeInstance>,
    /// The instances whose output this workflow designates as its own.
    pub designated_outputs: Vec<String>,
    /// The ways this workflow ends, in place of a designated output, in the order it names them.
    pub endings: Vec<Ending>,
    /// The global context types this workflow supplies itself, in the order it names them.
    pub globals: Vec<GlobalSource>,
}

/// One global context type a workflow supplies itself: the type, and the instance whose output
/// every node reading it is given.
// @A global supplied by an instance's output,TRACE_WORKFLOW_GLOBAL_SOURCE,trace,[],[DEC_GLOBAL_FROM_AN_INSTANCE_OR_AN_ARGUMENT]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GlobalSource {
    /// The global context type.
    pub context_type: ContextType,
    /// The instance whose output it is.
    pub instance: String,
}

impl WorkflowDefinition {
    /// The global context types `instance` reads, each once: those its own node type declares, in
    /// their order, then those of each node type the workflow lists under calls or uses, provided
    /// or withheld. A node type the definition does not carry reads none.
    // @An instance reads a called node type's globals as its own,IMPL_WORKFLOW_GLOBALS_READ,impl,[CREQ_VALIDATOR_GLOBAL_SUPPLIED, CREQ_SCHEDULER_WAITS_FOR_USED_GLOBALS],[DEC_GLOBAL_WAITED_FOR]
    pub fn globals_read_by<'d>(&'d self, instance: &NodeInstance) -> Vec<&'d ContextType> {
        let mut read: Vec<&ContextType> = Vec::new();
        let called = instance
            .calls
            .iter()
            .chain(&instance.uses)
            .chain(&instance.withheld);
        for name in std::iter::once(&instance.node_type).chain(called) {
            let declared = self
                .node_types
                .iter()
                .find(|declared| declared.name == *name);
            for global in declared.iter().flat_map(|declared| &declared.globals) {
                if !read.contains(&global) {
                    read.push(global);
                }
            }
        }
        read
    }

    /// Every global context type this workflow's instances read, once, with those reading it, in
    /// the order the instances first read them.
    pub fn globals_read(&self) -> Vec<GlobalRead> {
        let mut every: Vec<GlobalRead> = Vec::new();
        for instance in &self.instances {
            for global in self.globals_read_by(instance) {
                match every.iter_mut().find(|read| read.context_type == *global) {
                    Some(read) => read.readers.push(instance.name.clone()),
                    None => every.push(GlobalRead {
                        context_type: global.clone(),
                        readers: vec![instance.name.clone()],
                    }),
                }
            }
        }
        every
    }

    /// Every global context type read that no instance is named to supply, so that each run of this
    /// workflow is given one of it.
    // @A global no instance supplies part of the signature,IMPL_WORKFLOW_GLOBALS_NEEDED,impl,[CREQ_RUN_REFUSES_UNGIVEN_GLOBAL],[DEC_GLOBAL_FROM_AN_INSTANCE_OR_AN_ARGUMENT]
    pub fn globals_needed(&self) -> Vec<GlobalRead> {
        let mut read = self.globals_read();
        read.retain(|global| self.supplier_of(&global.context_type).is_none());
        read
    }

    /// The instance this workflow names to supply `global`, the first when it names several.
    pub fn supplier_of(&self, global: &ContextType) -> Option<&str> {
        self.globals
            .iter()
            .find(|source| source.context_type == *global)
            .map(|source| source.instance.as_str())
    }
}

/// One global context type instances of a workflow read, and which.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GlobalRead {
    /// The global context type.
    pub context_type: ContextType,
    /// The instances reading it, in the definition's order.
    pub readers: Vec<String>,
}

/// The type and the first of its readers, the rest counted.
impl fmt::Display for GlobalRead {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        const NAMED: usize = 5;
        let named = &self.readers[..self.readers.len().min(NAMED)];
        let more = self.readers.len() - named.len();
        write!(
            f,
            "the global {}, read by {}",
            self.context_type.as_str(),
            named.join(", ")
        )?;
        if more > 0 {
            write!(f, " and {more} more")?;
        }
        Ok(())
    }
}

// --- test builders -----------------------------------------------------------
// Used by the validator's tests and by the defect's.

/// A context type, from a name the caller knows is not empty.
#[cfg(test)]
pub(crate) fn context_type(name: &str) -> ContextType {
    ContextType::new(name).expect("a non-empty type name is accepted")
}

/// A node type requiring `required` and producing `output`, with no globals. Each parameter is `(name, context type)`.
#[cfg(test)]
pub(crate) fn node_type(name: &str, required: &[(&str, &str)], output: &str) -> NodeType {
    NodeType {
        name: name.to_owned(),
        description: String::new(),
        required: parameters(required),
        globals: Vec::new(),
        produces: Produces::Output(context_type(output)),
        endings: Vec::new(),
    }
}

#[cfg(test)]
impl NodeType {
    /// The same declaration, described as `description`.
    pub(crate) fn described(mut self, description: &str) -> Self {
        self.description = description.to_owned();
        self
    }

    /// The same declaration, as a router's, which declares no output.
    pub(crate) fn routing(mut self) -> Self {
        self.produces = Produces::Route;
        self
    }

    /// The same declaration, ending at `endings` in that order.
    pub(crate) fn ending_in(mut self, endings: &[&str]) -> Self {
        self.endings = endings.iter().map(|&ending| ending.to_owned()).collect();
        self
    }

    /// The same declaration, also reading `globals` by declaration.
    pub(crate) fn with_globals(mut self, globals: &[&str]) -> Self {
        self.globals = globals.iter().map(|&name| context_type(name)).collect();
        self
    }
}

#[cfg(test)]
impl NodeInstance {
    /// The same instance, also declaring calls to `calls`.
    pub(crate) fn with_calls(mut self, calls: &[&str]) -> Self {
        self.calls = calls.iter().map(|&name| name.to_owned()).collect();
        self
    }

    /// The same instance, `parameter` taking the workflow's argument part by part.
    pub(crate) fn each_argument(mut self, parameter: &str) -> Self {
        let mut taking = instance("", "", &[(parameter, "")]).bindings.remove(0);
        taking.argument = true;
        taking.each = true;
        self.bindings.push(taking);
        self
    }

    /// The same instance, its script also declared to call `uses`.
    pub(crate) fn with_uses(mut self, uses: &[&str]) -> Self {
        self.uses = uses.iter().map(|&name| name.to_owned()).collect();
        self
    }
}

/// Parameters from `(name, context type)` pairs, in the order given.
#[cfg(test)]
pub(crate) fn parameters(declared: &[(&str, &str)]) -> Vec<Parameter> {
    declared
        .iter()
        .map(|&(name, declared_type)| Parameter {
            name: name.to_owned(),
            context_type: context_type(declared_type),
        })
        .collect()
}

/// An instance of `node_type`, with `bindings` given as `(parameter, source
/// instance)` pairs.
#[cfg(test)]
pub(crate) fn instance(name: &str, node_type: &str, bindings: &[(&str, &str)]) -> NodeInstance {
    NodeInstance {
        name: name.to_owned(),
        node_type: node_type.to_owned(),
        bindings: bindings
            .iter()
            .map(|&(parameter, source)| Binding {
                parameter: parameter.to_owned(),
                source: source.to_owned(),
                input: None,
                first: None,
                otherwise: None,
                each: false,
                failed: None,
                failure: false,
                alternatives: Vec::new(),
                label: None,
                rounds: None,
                argument: false,
                most: None,
                goes_on: Vec::new(),
                ending: None,
            })
            .collect(),
        calls: Vec::new(),
        uses: Vec::new(),
        withheld: Vec::new(),
        branches: Vec::new(),
        failed: None,
        label: None,
        default: None,
        after: Vec::new(),
    }
}

#[cfg(test)]
impl NodeInstance {
    /// The same instance, also binding `parameter` to the output of `source`.
    pub(crate) fn bound(mut self, parameter: &str, source: &str) -> Self {
        let own = instance("", "", &[(parameter, source)]);
        self.bindings.extend(own.bindings);
        self
    }

    /// The same instance, its binding of `parameter` taken where its source ended at `ending`.
    /// Panics when nothing binds `parameter`.
    pub(crate) fn input_ending(mut self, parameter: &str, ending: &str) -> Self {
        let mut bindings = self.bindings.iter_mut();
        let own = bindings.find(|binding| binding.parameter == parameter);
        own.expect("a binding the instance has names an ending")
            .ending = Some(ending.to_owned());
        self
    }

    /// The same instance, also binding `parameter` to the input `input` of the
    /// instance `source`.
    pub(crate) fn taking(mut self, parameter: &str, source: &str, input: &str) -> Self {
        self.bindings.push(Binding {
            parameter: parameter.to_owned(),
            source: source.to_owned(),
            input: Some(input.to_owned()),
            first: None,
            otherwise: None,
            each: false,
            failed: None,
            failure: false,
            alternatives: Vec::new(),
            label: None,
            rounds: None,
            argument: false,
            most: None,
            goes_on: Vec::new(),
            ending: None,
        });
        self
    }

    /// The same instance, binding `parameter` to what `source` makes ending at `ending`.
    pub(crate) fn at_ending(mut self, parameter: &str, source: &str, ending: &str) -> Self {
        self.bindings.push(Binding {
            parameter: parameter.to_owned(),
            source: source.to_owned(),
            input: None,
            first: None,
            otherwise: None,
            each: false,
            failed: None,
            failure: false,
            alternatives: Vec::new(),
            label: None,
            rounds: None,
            argument: false,
            most: None,
            goes_on: Vec::new(),
            ending: Some(ending.to_owned()),
        });
        self
    }

    /// The same instance, its binding of `parameter` declaring `text` as its
    /// first context. Panics when nothing binds `parameter`.
    pub(crate) fn first(mut self, parameter: &str, text: &str) -> Self {
        let binding = self
            .bindings
            .iter_mut()
            .find(|binding| binding.parameter == parameter)
            .expect("a first context is declared on a binding the instance has");
        binding.first = Some(text.to_owned());
        self
    }

    /// The same instance, its binding of `parameter` declaring `text` as what is read on a pass its
    /// source is not made on. Panics when nothing binds `parameter`.
    pub(crate) fn otherwise(mut self, parameter: &str, text: &str) -> Self {
        let binding = self
            .bindings
            .iter_mut()
            .find(|binding| binding.parameter == parameter)
            .expect("what is read otherwise is declared on a binding the instance has");
        binding.otherwise = Some(text.to_owned());
        self
    }

    /// The same instance, its binding of `parameter` taking what it carries part
    /// by part. Panics when nothing binds `parameter`.
    pub(crate) fn each(mut self, parameter: &str) -> Self {
        let binding = self
            .bindings
            .iter_mut()
            .find(|binding| binding.parameter == parameter)
            .expect("a binding the instance has takes its parts");
        binding.each = true;
        self
    }

    /// The same instance, its binding of `parameter` taking what it carries part by part, the
    /// list going on at `endings`. Panics when nothing binds `parameter`.
    pub(crate) fn going_on(self, parameter: &str, endings: &[&str]) -> Self {
        let mut taking = self.each(parameter);
        let binding = taking.bindings.iter_mut().find(|binding| binding.each);
        let named = endings.iter().map(|&ending| ending.to_owned());
        binding.expect("just made to take its parts").goes_on = named.collect();
        taking
    }

    /// The same instance, its binding of `parameter` taking the first `most` parts of what it
    /// carries. Panics when nothing binds `parameter`.
    pub(crate) fn at_most(self, parameter: &str, most: u64) -> Self {
        let mut taking = self.each(parameter);
        let binding = taking.bindings.iter_mut().find(|binding| binding.each);
        binding.expect("just made to take its parts").most = Some(most);
        taking
    }

    /// The same instance, its binding of `parameter` taking a failed part as a part of
    /// `failed`. Panics when nothing binds `parameter`.
    pub(crate) fn failing(mut self, parameter: &str, failed: &str) -> Self {
        let binding = self
            .bindings
            .iter_mut()
            .find(|binding| binding.parameter == parameter)
            .expect("a binding the instance has takes its failed parts");
        binding.failed = Some(context_type(failed));
        self
    }

    /// The same instance, also binding `parameter` to `sources`, each an instance
    /// and the input of it taken, if any, as alternatives. Panics on none.
    pub(crate) fn either(mut self, parameter: &str, sources: &[(&str, Option<&str>)]) -> Self {
        let mut sources = sources.iter().map(|&(instance, input)| Source {
            instance: instance.to_owned(),
            input: input.map(str::to_owned),
            failure: false,
            ending: None,
        });
        let first = sources.next().expect("a binding names at least one source");
        self.bindings.push(Binding {
            parameter: parameter.to_owned(),
            source: first.instance,
            input: first.input,
            first: None,
            otherwise: None,
            each: false,
            failed: None,
            failure: false,
            alternatives: sources.collect(),
            label: None,
            rounds: None,
            argument: false,
            most: None,
            goes_on: Vec::new(),
            ending: None,
        });
        self
    }

    /// The same instance, a failure of its activation the result of its pass, of `failed`.
    pub(crate) fn failed_as(mut self, failed: &str) -> Self {
        self.failed = Some(context_type(failed));
        self
    }

    /// The same instance, also binding `parameter` to `sources`, each an instance and whether
    /// its failure rather than its output is taken, several as alternatives. Panics on none.
    pub(crate) fn taking_failures(mut self, parameter: &str, sources: &[(&str, bool)]) -> Self {
        let mut sources = sources.iter().map(|&(instance, failure)| Source {
            instance: instance.to_owned(),
            input: None,
            failure,
            ending: None,
        });
        let first = sources.next().expect("a binding names at least one source");
        self.bindings.push(Binding {
            parameter: parameter.to_owned(),
            source: first.instance,
            input: None,
            first: None,
            otherwise: None,
            each: false,
            failed: None,
            failure: first.failure,
            alternatives: sources.collect(),
            label: None,
            rounds: None,
            argument: false,
            most: None,
            goes_on: Vec::new(),
            ending: None,
        });
        self
    }

    /// The same instance, also coming after `instances`, each unlabelled.
    pub(crate) fn coming_after(mut self, instances: &[&str]) -> Self {
        self.after.extend(instances.iter().map(|&instance| After {
            instance: instance.to_owned(),
            ending: None,
            label: None,
        }));
        self
    }

    /// The same instance, also coming after `instance` where it ended at `ending`.
    pub(crate) fn after_ending(mut self, instance: &str, ending: &str) -> Self {
        self.after.push(After {
            instance: instance.to_owned(),
            ending: Some(ending.to_owned()),
            label: None,
        });
        self
    }

    /// The same instance, declaring `branches` as `(name, instances)` pairs.
    pub(crate) fn branching(mut self, branches: &[(&str, &[&str])]) -> Self {
        self.branches = branches
            .iter()
            .map(|&(name, instances)| Branch {
                name: name.to_owned(),
                instances: instances.iter().map(|&name| name.to_owned()).collect(),
            })
            .collect();
        self
    }
}

/// What every definition these builders make is called, and so the name a
/// signature defect about one carries.
#[cfg(test)]
pub(crate) const DEFINITION_NAME: &str = "workflow";

/// A definition of the given types and instances, designating `designated`.
#[cfg(test)]
pub(crate) fn definition(
    node_types: Vec<NodeType>,
    instances: Vec<NodeInstance>,
    designated: &[&str],
) -> WorkflowDefinition {
    WorkflowDefinition {
        name: DEFINITION_NAME.to_owned(),
        node_types,
        instances,
        designated_outputs: designated.iter().map(|&name| name.to_owned()).collect(),
        endings: Vec::new(),
        globals: Vec::new(),
    }
}

/// `workflow` ending at `endings`, each a name and its instance, in place of its output.
#[cfg(test)]
pub(crate) fn ending_at(
    mut workflow: WorkflowDefinition,
    endings: &[(&str, &str)],
) -> WorkflowDefinition {
    workflow.designated_outputs.clear();
    workflow.endings = endings
        .iter()
        .map(|&(name, instance)| Ending {
            name: name.to_owned(),
            instance: instance.to_owned(),
            ending: None,
            branch: None,
            input: None,
            label: None,
        })
        .collect();
    workflow
}

/// `workflow` supplying each global of `globals`, as `(context type, instance)` pairs.
#[cfg(test)]
pub(crate) fn supplying(
    mut workflow: WorkflowDefinition,
    globals: &[(&str, &str)],
) -> WorkflowDefinition {
    workflow.globals = globals
        .iter()
        .map(|&(global, instance)| GlobalSource {
            context_type: context_type(global),
            instance: instance.to_owned(),
        })
        .collect();
    workflow
}

/// `workflow` also ending at `name` where `router` takes `branch`, with its input `input`.
#[cfg(test)]
pub(crate) fn ending_on(
    mut workflow: WorkflowDefinition,
    name: &str,
    router: &str,
    branch: &str,
    input: &str,
) -> WorkflowDefinition {
    workflow.designated_outputs.clear();
    workflow.endings.push(Ending {
        name: name.to_owned(),
        instance: router.to_owned(),
        ending: None,
        branch: Some(EndingBranch {
            branch: branch.to_owned(),
            input: input.to_owned(),
        }),
        input: None,
        label: None,
    });
    workflow
}
