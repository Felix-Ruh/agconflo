//! A run of one workflow definition: what it is started with, how its caller
//! drives it, and the one way it ends. The run decides what may activate and
//! what a node is given; performing the activation is the caller's.

use std::collections::{HashMap, HashSet};
use std::fmt;
use std::marker::PhantomData;

use crate::defect::WiringDefect;
use crate::scheduler::{
    Activation, Gathering, Passes, given_global, next_activation, next_gathering,
};
use crate::workflow::{
    Binding, Branch, GlobalRead, NodeInstance, NodeType, Parameter, WorkflowDefinition,
};
use crate::{Context, ContextId, ContextType, IdSource, SourceExhausted, validate_wiring};

/// The contexts a run is given when it starts, each addressed by the instance
/// and the parameter it fills. Every argument supplied is kept, a second one
/// for the same pair included.
// @Arguments addressed per parameter and all kept,TRACE_RUN_ARGUMENTS,trace,[],[DEC_ARGUMENTS_PER_PARAMETER, NOTE_RUN_VALUES_HOLD_MALFORMED]
#[derive(Clone, Debug, Default)]
pub struct Arguments {
    supplied: Vec<Argument>,
    /// The contexts supplied as globals, each the one its type names.
    globals: Vec<Context>,
}

/// One context supplied for one instance's parameter.
#[derive(Clone, Debug)]
struct Argument {
    instance: String,
    parameter: String,
    context: Context,
}

impl Arguments {
    /// No arguments at all, which is what a workflow binding every parameter is
    /// started with.
    pub fn new() -> Self {
        Self::default()
    }

    /// The same arguments, also supplying `context` for `parameter` of
    /// `instance`.
    pub fn supply(mut self, instance: &str, parameter: &str, context: Context) -> Self {
        self.supplied.push(Argument {
            instance: instance.to_owned(),
            parameter: parameter.to_owned(),
            context,
        });
        self
    }

    /// The same arguments, also supplying `context` as the run's one context of its type for every
    /// instance reading that type as a global.
    // @A global argument named by its context's type,TRACE_RUN_GLOBAL_ARGUMENT,trace,[],[DEC_GLOBAL_FROM_AN_INSTANCE_OR_AN_ARGUMENT, NOTE_RUN_VALUES_HOLD_MALFORMED]
    pub fn supply_global(mut self, context: Context) -> Self {
        self.globals.push(context);
        self
    }

    /// The context supplied as the global `global`, or `None` when none was; the first, when more
    /// than one was, which a run refuses before reading.
    pub(crate) fn global(&self, global: &ContextType) -> Option<&Context> {
        self.globals
            .iter()
            .find(|context| context.declared_type() == global)
    }

    /// Every context supplied as a global, in the order it was supplied.
    pub(crate) fn globals(&self) -> &[Context] {
        &self.globals
    }

    /// The context supplied for that instance's parameter, or `None` when none
    /// was; the first, when more than one was, which a run refuses before reading.
    pub(crate) fn context_for(&self, instance: &str, parameter: &str) -> Option<&Context> {
        self.supplied
            .iter()
            .find(|a| a.instance == instance && a.parameter == parameter)
            .map(|a| &a.context)
    }

    /// How many arguments were supplied for that instance's parameter.
    pub(crate) fn count_for(&self, instance: &str, parameter: &str) -> usize {
        self.supplied
            .iter()
            .filter(|a| a.instance == instance && a.parameter == parameter)
            .count()
    }

    /// Every argument supplied, in the order it was supplied: the instance and
    /// parameter it fills, and the context filling it.
    pub(crate) fn iter(&self) -> impl Iterator<Item = (&str, &str, &Context)> {
        self.supplied
            .iter()
            .map(|a| (a.instance.as_str(), a.parameter.as_str(), &a.context))
    }
}

/// Why a run was not started: about what the caller supplied, known before any
/// instance has been looked at, and none of the four ways a run ends.
// @A refusal before the run starts,TRACE_RUN_START_REFUSAL,trace,[],[DEC_RUN_REFUSED_UNLESS_EVERY_INPUT_GIVEN, DEC_FAILURES_NON_EXHAUSTIVE]
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum StartRefusal {
    /// The workflow carries wiring defects, all of them.
    Wiring(Vec<WiringDefect>),
    /// The workflow's wiring is sound and the parameters nothing binds are not
    /// each filled by exactly one context of their declared type.
    Signature(Vec<SignatureFault>),
    /// Different contexts among the arguments, or among what they were composed
    /// from, share these identifiers, each named once in the order found.
    SharedIdentifiers(Vec<ContextId>),
    /// The identifier source lent to the start had issued every identifier,
    /// and the first contexts the workflow's bindings declare could not be
    /// made.
    SourceExhausted,
}

/// How many things were refused and of which kind, then each of them, but
/// identifiers, which are counted alone.
impl fmt::Display for StartRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fn each<T: fmt::Display>(items: &[T]) -> Vec<String> {
            items.iter().map(ToString::to_string).collect()
        }
        let (what, count, named) = match self {
            Self::Wiring(defects) => ("wiring defect", defects.len(), each(defects)),
            Self::Signature(faults) => ("signature fault", faults.len(), each(faults)),
            Self::SharedIdentifiers(ids) => ("shared identifier", ids.len(), Vec::new()),
            Self::SourceExhausted => {
                return f.write_str(
                    "the identifier source has issued every identifier, so no first context can be made",
                );
            }
        };
        write!(f, "the workflow carries {count} {what}")?;
        if count != 1 {
            write!(f, "s")?;
        }
        if !named.is_empty() {
            write!(f, ": {}", named.join("; "))?;
        }
        Ok(())
    }
}

impl std::error::Error for StartRefusal {}

/// One thing wrong with what a run was started with, rather than with the
/// workflow itself, naming the instance and the parameter it concerns.
// @A signature fault as values,TRACE_RUN_SIGNATURE_FAULT,trace,[],[DEC_ARGUMENTS_PER_PARAMETER, DEC_FAILURES_NON_EXHAUSTIVE]
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum SignatureFault {
    /// A parameter nothing binds that no argument fills.
    ParameterUnfilled {
        /// The instance whose parameter is unfilled.
        instance: String,
        /// The parameter no argument filled.
        parameter: String,
        /// The context type it is declared for.
        expected: ContextType,
    },
    /// An argument whose context type is not the one the parameter is declared
    /// for.
    ArgumentTypeDisagrees {
        /// The instance the argument was addressed to.
        instance: String,
        /// The parameter it fills.
        parameter: String,
        /// The context type the declaration names.
        expected: ContextType,
        /// The context type the argument actually carries.
        supplied: ContextType,
    },
    /// A parameter given more than one argument.
    ParameterSuppliedTwice {
        /// The instance whose parameter was supplied twice.
        instance: String,
        /// The parameter with two arguments.
        parameter: String,
    },
    /// An argument addressed to an instance the workflow does not carry, or to
    /// a parameter its node type does not declare.
    ArgumentMatchesNothing {
        /// The instance the argument named.
        instance: String,
        /// The parameter it named.
        parameter: String,
    },
    /// The argument of a parameter taken part by part is no list of that parameter's type.
    // @An argument that is no list as values,TRACE_RUN_ARGUMENT_LIST,trace,[],[DEC_ARGUMENT_TAKEN_PART_BY_PART]
    ArgumentNotAList {
        /// The instance.
        instance: String,
        /// The parameter.
        parameter: String,
        /// The type each part has to be of.
        expected: ContextType,
        /// The type of the first part of another, or `None` for a text, which has no parts.
        part: Option<ContextType>,
    },
    /// A global the workflow reads that no instance of it supplies and no argument gives.
    // @A global not given or given amiss as values,TRACE_RUN_GLOBAL_FAULT,trace,[],[DEC_GLOBAL_FROM_AN_INSTANCE_OR_AN_ARGUMENT]
    GlobalUnfilled(GlobalRead),
    /// A global given more than one argument.
    GlobalSuppliedTwice {
        /// The global.
        global: ContextType,
    },
    /// An argument given as a global that nothing in the workflow reads.
    GlobalMatchesNothing {
        /// The type it was given as.
        global: ContextType,
    },
    /// An argument given as a global that an instance of the workflow supplies.
    GlobalSuppliedByInstance {
        /// The global.
        global: ContextType,
        /// The instance supplying it.
        instance: String,
    },
}

impl fmt::Display for SignatureFault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ParameterUnfilled {
                instance,
                parameter,
                expected,
            } => write!(
                f,
                "{instance}.{parameter} is declared for {} and no argument fills it",
                expected.as_str()
            ),
            Self::ArgumentTypeDisagrees {
                instance,
                parameter,
                expected,
                supplied,
            } => write!(
                f,
                "{instance}.{parameter} is declared for {} and was given {}",
                expected.as_str(),
                supplied.as_str()
            ),
            Self::ParameterSuppliedTwice {
                instance,
                parameter,
            } => write!(f, "{instance}.{parameter} was given more than one argument"),
            Self::ArgumentMatchesNothing {
                instance,
                parameter,
            } => write!(
                f,
                "{instance}.{parameter} is not a parameter of this workflow"
            ),
            Self::ArgumentNotAList {
                instance,
                parameter,
                expected,
                part,
            } => {
                write!(
                    f,
                    "{instance}.{parameter} takes its argument part by part, as a list of {}, and was given ",
                    expected.as_str()
                )?;
                match part {
                    None => f.write_str("a text, which has no parts"),
                    Some(part) => write!(f, "a list with a part of the type {}", part.as_str()),
                }
            }
            Self::GlobalUnfilled(read) => {
                write!(
                    f,
                    "{read}, is supplied by no instance and no argument gives it"
                )
            }
            Self::GlobalSuppliedTwice { global } => write!(
                f,
                "the global {} was given more than one argument",
                global.as_str()
            ),
            Self::GlobalMatchesNothing { global } => write!(
                f,
                "the global {} was given as an argument, and nothing in this workflow reads it",
                global.as_str()
            ),
            Self::GlobalSuppliedByInstance { global, instance } => write!(
                f,
                "the global {} was given as an argument, and {instance} supplies it",
                global.as_str()
            ),
        }
    }
}

impl std::error::Error for SignatureFault {}

/// Every way the arguments fail to fill each parameter nothing binds and give each global exactly
/// once, every one looked at: parameters in the definition's order, then arguments that matched
/// nothing in the order supplied, a parameter a binding fills among them, then the globals.
// @A run whose inputs are not each given does not start,IMPL_RUN_SIGNATURE,impl,[CREQ_RUN_REFUSES_UNFILLED_SIGNATURE],[DEC_SIGNATURE_WITH_ENDINGS, DEC_FIRST_CONTEXT_DECLARED]
fn signature_faults(definition: &WorkflowDefinition, arguments: &Arguments) -> Vec<SignatureFault> {
    let mut faults = Vec::new();
    let mut matched: Vec<(&str, &str)> = Vec::new();

    for node in &definition.instances {
        let Some(declared) = definition
            .node_types
            .iter()
            .find(|declared| declared.name == node.node_type)
        else {
            continue;
        };

        for parameter in &declared.required {
            if node.wired(&parameter.name).is_some() {
                continue;
            }
            matched.push((&node.name, &parameter.name));
            let supplied = arguments.count_for(&node.name, &parameter.name);

            if supplied > 1 {
                faults.push(SignatureFault::ParameterSuppliedTwice {
                    instance: node.name.clone(),
                    parameter: parameter.name.clone(),
                });
                continue;
            }

            match arguments.context_for(&node.name, &parameter.name) {
                Some(context) if context.declared_type() != &parameter.context_type => {
                    faults.push(SignatureFault::ArgumentTypeDisagrees {
                        instance: node.name.clone(),
                        parameter: parameter.name.clone(),
                        expected: parameter.context_type.clone(),
                        supplied: context.declared_type().clone(),
                    });
                }
                Some(context) => {
                    faults.extend(argument_not_a_list(node, parameter, context));
                }
                None => faults.push(SignatureFault::ParameterUnfilled {
                    instance: node.name.clone(),
                    parameter: parameter.name.clone(),
                    expected: parameter.context_type.clone(),
                }),
            }
        }
    }

    for (instance, parameter, _) in arguments.iter() {
        if !matched.contains(&(instance, parameter)) {
            faults.push(SignatureFault::ArgumentMatchesNothing {
                instance: instance.to_owned(),
                parameter: parameter.to_owned(),
            });
        }
    }

    global_faults(definition, arguments, &mut faults);
    faults
}

/// The fault of `context`, given for `parameter` of `node`, where that takes its argument part by
/// part: a text, or a composition with a part of another type. `None` for any other parameter.
// @An argument taken part by part refused unless it is a list,IMPL_RUN_ARGUMENT_LIST,impl,[CREQ_RUN_REFUSES_ARGUMENT_NOT_A_LIST],[DEC_ARGUMENT_TAKEN_PART_BY_PART, DEC_EACH_TAKES_PARTS_OF_ITS_TYPE]
fn argument_not_a_list(
    node: &NodeInstance,
    parameter: &Parameter,
    context: &Context,
) -> Option<SignatureFault> {
    let mut bindings = node.bindings.iter();
    bindings.find(|binding| binding.each && binding.parameter == parameter.name)?;
    let part = match context.separator() {
        None => None,
        Some(_) => {
            let mut parts = context.parts().iter();
            Some(parts.find(|part| *part.declared_type() != parameter.context_type)?)
        }
    };
    Some(SignatureFault::ArgumentNotAList {
        instance: node.name.clone(),
        parameter: parameter.name.clone(),
        expected: parameter.context_type.clone(),
        part: part.map(|part| part.declared_type().clone()),
    })
}

/// Every way the arguments fail to give each global no instance supplies exactly once: each not
/// given, in the order read, then each given that is not needed or given again, once for each.
// @A run not given each global it needs does not start,IMPL_RUN_GLOBAL_SIGNATURE,impl,[CREQ_RUN_REFUSES_UNGIVEN_GLOBAL],[DEC_GLOBAL_FROM_AN_INSTANCE_OR_AN_ARGUMENT]
fn global_faults(
    definition: &WorkflowDefinition,
    arguments: &Arguments,
    faults: &mut Vec<SignatureFault>,
) {
    let read = definition.globals_read();
    for global in definition.globals_needed() {
        if arguments.global(&global.context_type).is_none() {
            faults.push(SignatureFault::GlobalUnfilled(global));
        }
    }
    let mut seen: Vec<&ContextType> = Vec::new();
    for context in arguments.globals() {
        let global = context.declared_type();
        let times = seen.iter().filter(|earlier| **earlier == global).count();
        seen.push(global);
        if times == 1 {
            faults.push(SignatureFault::GlobalSuppliedTwice {
                global: global.clone(),
            });
        }
        if times > 0 {
            continue;
        }
        if let Some(instance) = definition.supplier_of(global) {
            faults.push(SignatureFault::GlobalSuppliedByInstance {
                global: global.clone(),
                instance: instance.to_owned(),
            });
        } else if !read.iter().any(|read| read.context_type == *global) {
            faults.push(SignatureFault::GlobalMatchesNothing {
                global: global.clone(),
            });
        }
    }
}

/// Each context a binding declares as a text, with its instance and parameter.
pub(crate) type Texts = Vec<(String, String, Context)>;

/// The text each binding of `definition` declares, as `text` finds it, with its
/// instance and parameter, in the definition's order, and the type its
/// parameter is declared for. Asked only of a definition whose wiring is sound.
pub(crate) fn declared_texts(
    definition: &WorkflowDefinition,
    text: fn(&Binding) -> Option<&String>,
) -> Vec<(&str, &str, ContextType, &str)> {
    let mut declared = Vec::new();
    for node in &definition.instances {
        let Some(node_type) = definition
            .node_types
            .iter()
            .find(|declared| declared.name == node.node_type)
        else {
            continue;
        };
        for binding in &node.bindings {
            let (Some(text), Some(parameter)) = (
                text(binding),
                node_type
                    .required
                    .iter()
                    .find(|parameter| parameter.name == binding.parameter),
            ) else {
                continue;
            };
            declared.push((
                node.name.as_str(),
                binding.parameter.as_str(),
                parameter.context_type.clone(),
                text.as_str(),
            ));
        }
    }
    declared
}

/// A context of the text each binding of `definition` declares, as `text` finds it, made from
/// `source`, with its instance and parameter, in the definition's order.
// @First contexts and what is read otherwise made when a run starts,IMPL_RUN_MAKES_FIRSTS,impl,[CREQ_RUN_HOLDS_DECLARED_FIRST, CREQ_RUN_HOLDS_OTHERWISE],[DEC_FIRST_CONTEXT_DECLARED, DEC_OTHERWISE_RECORDED_AS_A_FIRST]
fn made_texts(
    definition: &WorkflowDefinition,
    text: fn(&Binding) -> Option<&String>,
    source: &mut IdSource,
) -> Result<Texts, StartRefusal> {
    declared_texts(definition, text)
        .into_iter()
        .map(|(instance, parameter, context_type, text)| {
            Context::text(source, context_type, text)
                .map(|context| (instance.to_owned(), parameter.to_owned(), context))
                .map_err(|_| StartRefusal::SourceExhausted)
        })
        .collect()
}

/// Everything the contexts a run starts holding hold - its arguments, then
/// its first contexts - or every identifier that different contexts among them
/// share, each named once.
// @Arguments hold one context per identifier,IMPL_RUN_HELD_ARGUMENTS,impl,[CREQ_RUN_REFUSES_SHARED_ARGUMENT_IDENTIFIER, CREQ_RUN_HOLDS_DECLARED_FIRST],[DEC_FIRST_CONTEXT_DECLARED]
fn held_from_the_start<'c>(
    started: impl Iterator<Item = &'c Context>,
) -> Result<HashMap<ContextId, Context>, Vec<ContextId>> {
    let mut held = HashMap::new();
    let mut shared: Vec<ContextId> = Vec::new();
    for argument in started {
        let (brought, found) = brought_in(&[&held], argument);
        held.extend(brought);
        for id in found {
            if !shared.contains(&id) {
                shared.push(id);
            }
        }
    }
    if shared.is_empty() {
        Ok(held)
    } else {
        Err(shared)
    }
}

/// What `context` would bring into a run holding `known` - the run's own
/// contexts and those of each activation in progress: every context reachable
/// from it, itself included, that none of them holds - and every identifier
/// under which it reaches a context other than the one they, or an earlier step
/// of the same walk, have under that identifier. A held context reached again is
/// the very context held, and the walk stops there; it keeps a stack of its own.
// @A second context under a held identifier is found,IMPL_RUN_BROUGHT_IN,impl,[CREQ_RUN_REFUSES_SHARED_ARGUMENT_IDENTIFIER, CREQ_RUN_REFUSES_SHARED_OUTPUT_IDENTIFIER],[DEC_COMPOSITION_BY_REFERENCE, DEC_IDENTIFIER_NAMES_ONE_CONTEXT, NOTE_CONTEXT_NO_RECURSION]
fn brought_in(
    known: &[&HashMap<ContextId, Context>],
    context: &Context,
) -> (HashMap<ContextId, Context>, Vec<ContextId>) {
    let mut brought: HashMap<ContextId, Context> = HashMap::new();
    let mut shared = Vec::new();
    let mut pending = vec![context];
    while let Some(reached) = pending.pop() {
        match known
            .iter()
            .find_map(|held| held.get(&reached.id()))
            .or_else(|| brought.get(&reached.id()))
        {
            Some(known) if known.is(reached) => {}
            Some(_) => {
                if !shared.contains(&reached.id()) {
                    shared.push(reached.id());
                }
            }
            None => {
                brought.insert(reached.id(), reached.clone());
                pending.extend(reached.parts());
            }
        }
    }
    (brought, shared)
}

/// Every way `call` misses the declaration of the node type it calls: each input
/// in the order given, then each required parameter it leaves unfilled.
fn call_faults(declared: &NodeType, call: &Call) -> Vec<CallFault> {
    let mut faults = Vec::new();
    let mut filled = HashSet::new();
    for (parameter, given) in &call.inputs {
        if !filled.insert(parameter.as_str()) {
            faults.push(CallFault::FilledTwice {
                parameter: parameter.clone(),
            });
            continue;
        }
        let declaration = declared
            .required
            .iter()
            .find(|declaration| declaration.name == *parameter);
        match declaration {
            None => faults.push(CallFault::UndeclaredParameter {
                parameter: parameter.clone(),
            }),
            Some(declaration) if declaration.context_type != *given.declared_type() => {
                faults.push(CallFault::WrongType {
                    parameter: parameter.clone(),
                    declared: declaration.context_type.clone(),
                    given: given.declared_type().clone(),
                });
            }
            Some(_) => {}
        }
    }
    for required in &declared.required {
        if !filled.contains(required.name.as_str()) {
            faults.push(CallFault::RequiredUnfilled {
                parameter: required.name.clone(),
            });
        }
    }
    faults
}

/// Reporting an outcome when the run had offered no activation, so there is no
/// instance to file it against.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NothingOutstanding;

impl fmt::Display for NothingOutstanding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("no activation is outstanding")
    }
}

impl std::error::Error for NothingOutstanding {}

/// Why an output reported for an activation was not accepted. Refusing an
/// output ends nothing: the activation stays outstanding, counted once.
// @A refused output leaves its activation outstanding,TRACE_RUN_OUTPUT_REFUSAL,trace,[],[DEC_REFUSED_OUTPUT_OUTSTANDING, DEC_FAILURES_NON_EXHAUSTIVE]
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum OutputRefusal {
    /// No activation was outstanding, so there is no instance the output could
    /// be filed against.
    NothingOutstanding,
    /// The output is not of the type the activation's node type declares.
    UndeclaredType {
        /// The instance the output was reported for.
        instance: String,
        /// The output type its node type declares.
        declared: ContextType,
        /// The type the reported output carries.
        reported: ContextType,
    },
    /// The output carries an identifier the run already holds, or that the
    /// activation waiting on this one's call holds.
    IdentifierHeld {
        /// The instance the output was reported for.
        instance: String,
        /// The identifier the run already holds.
        id: ContextId,
    },
    /// A context the output was composed from carries an identifier the run,
    /// or the output itself, holds for a different context.
    IdentifierShared {
        /// The instance the output was reported for.
        instance: String,
        /// The first identifier found shared.
        id: ContextId,
    },
    /// An output was reported for a router's activation, which produces no
    /// context: what a router is reported as is the instances it named.
    RouterOutput {
        /// The router the output was reported for.
        instance: String,
    },
    /// An output was reported without the ending reached, for an instance whose node type
    /// declares endings, or with one its node type does not declare.
    // @An output's ending checked against its node type's,TRACE_RUN_ENDING_REFUSED,trace,[],[DEC_ENDING_A_BRANCH_OF_ITS_INSTANCE]
    EndingUnfit {
        /// The instance the output was reported for.
        instance: String,
        /// The ending reported, if one was.
        reported: Option<String>,
        /// The endings its node type declares, in their order.
        declared: Vec<String>,
    },
    /// Instances to go on to were named for an activation that is not a
    /// router's own.
    NotARouter {
        /// The instance the names were reported for.
        instance: String,
    },
    /// A router named an instance that no edge out of it enters.
    NoEdgeTo {
        /// The router.
        instance: String,
        /// The instance it named.
        named: String,
    },
    /// A router named a branch its instance does not declare.
    // @A branch named that is not declared refused,TRACE_RUN_NO_SUCH_BRANCH,trace,[],[DEC_BRANCH_TAKEN_BY_ITS_NAME]
    NoSuchBranch {
        /// The router.
        instance: String,
        /// The branch it named.
        named: String,
        /// The branches its instance declares.
        branches: Vec<Branch>,
    },
    /// A router named instances that are not the instances of any one branch
    /// its instance declares, or named none where more than one branch does.
    NotABranch {
        /// The router.
        instance: String,
        /// The instances it named, in the order named.
        named: Vec<String>,
        /// The branches its instance declares.
        branches: Vec<Branch>,
    },
    /// An instance takes the output part by part, and it is a text, which has
    /// no part.
    // @An output taken part by part that is no list of its parameter's type refused,TRACE_RUN_NOT_A_LIST,trace,[],[DEC_EACH_TAKES_PARTS_OF_ITS_TYPE]
    NotAList {
        /// The instance the output was reported for.
        instance: String,
        /// The instance taking it part by part.
        reader: String,
        /// The parameter of that instance it fills.
        parameter: String,
    },
    /// An instance takes the output part by part, and it holds a part of
    /// another type than that instance's parameter.
    PartNotOfItsType {
        /// The instance the output was reported for.
        instance: String,
        /// The instance taking it part by part.
        reader: String,
        /// The parameter of that instance it fills.
        parameter: String,
        /// The first part of another type.
        part: ContextId,
    },
}

impl fmt::Display for OutputRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NothingOutstanding => NothingOutstanding.fmt(f),
            Self::UndeclaredType {
                instance,
                declared,
                reported,
            } => write!(
                f,
                "{instance} is declared to produce {} and was reported producing {}",
                declared.as_str(),
                reported.as_str()
            ),
            Self::IdentifierHeld { instance, id } => write!(
                f,
                "{instance} was reported producing {id:?}, which the run already holds"
            ),
            Self::IdentifierShared { instance, id } => write!(
                f,
                "{instance} was reported producing a context composed of a second context under {id:?}"
            ),
            Self::RouterOutput { instance } => write!(
                f,
                "{instance} is a router, which produces no context, and an output was reported for it; report the instances it names instead"
            ),
            Self::EndingUnfit {
                instance,
                reported,
                declared,
            } => {
                let reached = match reported {
                    Some(ending) => format!("at '{ending}'"),
                    None => "at none of its endings".to_owned(),
                };
                let declared = if declared.is_empty() {
                    "no endings".to_owned()
                } else {
                    format!("the endings '{}'", declared.join("', '"))
                };
                write!(
                    f,
                    "{instance} was reported ending {reached}, and its node type declares {declared}"
                )
            }
            Self::NotARouter { instance } => write!(
                f,
                "{instance} was reported naming instances to go on to, and its activation is not a router's own"
            ),
            Self::NoEdgeTo { instance, named } => {
                write!(
                    f,
                    "{instance} named {named}, which no edge out of it enters"
                )
            }
            Self::NotABranch {
                instance,
                named,
                branches,
            } => {
                let declared = declared_branches(branches);
                if named.is_empty() {
                    return write!(
                        f,
                        "{instance} named no instance, and more than one of its branches names none; name the branch it takes: {declared}"
                    );
                }
                write!(
                    f,
                    "{instance} named {}, which is not one of its branches: {declared}",
                    named.join(", ")
                )
            }
            Self::NoSuchBranch {
                instance,
                named,
                branches,
            } => write!(
                f,
                "{instance} named the branch {named}, which is not one of its branches: {}",
                declared_branches(branches)
            ),
            Self::NotAList {
                instance,
                reader,
                parameter,
            } => write!(
                f,
                "{instance} was reported producing a text, which {reader} takes part by part for {parameter} and which has no part: a list is a composition of its items"
            ),
            Self::PartNotOfItsType {
                instance,
                reader,
                parameter,
                part: id,
            } => write!(
                f,
                "{instance} was reported producing a list holding {id:?}, which is not of the type {reader} takes part by part for {parameter}"
            ),
        }
    }
}

impl std::error::Error for OutputRefusal {}

/// `branches` as a refusal lists them: each name with the instances it names.
fn declared_branches(branches: &[Branch]) -> String {
    let named = |branch: &Branch| match branch.instances.as_slice() {
        [] => format!("{}, naming no instance", branch.name),
        instances => format!("{} = {}", branch.name, instances.join(", ")),
    };
    branches.iter().map(named).collect::<Vec<_>>().join("; ")
}

/// One call a model made during an activation, as the activation's performer
/// reports it: the provider's identifier for it, the node type called, and a
/// context for each parameter the call fills. Built with [`Call::new`] and
/// [`Call::input`], it holds any shape a model can send, and is checked only
/// when it is reported.
// @A call holding any shape a model sends,TRACE_RUN_CALL_VALUE,trace,[],[DEC_CALL_CARRIES_STRING_VALUES, NOTE_RUN_VALUES_HOLD_MALFORMED]
#[derive(Clone, Debug)]
pub struct Call {
    id: String,
    node_type: String,
    inputs: Vec<(String, Context)>,
    by_script: bool,
}

/// One call a script made in the activation outstanding, and what it was given back, if it was.
// @A script's call beside what it was given back,TRACE_RUN_USED_VALUE,trace,[],[DEC_SCRIPT_CALL_IS_AN_ACTIVATION]
#[derive(Clone, Debug)]
pub struct Used {
    call: Call,
    given_back: Option<(Context, Option<String>)>,
}

impl Used {
    /// The call, as the script made it.
    pub fn call(&self) -> &Call {
        &self.call
    }

    /// The output it was given back with the ending reached, where its node type declares
    /// endings; `None` while it is performed.
    pub fn given_back(&self) -> Option<(&Context, Option<&str>)> {
        self.given_back
            .as_ref()
            .map(|(output, ending)| (output, ending.as_deref()))
    }
}

impl Call {
    /// A call, with the provider's identifier `id`, to `node_type`, filling no
    /// parameter yet.
    pub fn new(id: &str, node_type: &str) -> Self {
        Self {
            id: id.to_owned(),
            node_type: node_type.to_owned(),
            inputs: Vec::new(),
            by_script: false,
        }
    }

    /// The same call, made by the activation's script itself and not by a model.
    pub fn by_the_script(mut self) -> Self {
        self.by_script = true;
        self
    }

    /// Whether the activation's script made the call itself.
    pub fn made_by_script(&self) -> bool {
        self.by_script
    }

    /// The same call, also giving `context` for `parameter`.
    pub fn input(mut self, parameter: &str, context: Context) -> Self {
        self.inputs.push((parameter.to_owned(), context));
        self
    }

    /// The provider's identifier for this call, as it issued it.
    pub fn id(&self) -> &str {
        &self.id
    }

    /// The node type called.
    pub fn node_type(&self) -> &str {
        &self.node_type
    }

    /// Each parameter the call fills, with its context, in the order given.
    pub fn inputs(&self) -> &[(String, Context)] {
        &self.inputs
    }
}

/// One call a model made that its activation's performer refused, as the model
/// made it: the provider's identifier, the node type it named, a context holding
/// its arguments as the provider gave them, and the context it was answered with.
// @A refused call as the model made it,TRACE_RUN_REFUSED_CALL_VALUE,trace,[],[DEC_RECORD_HOLDS_REFUSED_CALLS]
#[derive(Clone, Debug)]
pub struct RefusedCall {
    id: String,
    node_type: String,
    arguments: Context,
    answer: Context,
}

impl RefusedCall {
    /// A refused call, with the provider's identifier `id`, to `node_type`, its
    /// arguments held in `arguments`, answered with `answer`.
    pub fn new(id: &str, node_type: &str, arguments: Context, answer: Context) -> Self {
        Self {
            id: id.to_owned(),
            node_type: node_type.to_owned(),
            arguments,
            answer,
        }
    }

    /// The provider's identifier for this call, as it issued it.
    pub fn id(&self) -> &str {
        &self.id
    }

    /// The node type the model named.
    pub fn node_type(&self) -> &str {
        &self.node_type
    }

    /// The call's arguments as the provider gave them.
    pub fn arguments(&self) -> &Context {
        &self.arguments
    }

    /// What the call was answered with in place of an output.
    pub fn answer(&self) -> &Context {
        &self.answer
    }
}

/// What an activation's performer sent out and got back: the offer and the
/// window a model call was made with, the answer, the calls the answer made,
/// each whole - the provider's identifier, the node type and the contexts it was
/// made with - and the calls of it that were refused.
// @An exchange of contexts,TRACE_RUN_EXCHANGE_VALUE,trace,[],[DEC_RECORD_HOLDS_EXCHANGES, DEC_RECORD_HOLDS_REFUSED_CALLS, DEC_RECORD_HOLDS_REASONING_AND_TIME]
#[derive(Clone, Debug)]
pub struct Exchange {
    offer: Vec<Context>,
    window: Context,
    answer: Context,
    calls: Vec<Call>,
    refused: Vec<RefusedCall>,
    role: Option<String>,
    model: Option<String>,
    outgrown: Vec<String>,
    tokens: Option<Tokens>,
    reasoning: Option<String>,
    milliseconds: Option<u64>,
}

/// The tokens a provider reported a model call took: those it read, and those
/// it wrote.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tokens {
    /// The tokens of the request.
    pub input: u64,
    /// The tokens of the answer.
    pub output: u64,
}

impl Exchange {
    /// An exchange that sent `window`, offering nothing, and got `answer` back,
    /// making no call.
    pub fn new(window: Context, answer: Context) -> Self {
        Self {
            offer: Vec::new(),
            window,
            answer,
            calls: Vec::new(),
            refused: Vec::new(),
            role: None,
            model: None,
            outgrown: Vec::new(),
            tokens: None,
            reasoning: None,
            milliseconds: None,
        }
    }

    /// The same exchange, made with the model `role` is played by.
    pub fn by(mut self, role: &str) -> Self {
        self.role = Some(role.to_owned());
        self
    }

    /// The same exchange, answered by the model the caller defined as `model`.
    pub fn answered_by(mut self, model: &str) -> Self {
        self.model = Some(model.to_owned());
        self
    }

    /// The same exchange, its provider having reported `tokens`.
    pub fn taking(mut self, tokens: Tokens) -> Self {
        self.tokens = Some(tokens);
        self
    }

    /// The role whose model the exchange was made with, if it is known.
    pub fn role(&self) -> Option<&str> {
        self.role.as_deref()
    }

    /// The name of the model that answered it, if it is known.
    pub fn model(&self) -> Option<&str> {
        self.model.as_deref()
    }

    /// The same exchange, its request first refused as too long by the model
    /// the caller defined as `model`, after any refusing it before.
    pub fn outgrowing(mut self, model: &str) -> Self {
        self.outgrown.push(model.to_owned());
        self
    }

    /// The models that refused its request as too long, in order.
    pub fn outgrown(&self) -> &[String] {
        &self.outgrown
    }

    /// The tokens its provider reported, if it reported them.
    pub fn tokens(&self) -> Option<Tokens> {
        self.tokens
    }

    /// The same exchange, its provider having sent `reasoning` beside the answer.
    pub fn thinking(mut self, reasoning: &str) -> Self {
        self.reasoning = Some(reasoning.to_owned());
        self
    }

    /// The reasoning its provider sent beside the answer, if it sent any.
    pub fn reasoning(&self) -> Option<&str> {
        self.reasoning.as_deref()
    }

    /// The same exchange, the request that was answered having taken
    /// `milliseconds`.
    pub fn lasting(mut self, milliseconds: u64) -> Self {
        self.milliseconds = Some(milliseconds);
        self
    }

    /// How long the request that was answered took, in milliseconds, if it is
    /// known.
    pub fn milliseconds(&self) -> Option<u64> {
        self.milliseconds
    }

    /// The same exchange, its answer also making `refused`, which was refused.
    pub fn refusing(mut self, refused: RefusedCall) -> Self {
        self.refused.push(refused);
        self
    }

    /// The calls of the answer that were refused, in the order it made them.
    pub fn refused(&self) -> &[RefusedCall] {
        &self.refused
    }

    /// The same exchange, having offered `offer` as well.
    pub fn offering(mut self, offer: Vec<Context>) -> Self {
        self.offer = offer;
        self
    }

    /// The same exchange, its answer also making `call`.
    pub fn calling(mut self, call: Call) -> Self {
        self.calls.push(call);
        self
    }

    /// What was offered with the window, one context per thing offered.
    pub fn offer(&self) -> &[Context] {
        &self.offer
    }

    /// The window sent.
    pub fn window(&self) -> &Context {
        &self.window
    }

    /// The answer that came back.
    pub fn answer(&self) -> &Context {
        &self.answer
    }

    /// The calls the answer made, in the order it made them.
    pub fn calls(&self) -> &[Call] {
        &self.calls
    }

    /// Every context the exchange holds: the offer, the window, the answer, then
    /// each call's contexts, then each refused call's arguments and answer.
    fn contexts(&self) -> impl Iterator<Item = &Context> {
        self.offer
            .iter()
            .chain([&self.window, &self.answer])
            .chain(
                self.calls
                    .iter()
                    .flat_map(|call| call.inputs.iter().map(|(_, given)| given)),
            )
            .chain(
                self.refused
                    .iter()
                    .flat_map(|refused| [&refused.arguments, &refused.answer]),
            )
    }
}

/// Why a reported call was not accepted. A refused call is no activation:
/// nothing is offered, the budget is not spent, and the activation that made it
/// stays outstanding.
// @A refused call spends nothing,TRACE_RUN_CALL_REFUSAL,trace,[],[DEC_CALL_IS_AN_ACTIVATION, DEC_FAILURES_NON_EXHAUSTIVE]
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum CallRefusal {
    /// No activation was outstanding, so there is no instance whose calls the
    /// call could be checked against.
    NothingOutstanding,
    /// The outstanding activation's instance does not declare a call to that
    /// node type.
    Undeclared {
        /// The instance whose activation made the call.
        instance: String,
        /// The node type called.
        node_type: String,
    },
    /// The outstanding activation's instance does not name that node type among those its script
    /// may call.
    NotUsed {
        /// The instance whose script made the call.
        instance: String,
        /// The node type called.
        node_type: String,
    },
    /// The outstanding activation is itself a call's, and calls go one deep.
    CalledFromACall {
        /// The instance the calling activation is for.
        instance: String,
        /// The node type called.
        node_type: String,
    },
    /// The call does not fill the node type's parameters as it declares them,
    /// each fault named.
    Unfilled {
        /// The instance whose activation made the call.
        instance: String,
        /// The node type called.
        node_type: String,
        /// Every way the call's inputs miss the declaration, in the order found:
        /// the inputs as given, then the required parameters left unfilled.
        faults: Vec<CallFault>,
    },
    /// A context the call gives shares its identifier with a different context
    /// the run holds.
    IdentifierShared {
        /// The instance whose activation made the call.
        instance: String,
        /// The first identifier found shared.
        id: ContextId,
    },
}

/// One way a call's inputs miss the declaration of the node type called.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum CallFault {
    /// A parameter the node type declares neither as required nor as optional.
    UndeclaredParameter {
        /// The parameter as the call names it.
        parameter: String,
    },
    /// A parameter the call fills more than once.
    FilledTwice {
        /// The parameter.
        parameter: String,
    },
    /// A required parameter the call gives no context for.
    RequiredUnfilled {
        /// The parameter.
        parameter: String,
    },
    /// A parameter given a context of another type than it is declared for.
    WrongType {
        /// The parameter.
        parameter: String,
        /// The type it is declared for.
        declared: ContextType,
        /// The type of the context given.
        given: ContextType,
    },
}

impl CallFault {
    /// The parameter this fault concerns.
    pub fn parameter(&self) -> &str {
        match self {
            Self::UndeclaredParameter { parameter }
            | Self::FilledTwice { parameter }
            | Self::RequiredUnfilled { parameter }
            | Self::WrongType { parameter, .. } => parameter,
        }
    }
}

impl fmt::Display for CallRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NothingOutstanding => NothingOutstanding.fmt(f),
            Self::Undeclared {
                instance,
                node_type,
            } => write!(f, "{instance} does not declare a call to {node_type}"),
            Self::NotUsed {
                instance,
                node_type,
            } => write!(
                f,
                "{instance} does not name {node_type} under uses, so its script may not call it"
            ),
            Self::CalledFromACall {
                instance,
                node_type,
            } => write!(
                f,
                "a call to {node_type} was made by a called node type's activation for {instance}, and calls go one deep"
            ),
            Self::Unfilled {
                instance,
                node_type,
                faults,
            } => {
                let parameters: Vec<&str> = faults.iter().map(CallFault::parameter).collect();
                write!(
                    f,
                    "{instance}'s call to {node_type} does not fill it as declared: {}",
                    parameters.join(", ")
                )
            }
            Self::IdentifierShared { instance, id } => write!(
                f,
                "{instance}'s call gives a second context under {id:?}, which the run holds"
            ),
        }
    }
}

impl std::error::Error for CallRefusal {}

/// Why a reported exchange was not accepted. Nothing of it is held, and the
/// activation stays outstanding.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ExchangeRefusal {
    /// No activation was outstanding to hold it with.
    NothingOutstanding,
    /// A context of the exchange shares its identifier with a different context
    /// the run holds.
    IdentifierShared {
        /// The instance the outstanding activation is for.
        instance: String,
        /// The first identifier found shared.
        id: ContextId,
    },
}

impl fmt::Display for ExchangeRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NothingOutstanding => NothingOutstanding.fmt(f),
            Self::IdentifierShared { instance, id } => write!(
                f,
                "an exchange of {instance} holds a second context under {id:?}, which the run holds"
            ),
        }
    }
}

impl std::error::Error for ExchangeRefusal {}

/// An activation being performed, with what it has brought into the run so far,
/// which becomes the run's when its output is accepted.
#[derive(Clone, Debug)]
struct InProgress {
    activation: Activation,
    exchanges: Vec<Exchange>,
    /// The calls its script made itself, in the order made.
    uses: Vec<Used>,
    contexts: HashMap<ContextId, Context>,
}

impl InProgress {
    fn new(activation: Activation) -> Self {
        Self {
            activation,
            exchanges: Vec::new(),
            uses: Vec::new(),
            contexts: HashMap::new(),
        }
    }
}

/// The one way a run ended: one of four, generic over the caller's own failure
/// type. A caller that reports no failure names [`std::convert::Infallible`].
// @Four endings and a typed failure,TRACE_RUN_ENDING,trace,[],[DEC_RUN_ENDS_ONE_WAY]
#[derive(Clone, Debug)]
pub enum RunEnding<F> {
    /// The designated instance produced, and this is what it produced.
    Completed(Context),
    /// The run completed at one of the endings its workflow names: that ending, and what its
    /// instance produced.
    // @A completion at a named ending,TRACE_RUN_COMPLETED_AT,trace,[],[DEC_RUN_ENDS_AT_A_NAMED_ENDING, DEC_RUN_ENDS_ONE_WAY]
    CompletedAt {
        /// The ending's name.
        ending: String,
        /// What its instance produced.
        result: Context,
    },
    /// The caller reported an activation as failed.
    NodeFailed {
        /// The instance whose activation failed.
        instance: String,
        /// What the caller said went wrong.
        failure: F,
    },
    /// The run had made as many activations as its budget allows.
    BudgetExceeded {
        /// The budget it was held to.
        budget: usize,
    },
    /// Nothing more could activate and the designated instance had produced
    /// nothing.
    Quiescent {
        /// Every instance that never activated, in the order the definition
        /// carries them.
        waiting: Vec<String>,
    },
}

/// What a run has for its caller: one activation to perform, a gathering to
/// compose, or its ending.
#[derive(Clone, Debug)]
pub enum Step<F> {
    /// Perform this activation and report back with [`Run::produced`].
    Activate(Activation),
    /// Compose, with [`Run::gather`], the outputs of every part of a pass of
    /// this instance, which takes a binding part by part.
    // @A gathering handed to the caller to compose,TRACE_RUN_STEP_GATHER,trace,[],[DEC_GATHERING_COMPOSED_BY_THE_CALLER]
    Gather(String),
    /// The run is over, and this is how.
    Ended(RunEnding<F>),
}

/// Why [`Run::gather`] composed nothing. The run is as it was.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatherRefusal {
    /// No gathering was due: the run offers an activation or its ending next.
    NothingDue,
    /// The identifier source lent had issued every identifier it has.
    SourceExhausted,
}

impl fmt::Display for GatherRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NothingDue => f.write_str("no gathering is due"),
            Self::SourceExhausted => SourceExhausted.fmt(f),
        }
    }
}

impl std::error::Error for GatherRefusal {}

/// Why [`Run::fail_item`] took no failure. The run is as it was.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ItemRefusal {
    /// No activation was outstanding.
    NothingOutstanding,
    /// Nothing takes the activation's failure: it was given no item whose binding says what a
    /// failed part is, and its instance declares no failure of its pass.
    NotAnItem {
        /// The instance of the activation.
        instance: String,
    },
    /// The identifier source lent had issued every identifier it has.
    SourceExhausted,
}

impl fmt::Display for ItemRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NothingOutstanding => NothingOutstanding.fmt(f),
            Self::NotAnItem { instance } => write!(
                f,
                "the activation of '{instance}' was given no item whose failure its binding takes, and its instance declares no failure of its own"
            ),
            Self::SourceExhausted => SourceExhausted.fmt(f),
        }
    }
}

impl std::error::Error for ItemRefusal {}

/// A run's state as its record writes it: everything it was started with and
/// everything it has accepted since, and nothing that can be derived from those.
// @A run's state as its record writes it,TRACE_RUN_RECORDED,trace,[],[DEC_RECORD_HOLDS_EXCHANGES]
pub(crate) struct Recorded<'r> {
    /// The budget the run is held to, or `None` for none.
    pub(crate) budget: Option<usize>,
    /// The activations it has spent: its outputs, routes, failures taken and activations let
    /// go, and one more for each activation outstanding or waiting on a call.
    pub(crate) spent: usize,
    /// What it was started with.
    pub(crate) arguments: &'r Arguments,
    /// The first context of each binding declaring one, with its instance and
    /// parameter, in the definition's order.
    pub(crate) firsts: &'r [(String, String, Context)],
    pub(crate) otherwise: &'r [(String, String, Context)],
    /// Every exchange, call, output and route the run accepted, in the order it
    /// accepted them.
    pub(crate) log: &'r [Event],
    /// Every context it holds, each under its identifier: the run's own, and
    /// those of each activation in progress, which are disjoint.
    pub(crate) held: Vec<&'r HashMap<ContextId, Context>>,
}

/// One thing a run accepted, in the order it accepted it, in one list for every
/// kind - what a record writes and a resume replays.
// @One ordered list of what a run accepted,TRACE_RUN_EVENT,trace,[],[DEC_RESUME_REPLAYS_CALLS, NOTE_RUN_ONE_EVENT_LIST]
#[derive(Clone, Debug)]
pub(crate) enum Event {
    /// An exchange held with the activation for `instance` performing `call`,
    /// or its own when `call` is `None`.
    Exchange {
        instance: String,
        performing: Option<String>,
        exchange: Exchange,
    },
    /// A call the activation for `instance` made.
    Call { instance: String, call: Call },
    /// An output accepted for an activation.
    Output {
        activation: Activation,
        output: Context,
        /// The ending it reached, for an instance whose node type declares endings.
        ending: Option<String>,
    },
    /// The instances a router's own activation named, accepted, and the branch taken where it
    /// names no instance.
    Routed {
        activation: Activation,
        route: Vec<String>,
        branch: Option<String>,
    },
    /// The outputs of every part of a pass of `instance`, composed as its output for that pass,
    /// those that ended at an ending its list goes on at apart, by that ending's name, and where
    /// its list was taken short how many parts were taken and how many it has.
    Gathered {
        instance: String,
        output: Context,
        going_on: Vec<(String, Context)>,
        short: Option<(usize, usize)>,
    },
    /// The failure of `activation`, taken as the output of the part it was given or as its pass's
    /// result, and the call whose activation was outstanding beneath it when it failed, if one was.
    Failed {
        activation: Activation,
        performing: Option<String>,
        failure: Context,
    },
    /// The activation numbered `number` let go, for `instance` to be offered another, and the call
    /// whose activation was outstanding beneath it, if one was.
    LetGo {
        instance: String,
        performing: Option<String>,
        number: usize,
    },
    /// Activations the caller spent elsewhere for the activation for
    /// `instance` performing `call`, or its own when `call` is `None`, and the
    /// place the caller named for them.
    Elsewhere {
        instance: String,
        performing: Option<String>,
        activations: usize,
        place: String,
    },
}

/// One run of one workflow definition, which it borrows and never changes.
pub struct Run<'a, F> {
    definition: &'a WorkflowDefinition,
    arguments: Arguments,
    /// The first context of each binding declaring one, with its instance and
    /// parameter, in the definition's order.
    firsts: Texts,
    /// What each binding declaring it reads where its sources are not made, by the same.
    otherwise: Texts,
    /// What each instance has produced, pass by pass, and the passes it runs
    /// on.
    passes: Passes,
    /// Every context the run holds - its arguments, its first contexts, the
    /// outputs it has accepted, and everything any of them was composed from -
    /// each under its identifier.
    held: HashMap<ContextId, Context>,
    /// Every exchange, call, output and route accepted, in the order they were
    /// accepted.
    log: Vec<Event>,
    /// The exchanges each accepted activation made, in the order accepted.
    settled_exchanges: Vec<Vec<Exchange>>,
    /// The activation being performed, with what it has brought in so far.
    outstanding: Option<InProgress>,
    /// The activation whose call is being performed, waiting beneath it.
    suspended: Option<InProgress>,
    /// A call accepted and not yet offered, which the next step offers.
    called: Option<Activation>,
    /// The activations the run may make, or `None` for no count.
    budget: Option<usize>,
    activations: usize,
    failure: PhantomData<fn() -> F>,
}

/// The run's state, requiring nothing of the failure type.
impl<F> fmt::Debug for Run<'_, F> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Run")
            .field("definition", &self.definition.name)
            .field("passes", &self.passes)
            .field(
                "outstanding",
                &self
                    .outstanding
                    .as_ref()
                    .map(|outstanding| outstanding.activation.instance()),
            )
            .field("activations", &self.activations)
            .field("budget", &self.budget)
            .finish()
    }
}

impl<'a, F> Run<'a, F> {
    /// A run of `definition`, or a refusal saying why it cannot be started: the
    /// wiring checked first, refusing on every defect; the signature second, only
    /// when the wiring is sound; then the first context of each binding
    /// declaring one made from `source`, the source the caller makes the run's
    /// contexts from; and the identifiers of the arguments and those first
    /// contexts last, against each other and everything they were composed from.
    // @A run of a defective workflow does not start,IMPL_RUN_REFUSES_DEFECTS,impl,[CREQ_RUN_REFUSES_DEFECTS, CREQ_RUN_REFUSAL_NAMES_EVERY_DEFECT, CREQ_RUN_REFUSES_UNPAIRED],[DEC_RUN_REFUSED_UNLESS_EVERY_INPUT_GIVEN, DEC_NEVER_TOGETHER_IS_WIRING]
    pub fn start(
        definition: &'a WorkflowDefinition,
        arguments: Arguments,
        budget: impl Into<Option<usize>>,
        source: &mut IdSource,
    ) -> Result<Self, StartRefusal> {
        Self::checked(definition, &arguments)?;
        let firsts = made_texts(definition, |binding| binding.first.as_ref(), source)?;
        let otherwise = made_texts(definition, |binding| binding.otherwise.as_ref(), source)?;
        Self::begun(definition, arguments, firsts, otherwise, budget.into())
    }

    /// Nothing, or the refusal of a run of `definition` given `arguments` for
    /// its wiring, then for its signature.
    pub(crate) fn checked(
        definition: &WorkflowDefinition,
        arguments: &Arguments,
    ) -> Result<(), StartRefusal> {
        let defects = validate_wiring(definition);
        if !defects.is_empty() {
            return Err(StartRefusal::Wiring(defects));
        }

        let faults = signature_faults(definition, arguments);
        if !faults.is_empty() {
            return Err(StartRefusal::Signature(faults));
        }
        Ok(())
    }

    /// A run of `definition`, its wiring and signature checked, holding
    /// `arguments` and `firsts`, the first context of each binding declaring
    /// one - or the refusal of its identifiers.
    pub(crate) fn begun(
        definition: &'a WorkflowDefinition,
        arguments: Arguments,
        firsts: Texts,
        otherwise: Texts,
        budget: Option<usize>,
    ) -> Result<Self, StartRefusal> {
        let given = |texts: &Texts| {
            texts
                .iter()
                .map(|(instance, parameter, context)| {
                    ((instance.clone(), parameter.clone()), context.clone())
                })
                .collect()
        };

        let passes = Passes::new(definition, given(&firsts)).reading(given(&otherwise));

        let started = arguments
            .iter()
            .map(|(_, _, context)| context)
            .chain(arguments.globals())
            .chain(
                firsts
                    .iter()
                    .chain(&otherwise)
                    .map(|(_, _, context)| context),
            );
        let held = held_from_the_start(started).map_err(StartRefusal::SharedIdentifiers)?;

        Ok(Self {
            definition,
            passes,
            arguments,
            firsts,
            otherwise,
            held,
            log: Vec::new(),
            settled_exchanges: Vec::new(),
            outstanding: None,
            suspended: None,
            called: None,
            budget,
            activations: 0,
            failure: PhantomData,
        })
    }

    /// What the caller does next, asked in order: completion, the outstanding activation again, a
    /// gathering due unless a call waits, over budget, the call, the scheduler's next activation, or
    /// quiescence. An activation is counted and numbered once when first offered; a gathering never.
    // @Completion then a gathering then the budget then a call then quiescence,IMPL_RUN_STEP,impl,[CREQ_RUN_COMPLETES, CREQ_RUN_STOPS_AT_BUDGET, CREQ_RUN_UNCOUNTED_WITHOUT_A_BUDGET, CREQ_RUN_ENDS_QUIESCENT, CREQ_RUN_CALL_OFFERED, CREQ_RUN_NUMBERS_ACTIVATIONS, CREQ_RUN_GATHERS, CREQ_RUN_GATHERING_UNCOUNTED],[DEC_CALL_IS_AN_ACTIVATION, DEC_INVOKED_RECORD_BESIDE_ITS_STEP, DEC_STEPS_BOUNDED_BY_PRICE_OR_COUNT, DEC_GATHERING_UNCOUNTED]
    pub fn step(&mut self) -> Step<F> {
        if let Some(ending) = self.result() {
            return Step::Ended(ending);
        }

        if let Some(outstanding) = &self.outstanding {
            return Step::Activate(outstanding.activation.clone());
        }

        if self.called.is_none()
            && let Some(gathering) = self.gathering()
        {
            return Step::Gather(gathering.instance);
        }

        if let Some(budget) = self.budget.filter(|&budget| self.activations >= budget) {
            return Step::Ended(RunEnding::BudgetExceeded { budget });
        }

        if let Some(mut called) = self.called.take() {
            self.activations += 1;
            called.number = self.activations;
            self.outstanding = Some(InProgress::new(called.clone()));
            return Step::Activate(called);
        }

        match next_activation(self.definition, &self.arguments, &self.passes) {
            Some(mut activation) => {
                self.activations += 1;
                activation.number = self.activations;
                self.outstanding = Some(InProgress::new(activation.clone()));
                Step::Activate(activation)
            }
            None => Step::Ended(RunEnding::Quiescent {
                waiting: self.never_activated(),
            }),
        }
    }

    /// Report that the outstanding activation failed, which ends the run with the
    /// caller's own failure value and the instance it was reported for. Consumes
    /// the run, so no further activation can be offered. Refused when no
    /// activation is outstanding.
    // @A failed activation ends the run,IMPL_RUN_FAILED,impl,[CREQ_RUN_ENDS_ON_FAILURE]
    pub fn fail(self, failure: F) -> Result<RunEnding<F>, NothingOutstanding> {
        let outstanding = self.outstanding.ok_or(NothingOutstanding)?;
        Ok(RunEnding::NodeFailed {
            instance: outstanding.activation.instance().to_owned(),
            failure,
        })
    }

    /// Take `reason` as the failure of the outstanding activation, or the one beneath a call's: a
    /// text from `source` of the type its binding taking parts or else its instance declares, held
    /// as its part's output or as its pass's result. Refused, the run as it was.
    // @A failure taken as its part's output or its pass's result,IMPL_RUN_FAIL_ITEM,impl,[CREQ_RUN_TAKES_ITEM_FAILURE, CREQ_RUN_TAKES_PASS_FAILURE],[DEC_FAILED_ITEM_A_PART_OF_ITS_TYPE, DEC_FAILED_ITEM_RECORDED, DEC_PASS_FAILURE_DECLARED_ON_THE_INSTANCE, DEC_PASS_FAILURE_RECORDED]
    pub fn fail_item(&mut self, reason: &str, source: &mut IdSource) -> Result<(), ItemRefusal> {
        let (failed, pass) = self.failed_type()?;
        let failure =
            Context::text(source, failed, reason).map_err(|_| ItemRefusal::SourceExhausted)?;
        self.take_failure(failure, pass);
        Ok(())
    }

    /// The type the activation in progress fails as, and whether that is its pass's failure: the
    /// type its instance's binding taking parts gives a failed part, or else the one its instance
    /// declares for its passes. Or why nothing takes its failure.
    fn failed_type(&self) -> Result<(ContextType, bool), ItemRefusal> {
        let item = self.item().ok_or(ItemRefusal::NothingOutstanding)?;
        let instance = item.activation.instance();
        let node = self
            .definition
            .instances
            .iter()
            .find(|node| node.name == instance);
        let of_part = node
            .and_then(|node| node.bindings.iter().find(|binding| binding.each))
            .and_then(|binding| binding.failed.clone());
        let of_pass = node.and_then(|node| node.failed.clone());
        of_part
            .map(|failed| (failed, false))
            .or_else(|| of_pass.map(|failed| (failed, true)))
            .ok_or_else(|| ItemRefusal::NotAnItem {
                instance: instance.to_owned(),
            })
    }

    /// The instance's own activation in progress: the outstanding one, or the one beneath the
    /// call whose activation is outstanding.
    fn item(&self) -> Option<&InProgress> {
        let outstanding = self.outstanding.as_ref()?;
        if outstanding.activation.call().is_some() {
            self.suspended.as_ref()
        } else {
            Some(outstanding)
        }
    }

    /// The activation [`Run::fail_item`] would take a failure for, if one is in progress.
    pub(crate) fn item_activation(&self) -> Option<&Activation> {
        self.item().map(|item| &item.activation)
    }

    /// `failure` taken as the output of the item in progress, or as its pass's result when `pass`:
    /// what it and a call beneath it brought in held, the call dropped, and the failure logged.
    fn take_failure(&mut self, failure: Context, pass: bool) {
        let (item, performing) = self.taken_out();
        self.held.insert(failure.id(), failure.clone());
        if pass {
            self.passes.failed(&item, &failure);
        } else {
            self.passes.produced(&item, &failure);
        }
        self.log.push(Event::Failed {
            activation: item,
            performing,
            failure,
        });
    }

    /// The instance's own activation in progress let go: the next step offers its instance another,
    /// numbered and counted as any, given the same. What it and a call beneath it exchanged and
    /// brought in stays held. `false`, the run as it was, where it holds no exchange and no call.
    // @An activation let go and its instance offered another,IMPL_RUN_LET_GO,impl,[CREQ_RUN_LETS_AN_ACTIVATION_GO],[DEC_ANEW_IS_ANOTHER_ACTIVATION]
    pub fn let_go(&mut self) -> bool {
        let begun = |item: &InProgress| !item.exchanges.is_empty() || !item.uses.is_empty();
        if !self.item().is_some_and(begun) {
            return false;
        }
        let (item, performing) = self.taken_out();
        self.log.push(Event::LetGo {
            instance: item.instance,
            performing,
            number: item.number,
        });
        true
    }

    /// The item in progress and the call beneath it, by its identifier, taken out of the run's
    /// hands: what both brought in held, and what they exchanged settled.
    fn taken_out(&mut self) -> (Activation, Option<String>) {
        let Some(outstanding) = self.outstanding.take() else {
            unreachable!("an item is in progress");
        };
        let (item, call) = if outstanding.activation.call().is_some() {
            let Some(item) = self.suspended.take() else {
                unreachable!("a call's activation is outstanding above its caller");
            };
            (item, Some(outstanding))
        } else {
            (outstanding, None)
        };
        let performing = call.as_ref().and_then(|call| call.activation.call.clone());
        if let Some(call) = call {
            self.held.extend(call.contexts);
            self.settled_exchanges.push(call.exchanges);
        }
        self.held.extend(item.contexts);
        self.settled_exchanges.push(item.exchanges);
        self.called = None;
        (item.activation, performing)
    }

    /// Take `recorded` as the failure of the activation in progress, when it is what
    /// [`Run::fail_item`] would make: a text of the type it fails as, under an identifier the run
    /// does not hold. `false`, nothing taken.
    pub(crate) fn refailed(&mut self, recorded: &Context) -> bool {
        let Ok((failed, pass)) = self.failed_type() else {
            return false;
        };
        let same = recorded.declared_type() == &failed
            && recorded.separator().is_none()
            && !self
                .known()
                .iter()
                .any(|held| held.contains_key(&recorded.id()));
        if same {
            self.take_failure(recorded.clone(), pass);
        }
        same
    }

    /// Compose, from `source`, the outputs of every part of the pass the gathering due is of, in
    /// the parts' order, apart for each ending its list goes on at, as its instance's type and
    /// joined as its list was, and take them as that pass's. Refused, with nothing taken.
    // @A gathering composed from the caller's source and taken,IMPL_RUN_GATHER,impl,[CREQ_RUN_GATHERS],[DEC_GATHERING_COMPOSED_BY_THE_CALLER, DEC_GATHERED_WITH_THE_LIST_SEPARATOR]
    pub fn gather(&mut self, source: &mut IdSource) -> Result<(), GatherRefusal> {
        let gathering = self
            .gathering()
            .filter(|_| self.outstanding.is_none() && self.called.is_none())
            .ok_or(GatherRefusal::NothingDue)?;
        // @A composition made for each ending a list goes on at,IMPL_RUN_GATHERS_APART,impl,[CREQ_RUN_GATHERS_EACH_ENDING],[DEC_LIST_GONE_THROUGH_ENDS_TOGETHER, DEC_GATHERING_COMPOSED_BY_THE_CALLER]
        let mut composed = |parts: &[Context]| {
            let of = gathering.output.clone();
            Context::compose(source, of, parts, &gathering.separator)
                .map_err(|_| GatherRefusal::SourceExhausted)
        };
        let output = composed(&gathering.parts)?;
        let mut going_on = Vec::new();
        for (ending, parts) in &gathering.going_on {
            going_on.push((ending.clone(), composed(parts)?));
        }
        self.take_gathered(gathering, output, going_on);
        Ok(())
    }

    /// Take `recorded`, and `going_on` by the ending each is of, as the gathering due of
    /// `instance`, when they are exactly what [`Run::gather`] would compose of a list taken as
    /// `short` says, each under an identifier of its own the run does not hold. `false`, none taken.
    pub(crate) fn regathered(
        &mut self,
        instance: &str,
        recorded: &Context,
        going_on: &[(String, Context)],
        short: Option<(usize, usize)>,
    ) -> bool {
        let Some(gathering) = self
            .gathering()
            .filter(|gathering| gathering.instance == instance)
        else {
            return false;
        };
        let is = |recorded: &Context, parts: &[Context]| {
            recorded.declared_type() == &gathering.output
                && recorded.separator() == Some(gathering.separator.as_str())
                && recorded.parts().len() == parts.len()
                && recorded
                    .parts()
                    .iter()
                    .zip(parts)
                    .all(|(part, made)| part.is(made))
                && !self.holds(recorded.id())
        };
        // @Each recorded composition of a list gone through held to its ending's,IMPL_RUN_REGATHERS_APART,impl,[CREQ_RECORD_HOLDS_ENDINGS_GONE_ON],[DEC_RECORD_HOLDS_WHAT_A_LIST_CAME_TO]
        let apart = going_on.len() == gathering.going_on.len()
            && gathering
                .going_on
                .iter()
                .zip(going_on)
                .all(|(due, own)| due.0 == own.0 && is(&own.1, &due.1));
        let made = std::iter::once(recorded).chain(going_on.iter().map(|(_, context)| context));
        let ids: HashSet<ContextId> = made.map(Context::id).collect();
        // @What a recorded gathering says was taken of its list held to it,IMPL_RUN_REGATHERS_SHORT,impl,[CREQ_RECORD_HOLDS_LISTS_TAKEN_SHORT],[DEC_RECORD_HOLDS_WHAT_A_LIST_CAME_TO]
        let same = short == gathering.short
            && is(recorded, &gathering.parts)
            && apart
            && ids.len() == going_on.len() + 1;
        if same {
            self.take_gathered(gathering, recorded.clone(), going_on.to_vec());
        }
        same
    }

    /// The gathering due next, if one is.
    fn gathering(&self) -> Option<Gathering> {
        next_gathering(self.definition, &self.arguments, &self.passes)
    }

    /// `composed`, and `going_on` for each ending the list goes on at, held and taken as the pass
    /// `gathering` is due for, and logged with what was taken of its list.
    fn take_gathered(
        &mut self,
        gathering: Gathering,
        composed: Context,
        going_on: Vec<(String, Context)>,
    ) {
        let (instance, short) = (gathering.instance, gathering.short);
        self.held.insert(composed.id(), composed.clone());
        for (_, context) in &going_on {
            self.held.insert(context.id(), context.clone());
        }
        self.passes
            .gathered(&instance, &composed, &going_on, gathering.given);
        self.log.push(Event::Gathered {
            instance,
            output: composed,
            going_on,
            short,
        });
    }

    /// Report activations the caller spent elsewhere for the outstanding
    /// activation, and the place it names for them: they count against the
    /// budget from now on, and are recorded with that activation. Refused, with
    /// nothing counted, when no activation is outstanding.
    // @Activations spent elsewhere counted and kept with their place,IMPL_RUN_SPENT_ELSEWHERE,impl,[CREQ_RUN_COUNTS_ELSEWHERE],[DEC_ONE_BUDGET_OR_NONE_FOR_AN_INVOCATION]
    pub fn spent_elsewhere(
        &mut self,
        activations: usize,
        place: &str,
    ) -> Result<(), NothingOutstanding> {
        let outstanding = self.outstanding.as_ref().ok_or(NothingOutstanding)?;
        self.log.push(Event::Elsewhere {
            instance: outstanding.activation.instance().to_owned(),
            performing: outstanding.activation.call.clone(),
            activations,
            place: place.to_owned(),
        });
        self.activations = self.activations.saturating_add(activations);
        Ok(())
    }

    /// Report that the budget ran out while the outstanding activation was performed
    /// elsewhere: the run ends over its budget, or over the activations it spent when it
    /// has none. Consumes the run, as a failure does; refused when nothing is outstanding.
    // @A budget run out elsewhere ends the run over its budget,IMPL_RUN_OVER_BUDGET_ELSEWHERE,impl,[CREQ_RUN_ENDS_OVER_BUDGET_ELSEWHERE],[DEC_INVOKED_ENDING_SETTLES_THE_STEP]
    pub fn over_budget(self) -> Result<RunEnding<F>, NothingOutstanding> {
        self.outstanding.ok_or(NothingOutstanding)?;
        Ok(RunEnding::BudgetExceeded {
            budget: self.budget.unwrap_or(self.activations),
        })
    }

    /// Report what the outstanding activation produced.
    ///
    /// Refused, and nothing recorded, when the output is not of the type the
    /// activation's node type declares, carries an identifier the run already
    /// holds, or was composed from a second context under an identifier the run
    /// or the output holds for another; the activation then stays outstanding and
    /// is not counted again. An output may be a context its own activation
    /// brought in, and not one another activation in progress holds.
    ///
    /// Accepted for a call's activation, the output is the called node type's
    /// and no instance's: the calling activation is outstanding again, and the
    /// output goes to it alone.
    // @An output is checked before it is recorded,IMPL_RUN_PRODUCED,impl,[CREQ_RUN_REFUSES_UNDECLARED_OUTPUT, CREQ_RUN_REFUSES_HELD_IDENTIFIER, CREQ_RUN_REFUSES_SHARED_OUTPUT_IDENTIFIER, CREQ_RUN_REFUSED_OUTPUT_OUTSTANDING, CREQ_RUN_CALL_OUTPUT_TO_CALLER],[DEC_REFUSED_OUTPUT_OUTSTANDING, DEC_CALL_IS_AN_ACTIVATION]
    pub fn produced(&mut self, context: Context) -> Result<(), OutputRefusal> {
        self.accept(context, None)
    }

    /// Report what the outstanding activation of an instance whose node type declares endings
    /// produced, and the ending it reached; refused as [`Run::produced`] is, and where its node
    /// type declares no such ending.
    // @An output reported with the ending it reached,IMPL_RUN_PRODUCED_ENDING,impl,[CREQ_RUN_TAKES_THE_ENDING_REACHED],[DEC_ENDING_A_BRANCH_OF_ITS_INSTANCE]
    pub fn produced_ending(&mut self, context: Context, ending: &str) -> Result<(), OutputRefusal> {
        self.accept(context, Some(ending))
    }

    /// Report the instances the outstanding activation of a router named for its run to go on to,
    /// in the order named, none meaning the one branch naming none, or nowhere where none does.
    /// Refused, the activation outstanding, for any names that are not one branch's instances.
    // @A route checked and the router's inputs walked where named,IMPL_RUN_ROUTED,impl,[CREQ_RUN_WALKS_ROUTED, CREQ_RUN_REFUSES_BAD_ROUTE],[DEC_ONE_GRAPH, DEC_ROUTER_PASSES_ON_ITS_INPUTS]
    pub fn routed(&mut self, route: Vec<String>) -> Result<(), OutputRefusal> {
        let outstanding = self
            .outstanding
            .as_ref()
            .ok_or(OutputRefusal::NothingOutstanding)?;
        let activation = &outstanding.activation;
        let instance = activation.instance().to_owned();
        if !self.routes(activation) {
            return Err(OutputRefusal::NotARouter { instance });
        }
        let entered = |named: &str| {
            self.definition
                .instances
                .iter()
                .any(|consumer| consumer.name == named && consumer.reads_from(&instance))
        };
        if let Some(named) = route.iter().find(|named| !entered(named)) {
            return Err(OutputRefusal::NoEdgeTo {
                instance,
                named: named.clone(),
            });
        }
        let declared = self.branches_of(&instance);
        let branch = self.branch_named(&instance, &route);
        // @Naming nothing refused where more than one branch names none,IMPL_RUN_NAMING_NOTHING,impl,[CREQ_RUN_REFUSES_UNDECLARED_BRANCH],[DEC_BRANCH_TAKEN_BY_ITS_NAME]
        let fits = if route.is_empty() {
            let naming_none = declared.iter().filter(|own| own.instances.is_empty());
            naming_none.count() < 2
        } else {
            branch.is_some()
        };
        if !fits {
            return Err(OutputRefusal::NotABranch {
                named: route,
                branches: declared.to_vec(),
                instance,
            });
        }
        self.take_route(route, branch);
        Ok(())
    }

    /// Report the branch the outstanding activation of a router took by its name, as
    /// [`Run::routed`] reports the instances it names. Refused, the activation outstanding, when
    /// nothing is, when it is not a router's own, or when its instance declares no such branch.
    // @A branch reported by its name taken,IMPL_RUN_BRANCH_BY_NAME,impl,[CREQ_RUN_TAKES_A_BRANCH_BY_NAME],[DEC_BRANCH_TAKEN_BY_ITS_NAME]
    pub fn routed_to_branch(&mut self, named: &str) -> Result<(), OutputRefusal> {
        let outstanding = self
            .outstanding
            .as_ref()
            .ok_or(OutputRefusal::NothingOutstanding)?;
        let instance = outstanding.activation.instance().to_owned();
        if !self.routes(&outstanding.activation) {
            return Err(OutputRefusal::NotARouter { instance });
        }
        let declared = self.branches_of(&instance);
        let Some(at) = declared.iter().position(|branch| branch.name == named) else {
            return Err(OutputRefusal::NoSuchBranch {
                named: named.to_owned(),
                branches: declared.to_vec(),
                instance,
            });
        };
        let route = declared[at].instances.clone();
        self.take_route(route, Some(at));
        Ok(())
    }

    /// The route logged last, with the branch it took where it names no instance.
    pub(crate) fn last_route(&self) -> Option<(&[String], Option<&str>)> {
        match self.log.last()? {
            Event::Routed { route, branch, .. } => Some((route, branch.as_deref())),
            _ => None,
        }
    }

    /// `route`, the instances of the branch at `branch` where it is one, taken as the route of
    /// the outstanding activation, a router's own, and logged.
    fn take_route(&mut self, route: Vec<String>, branch: Option<usize>) {
        let Some(done) = self.outstanding.take() else {
            unreachable!("an outstanding activation was just read");
        };
        self.held.extend(done.contexts);
        self.passes.routed(&done.activation, branch);
        let naming_none = branch
            .filter(|_| route.is_empty())
            .and_then(|at| self.branches_of(done.activation.instance()).get(at))
            .map(|branch| branch.name.clone());
        self.log.push(Event::Routed {
            activation: done.activation,
            route,
            branch: naming_none,
        });
        self.settled_exchanges.push(done.exchanges);
        self.outstanding = self.suspended.take();
    }

    /// Whether `activation` is a router's own: its instance's, and of a node
    /// type that routes.
    fn routes(&self, activation: &Activation) -> bool {
        activation.call().is_none()
            && self
                .definition
                .node_types
                .iter()
                .any(|declared| declared.name == activation.node_type() && declared.routes())
    }

    /// The endings `node_type` declares, none for one the definition does not carry.
    fn endings_of(&self, node_type: &str) -> &'a [String] {
        self.definition
            .node_types
            .iter()
            .find(|declared| declared.name == node_type)
            .map_or(&[], |declared| declared.endings.as_slice())
    }

    /// The branches `router`'s instance declares.
    fn branches_of(&self, router: &str) -> &[Branch] {
        self.definition
            .instances
            .iter()
            .find(|node| node.name == router)
            .map_or(&[], |node| &node.branches)
    }

    /// The position of the branch of `router` naming exactly the instances
    /// `named` names, in whatever order and however often, or `None` when no
    /// branch does.
    // @A route is one of the router's branches,IMPL_RUN_ROUTE_IS_A_BRANCH,impl,[CREQ_RUN_REFUSES_UNDECLARED_BRANCH],[DEC_ROUTER_BRANCHES_DECLARED]
    fn branch_named(&self, router: &str, named: &[String]) -> Option<usize> {
        let named: HashSet<&str> = named.iter().map(String::as_str).collect();
        self.branches_of(router).iter().position(|branch| {
            branch
                .instances
                .iter()
                .map(String::as_str)
                .collect::<HashSet<_>>()
                == named
        })
    }

    /// The refusal of `output`, made by `instance` at `ending`, for the first instance taking it
    /// part by part: a text, or a composition with a part of another type than that parameter's.
    /// `None` when nothing takes it so, it is such a list, or a gathering joins it to others.
    // @An output held to the lists of the readers taking the ending it was made at,IMPL_RUN_LIST_OF_ITS_ENDING,impl,[CREQ_RUN_REFUSES_NOT_A_LIST],[DEC_EACH_TAKES_PARTS_OF_ITS_TYPE, DEC_ENDING_A_BRANCH_OF_ITS_INSTANCE]
    fn not_a_list(
        &self,
        instance: &str,
        output: &Context,
        ending: Option<&str>,
    ) -> Option<OutputRefusal> {
        let own = self
            .definition
            .instances
            .iter()
            .find(|own| own.name == instance)?;
        let first = self.endings_of(&own.node_type).first().map(String::as_str);
        let goes_on = ending.is_some_and(|ending| own.goes_on().iter().any(|on| on == ending));
        if own.bindings.iter().any(|binding| binding.each) && (ending == first || goes_on) {
            return None;
        }
        self.definition.instances.iter().find_map(|reader| {
            let binding = reader
                .bindings
                .iter()
                .find(|b| b.each && b.sources() == [(instance, None, false, ending)])?;
            let declared = self
                .definition
                .node_types
                .iter()
                .find(|declared| declared.name == reader.node_type)?
                .required
                .iter()
                .find(|parameter| parameter.name == binding.parameter)?;
            if output.separator().is_none() {
                return Some(OutputRefusal::NotAList {
                    instance: instance.to_owned(),
                    reader: reader.name.clone(),
                    parameter: binding.parameter.clone(),
                });
            }
            output
                .parts()
                .iter()
                .find(|part| part.declared_type() != &declared.context_type)
                .map(|part| OutputRefusal::PartNotOfItsType {
                    instance: instance.to_owned(),
                    reader: reader.name.clone(),
                    parameter: binding.parameter.clone(),
                    part: part.id(),
                })
        })
    }

    /// An output checked and accepted.
    fn accept(&mut self, context: Context, ending: Option<&str>) -> Result<(), OutputRefusal> {
        let outstanding = self
            .outstanding
            .as_ref()
            .ok_or(OutputRefusal::NothingOutstanding)?;
        let activation = &outstanding.activation;
        let instance = activation.instance().to_owned();

        // A router's own activation, and any of a node type declaring no
        // output, produces no context.
        let declared = match activation.output() {
            Some(declared) if !self.routes(activation) => declared,
            _ => return Err(OutputRefusal::RouterOutput { instance }),
        };
        // @A script's call reaching an ending as an instance's own activation does,IMPL_RUN_SCRIPT_CALL_ENDING,impl,[CREQ_RUN_SCRIPT_CALL_GIVEN_BACK],[DEC_SCRIPT_CALL_IS_AN_ACTIVATION]
        let endings = if activation.call().is_none() || activation.by_script {
            self.endings_of(activation.node_type())
        } else {
            &[]
        };
        let reached = match ending {
            Some(named) => endings.iter().position(|declared| declared == named),
            None => None,
        };
        let fits = match ending {
            None => endings.is_empty(),
            Some(_) => reached.is_some(),
        };
        if !fits {
            return Err(OutputRefusal::EndingUnfit {
                instance,
                reported: ending.map(str::to_owned),
                declared: endings.to_vec(),
            });
        }
        if context.declared_type() != declared {
            return Err(OutputRefusal::UndeclaredType {
                instance,
                declared: declared.clone(),
                reported: context.declared_type().clone(),
            });
        }
        // @An output taken part by part checked as a list of its reader's type,IMPL_RUN_NOT_A_LIST,impl,[CREQ_RUN_REFUSES_NOT_A_LIST],[DEC_EACH_TAKES_PARTS_OF_ITS_TYPE]
        if activation.call().is_none()
            && let Some(refusal) = self.not_a_list(&instance, &context, ending)
        {
            return Err(refusal);
        }

        let held_by_the_caller = self
            .suspended
            .as_ref()
            .is_some_and(|caller| caller.contexts.contains_key(&context.id()));
        if self.holds(context.id()) || held_by_the_caller {
            return Err(OutputRefusal::IdentifierHeld {
                instance: activation.instance().to_owned(),
                id: context.id(),
            });
        }

        let (brought, shared) = brought_in(&self.known(), &context);
        if let Some(&id) = shared.first() {
            return Err(OutputRefusal::IdentifierShared {
                instance: activation.instance().to_owned(),
                id,
            });
        }

        let Some(done) = self.outstanding.take() else {
            unreachable!("an outstanding activation was just read");
        };
        // @What a script's call gave held with the step that made it,IMPL_RUN_SCRIPT_CALL_HELD,impl,[CREQ_RUN_SCRIPT_CALL_GIVEN_BACK],[DEC_SCRIPT_CALL_IS_AN_ACTIVATION]
        match self
            .suspended
            .as_mut()
            .filter(|_| done.activation.by_script)
        {
            Some(caller) => {
                caller.contexts.extend(done.contexts);
                caller.contexts.extend(brought);
                if let Some(used) = caller.uses.last_mut() {
                    used.given_back = Some((context.clone(), ending.map(str::to_owned)));
                }
            }
            None => {
                self.held.extend(done.contexts);
                self.held.extend(brought);
            }
        }
        if done.activation.call().is_none() {
            match reached {
                Some(at) => self.passes.produced_at(&done.activation, &context, at),
                None => self.passes.produced(&done.activation, &context),
            }
        }
        self.log.push(Event::Output {
            activation: done.activation,
            output: context,
            ending: ending.map(str::to_owned),
        });
        self.settled_exchanges.push(done.exchanges);
        self.outstanding = self.suspended.take();
        Ok(())
    }

    /// Report a call the outstanding activation's model made, to be performed as
    /// an activation of the node type called.
    ///
    /// Accepted, the calling activation waits beneath the call, and the next
    /// step offers the node type's activation for the calling instance, given
    /// the call's contexts in the order the node type declares its parameters;
    /// its output comes back through [`Run::produced`], after which the calling
    /// activation is outstanding again.
    ///
    /// Refused, with nothing offered or spent and the activation outstanding as
    /// it was, when nothing is outstanding, when the outstanding activation is
    /// itself a call's, when its instance does not declare a call to that node
    /// type, when the call does not fill the node type's parameters as declared,
    /// naming every such parameter, or when a context it gives is a second one
    /// under an identifier the run holds.
    // @A call checked and offered as the next activation,IMPL_RUN_CALL,impl,[CREQ_RUN_CALL_OFFERED, CREQ_RUN_REFUSES_UNDECLARED_CALL, CREQ_RUN_REFUSES_UNFILLED_CALL, CREQ_RUN_REFUSES_SHARED_CALL_IDENTIFIER],[DEC_CALL_IS_AN_ACTIVATION]
    pub fn call(&mut self, call: Call) -> Result<(), CallRefusal> {
        let Some(outstanding) = &self.outstanding else {
            return Err(CallRefusal::NothingOutstanding);
        };
        let instance = outstanding.activation.instance().to_owned();
        let node_type = call.node_type.clone();

        if outstanding.activation.call().is_some() {
            return Err(CallRefusal::CalledFromACall {
                instance,
                node_type,
            });
        }

        // @A script's call held to what its instance names under uses,IMPL_RUN_SCRIPT_CALL,impl,[CREQ_RUN_SCRIPT_CALL_OFFERED, CREQ_RUN_REFUSES_CALL_NOT_USED],[DEC_USES_APART_FROM_CALLS, DEC_SCRIPT_CALL_IS_AN_ACTIVATION]
        let node = self
            .definition
            .instances
            .iter()
            .find(|node| node.name == instance);
        let declares = node.is_some_and(|node| {
            let named = if call.by_script {
                &node.uses
            } else {
                &node.calls
            };
            named.contains(&node_type)
        });
        let declared = self
            .definition
            .node_types
            .iter()
            .find(|declared| declared.name == node_type);
        let (true, Some(declared)) = (declares, declared) else {
            return Err(if call.by_script {
                CallRefusal::NotUsed {
                    instance,
                    node_type,
                }
            } else {
                CallRefusal::Undeclared {
                    instance,
                    node_type,
                }
            });
        };

        let faults = call_faults(declared, &call);
        if !faults.is_empty() {
            return Err(CallRefusal::Unfilled {
                instance,
                node_type,
                faults,
            });
        }

        let mut brought_all: HashMap<ContextId, Context> = HashMap::new();
        for (_, given) in &call.inputs {
            let mut known = self.known();
            known.push(&brought_all);
            let (brought, shared) = brought_in(&known, given);
            if let Some(&id) = shared.first() {
                return Err(CallRefusal::IdentifierShared { instance, id });
            }
            brought_all.extend(brought);
        }

        // @A called step given the globals its own node type reads,IMPL_RUN_CALL_GLOBALS,impl,[CREQ_RUN_GIVES_CALLED_GLOBALS],[DEC_GLOBAL_WAITED_FOR, DEC_GLOBAL_GIVEN_AS_AN_INPUT]
        let globals = declared.globals.iter().map(|global| {
            let context = given_global(self.definition, &self.arguments, &self.passes, global);
            let context =
                context.expect("an instance waits for each global that what it may call reads");
            (global.as_str().to_owned(), context.clone())
        });
        let inputs = declared
            .required
            .iter()
            .filter_map(|parameter| {
                call.inputs
                    .iter()
                    .find(|(given, _)| *given == parameter.name)
                    .cloned()
            })
            .chain(globals)
            .collect();
        self.log.push(Event::Call {
            instance: instance.clone(),
            call: call.clone(),
        });
        let used = call.by_script.then(|| Used {
            call: call.clone(),
            given_back: None,
        });
        let activation = Activation {
            instance,
            node_type,
            by_script: call.by_script,
            call: Some(call.id),
            inputs,
            list: None,
            output: declared.output().cloned(),
            number: 0,
        };

        let Some(mut caller) = self.outstanding.take() else {
            unreachable!("an outstanding activation was just read");
        };
        caller.contexts.extend(brought_all);
        caller.uses.extend(used);
        self.suspended = Some(caller);
        self.called = Some(activation);
        Ok(())
    }

    /// Report an exchange the outstanding activation made, to be held with it
    /// and, once its output is accepted, with the run. Refused, holding nothing
    /// of it, when nothing is outstanding or when a context of it is a second
    /// one under an identifier the run holds; a context held already brings
    /// nothing in.
    // @An exchange held with its activation,IMPL_RUN_EXCHANGE,impl,[CREQ_RUN_HOLDS_EXCHANGES, CREQ_RUN_HOLDS_REFUSED_CALLS, CREQ_RUN_REFUSES_SHARED_CALL_IDENTIFIER]
    pub fn exchange(&mut self, exchange: Exchange) -> Result<(), ExchangeRefusal> {
        let Some(outstanding) = &self.outstanding else {
            return Err(ExchangeRefusal::NothingOutstanding);
        };
        let instance = outstanding.activation.instance().to_owned();

        let mut brought_all: HashMap<ContextId, Context> = HashMap::new();
        for context in exchange.contexts() {
            let mut known = self.known();
            known.push(&brought_all);
            let (brought, shared) = brought_in(&known, context);
            if let Some(&id) = shared.first() {
                return Err(ExchangeRefusal::IdentifierShared { instance, id });
            }
            brought_all.extend(brought);
        }

        let Some(outstanding) = self.outstanding.as_mut() else {
            unreachable!("an outstanding activation was just read");
        };
        self.log.push(Event::Exchange {
            instance,
            performing: outstanding.activation.call.clone(),
            exchange: exchange.clone(),
        });
        outstanding.contexts.extend(brought_all);
        outstanding.exchanges.push(exchange);
        Ok(())
    }

    /// The exchanges the outstanding activation has made, in the order they
    /// were reported, or none when nothing is outstanding.
    pub fn exchanges(&self) -> &[Exchange] {
        self.outstanding
            .as_ref()
            .map_or(&[], |outstanding| &outstanding.exchanges)
    }

    /// The calls the outstanding activation's script made itself, in the order made, each with
    /// what it was given back, or none when nothing is outstanding.
    // @A script's calls asked of the activation that made them,IMPL_RUN_USED,impl,[CREQ_RUN_SCRIPT_CALL_GIVEN_BACK]
    pub fn used(&self) -> &[Used] {
        self.outstanding
            .as_ref()
            .map_or(&[], |outstanding| &outstanding.uses)
    }

    /// The output accepted for the call `id` the outstanding activation made, or
    /// `None` when it made no such call or its output has not been accepted.
    /// A call an earlier activation of the same instance made is not this
    /// one's, whatever it was named.
    // @A called output asked of its own activation alone,IMPL_RUN_CALLED,impl,[CREQ_RUN_CALL_OUTPUT_TO_CALLER]
    pub fn called(&self, id: &str) -> Option<&Context> {
        let caller = self.outstanding()?;
        if caller.call().is_some() {
            return None;
        }
        // Back through the log as far as the instance's previous output, route or
        // failure of its own, or its being let go, which ended its previous activation.
        self.log
            .iter()
            .rev()
            .take_while(|event| match event {
                Event::Output { activation, .. }
                | Event::Routed { activation, .. }
                | Event::Failed { activation, .. } => {
                    activation.instance() != caller.instance() || activation.call().is_some()
                }
                Event::LetGo { instance, .. } => instance != caller.instance(),
                _ => true,
            })
            .find_map(|event| match event {
                Event::Output {
                    activation, output, ..
                } if activation.instance() == caller.instance()
                    && !activation.by_script
                    && activation.call() == Some(id) =>
                {
                    Some(output)
                }
                _ => None,
            })
    }

    /// Every set of contexts an identifier is checked against: the run's own,
    /// and those of each activation in progress.
    fn known(&self) -> Vec<&HashMap<ContextId, Context>> {
        let mut known = vec![&self.held];
        known.extend(self.outstanding.as_ref().map(|now| &now.contexts));
        known.extend(self.suspended.as_ref().map(|caller| &caller.contexts));
        known
    }

    /// What a record of this run holds, read without changing it.
    pub(crate) fn recorded(&self) -> Recorded<'_> {
        Recorded {
            budget: self.budget,
            spent: self.activations,
            arguments: &self.arguments,
            firsts: &self.firsts,
            otherwise: &self.otherwise,
            log: &self.log,
            held: self.known(),
        }
    }

    /// The activation outstanding, if one is.
    pub(crate) fn outstanding(&self) -> Option<&Activation> {
        self.outstanding
            .as_ref()
            .map(|outstanding| &outstanding.activation)
    }

    /// Whether the run holds a context under `id`: an argument, an accepted
    /// output, or anything either was composed from - asked of the whole run.
    // @Everything a run holds,IMPL_RUN_HOLDS,impl,[CREQ_RUN_REFUSES_HELD_IDENTIFIER]
    fn holds(&self, id: ContextId) -> bool {
        self.held.contains_key(&id)
    }

    /// The context the designated instance produced, when it has; for a workflow naming its
    /// endings, the first whose instance has produced, with what it produced, or whose router
    /// has taken its branch, with the input it names.
    // @Completion is the designated output alone,TRACE_RUN_RESULT,trace,[],[DEC_COMPLETION_IS_DESIGNATED_OUTPUT]
    pub(crate) fn result(&self) -> Option<RunEnding<F>> {
        // @A run ended at the first ending made,IMPL_RUN_ENDS_AT_AN_ENDING,impl,[CREQ_RUN_ENDS_AT_AN_ENDING],[DEC_RUN_ENDS_AT_A_NAMED_ENDING]
        if !self.definition.endings.is_empty() {
            return self.definition.endings.iter().find_map(|ending| {
                // @An ending on a branch reached where its router took it,IMPL_RUN_ENDS_ON_A_BRANCH,impl,[CREQ_RUN_ENDS_ON_A_BRANCH],[DEC_WORKFLOW_ENDS_ON_A_BRANCH]
                if let Some(on) = &ending.branch {
                    let took = self.passes.last_taken(&ending.instance)?;
                    let taken = self.branches_of(&ending.instance).get(took)?;
                    let given = self.passes.last_given(&ending.instance, &on.input)?;
                    return (taken.name == on.branch).then(|| RunEnding::CompletedAt {
                        ending: ending.name.clone(),
                        result: given.clone(),
                    });
                }
                // @An ending passed on reached only where its instance reached it,IMPL_RUN_ENDING_PASSED_ON,impl,[CREQ_RUN_ENDS_AT_AN_ENDING],[DEC_ENDINGS_DECLARED_BY_THE_WORKFLOW, DEC_LIST_GONE_THROUGH_ENDS_TOGETHER]
                let made = match &ending.ending {
                    None => self.passes.latest(&ending.instance),
                    Some(passed) => {
                        let mut instances = self.definition.instances.iter();
                        let own = instances.find(|own| own.name == ending.instance)?;
                        let mut declared = self.endings_of(&own.node_type).iter();
                        let at = declared.position(|declared| declared == passed)?;
                        self.passes.latest_at(&ending.instance, passed, at)
                    }
                };
                // @An ending giving what its instance was given on the pass reaching it,IMPL_RUN_ENDS_WITH_AN_INPUT,impl,[CREQ_RUN_ENDS_WITH_AN_INPUT],[DEC_ENDING_GIVES_AN_INPUT]
                let made = made.filter(|_| self.passes.settled(&ending.instance))?;
                let result = match &ending.input {
                    Some(input) => self.passes.last_given(&ending.instance, input)?.clone(),
                    None => made.clone(),
                };
                Some(RunEnding::CompletedAt {
                    ending: ending.name.clone(),
                    result,
                })
            });
        }
        let designated = self.definition.designated_outputs.first()?;
        self.passes
            .latest(designated)
            .filter(|_| self.passes.settled(designated))
            .cloned()
            .map(RunEnding::Completed)
    }

    /// Every instance that never activated, in the order the definition
    /// carries them.
    fn never_activated(&self) -> Vec<String> {
        self.definition
            .instances
            .iter()
            .filter(|node| !self.passes.has_run(&node.name))
            .map(|node| node.name.clone())
            .collect()
    }
}

#[cfg(test)]
use std::convert::Infallible;

#[cfg(test)]
use crate::wiring::well_formed_definition;
#[cfg(test)]
use crate::workflow::{context_type, definition, instance, node_type, supplying};
#[cfg(test)]
use proptest::prelude::*;

/// A context of `type_name`, from a source the caller keeps.
#[cfg(test)]
fn ctx(source: &mut IdSource, type_name: &str) -> Context {
    Context::text(source, context_type(type_name), "x").expect("a fresh source issues")
}

/// Drive a run to its ending, producing a fresh context of the declared output
/// type for each activation, and return the ending with every instance activated
/// and the identifier of what it produced, in order.
#[cfg(test)]
fn drive(
    workflow: &WorkflowDefinition,
    arguments: Arguments,
    budget: impl Into<Option<usize>>,
    source: &mut IdSource,
) -> (RunEnding<Infallible>, Vec<(String, Option<ContextId>)>) {
    let mut run =
        Run::<Infallible>::start(workflow, arguments, budget, source).expect("the wiring is sound");
    let mut activated = Vec::new();
    loop {
        match run.step() {
            Step::Ended(ending) => return (ending, activated),
            Step::Gather(_) => run.gather(source).expect("a fresh source issues"),
            Step::Activate(activation) => {
                // A router makes no context: it is driven by naming nowhere.
                match activation.output() {
                    None => {
                        activated.push((activation.instance().to_owned(), None));
                        run.routed(Vec::new())
                    }
                    Some(declared) => {
                        let produced = ctx(source, declared.as_str());
                        activated.push((activation.instance().to_owned(), Some(produced.id())));
                        run.produced(produced)
                    }
                }
                .expect("an activation had just been offered");
            }
        }
    }
}

/// The instances a run activated, in order.
#[cfg(test)]
fn names(activated: &[(String, Option<ContextId>)]) -> Vec<&str> {
    activated.iter().map(|(name, _)| name.as_str()).collect()
}

/// A workflow of `count` instances in a chain, the last of them designated.
#[cfg(test)]
fn chain(count: usize) -> WorkflowDefinition {
    let types = vec![
        node_type("Src", &[], "note"),
        node_type("Step", &[("input", "note")], "note"),
    ];
    let mut instances = vec![instance("n0", "Src", &[])];
    for step in 1..count {
        instances.push(instance(
            &format!("n{step}"),
            "Step",
            &[("input", &format!("n{}", step - 1))],
        ));
    }
    let last = format!("n{}", count - 1);
    definition(types, instances, &[&last])
}

#[cfg(test)]
#[test]
fn defective_workflow_is_refused() {
    let types = vec![
        node_type("Src", &[], "note"),
        node_type("Sink", &[("must", "note")], "note"),
    ];
    let broken = definition(
        types.clone(),
        vec![instance("sink", "Sink", &[("must", "ghost")])],
        &["sink"],
    );

    // Refused, and carrying wiring defects rather than one of the four endings:
    // a caller can tell a workflow it must fix from a run that happened.
    let refusal = Run::<Infallible>::start(&broken, Arguments::new(), 10, &mut IdSource::new())
        .expect_err("a defective workflow does not start");
    let StartRefusal::Wiring(defects) = refusal else {
        panic!("a broken wire is a wiring defect, not a signature fault: {refusal:?}")
    };
    assert!(!defects.is_empty());

    // No activation was offered: `start` handed back no run at all.

    // The control: the same shape with the wire repaired starts.
    let sound = definition(
        types,
        vec![
            instance("a", "Src", &[]),
            instance("sink", "Sink", &[("must", "a")]),
        ],
        &["sink"],
    );
    assert!(Run::<Infallible>::start(&sound, Arguments::new(), 10, &mut IdSource::new()).is_ok());
}

#[cfg(test)]
#[test]
fn refusal_carries_every_defect() {
    let types = vec![
        node_type("Differ", &[], "diff"),
        node_type("Pair", &[("left", "note"), ("right", "note")], "note"),
        node_type("Sink", &[("input", "note")], "note"),
    ];
    let instances = vec![
        instance("a", "Differ", &[]),
        // Two defects on one instance: a binding to a parameter its type does
        // not declare, and a wire whose ends disagree.
        instance("b", "Pair", &[("left", "a"), ("centre", "a")]),
        instance("c", "Sink", &[("input", "ghost")]),
        instance("d", "Missing", &[]),
    ];
    // And no designated output, a fifth defect of a fifth class.
    let broken = definition(types, instances, &[]);

    let refusal = Run::<Infallible>::start(&broken, Arguments::new(), 10, &mut IdSource::new())
        .expect_err("a defective workflow does not start");
    let StartRefusal::Wiring(defects) = refusal else {
        panic!("every one of these is a wiring defect: {refusal:?}")
    };

    // Compared against the validator's own report as a whole.
    assert_eq!(defects, validate_wiring(&broken));
    assert_eq!(defects.len(), 5);
}

#[cfg(test)]
#[test]
fn completes_on_designated_output() {
    let mut source = IdSource::new();
    let workflow = chain(2);

    let (ending, activated) = drive(&workflow, Arguments::new(), 10, &mut source);
    assert_eq!(names(&activated), ["n0", "n1"]);
    match ending {
        RunEnding::Completed(result) => {
            // The context itself, compared by identity as well.
            assert_eq!(result.render(), "x");
            assert_eq!(result.declared_type().as_str(), "note");
            assert_eq!(Some(result.id()), activated[1].1);
        }
        other => panic!("a workflow whose output produced should complete, not {other:?}"),
    }
}

#[cfg(test)]
#[test]
fn completes_before_offering_more() {
    let mut source = IdSource::new();
    let types = vec![
        node_type("Src", &[], "note"),
        node_type("Step", &[("input", "note")], "note"),
    ];
    // A branch nothing is waiting for, written after the designated instance so
    // that what is asserted is the run ending rather than the order of a scan.
    let instances = vec![
        instance("a", "Src", &[]),
        instance("sink", "Step", &[("input", "a")]),
        instance("branch", "Src", &[]),
    ];
    let workflow = definition(types, instances, &["sink"]);

    let (ending, activated) = drive(&workflow, Arguments::new(), 10, &mut source);
    assert!(matches!(ending, RunEnding::Completed(_)));
    // The branch is never offered: a run that carried on would arrive at the
    // same result having spent an activation on it.
    assert_eq!(names(&activated), ["a", "sink"]);
}

#[cfg(test)]
#[test]
fn result_is_the_designated_context() {
    let mut source = IdSource::new();
    let types = vec![
        node_type("Src", &[], "note"),
        node_type("Pair", &[("left", "note"), ("right", "note")], "note"),
    ];
    // Three instances produce before the run completes.
    let instances = vec![
        instance("p", "Src", &[]),
        instance("q", "Src", &[]),
        instance("sink", "Pair", &[("left", "p"), ("right", "q")]),
    ];
    let workflow = definition(types, instances, &["sink"]);

    let (ending, activated) = drive(&workflow, Arguments::new(), 10, &mut source);
    assert_eq!(activated.len(), 3);
    let designated = activated
        .iter()
        .find(|(name, _)| name == "sink")
        .expect("the designated instance activated");
    match ending {
        RunEnding::Completed(result) => {
            assert_eq!(Some(result.id()), designated.1);
            // And it is none of the others.
            for (name, id) in &activated {
                if name != "sink" {
                    assert_ne!(Some(result.id()), *id);
                }
            }
        }
        other => panic!("expected completion, got {other:?}"),
    }
}

#[cfg(test)]
#[test]
fn cycle_unstarted_refused() {
    let mut source = IdSource::new();
    let types = vec![
        node_type("Src", &[], "note"),
        node_type("Step", &[("input", "note")], "note"),
    ];
    // `e` could run, and `c1` and `c2` are bound to each other's output with
    // no first context declared, the designated output among them.
    let instances = vec![
        instance("e", "Src", &[]),
        instance("c1", "Step", &[("input", "c2")]),
        instance("c2", "Step", &[("input", "c1")]),
    ];
    let workflow = definition(types, instances, &["c1"]);

    // Refused before anything runs, naming the cycle, rather than ending
    // quiescent once `e` has run.
    let refusal = Run::<Infallible>::start(&workflow, Arguments::new(), 10, &mut source)
        .expect_err("a cycle nothing starts");
    assert_eq!(
        refusal,
        StartRefusal::Wiring(vec![WiringDefect::CycleUnstarted {
            instances: vec!["c1".to_owned(), "c2".to_owned()],
        }])
    );

    // The control: one of its bindings declaring its first context, it runs.
    let mut started = workflow.clone();
    started.instances[1].bindings[0].first = Some(String::new());
    let (ending, activated) = drive(&started, Arguments::new(), 10, &mut source);
    assert!(matches!(ending, RunEnding::Completed(_)), "{ending:?}");
    assert_eq!(names(&activated), ["e", "c1"]);
}

#[cfg(test)]
#[test]
fn idle_instance_does_not_make_it_stuck() {
    let mut source = IdSource::new();
    let types = vec![
        node_type("Src", &[], "note"),
        node_type("Step", &[("input", "note")], "note"),
        node_type("Route", &[("draft", "note")], "note").routing(),
    ];
    // `idle` is on a branch the router does not take, and never runs. The
    // designated instance does not depend on it, so the run finishes.
    let instances = vec![
        instance("e", "Src", &[]),
        instance("r", "Route", &[("draft", "e")]).branching(&[("side", &["idle"])]),
        instance("idle", "Step", &[]).taking("input", "r", "draft"),
        instance("out", "Step", &[("input", "e")]),
    ];
    let workflow = definition(types, instances, &["out"]);

    let (ending, activated) = drive(&workflow, Arguments::new(), 10, &mut source);
    assert_eq!(names(&activated), ["e", "r", "out"]);
    assert!(
        matches!(ending, RunEnding::Completed(_)),
        "an instance no route reached is not a stuck run: {ending:?}"
    );
}

#[cfg(test)]
#[test]
fn quiescent_names_only_unproduced() {
    let mut source = IdSource::new();
    let types = vec![
        node_type("Src", &[], "note"),
        node_type("Step", &[("input", "note")], "note"),
        node_type("Route", &[("draft", "note")], "note").routing(),
    ];
    // `e` and the router do their work; the router names nothing, and the rest,
    // the designated instance among them, are on the branch it did not take.
    let instances = vec![
        instance("e", "Src", &[]),
        instance("r", "Route", &[("draft", "e")]).branching(&[("on", &["c1"])]),
        instance("c1", "Step", &[]).taking("input", "r", "draft"),
        instance("c2", "Step", &[("input", "c1")]),
    ];
    let workflow = definition(types, instances, &["c2"]);

    let (ending, activated) = drive(&workflow, Arguments::new(), 10, &mut source);
    assert_eq!(names(&activated), ["e", "r"]);
    match ending {
        RunEnding::Quiescent { waiting } => assert_eq!(waiting, ["c1", "c2"]),
        other => panic!("expected quiescence, got {other:?}"),
    }
}

#[cfg(test)]
#[test]
fn budget_stops_at_the_limit() {
    let mut source = IdSource::new();
    let workflow = chain(3);

    let (ending, activated) = drive(&workflow, Arguments::new(), 2, &mut source);
    // Counted rather than inferred from the ending: a run that checks after
    // offering ends the same way having spent three.
    assert_eq!(names(&activated), ["n0", "n1"]);
    match ending {
        RunEnding::BudgetExceeded { budget } => assert_eq!(budget, 2),
        other => panic!("expected the budget to stop it, got {other:?}"),
    }
}

#[cfg(test)]
#[test]
fn zero_budget_activates_nothing() {
    let mut source = IdSource::new();
    let workflow = chain(2);

    let (ending, activated) = drive(&workflow, Arguments::new(), 0, &mut source);
    assert!(
        activated.is_empty(),
        "a budget of nought is a limit, not the absence of one"
    );
    match ending {
        RunEnding::BudgetExceeded { budget } => assert_eq!(budget, 0),
        other => panic!("expected the budget to stop it, got {other:?}"),
    }
}

#[cfg(test)]
#[test]
fn last_permitted_activation_completes() {
    let mut source = IdSource::new();
    let workflow = chain(2);

    // Exactly as many activations as the budget allows: the run finished, so it
    // completed rather than being reported as a runaway.
    let (ending, activated) = drive(&workflow, Arguments::new(), 2, &mut source);
    assert_eq!(names(&activated), ["n0", "n1"]);
    assert!(
        matches!(ending, RunEnding::Completed(_)),
        "a run that finished on its last permitted activation completed: {ending:?}"
    );
}

#[cfg(test)]
proptest! {
    /// However a run ends, it never offers more activations than its budget
    /// allows.
    #[test]
    fn activations_never_exceed_budget(workflow in well_formed_definition(), budget in 0..6usize) {
        let mut source = IdSource::new();
        let arguments = every_parameter_supplied(&workflow, &mut source);
        let mut run = Run::<Infallible>::start(&workflow, arguments, budget, &mut source)
            .expect("a well-formed definition starts");
        let mut activations = 0;
        loop {
            match run.step() {
                Step::Gather(instance) => unreachable!("no binding here is taken part by part, and {instance} gathers"),
                Step::Ended(_) => break,
                Step::Activate(activation) => {
                    activations += 1;
                    prop_assert!(activations <= budget);
                    match activation.output() {
                        None => run.routed(Vec::new()),
                        Some(declared) => run.produced(ctx(&mut source, declared.as_str())),
                    }
                    .expect("an activation was offered");
                }
            }
        }
        prop_assert!(activations <= budget);
    }

    /// A well-formed definition, every parameter nothing binds supplied and a generous
    /// budget, completes - and its result is what its designated instance
    /// produced.
    #[test]
    fn well_formed_runs_complete(workflow in well_formed_definition()) {
        let mut source = IdSource::new();
        let arguments = every_parameter_supplied(&workflow, &mut source);
        let budget = workflow.instances.len();
        let (ending, activated) = drive(&workflow, arguments, budget, &mut source);
        let designated = &workflow.designated_outputs[0];
        let produced = activated
            .iter()
            .find(|(name, _)| name == designated)
            .and_then(|(_, id)| *id);

        match ending {
            RunEnding::Completed(result) => {
                prop_assert_eq!(Some(result.id()), produced);
            }
            other => prop_assert!(false, "a well-formed workflow completes, got {:?}", other),
        }
    }
}

/// An argument from `source` for every parameter of `workflow` that nothing
/// binds and every global no instance supplies, each of its declared type.
#[cfg(test)]
fn every_parameter_supplied(workflow: &WorkflowDefinition, source: &mut IdSource) -> Arguments {
    let mut arguments = Arguments::new();
    for global in workflow.globals_needed() {
        arguments = arguments.supply_global(ctx(source, global.context_type.as_str()));
    }
    for node in &workflow.instances {
        let declared = workflow
            .node_types
            .iter()
            .find(|declared| declared.name == node.node_type)
            .expect("a well-formed definition declares every type it names");
        for parameter in &declared.required {
            if node.bindings.iter().any(|b| b.parameter == parameter.name) {
                continue;
            }
            let supplied = ctx(source, parameter.context_type.as_str());
            arguments = arguments.supply(&node.name, &parameter.name, supplied);
        }
    }
    arguments
}

/// The signature faults a refusal carries, or a panic naming what came instead.
#[cfg(test)]
fn signature(refusal: StartRefusal) -> Vec<SignatureFault> {
    match refusal {
        StartRefusal::Signature(faults) => faults,
        other => panic!("expected a signature refusal, got {other:?}"),
    }
}

/// One instance of a type requiring `seed` of `declared`, nothing binding it,
/// designated.
#[cfg(test)]
fn one_input(declared: &str) -> WorkflowDefinition {
    let types = vec![node_type("Given", &[("seed", declared)], declared)];
    let instances = vec![instance("e", "Given", &[])];
    definition(types, instances, &["e"])
}

#[cfg(test)]
#[test]
fn missing_argument_is_refused() {
    let workflow = one_input("note");

    // Which answer came back is the assertion, not merely that the run did not
    // complete.
    let refusal = Run::<Infallible>::start(&workflow, Arguments::new(), 10, &mut IdSource::new())
        .expect_err("a parameter nothing binds with no argument is refused");
    assert_eq!(
        signature(refusal),
        vec![SignatureFault::ParameterUnfilled {
            instance: "e".to_owned(),
            parameter: "seed".to_owned(),
            expected: context_type("note"),
        }]
    );
}

#[cfg(test)]
#[test]
fn argument_of_wrong_type_is_refused() {
    let mut source = IdSource::new();
    let workflow = one_input("note");

    // No binding exists to compare, so the wiring validator cannot see this and
    // the run is the only thing that can.
    assert!(validate_wiring(&workflow).is_empty());

    let arguments = Arguments::new().supply("e", "seed", ctx(&mut source, "diff"));
    let refusal = Run::<Infallible>::start(&workflow, arguments, 10, &mut source)
        .expect_err("an argument of the wrong context type is refused");
    assert_eq!(
        signature(refusal),
        vec![SignatureFault::ArgumentTypeDisagrees {
            instance: "e".to_owned(),
            parameter: "seed".to_owned(),
            expected: context_type("note"),
            supplied: context_type("diff"),
        }]
    );
}

#[cfg(test)]
#[test]
fn first_context_declared_comes_first() {
    let mut source = IdSource::new();
    let types = vec![
        node_type("Src", &[], "note"),
        node_type("Take", &[("seed", "note")], "note"),
    ];
    let instances = vec![
        instance("a", "Src", &[]),
        instance("e", "Take", &[("seed", "a")]).first("seed", "start"),
        instance("sink", "Take", &[("seed", "e")]),
    ];
    let workflow = definition(types, instances, &["sink"]);
    assert!(validate_wiring(&workflow).is_empty());

    // e takes the first context its binding declares first, and then what a
    // walked along the binding - though a produced before e ran at all.
    let mut run = Run::<Infallible>::start(&workflow, Arguments::new(), 10, &mut source)
        .expect("nothing to give");
    let mut given = Vec::new();
    let mut outputs = HashMap::new();
    let mut first = None;
    loop {
        match run.step() {
            Step::Gather(instance) => {
                unreachable!("no binding here is taken part by part, and {instance} gathers")
            }
            Step::Activate(activation) => {
                if activation.instance() == "e" && first.is_none() {
                    first = Some(activation.inputs()[0].1.clone());
                }
                let produced = ctx(&mut source, "note");
                given.push((
                    activation.instance().to_owned(),
                    activation
                        .inputs()
                        .iter()
                        .map(|(_, c)| c.id())
                        .collect::<Vec<_>>(),
                ));
                outputs
                    .entry(activation.instance().to_owned())
                    .or_insert_with(Vec::new)
                    .push(produced.id());
                run.produced(produced).expect("of the declared type");
            }
            Step::Ended(ending) => {
                assert!(matches!(ending, RunEnding::Completed(_)), "{ending:?}");
                break;
            }
        }
    }
    let first = first.expect("e ran");
    assert_eq!(
        (first.render().as_ref(), first.declared_type().as_str()),
        ("start", "note")
    );
    assert_eq!(
        given,
        vec![
            ("a".to_owned(), vec![]),
            ("e".to_owned(), vec![first.id()]),
            ("e".to_owned(), vec![outputs["a"][0]]),
            ("sink".to_owned(), vec![outputs["e"][0]]),
        ]
    );
    // It is held by the run, as an argument is.
    assert!(run.holds(first.id()));
}

#[cfg(test)]
#[test]
fn argument_for_bound_parameter_refused() {
    let mut source = IdSource::new();
    let types = vec![
        node_type("Src", &[], "note"),
        node_type("Take", &[("seed", "note")], "note"),
    ];
    let instances = vec![
        instance("a", "Src", &[]),
        instance("e", "Take", &[("seed", "a")]).first("seed", ""),
        instance("f", "Take", &[("seed", "a")]),
    ];
    let workflow = definition(types, instances, &["f"]);

    // A context for a parameter a binding fills, declaring a first context or
    // not, is not one of the workflow's parameters: each refused, once.
    let arguments = Arguments::new()
        .supply("e", "seed", ctx(&mut source, "note"))
        .supply("f", "seed", ctx(&mut source, "note"))
        .supply("f", "seed", ctx(&mut source, "note"));
    let refusal = Run::<Infallible>::start(&workflow, arguments, 10, &mut source)
        .expect_err("not the workflow's parameters");
    let matches_nothing = |instance: &str| SignatureFault::ArgumentMatchesNothing {
        instance: instance.to_owned(),
        parameter: "seed".to_owned(),
    };
    assert_eq!(
        signature(refusal),
        vec![
            matches_nothing("e"),
            matches_nothing("f"),
            matches_nothing("f")
        ]
    );

    // The control: given nothing, it starts.
    assert!(Run::<Infallible>::start(&workflow, Arguments::new(), 10, &mut source).is_ok());
}

#[cfg(test)]
#[test]
fn loop_state_passed_back_by_a_router() {
    let mut source = IdSource::new();
    let types = vec![
        node_type("Src", &[], "note"),
        node_type("Verdict", &[("goal", "note"), ("previous", "note")], "note"),
        node_type("Judge", &[("goal", "note"), ("state", "note")], "note").routing(),
        node_type("Take", &[("input", "note")], "note"),
    ];
    // A loop's state made by `verdict` and passed back to it by the router
    // `judge` as one of the router's inputs, `verdict`'s binding declaring its
    // first context; the router goes round by naming `verdict` and on by
    // naming `out`.
    let instances = vec![
        instance("g", "Src", &[]),
        instance("verdict", "Verdict", &[("goal", "g")])
            .taking("previous", "judge", "state")
            .first("previous", "start"),
        instance("judge", "Judge", &[("goal", "g"), ("state", "verdict")])
            .branching(&[("again", &["verdict"]), ("done", &["out"])]),
        instance("out", "Take", &[]).taking("input", "judge", "goal"),
    ];
    let workflow = definition(types, instances, &["out"]);
    assert_eq!(validate_wiring(&workflow), Vec::new());

    let mut run = Run::<Infallible>::start(&workflow, Arguments::new(), 20, &mut source)
        .expect("a loop its first context starts");
    let goal = ctx(&mut source, "note");
    assert_eq!(offered(&mut run).instance(), "g");
    run.produced(goal.clone()).expect("the goal");

    // Each pass of `verdict` is given the goal and its own state of the pass
    // before, which the router passed back - the declared text on its first.
    let mut made: Vec<Context> = Vec::new();
    for pass in 0..3 {
        let judging = offered(&mut run);
        assert_eq!(judging.instance(), "verdict");
        assert!(judging.inputs()[0].1.is(&goal));
        let previous = &judging.inputs()[1].1;
        match pass {
            0 => assert_eq!(previous.render(), "start"),
            _ => assert!(previous.is(&made[pass - 1])),
        }
        let state = ctx(&mut source, "note");
        made.push(state.clone());
        run.produced(state).expect("the state");

        let routing = offered(&mut run);
        assert_eq!(routing.instance(), "judge");
        assert!(routing.inputs()[1].1.is(&made[pass]));
        let route = if pass < 2 { "verdict" } else { "out" };
        run.routed(vec![route.to_owned()]).expect("a branch");
    }

    // Once it names `out`, `out` is given the goal the judge was given, and
    // the run completes.
    let last = offered(&mut run);
    assert_eq!(last.instance(), "out");
    assert!(last.inputs()[0].1.is(&goal));
    run.produced(ctx(&mut source, "note")).expect("the result");
    assert!(matches!(run.step(), Step::Ended(RunEnding::Completed(_))));

    // The controls: declaring no first context, `verdict` and the judge are a
    // cycle nothing starts; and the router reading its own output, the shape
    // before routers made no context, is refused for taking an output a
    // router does not make.
    let mut unstarted = workflow.clone();
    unstarted.instances[1].bindings[1].first = None;
    assert_eq!(
        validate_wiring(&unstarted),
        vec![WiringDefect::CycleUnstarted {
            instances: vec!["verdict".to_owned(), "judge".to_owned()],
        }]
    );
    let reading_itself = definition(
        vec![
            node_type("Src", &[], "note"),
            node_type("Judge", &[("goal", "note"), ("previous", "note")], "note").routing(),
            node_type("Take", &[("input", "note")], "note"),
        ],
        vec![
            instance("g", "Src", &[]),
            instance("judge", "Judge", &[("goal", "g"), ("previous", "judge")])
                .first("previous", "start")
                .branching(&[("again", &["judge"]), ("done", &["out"])]),
            instance("out", "Take", &[]).taking("input", "judge", "goal"),
        ],
        &["out"],
    );
    assert_eq!(
        validate_wiring(&reading_itself),
        vec![WiringDefect::RouterOutputTaken {
            instance: "judge".to_owned(),
            parameter: "previous".to_owned(),
            router: "judge".to_owned(),
        }]
    );
}

#[cfg(test)]
#[test]
fn first_from_exhausted_source_refused() {
    let types = vec![node_type("Take", &[("seed", "note")], "note")];
    let declaring = definition(
        types.clone(),
        vec![instance("x", "Take", &[("seed", "x")]).first("seed", "")],
        &["x"],
    );
    let refusal = Run::<Infallible>::start(
        &declaring,
        Arguments::new(),
        10,
        &mut IdSource::resumed_at(None),
    )
    .expect_err("nothing left to issue");
    assert_eq!(refusal, StartRefusal::SourceExhausted);
    assert_eq!(
        refusal.to_string(),
        "the identifier source has issued every identifier, so no first context can be made"
    );

    // The control: a workflow declaring none needs nothing of the source.
    let declaring_none = definition(types, vec![instance("x", "Take", &[])], &["x"]);
    let mut source = IdSource::new();
    let argument = ctx(&mut source, "note");
    let arguments = Arguments::new().supply("x", "seed", argument);
    assert!(
        Run::<Infallible>::start(
            &declaring_none,
            arguments,
            10,
            &mut IdSource::resumed_at(None)
        )
        .is_ok()
    );
}

#[cfg(test)]
#[test]
fn first_shares_no_identifier() {
    let types = vec![
        node_type("Take", &[("seed", "note")], "note"),
        node_type("Pair", &[("left", "note"), ("right", "note")], "note"),
    ];
    let instances = vec![
        instance("x", "Take", &[("seed", "x")]).first("seed", ""),
        instance("j", "Pair", &[("left", "x")]),
    ];
    let workflow = definition(types, instances, &["j"]);

    // The argument made from one source, and the run lent another that has
    // issued nothing: the first context is made under the argument's
    // identifier, and the run is refused naming it.
    let argument = ctx(&mut IdSource::new(), "note");
    let held = argument.id();
    let arguments = Arguments::new().supply("j", "right", argument);
    let refusal = Run::<Infallible>::start(&workflow, arguments.clone(), 10, &mut IdSource::new())
        .expect_err("two contexts under one identifier");
    assert_eq!(refusal, StartRefusal::SharedIdentifiers(vec![held]));

    // The control: lent the source the argument came from, it starts.
    let mut source = IdSource::new();
    let argument = ctx(&mut source, "note");
    let arguments = Arguments::new().supply("j", "right", argument);
    assert!(Run::<Infallible>::start(&workflow, arguments, 10, &mut source).is_ok());
}

/// Drive a run of `workflow` to its ending, each activation producing a fresh
/// context: the ending, and each activation's instance with the identifiers it
/// was given and the one it produced, in order.
#[cfg(test)]
#[allow(clippy::type_complexity)]
fn passes(
    workflow: &WorkflowDefinition,
    arguments: Arguments,
    budget: usize,
    source: &mut IdSource,
) -> (
    RunEnding<Infallible>,
    Vec<(String, Vec<ContextId>, ContextId)>,
) {
    let mut run = Run::<Infallible>::start(workflow, arguments, budget, source).expect("it starts");
    let mut passes = Vec::new();
    loop {
        match run.step() {
            Step::Gather(instance) => {
                unreachable!("no binding here is taken part by part, and {instance} gathers")
            }
            Step::Activate(activation) => {
                let declared = activation
                    .output()
                    .expect("no router among these workflows");
                let produced = ctx(source, declared.as_str());
                passes.push((
                    activation.instance().to_owned(),
                    activation.inputs().iter().map(|(_, c)| c.id()).collect(),
                    produced.id(),
                ));
                run.produced(produced).expect("of the declared type");
            }
            Step::Ended(ending) => return (ending, passes),
        }
    }
}

#[cfg(test)]
#[test]
fn output_walks_every_edge() {
    let mut source = IdSource::new();
    let types = vec![
        node_type("Src", &[], "note"),
        node_type("Take", &[("seed", "note")], "note"),
        node_type("Pair", &[("left", "note"), ("right", "note")], "note"),
    ];
    // p is given its declared first context and then q's output, and comes
    // before its two consumers, so it produces twice before either runs. The
    // designated instance joins the two consumers and comes last, so it runs
    // once each consumer has run its two passes.
    let instances = vec![
        instance("q", "Src", &[]),
        instance("p", "Take", &[("seed", "q")]).first("seed", ""),
        instance("c1", "Take", &[("seed", "p")]),
        instance("c2", "Take", &[("seed", "p")]),
        instance("j", "Pair", &[("left", "c1"), ("right", "c2")]),
    ];
    let workflow = definition(types, instances, &["j"]);
    let (ending, passes) = passes(&workflow, Arguments::new(), 20, &mut source);
    assert!(matches!(ending, RunEnding::Completed(_)), "{ending:?}");
    let of = |name: &str| -> Vec<(Vec<ContextId>, ContextId)> {
        passes
            .iter()
            .filter(|(instance, _, _)| instance == name)
            .map(|(_, given, made)| (given.clone(), *made))
            .collect()
    };
    let made: Vec<ContextId> = of("p").iter().map(|(_, made)| *made).collect();
    assert_eq!(made.len(), 2);
    let names: Vec<&str> = passes.iter().map(|(name, _, _)| name.as_str()).collect();
    assert_eq!(names, ["q", "p", "p", "c1", "c1", "c2", "c2", "j"]);

    // Each consumer is given the first output, then the second.
    for consumer in ["c1", "c2"] {
        let given: Vec<Vec<ContextId>> = of(consumer).into_iter().map(|(given, _)| given).collect();
        assert_eq!(given, [vec![made[0]], vec![made[1]]], "{consumer}");
    }
}

#[cfg(test)]
#[test]
fn budget_counts_each_pass() {
    let mut source = IdSource::new();
    // One instance reading its own output, declaring its first context: it
    // runs again on every output, until the budget stops it. The designated
    // instance reads it and comes after it, so it is never offered while the
    // first is ready.
    let types = vec![node_type("Take", &[("seed", "note")], "note")];
    let instances = vec![
        instance("x", "Take", &[("seed", "x")]).first("seed", ""),
        instance("after", "Take", &[("seed", "x")]),
    ];
    let workflow = definition(types, instances, &["after"]);
    let (ending, passes) = passes(&workflow, Arguments::new(), 5, &mut source);
    assert!(
        matches!(ending, RunEnding::BudgetExceeded { budget: 5 }),
        "{ending:?}"
    );
    // Five activations of one instance, each given the one before's output.
    assert_eq!(passes.len(), 5);
    for pair in passes.windows(2) {
        assert_eq!(pair[0].0, "x");
        assert_eq!(pair[1].1, [pair[0].2]);
    }
}

/// The workflow of [`budget_counts_each_pass`]: `x` reads its own output and
/// runs again on every one, and `after` is never offered while `x` is ready.
#[cfg(test)]
fn endless() -> WorkflowDefinition {
    let types = vec![node_type("Take", &[("seed", "note")], "note")];
    let instances = vec![
        instance("x", "Take", &[("seed", "x")]).first("seed", ""),
        instance("after", "Take", &[("seed", "x")]),
    ];
    definition(types, instances, &["after"])
}

#[cfg(test)]
#[test]
fn no_budget_keeps_offering() {
    let mut source = IdSource::new();
    let workflow = endless();
    let mut run =
        Run::<Infallible>::start(&workflow, Arguments::new(), None, &mut source).expect("starts");
    // Far past any budget the other tests give, every step still activates.
    for number in 1..=200 {
        let Step::Activate(activation) = run.step() else {
            panic!("a run with no budget ended at activation {number}");
        };
        assert_eq!(activation.number(), number);
        run.produced(ctx(&mut source, "note")).expect("accepted");
    }

    // A budget run out elsewhere still ends it, over what it had spent.
    let Step::Activate(_) = run.step() else {
        panic!("the next activation");
    };
    assert!(matches!(
        run.over_budget(),
        Ok(RunEnding::BudgetExceeded { budget: 201 })
    ));
}

#[cfg(test)]
proptest! {
    /// A well-formed definition run with no budget completes as it does under
    /// a budget just large enough, activating the same instances in turn.
    #[test]
    fn no_budget_completes_as_a_budget_does(workflow in well_formed_definition()) {
        let mut source = IdSource::new();
        let arguments = every_parameter_supplied(&workflow, &mut source);
        let (counted, counted_order) = drive(&workflow, arguments, workflow.instances.len(), &mut source);

        let mut source = IdSource::new();
        let arguments = every_parameter_supplied(&workflow, &mut source);
        let (uncounted, uncounted_order) = drive(&workflow, arguments, None, &mut source);

        prop_assert!(matches!(counted, RunEnding::Completed(_)), "{:?}", counted);
        prop_assert!(matches!(uncounted, RunEnding::Completed(_)), "{:?}", uncounted);
        prop_assert_eq!(names(&counted_order), names(&uncounted_order));
    }
}

/// A router given a draft and a review, with two branches after it: `revise`
/// taking its inputs `review` and `draft`, and `close` taking its input
/// `review`. The designated instance is on a third branch, which no test takes.
#[cfg(test)]
fn branching() -> WorkflowDefinition {
    let types = vec![
        node_type("Src", &[], "note"),
        node_type("route", &[("draft", "note"), ("review", "note")], "note").routing(),
        node_type("revise", &[("verdict", "note"), ("draft", "note")], "note"),
        node_type("Take", &[("seed", "note")], "note"),
    ];
    let instances = vec![
        instance("d", "Src", &[]),
        instance("w", "Src", &[]),
        instance("r", "route", &[("draft", "d"), ("review", "w")]).branching(&[
            ("revise", &["revise"]),
            ("both", &["close", "revise"]),
            ("end", &["out"]),
        ]),
        instance("revise", "revise", &[])
            .taking("verdict", "r", "review")
            .taking("draft", "r", "draft"),
        instance("close", "Take", &[]).taking("seed", "r", "review"),
        instance("out", "Take", &[]).taking("seed", "r", "review"),
    ];
    definition(types, instances, &["out"])
}

/// The run of `branching()` up to its router's activation, with what the two
/// sources produced.
#[cfg(test)]
fn at_the_router<'w>(
    workflow: &'w WorkflowDefinition,
    source: &mut IdSource,
) -> (Run<'w, Infallible>, Context, Context) {
    let mut run = Run::<Infallible>::start(workflow, Arguments::new(), 20, source).expect("sound");
    let mut made = Vec::new();
    for expected in ["d", "w"] {
        assert_eq!(offered(&mut run).instance(), expected);
        let output = ctx(source, "note");
        made.push(output.clone());
        run.produced(output).expect("of the declared type");
    }
    assert_eq!(offered(&mut run).instance(), "r");
    (run, made[0].clone(), made[1].clone())
}

#[cfg(test)]
#[test]
fn routed_walks_chosen() {
    let workflow = branching();

    // Named for the first branch: it is given the very review and draft the
    // router was given, and the other branch is given nothing.
    let mut source = IdSource::new();
    let (mut run, draft, review) = at_the_router(&workflow, &mut source);
    run.routed(vec!["revise".to_owned()])
        .expect("a router naming a branch it has an edge into");
    let next = offered(&mut run);
    assert_eq!(next.instance(), "revise");
    assert!(next.inputs()[0].1.is(&review));
    assert!(next.inputs()[1].1.is(&draft));
    run.produced(ctx(&mut source, "note")).expect("revised");
    match run.step() {
        Step::Ended(RunEnding::Quiescent { waiting }) => {
            assert!(waiting.contains(&"close".to_owned()), "{waiting:?}");
        }
        other => panic!("close is given nothing, and the run can go no further: {other:?}"),
    }

    // Named for both: each is given its own.
    let mut source = IdSource::new();
    let (mut run, draft, review) = at_the_router(&workflow, &mut source);
    run.routed(vec!["close".to_owned(), "revise".to_owned()])
        .expect("both branches");
    let mut given = HashMap::new();
    for _ in 0..2 {
        let next = offered(&mut run);
        given.insert(next.instance().to_owned(), next.inputs().to_vec());
        run.produced(ctx(&mut source, "note"))
            .expect("of the declared type");
    }
    assert!(given["revise"][1].1.is(&draft));
    assert!(given["close"][0].1.is(&review));
}

#[cfg(test)]
#[test]
fn bad_route_refused() {
    let workflow = branching();
    let mut source = IdSource::new();
    let (mut run, _, _) = at_the_router(&workflow, &mut source);

    // An output reported for a router, which makes none.
    assert_eq!(
        run.produced(ctx(&mut source, "note")),
        Err(OutputRefusal::RouterOutput {
            instance: "r".to_owned()
        })
    );
    // An instance no edge out of the router enters, beside one that is fine.
    assert_eq!(
        run.routed(vec!["revise".to_owned(), "never".to_owned()]),
        Err(OutputRefusal::NoEdgeTo {
            instance: "r".to_owned(),
            named: "never".to_owned(),
        })
    );
    // Refused, nothing was walked: the router is still outstanding.
    assert_eq!(offered(&mut run).instance(), "r");

    // Naming none is a route: the run goes nowhere from here.
    run.routed(Vec::new()).expect("a router may name nothing");
    assert!(matches!(
        run.step(),
        Step::Ended(RunEnding::Quiescent { .. })
    ));

    // A transform's output reported with a route.
    let mut source = IdSource::new();
    let mut run =
        Run::<Infallible>::start(&workflow, Arguments::new(), 20, &mut source).expect("sound");
    assert_eq!(offered(&mut run).instance(), "d");
    assert_eq!(
        run.routed(vec!["r".to_owned()]),
        Err(OutputRefusal::NotARouter {
            instance: "d".to_owned()
        })
    );
    assert_eq!(offered(&mut run).instance(), "d");
}

#[cfg(test)]
#[test]
fn route_not_a_branch_refused() {
    let workflow = branching();
    let mut source = IdSource::new();
    let (mut run, draft, _) = at_the_router(&workflow, &mut source);

    // Each instance an edge enters, and together not a branch: refused naming
    // what was named and the branches declared, and nothing walked.
    let refused = run
        .routed(vec!["close".to_owned()])
        .expect_err("close alone is no branch");
    assert_eq!(
        refused,
        OutputRefusal::NotABranch {
            instance: "r".to_owned(),
            named: vec!["close".to_owned()],
            branches: workflow.instances[2].branches.clone(),
        }
    );
    assert_eq!(
        refused.to_string(),
        "r named close, which is not one of its branches: revise = revise; both = close, revise; end = out"
    );
    assert_eq!(offered(&mut run).instance(), "r");

    // A branch named in another order, one instance twice, is that branch.
    run.routed(vec![
        "revise".to_owned(),
        "close".to_owned(),
        "revise".to_owned(),
    ])
    .expect("the branch both");
    let mut offered_next = Vec::new();
    for _ in 0..2 {
        let next = offered(&mut run);
        offered_next.push(next.instance().to_owned());
        if next.instance() == "revise" {
            assert!(next.inputs()[1].1.is(&draft));
        }
        run.produced(ctx(&mut source, "note"))
            .expect("of the declared type");
    }
    offered_next.sort();
    assert_eq!(offered_next, ["close", "revise"]);
}

/// A router `r` given `d`'s output, with `y` taking its input on `yes`, and
/// `j`, designated, reading `y`'s output or, on `no`, the router's input.
#[cfg(test)]
fn meeting() -> WorkflowDefinition {
    let types = vec![
        node_type("Src", &[], "note"),
        node_type("route", &[("draft", "note")], "note").routing(),
        node_type("Take", &[("seed", "note")], "note"),
    ];
    let instances = vec![
        instance("d", "Src", &[]),
        instance("r", "route", &[("draft", "d")]).branching(&[("yes", &["y"]), ("no", &["j"])]),
        instance("y", "Take", &[]).taking("seed", "r", "draft"),
        instance("j", "Take", &[]).either("seed", &[("y", None), ("r", Some("draft"))]),
    ];
    definition(types, instances, &["j"])
}

#[cfg(test)]
#[test]
fn routed_into_an_alternative() {
    let workflow = meeting();
    let start = |source: &mut IdSource| {
        let mut run =
            Run::<Infallible>::start(&workflow, Arguments::new(), 10, source).expect("sound");
        assert_eq!(offered(&mut run).instance(), "d");
        let draft = ctx(source, "note");
        run.produced(draft.clone()).expect("of the declared type");
        assert_eq!(offered(&mut run).instance(), "r");
        (run, draft)
    };

    // Named the node an edge enters through its second source only: accepted,
    // and the node is given the router's input.
    let mut source = IdSource::new();
    let (mut run, draft) = start(&mut source);
    run.routed(vec!["j".to_owned()])
        .expect("an edge out of the router enters j");
    let next = offered(&mut run);
    assert_eq!(next.instance(), "j");
    assert!(next.inputs()[0].1.is(&draft));
    let result = ctx(&mut source, "note");
    run.produced(result.clone()).expect("of the declared type");
    match run.step() {
        Step::Ended(RunEnding::Completed(made)) => assert!(made.is(&result)),
        other => panic!("the designated node made its output: {other:?}"),
    }

    // The other branch: the node is given what `y` made.
    let mut source = IdSource::new();
    let (mut run, _) = start(&mut source);
    run.routed(vec!["y".to_owned()]).expect("a branch");
    assert_eq!(offered(&mut run).instance(), "y");
    let made = ctx(&mut source, "note");
    run.produced(made.clone()).expect("of the declared type");
    let next = offered(&mut run);
    assert_eq!(next.instance(), "j");
    assert!(next.inputs()[0].1.is(&made));

    // Nowhere: the node is given nothing, and the run can go no further.
    let mut source = IdSource::new();
    let (mut run, _) = start(&mut source);
    run.routed(Vec::new()).expect("a router may name nothing");
    match run.step() {
        Step::Ended(RunEnding::Quiescent { waiting }) => assert_eq!(waiting, ["y", "j"]),
        other => panic!("nothing more can activate: {other:?}"),
    }
}

#[cfg(test)]
#[test]
fn alternative_taken_part_by_part_gives_its_gathering() {
    // On `yes`, `w` takes `d`'s list part by part; `j` reads what `w` gives
    // back or, on `no`, the router's input: the gathering, not a part.
    let types = vec![
        node_type("Src", &[], "item"),
        node_type("route", &[("draft", "item")], "item").routing(),
        node_type("Work", &[("gate", "item"), ("item", "item")], "item"),
        node_type("Take", &[("seed", "item")], "item"),
    ];
    let instances = vec![
        instance("d", "Src", &[]),
        instance("r", "route", &[("draft", "d")]).branching(&[("yes", &["w"]), ("no", &["j"])]),
        instance("w", "Work", &[("item", "d")])
            .taking("gate", "r", "draft")
            .each("item"),
        instance("j", "Take", &[]).either("seed", &[("w", None), ("r", Some("draft"))]),
    ];
    let workflow = definition(types, instances, &["j"]);
    assert_eq!(validate_wiring(&workflow), Vec::new());
    let mut source = IdSource::new();
    let mut run =
        Run::<Infallible>::start(&workflow, Arguments::new(), None, &mut source).expect("sound");
    let (mut parts, mut seed) = (Vec::new(), None);
    let mut made = Some(list(&mut source, 2, "\n"));
    let ending = loop {
        match run.step() {
            Step::Ended(ending) => break ending,
            Step::Gather(instance) => {
                assert_eq!(instance, "w");
                run.gather(&mut source).expect("due");
            }
            Step::Activate(activation) => match activation.instance() {
                "d" => run
                    .produced(made.take().expect("d runs once"))
                    .expect("a list"),
                "r" => run.routed(vec!["w".to_owned()]).expect("a branch"),
                "w" => {
                    let output = ctx(&mut source, "item");
                    parts.push(output.clone());
                    run.produced(output).expect("a part")
                }
                _ => {
                    seed = Some(activation.inputs()[0].1.clone());
                    run.produced(ctx(&mut source, "item")).expect("declared")
                }
            },
        }
    };
    assert!(matches!(ending, RunEnding::Completed(_)), "{ending:?}");
    let seed = seed.expect("j ran");
    assert_eq!(parts.len(), 2);
    assert_eq!(
        seed.parts().len(),
        2,
        "j is given the gathering of w's parts"
    );
    for (part, output) in seed.parts().iter().zip(&parts) {
        assert!(part.is(output));
    }
}

/// A review loop with a branch beside it: `d` drafts from a brief and what the
/// router `r` sends back, declaring its first; `x` and `s` read every
/// draft; `r` sends it `back` to `d`, `both` back and to `y`, or `on` to `f`
/// and `y`; `j` joins `x` and `y`, `m` the draft and `s`, `g` the `y` and
/// `f` of the pass the loop ends on; and `never` reads only itself, so a run
/// ends quiescent once everything else is done.
#[cfg(test)]
fn branching_loop() -> WorkflowDefinition {
    let types = vec![
        node_type("Src", &[], "note"),
        node_type("Draft", &[("brief", "note"), ("feedback", "note")], "note"),
        node_type("Route", &[("draft", "note")], "note").routing(),
        node_type("Take", &[("input", "note")], "note"),
        node_type("Pair", &[("left", "note"), ("right", "note")], "note"),
    ];
    let instances = vec![
        instance("b", "Src", &[]),
        instance("d", "Draft", &[("brief", "b")])
            .taking("feedback", "r", "draft")
            .first("feedback", ""),
        instance("x", "Take", &[("input", "d")]),
        instance("s", "Take", &[("input", "d")]),
        instance("r", "Route", &[("draft", "d")]).branching(&[
            ("back", &["d"]),
            ("both", &["d", "y"]),
            ("on", &["f", "y"]),
            ("end", &["never"]),
        ]),
        instance("y", "Take", &[]).taking("input", "r", "draft"),
        instance("f", "Take", &[]).taking("input", "r", "draft"),
        instance("j", "Pair", &[("left", "x"), ("right", "y")]),
        instance("m", "Pair", &[("left", "d"), ("right", "s")]),
        instance("g", "Pair", &[("left", "y"), ("right", "f")]),
        instance("never", "Take", &[]).taking("input", "r", "draft"),
    ];
    definition(types, instances, &["never"])
}

/// What a run of `branching_loop` did: each activation's instance with, for
/// each input, the pass of `d` it was made from, `None` for one made from no
/// draft.
#[cfg(test)]
type Seen = Vec<(String, Vec<Option<usize>>)>;

/// Where a drive of `branching_loop` stopped: what it saw, the record when it
/// stopped short of the ending, the identifier source, and the pass of `d`
/// each context was made from.
#[cfg(test)]
type Driven = (
    Seen,
    Option<String>,
    IdSource,
    HashMap<ContextId, Option<usize>>,
);

/// `branching_loop` run with the router choosing `routes`, one a pass -
/// `back`, `both`, `on` or nothing, and nothing once they run out - to its
/// ending, or until `stop_after` activations.
#[cfg(test)]
fn drive_loop(
    workflow: &WorkflowDefinition,
    routes: &[Option<&str>],
    stop_after: Option<usize>,
) -> Driven {
    let mut source = IdSource::new();
    let run = Run::<()>::start(workflow, Arguments::new(), 200, &mut source).expect("it starts");
    continue_loop(run, source, routes, stop_after, Vec::new(), HashMap::new())
}

/// `drive_loop` from a run already under way, having seen `seen`.
#[cfg(test)]
fn continue_loop(
    mut run: Run<'_, ()>,
    mut source: IdSource,
    routes: &[Option<&str>],
    stop_after: Option<usize>,
    mut seen: Seen,
    mut made_from: HashMap<ContextId, Option<usize>>,
) -> Driven {
    let branch = |name: &str| -> Vec<String> {
        match name {
            "back" => vec!["d".to_owned()],
            "both" => vec!["y".to_owned(), "d".to_owned()],
            _ => vec!["f".to_owned(), "y".to_owned()],
        }
    };
    loop {
        if stop_after.is_some_and(|stop| seen.len() == stop) {
            let record = run.record(&source);
            return (seen, Some(record), source, made_from);
        }
        match run.step() {
            Step::Gather(instance) => {
                unreachable!("no binding here is taken part by part, and {instance} gathers")
            }
            Step::Ended(_) => return (seen, None, source, made_from),
            Step::Activate(activation) => {
                let instance = activation.instance().to_owned();
                let drafts: Vec<Option<usize>> = activation
                    .inputs()
                    .iter()
                    .map(|(_, given)| made_from.get(&given.id()).copied().flatten())
                    .collect();
                let passes = seen.iter().filter(|(name, _)| *name == instance).count();
                seen.push((instance.clone(), drafts.clone()));
                if instance == "r" {
                    let named = routes
                        .get(passes)
                        .copied()
                        .flatten()
                        .map_or(Vec::new(), branch);
                    run.routed(named).expect("a branch");
                } else {
                    let output = ctx(&mut source, "note");
                    let from = match instance.as_str() {
                        "d" => Some(passes),
                        _ => drafts.iter().copied().flatten().next(),
                    };
                    made_from.insert(output.id(), from);
                    run.produced(output).expect("of the declared type");
                }
            }
        }
    }
}

/// What `name` was given on each of its passes, as the passes of `d` its
/// inputs were made from.
#[cfg(test)]
fn passes_of_instance(seen: &Seen, name: &str) -> Vec<Vec<Option<usize>>> {
    seen.iter()
        .filter(|(instance, _)| instance == name)
        .map(|(_, drafts)| drafts.clone())
        .collect()
}

#[cfg(test)]
#[test]
fn branch_reads_its_own_pass() {
    let workflow = branching_loop();
    // Back, then back and to `y`, then nowhere: `y` runs on the second pass
    // only, and `j` beside it is given the `x` of that pass, not the first.
    let routes = [Some("back"), Some("both"), None];
    let (seen, _, _, _) = drive_loop(&workflow, &routes, None);
    assert_eq!(passes_of_instance(&seen, "y"), [vec![Some(1)]]);
    assert_eq!(passes_of_instance(&seen, "j"), [vec![Some(1), Some(1)]]);
    assert_eq!(
        passes_of_instance(&seen, "x"),
        [vec![Some(0)], vec![Some(1)], vec![Some(2)]]
    );
    assert!(passes_of_instance(&seen, "f").is_empty());

    // Resumed from a record taken after `y` and before `j`, the run goes on
    // exactly as it did.
    let stop = seen
        .iter()
        .position(|(instance, _)| instance == "j")
        .expect("j ran");
    let (before, record, _, made_from) = drive_loop(&workflow, &routes, Some(stop));
    let (resumed, source) =
        Run::<()>::resume(&workflow, &record.expect("stopped short")).expect("it resumes");
    let (after, _, _, _) = continue_loop(resumed, source, &routes, None, before, made_from);
    assert_eq!(after, seen);
}

#[cfg(test)]
#[test]
fn unpaired_run_refused() {
    // `j` joining `k`, sent the draft when it goes back alone, and `f`, sent
    // it when the loop ends - two branches no route takes together: refused
    // before anything runs, naming it and the passes of each of its inputs.
    let mut workflow = branching_loop();
    workflow.instances[4] = instance("r", "Route", &[("draft", "d")]).branching(&[
        ("back", &["d", "k"]),
        ("both", &["d", "y"]),
        ("on", &["f", "y"]),
        ("end", &["never"]),
    ]);
    workflow.instances[7] = instance("j", "Pair", &[("left", "k"), ("right", "f")]);
    workflow
        .instances
        .push(instance("k", "Take", &[]).taking("input", "r", "draft"));
    let mut source = IdSource::new();
    let refused =
        Run::<()>::start(&workflow, Arguments::new(), 200, &mut source).expect_err("j has no pass");
    assert_eq!(
        refused,
        StartRefusal::Wiring(vec![WiringDefect::Unpaired(crate::Unpaired {
            instance: "j".to_owned(),
            inputs: vec![
                (
                    "left".to_owned(),
                    "the passes on which 'r' takes 'back'".to_owned()
                ),
                (
                    "right".to_owned(),
                    "the passes on which 'r' takes 'on'".to_owned()
                ),
            ],
            orders: Vec::new(),
            parted: Some("r".to_owned()),
        })])
    );
    assert_eq!(
        refused.to_string(),
        "the workflow carries 1 wiring defect: the inputs of 'j' come on passes no one of which \
         encloses the others, so no activation of it could be given one pass's contexts: 'left' \
         on the passes on which 'r' takes 'back', 'right' on the passes on which 'r' takes 'on'; no one route of 'r' leads to them all"
    );

    // The control: the loop with its join reading the two branches a route
    // takes together starts.
    assert!(Run::<()>::start(&branching_loop(), Arguments::new(), 200, &mut source).is_ok());
}

#[cfg(test)]
proptest! {
    /// Whatever the router chooses, every activation of a node reading two
    /// inputs is given both from one pass of the loop, and the order the
    /// definition carries its instances in changes nothing any activation is
    /// given.
    #[test]
    fn passes_ignore_instance_order(
        choices in proptest::collection::vec(0..4usize, 0..5),
        rotation in 0..10usize,
    ) {
        let routes: Vec<Option<&str>> = choices
            .iter()
            .map(|&choice| ["back", "both", "on"].get(choice).copied())
            .collect();
        let workflow = branching_loop();
        let (seen, _, _, _) = drive_loop(&workflow, &routes, None);

        // The loop goes round while the router sends the draft back, `j` runs
        // once for each time it sent it to `y` as well, and `g` once if the
        // loop ended sending it on: what follows is asked of every one of
        // those passes, and of none that did not happen.
        let looped = routes
            .iter()
            .take_while(|choice| matches!(choice, Some("back" | "both")));
        let both = looped.filter(|choice| **choice == Some("both")).count();
        let ended_on = routes
            .iter()
            .find(|choice| !matches!(choice, Some("back" | "both")))
            == Some(&Some("on"));
        prop_assert_eq!(
            passes_of_instance(&seen, "j").len(),
            both + usize::from(ended_on)
        );
        prop_assert_eq!(passes_of_instance(&seen, "g").len(), usize::from(ended_on));
        prop_assert_eq!(
            passes_of_instance(&seen, "m").len(),
            passes_of_instance(&seen, "d").len()
        );

        for pair in ["j", "m", "g"] {
            for drafts in passes_of_instance(&seen, pair) {
                prop_assert_eq!(drafts[0], drafts[1], "{} given two passes", pair);
            }
        }

        let mut reordered = workflow.clone();
        reordered.instances.reverse();
        let length = reordered.instances.len();
        reordered.instances.rotate_left(rotation % length);
        let (again, _, _, _) = drive_loop(&reordered, &routes, None);
        let sorted = |mut seen: Seen| {
            seen.sort();
            seen
        };
        prop_assert_eq!(sorted(seen), sorted(again));
    }
}

#[cfg(test)]
#[test]
fn inputs_given_where_nothing_binds() {
    let mut source = IdSource::new();
    let types = vec![
        node_type("Src", &[], "note"),
        node_type("Pair", &[("left", "note"), ("right", "note")], "note"),
    ];
    // Two instances past the first, each with one parameter wired and one
    // that nothing binds, and neither marked in any way.
    let instances = vec![
        instance("a", "Src", &[]),
        instance("b", "Pair", &[("left", "a")]),
        instance("c", "Pair", &[("left", "b")]),
    ];
    let workflow = definition(types, instances, &["c"]);

    // Given nothing, the run is refused naming both, in the definition's order.
    let refusal = Run::<Infallible>::start(&workflow, Arguments::new(), 10, &mut source)
        .expect_err("two inputs are not given");
    assert_eq!(
        signature(refusal),
        vec![
            SignatureFault::ParameterUnfilled {
                instance: "b".to_owned(),
                parameter: "right".to_owned(),
                expected: context_type("note"),
            },
            SignatureFault::ParameterUnfilled {
                instance: "c".to_owned(),
                parameter: "right".to_owned(),
                expected: context_type("note"),
            },
        ]
    );

    // Given both, each instance is given its own beside what is wired to it.
    let (for_b, for_c) = (ctx(&mut source, "note"), ctx(&mut source, "note"));
    let (b_id, c_id) = (for_b.id(), for_c.id());
    let arguments = Arguments::new()
        .supply("b", "right", for_b)
        .supply("c", "right", for_c);
    let mut run =
        Run::<Infallible>::start(&workflow, arguments, 10, &mut source).expect("every input given");
    let mut given = Vec::new();
    loop {
        match run.step() {
            Step::Gather(instance) => {
                unreachable!("no binding here is taken part by part, and {instance} gathers")
            }
            Step::Activate(activation) => {
                let inputs: Vec<(String, ContextId)> = activation
                    .inputs()
                    .iter()
                    .map(|(parameter, context)| (parameter.clone(), context.id()))
                    .collect();
                let produced = ctx(&mut source, "note");
                given.push((activation.instance().to_owned(), inputs, produced.id()));
                run.produced(produced).expect("of the declared type");
            }
            Step::Ended(ending) => {
                assert!(matches!(ending, RunEnding::Completed(_)), "{ending:?}");
                break;
            }
        }
    }
    let (a_out, b_out) = (given[0].2, given[1].2);
    assert_eq!(
        given
            .iter()
            .map(|(name, inputs, _)| (name.as_str(), inputs.clone()))
            .collect::<Vec<_>>(),
        vec![
            ("a", vec![]),
            (
                "b",
                vec![("left".to_owned(), a_out), ("right".to_owned(), b_id)]
            ),
            (
                "c",
                vec![("left".to_owned(), b_out), ("right".to_owned(), c_id)]
            ),
        ]
    );
}

#[cfg(test)]
#[test]
fn argument_for_no_parameter_is_refused() {
    let mut source = IdSource::new();
    let workflow = one_input("note");
    let good = ctx(&mut source, "note");

    // A typo in the instance name. Ignoring it leaves the real parameter
    // unfilled while the caller believes it supplied one.
    let arguments = Arguments::new().supply("e", "seed", good.clone()).supply(
        "ee",
        "seed",
        ctx(&mut source, "note"),
    );
    let refusal = Run::<Infallible>::start(&workflow, arguments, 10, &mut source)
        .expect_err("an argument naming no instance is refused");
    assert_eq!(
        signature(refusal),
        vec![SignatureFault::ArgumentMatchesNothing {
            instance: "ee".to_owned(),
            parameter: "seed".to_owned(),
        }]
    );

    // And a typo in the parameter name.
    let arguments =
        Arguments::new()
            .supply("e", "seed", good)
            .supply("e", "sead", ctx(&mut source, "note"));
    let refusal = Run::<Infallible>::start(&workflow, arguments, 10, &mut source)
        .expect_err("an argument naming no parameter is refused");
    assert_eq!(
        signature(refusal),
        vec![SignatureFault::ArgumentMatchesNothing {
            instance: "e".to_owned(),
            parameter: "sead".to_owned(),
        }]
    );

    // A parameter given two arguments is the same question from the other side.
    let arguments = Arguments::new()
        .supply("e", "seed", ctx(&mut source, "note"))
        .supply("e", "seed", ctx(&mut source, "note"));
    let refusal = Run::<Infallible>::start(&workflow, arguments, 10, &mut source)
        .expect_err("a parameter supplied twice is refused");
    assert_eq!(
        signature(refusal),
        vec![SignatureFault::ParameterSuppliedTwice {
            instance: "e".to_owned(),
            parameter: "seed".to_owned(),
        }]
    );

    // Both typos at once are two faults.
    let arguments = Arguments::new()
        .supply("e", "seed", ctx(&mut source, "note"))
        .supply("ee", "seed", ctx(&mut source, "note"))
        .supply("e", "sead", ctx(&mut source, "note"));
    let refusal = Run::<Infallible>::start(&workflow, arguments, 10, &mut source)
        .expect_err("two arguments matching nothing are refused");
    assert_eq!(
        signature(refusal),
        vec![
            SignatureFault::ArgumentMatchesNothing {
                instance: "ee".to_owned(),
                parameter: "seed".to_owned(),
            },
            SignatureFault::ArgumentMatchesNothing {
                instance: "e".to_owned(),
                parameter: "sead".to_owned(),
            },
        ]
    );
}

#[cfg(test)]
#[test]
fn signature_filled_exactly_starts() {
    let mut source = IdSource::new();
    // Two instances whose node types each declare a parameter called the
    // same thing, for two different context types, and `p` and `p2`, two
    // instances of one node type: separate parameters, all of them.
    let types = vec![
        node_type("Alpha", &[("seed", "note")], "note"),
        node_type("Beta", &[("seed", "diff")], "note"),
        node_type(
            "Join",
            &[("left", "note"), ("right", "note"), ("extra", "note")],
            "note",
        ),
    ];
    let instances = vec![
        instance("p", "Alpha", &[]),
        instance("q", "Beta", &[]),
        instance("p2", "Alpha", &[]),
        instance(
            "j",
            "Join",
            &[("left", "p"), ("right", "q"), ("extra", "p2")],
        ),
    ];
    let workflow = definition(types, instances, &["j"]);

    // One argument per parameter nothing binds, each of the declared type.
    let alpha_seed = ctx(&mut source, "note");
    let beta_seed = ctx(&mut source, "diff");
    let (alpha_id, beta_id) = (alpha_seed.id(), beta_seed.id());
    let p2_seed = ctx(&mut source, "note");
    let p2_id = p2_seed.id();
    let arguments = Arguments::new()
        .supply("p", "seed", alpha_seed)
        .supply("q", "seed", beta_seed)
        .supply("p2", "seed", p2_seed);

    let mut run = Run::<Infallible>::start(&workflow, arguments, 10, &mut source)
        .expect("the signature is filled");

    // Each instance is given its own argument rather than one shared by
    // name, which is the whole point of addressing them per instance.
    let mut seen = Vec::new();
    loop {
        match run.step() {
            Step::Gather(instance) => {
                unreachable!("no binding here is taken part by part, and {instance} gathers")
            }
            Step::Ended(ending) => {
                assert!(matches!(ending, RunEnding::Completed(_)), "{ending:?}");
                break;
            }
            Step::Activate(activation) => {
                // Same node type, same parameter name, its own argument.
                if activation.instance() == "p" {
                    assert_eq!(activation.inputs()[0].1.id(), alpha_id);
                }
                if activation.instance() == "p2" {
                    assert_eq!(activation.inputs()[0].1.id(), p2_id);
                }
                if activation.instance() == "q" {
                    assert_eq!(activation.inputs().len(), 1, "its one parameter");
                    assert_eq!(activation.inputs()[0].1.id(), beta_id);
                }
                seen.push(activation.instance().to_owned());
                let produced = ctx(&mut source, "note");
                run.produced(produced).expect("an activation was offered");
            }
        }
    }
    assert_eq!(seen, ["p", "q", "p2", "j"]);
}

/// A caller's own failure type, with named variants.
#[cfg(test)]
#[derive(Clone, Debug, PartialEq, Eq)]
enum NodeTrouble {
    Refused(&'static str),
    TimedOut,
}

/// A workflow of two instances that are both ready from the start, the first
/// designated.
#[cfg(test)]
fn two_ready() -> WorkflowDefinition {
    let types = vec![node_type("Src", &[], "note")];
    let instances = vec![instance("a", "Src", &[]), instance("b", "Src", &[])];
    definition(types, instances, &["a"])
}

#[cfg(test)]
#[test]
fn failed_activation_ends_the_run() {
    let mut source = IdSource::new();
    let workflow = two_ready();

    let mut run =
        Run::<NodeTrouble>::start(&workflow, Arguments::new(), 10, &mut source).expect("sound");
    let Step::Activate(activation) = run.step() else {
        panic!("an instance with nothing to wait for is offered")
    };
    assert_eq!(activation.instance(), "a");

    let ending = run
        .fail(NodeTrouble::Refused("the node said no"))
        .expect("an activation was outstanding");

    // The instance is named, and the failure matched as the caller's own value.
    match ending {
        RunEnding::NodeFailed { instance, failure } => {
            assert_eq!(instance, "a");
            assert_eq!(failure, NodeTrouble::Refused("the node said no"));
        }
        other => panic!("a reported failure ends the run as a failure, not {other:?}"),
    }

    // That the run offers nothing further: `fail` consumes the run, so carrying
    // on does not compile.
    crate::compile_fail::assert_refused(
        "run_continues_after_failing",
        "fn after(mut run: agconflo_core::Run<'static, ()>) { let _ = run.fail(()); let _ = run.step(); }",
        "E0382",
        "moved value",
    );

    // `b` was ready the whole time; the same workflow driven without a failure
    // goes on to activate it.
    let (_, activated) = drive(&workflow, Arguments::new(), 10, &mut source);
    assert_eq!(names(&activated), ["a"]);

    // And with `b` designated instead, it is reached - so it really was ready.
    let types = vec![node_type("Src", &[], "note")];
    let instances = vec![instance("a", "Src", &[]), instance("b", "Src", &[])];
    let b_designated = definition(types, instances, &["b"]);
    let (_, activated) = drive(&b_designated, Arguments::new(), 10, &mut source);
    assert_eq!(names(&activated), ["a", "b"]);
}

#[cfg(test)]
#[test]
fn failure_with_no_activation_is_refused() {
    let mut source = IdSource::new();
    let workflow = two_ready();

    // Nothing has been offered yet.
    let run =
        Run::<NodeTrouble>::start(&workflow, Arguments::new(), 10, &mut source).expect("sound");
    assert_eq!(
        run.fail(NodeTrouble::TimedOut).unwrap_err(),
        NothingOutstanding
    );

    // And nothing is outstanding once an outcome has been reported for it.
    let mut run =
        Run::<NodeTrouble>::start(&workflow, Arguments::new(), 10, &mut source).expect("sound");
    let Step::Activate(_) = run.step() else {
        panic!("an instance with nothing to wait for is offered")
    };
    run.produced(ctx(&mut source, "note"))
        .expect("an activation was outstanding");
    assert_eq!(
        run.fail(NodeTrouble::TimedOut).unwrap_err(),
        NothingOutstanding
    );
}

/// The activation a run offers next, or a panic naming what came instead.
#[cfg(test)]
fn offered<F: fmt::Debug>(run: &mut Run<'_, F>) -> Activation {
    match run.step() {
        Step::Gather(instance) => {
            unreachable!("no binding here is taken part by part, and {instance} gathers")
        }
        Step::Activate(activation) => activation,
        Step::Ended(ending) => panic!("expected an activation, the run ended: {ending:?}"),
    }
}

#[cfg(test)]
#[test]
fn undeclared_output_is_refused() {
    let mut source = IdSource::new();
    let workflow = chain(2);
    let mut run =
        Run::<Infallible>::start(&workflow, Arguments::new(), 10, &mut source).expect("sound");

    assert_eq!(offered(&mut run).instance(), "n0");
    // `n0`'s type declares `note`, and it is answered with a `diff`.
    let refusal = run
        .produced(ctx(&mut source, "diff"))
        .expect_err("an output of an undeclared type is refused");
    // Matched as a whole, so a refusal naming the wrong instance or either type
    // wrongly fails, and so a refusal of the other kind cannot stand in for it.
    assert_eq!(
        refusal,
        OutputRefusal::UndeclaredType {
            instance: "n0".to_owned(),
            declared: context_type("note"),
            reported: context_type("diff"),
        }
    );

    // Refused before it was recorded: had it been recorded, `n1` - bound to
    // `n0` - would be ready and offered now.
    assert_eq!(offered(&mut run).instance(), "n0");
}

#[cfg(test)]
#[test]
fn designated_undeclared_output_is_refused() {
    let mut source = IdSource::new();
    // Nothing consumes the designated instance's output, so a run comparing
    // outputs with the parameters they reach checks nothing here.
    let workflow = definition(
        vec![node_type("Src", &[], "note")],
        vec![instance("only", "Src", &[])],
        &["only"],
    );
    let mut run =
        Run::<Infallible>::start(&workflow, Arguments::new(), 10, &mut source).expect("sound");

    offered(&mut run);
    let refusal = run
        .produced(ctx(&mut source, "diff"))
        .expect_err("the result's type is checked too");
    assert_eq!(
        refusal,
        OutputRefusal::UndeclaredType {
            instance: "only".to_owned(),
            declared: context_type("note"),
            reported: context_type("diff"),
        }
    );
    // And the run did not complete with the mistyped result.
    assert_eq!(offered(&mut run).instance(), "only");
}

#[cfg(test)]
#[test]
fn output_of_declared_type_is_accepted() {
    let mut source = IdSource::new();
    // `Summ` changes the type: it takes a `note` and produces a `summary`, so a
    // run comparing an output with its inputs refuses it for being right.
    let types = vec![
        node_type("Src", &[], "note"),
        node_type("Summ", &[("input", "note")], "summary"),
    ];
    let workflow = definition(
        types,
        vec![
            instance("a", "Src", &[]),
            instance("s", "Summ", &[("input", "a")]),
        ],
        &["s"],
    );

    // Answered with a plain context of the declared type.
    let (ending, _) = drive(&workflow, Arguments::new(), 10, &mut source);
    assert!(matches!(ending, RunEnding::Completed(_)), "{ending:?}");

    // And with a composition of the declared type whose part is a `note`: a
    // composition's type is the one it was declared with, whatever its parts'.
    let mut run =
        Run::<Infallible>::start(&workflow, Arguments::new(), 10, &mut source).expect("sound");
    offered(&mut run);
    run.produced(ctx(&mut source, "note"))
        .expect("of the declared type");
    let activation = offered(&mut run);
    let composed = Context::compose(
        &mut source,
        context_type("summary"),
        [&activation.inputs()[0].1],
        "",
    )
    .expect("a fresh source issues");
    run.produced(composed)
        .expect("a composition of the declared type is accepted");
    assert!(matches!(run.step(), Step::Ended(RunEnding::Completed(_))));
}

#[cfg(test)]
#[test]
fn passed_through_argument_is_refused() {
    let mut source = IdSource::new();
    // Declared `note` in and `note` out, so only the identifier is wrong.
    let workflow = one_input("note");
    let argument = ctx(&mut source, "note");
    let held = argument.id();
    let arguments = Arguments::new().supply("e", "seed", argument);
    let mut run = Run::<Infallible>::start(&workflow, arguments, 10, &mut source).expect("sound");

    let activation = offered(&mut run);
    let refusal = run
        .produced(activation.inputs()[0].1.clone())
        .expect_err("an argument handed back is refused");
    assert_eq!(
        refusal,
        OutputRefusal::IdentifierHeld {
            instance: "e".to_owned(),
            id: held,
        }
    );

    // A part the argument was composed from is held too, though it is neither
    // an argument nor an output: handed back, it would be credited to `e`.
    let inner = ctx(&mut source, "note");
    let argument = Context::compose(&mut source, context_type("note"), [&inner], "")
        .expect("a fresh source issues");
    let arguments = Arguments::new().supply("e", "seed", argument);
    let mut run = Run::<Infallible>::start(&workflow, arguments, 10, &mut source).expect("sound");
    offered(&mut run);
    assert_eq!(
        run.produced(inner.clone()),
        Err(OutputRefusal::IdentifierHeld {
            instance: "e".to_owned(),
            id: inner.id(),
        })
    );
}

#[cfg(test)]
#[test]
fn passed_through_output_is_refused() {
    let mut source = IdSource::new();
    // `a` and `b` are not wired to each other, so a run asking only about the
    // instance's own inputs finds nothing to compare.
    let workflow = definition(
        vec![node_type("Src", &[], "note")],
        vec![instance("a", "Src", &[]), instance("b", "Src", &[])],
        &["b"],
    );
    let mut run =
        Run::<Infallible>::start(&workflow, Arguments::new(), 10, &mut source).expect("sound");

    assert_eq!(offered(&mut run).instance(), "a");
    let from_a = ctx(&mut source, "note");
    run.produced(from_a.clone()).expect("a new context");

    assert_eq!(offered(&mut run).instance(), "b");
    let refusal = run
        .produced(from_a.clone())
        .expect_err("another instance's output handed back is refused");
    assert_eq!(
        refusal,
        OutputRefusal::IdentifierHeld {
            instance: "b".to_owned(),
            id: from_a.id(),
        }
    );
}

#[cfg(test)]
#[test]
fn output_composing_its_input_is_accepted() {
    let mut source = IdSource::new();
    let workflow = chain(2);
    let mut run =
        Run::<Infallible>::start(&workflow, Arguments::new(), 10, &mut source).expect("sound");

    offered(&mut run);
    run.produced(ctx(&mut source, "note"))
        .expect("a new context");

    let activation = offered(&mut run);
    let input = activation.inputs()[0].1.clone();
    let composed = Context::compose(&mut source, context_type("note"), [&input], "")
        .expect("a fresh source issues");
    let composed_id = composed.id();
    run.produced(composed)
        .expect("a composition holding the input is new to the run");

    // The result is the composition, holding the input as itself.
    match run.step() {
        Step::Ended(RunEnding::Completed(result)) => {
            assert_eq!(result.id(), composed_id);
            assert_ne!(result.id(), input.id());
            assert_eq!(result.parts()[0].id(), input.id());
        }
        other => panic!("expected completion, got {other:?}"),
    }
}

/// A chain of `count` instances whose first takes one
/// `note` argument, the last designated.
#[cfg(test)]
fn input_chain(count: usize) -> WorkflowDefinition {
    let types = vec![
        node_type("Given", &[("seed", "note")], "note"),
        node_type("Step", &[("input", "note")], "note"),
    ];
    let mut instances = vec![instance("n0", "Given", &[])];
    for step in 1..count {
        instances.push(instance(
            &format!("n{step}"),
            "Step",
            &[("input", &format!("n{}", step - 1))],
        ));
    }
    let last = format!("n{}", count - 1);
    definition(types, instances, &[&last])
}

/// What a caller answers one activation with.
#[cfg(test)]
#[derive(Clone, Debug)]
enum Answer {
    /// A new context built from nothing the run holds.
    Fresh,
    /// A composition of the held context at this index, modulo how many there
    /// are.
    Compose(usize),
    /// The held context at this index handed back unchanged, and a new context
    /// once that has been refused.
    HandBack(usize),
}

#[cfg(test)]
proptest! {
    /// However a caller answers, an output is refused exactly when it was handed
    /// back, and nothing the run was started with or accepted shares an
    /// identifier with anything else it holds.
    #[test]
    fn accepted_outputs_are_all_new(
        answers in prop::collection::vec(
            prop_oneof![
                Just(Answer::Fresh),
                any::<usize>().prop_map(Answer::Compose),
                any::<usize>().prop_map(Answer::HandBack),
            ],
            1..7,
        ),
    ) {
        let mut source = IdSource::new();
        let workflow = input_chain(answers.len());
        let argument = ctx(&mut source, "note");
        let mut held = vec![argument.clone()];
        let arguments = Arguments::new().supply("n0", "seed", argument);
        let mut run = Run::<Infallible>::start(&workflow, arguments, answers.len(), &mut source)
            .expect("sound");

        for answer in &answers {
            let activation = offered(&mut run);
            let pick = |index: usize| held[index % held.len()].clone();
            let accepted = match answer {
                Answer::Fresh => ctx(&mut source, "note"),
                Answer::Compose(index) => {
                    let part = pick(*index);
                    Context::compose(&mut source, context_type("note"), [&part], "")
                        .expect("a fresh source issues")
                }
                Answer::HandBack(index) => {
                    let back = pick(*index);
                    prop_assert_eq!(
                        run.produced(back.clone()),
                        Err(OutputRefusal::IdentifierHeld {
                            instance: activation.instance().to_owned(),
                            id: back.id(),
                        })
                    );
                    ctx(&mut source, "note")
                }
            };
            prop_assert_eq!(run.produced(accepted.clone()), Ok(()));
            held.push(accepted);
        }

        prop_assert!(matches!(run.step(), Step::Ended(RunEnding::Completed(_))));
        let ids: std::collections::HashSet<_> = held.iter().map(Context::id).collect();
        prop_assert_eq!(ids.len(), held.len());
    }
}

#[cfg(test)]
#[test]
fn refused_output_keeps_the_activation() {
    let mut source = IdSource::new();
    let workflow = chain(2);
    let mut run =
        Run::<Infallible>::start(&workflow, Arguments::new(), 10, &mut source).expect("sound");

    assert_eq!(offered(&mut run).instance(), "n0");
    run.produced(ctx(&mut source, "diff"))
        .expect_err("an undeclared type is refused");

    // Not ended, and the same instance again rather than its consumer.
    assert_eq!(offered(&mut run).instance(), "n0");

    // An accepted answer lets the run go on to completion.
    run.produced(ctx(&mut source, "note"))
        .expect("of the declared type");
    assert_eq!(offered(&mut run).instance(), "n1");
    run.produced(ctx(&mut source, "note"))
        .expect("of the declared type");
    assert!(matches!(run.step(), Step::Ended(RunEnding::Completed(_))));
}

#[cfg(test)]
#[test]
fn refusal_does_not_spend_the_budget() {
    let mut source = IdSource::new();
    let workflow = chain(2);
    // Exactly as many activations as there are instances.
    let mut run =
        Run::<Infallible>::start(&workflow, Arguments::new(), 2, &mut source).expect("sound");

    offered(&mut run);
    run.produced(ctx(&mut source, "diff"))
        .expect_err("an undeclared type is refused");
    offered(&mut run);
    run.produced(ctx(&mut source, "note"))
        .expect("of the declared type");
    assert_eq!(offered(&mut run).instance(), "n1");
    run.produced(ctx(&mut source, "note"))
        .expect("of the declared type");

    // Counted a second time, the refused activation would have left no budget
    // for `n1`, and the run would have ended on it instead.
    match run.step() {
        Step::Ended(RunEnding::Completed(_)) => {}
        other => panic!("a refusal spends nothing, so the run completes: {other:?}"),
    }
}

#[cfg(test)]
#[test]
fn refused_output_can_be_failed() {
    let mut source = IdSource::new();
    let workflow = chain(2);
    let mut run =
        Run::<NodeTrouble>::start(&workflow, Arguments::new(), 10, &mut source).expect("sound");

    offered(&mut run);
    run.produced(ctx(&mut source, "diff"))
        .expect_err("an undeclared type is refused");

    // Still outstanding, so the caller can give up on it.
    match run.fail(NodeTrouble::Refused("no acceptable output")) {
        Ok(RunEnding::NodeFailed { instance, failure }) => {
            assert_eq!(instance, "n0");
            assert_eq!(failure, NodeTrouble::Refused("no acceptable output"));
        }
        other => panic!("a refused activation can be failed, got {other:?}"),
    }
}

/// Four instances of one type, each taking one `note` from the run, all feeding a
/// join that is designated.
#[cfg(test)]
fn four_entries() -> WorkflowDefinition {
    let types = vec![
        node_type("Given", &[("seed", "note")], "note"),
        node_type(
            "Join",
            &[("a", "note"), ("b", "note"), ("c", "note"), ("d", "note")],
            "note",
        ),
    ];
    let instances = vec![
        instance("pa", "Given", &[]),
        instance("pb", "Given", &[]),
        instance("pc", "Given", &[]),
        instance("pd", "Given", &[]),
        instance(
            "j",
            "Join",
            &[("a", "pa"), ("b", "pb"), ("c", "pc"), ("d", "pd")],
        ),
    ];
    definition(types, instances, &["j"])
}

#[cfg(test)]
#[test]
fn arguments_sharing_an_identifier_are_refused() {
    let workflow = four_entries();
    let (mut one, mut two) = (IdSource::new(), IdSource::new());

    // `pa` and `pb`: two sources, one identifier - the measured shape.
    let first = ctx(&mut one, "note");
    let second = ctx(&mut two, "note");
    assert_eq!(first.id(), second.id());
    // `pc` and `pd`: `pd` is new under its own identifier, and was composed
    // from a context repeating `pc`'s.
    let third = ctx(&mut one, "note");
    let repeat = ctx(&mut two, "note");
    assert_eq!(third.id(), repeat.id());
    let fourth = Context::compose(&mut two, context_type("note"), [&repeat], "")
        .expect("a fresh source issues");
    assert_ne!(fourth.id(), third.id());

    let arguments = Arguments::new()
        .supply("pa", "seed", first.clone())
        .supply("pb", "seed", second)
        .supply("pc", "seed", third.clone())
        .supply("pd", "seed", fourth);
    let refusal = Run::<Infallible>::start(&workflow, arguments, 10, &mut IdSource::new())
        .expect_err("two contexts, one id");
    // Both identifiers, each once, as a refusal of its own kind.
    assert_eq!(
        refusal,
        StartRefusal::SharedIdentifiers(vec![first.id(), third.id()])
    );
}

#[cfg(test)]
#[test]
fn one_context_for_two_parameters_starts() {
    let mut source = IdSource::new();
    let workflow = four_entries();
    let shared = ctx(&mut source, "note");
    let composed = Context::compose(&mut source, context_type("note"), [&shared], "")
        .expect("a fresh source issues");

    // One context reached three times, and a composition of it: one identifier
    // per context, however often each is reached.
    let arguments = Arguments::new()
        .supply("pa", "seed", shared.clone())
        .supply("pb", "seed", shared.clone())
        .supply("pc", "seed", composed)
        .supply("pd", "seed", shared);
    let (ending, _) = drive(&workflow, arguments, 10, &mut source);
    assert!(matches!(ending, RunEnding::Completed(_)), "{ending:?}");
}

#[cfg(test)]
#[test]
fn part_sharing_an_identifier_is_refused() {
    let workflow = input_chain(3);
    let (mut own, mut other) = (IdSource::new(), IdSource::new());
    let argument = ctx(&mut own, "note");
    let arguments = Arguments::new().supply("n0", "seed", argument.clone());
    let mut run =
        Run::<Infallible>::start(&workflow, arguments, 10, &mut IdSource::new()).expect("sound");

    // The measured shape: a new part under the argument's identifier.
    let activation = offered(&mut run);
    let part = ctx(&mut other, "note");
    assert_eq!(part.id(), argument.id());
    let output = Context::compose(
        &mut other,
        context_type("note"),
        [&activation.inputs()[0].1, &part],
        "",
    )
    .expect("a fresh source issues");
    assert_eq!(
        run.produced(output),
        Err(OutputRefusal::IdentifierShared {
            instance: "n0".to_owned(),
            id: argument.id(),
        })
    );

    // Answered properly, `n0`'s output is composed of the argument and a part of
    // its own, both from the run's source, and accepted.
    let own_part = ctx(&mut own, "note");
    let accepted = Context::compose(
        &mut own,
        context_type("note"),
        [&activation.inputs()[0].1, &own_part],
        "",
    )
    .expect("a fresh source issues");
    run.produced(accepted).expect("one source, nothing shared");

    // A later output repeating the identifier of that earlier output's part -
    // which is neither an argument nor an output - is refused too, so the run
    // remembers what an accepted output brought in.
    offered(&mut run);
    let mut late = IdSource::new();
    let mut repeat = ctx(&mut late, "note");
    while repeat.id() != own_part.id() {
        repeat = ctx(&mut late, "note");
    }
    let output = Context::compose(&mut own, context_type("note"), [&repeat], "")
        .expect("a fresh source issues");
    assert_eq!(
        run.produced(output),
        Err(OutputRefusal::IdentifierShared {
            instance: "n1".to_owned(),
            id: own_part.id(),
        })
    );
}

#[cfg(test)]
#[test]
fn parts_sharing_an_identifier_are_refused() {
    let workflow = chain(1);
    let mut run = Run::<Infallible>::start(&workflow, Arguments::new(), 10, &mut IdSource::new())
        .expect("sound");
    offered(&mut run);

    // Two new contexts, from two sources, under an identifier the run has never
    // held: they collide with each other and with nothing else.
    let (mut one, mut two) = (IdSource::new(), IdSource::new());
    let left = ctx(&mut one, "note");
    let right = ctx(&mut two, "note");
    assert_eq!(left.id(), right.id());
    let output = Context::compose(&mut one, context_type("note"), [&left, &right], "")
        .expect("a fresh source issues");
    assert_eq!(
        run.produced(output),
        Err(OutputRefusal::IdentifierShared {
            instance: "n0".to_owned(),
            id: left.id(),
        })
    );
}

#[cfg(test)]
#[test]
fn output_composing_held_parts_is_accepted() {
    let mut source = IdSource::new();
    let workflow = input_chain(1);
    let inner = ctx(&mut source, "note");
    let argument = Context::compose(&mut source, context_type("note"), [&inner], "")
        .expect("a fresh source issues");
    let arguments = Arguments::new().supply("n0", "seed", argument);
    let mut run = Run::<Infallible>::start(&workflow, arguments, 10, &mut source).expect("sound");

    // The input, a part the input was composed from, and a new context: every
    // held context in it is the context the run holds.
    let activation = offered(&mut run);
    let input = &activation.inputs()[0].1;
    let fresh = ctx(&mut source, "note");
    let output = Context::compose(
        &mut source,
        context_type("note"),
        [input, &input.parts()[0], &fresh],
        "",
    )
    .expect("a fresh source issues");
    run.produced(output)
        .expect("held contexts reached by reference are the held contexts");
    assert!(matches!(run.step(), Step::Ended(RunEnding::Completed(_))));
}

/// Every context reachable from `roots`, themselves included, grouped by
/// identifier - so that a test can ask whether any identifier names two.
#[cfg(test)]
fn by_identifier(roots: &[Context]) -> HashMap<ContextId, Vec<Context>> {
    let mut found: HashMap<ContextId, Vec<Context>> = HashMap::new();
    let mut pending: Vec<Context> = roots.to_vec();
    while let Some(context) = pending.pop() {
        let under = found.entry(context.id()).or_default();
        if under.iter().any(|known| known.is(&context)) {
            continue;
        }
        under.push(context.clone());
        pending.extend(context.parts().iter().cloned());
    }
    found
}

#[cfg(test)]
proptest! {
    /// However a caller mixes two identifier sources, composing freely of what
    /// the run holds and of new contexts, no identifier names two different
    /// contexts among everything the run accepted or started with.
    #[test]
    fn no_identifier_names_two_contexts(
        answers in prop::collection::vec(
            (any::<bool>(), prop::collection::vec(any::<prop::sample::Index>(), 0..3), any::<bool>()),
            1..7,
        ),
    ) {
        let workflow = input_chain(answers.len());
        let mut sources = [IdSource::new(), IdSource::new()];
        let argument = ctx(&mut sources[0], "note");
        let mut accepted = vec![argument.clone()];
        let arguments = Arguments::new().supply("n0", "seed", argument);
        let mut run = Run::<Infallible>::start(&workflow, arguments, answers.len(), &mut IdSource::new())
            .expect("sound");

        for (use_second, picks, add_new) in &answers {
            offered(&mut run);
            // Anything the run holds, parts included, may be picked.
            let holdable: Vec<Context> = by_identifier(&accepted)
                .into_values()
                .flatten()
                .collect();
            let mut parts: Vec<Context> = picks.iter().map(|pick| pick.get(&holdable).clone()).collect();
            let source = &mut sources[usize::from(*use_second)];
            if *add_new {
                parts.push(ctx(source, "note"));
            }
            let output = Context::compose(source, context_type("note"), &parts, "")
                .expect("a fresh source issues");
            if run.produced(output.clone()).is_ok() {
                accepted.push(output);
            } else {
                // Refused: answer from the run's own source instead, composed of
                // nothing it could collide with.
                let fresh = ctx(&mut sources[0], "note");
                let safe = Context::compose(&mut sources[0], context_type("note"), [&fresh], "")
                    .expect("a fresh source issues");
                if run.produced(safe.clone()).is_ok() {
                    accepted.push(safe);
                } else {
                    // Even that can repeat what the second source issued; the
                    // run stops here, and what it accepted is still checked.
                    break;
                }
            }
        }

        for (id, contexts) in by_identifier(&accepted) {
            prop_assert_eq!(contexts.len(), 1, "{:?} names {} contexts", id, contexts.len());
        }
    }
}

// --- calls and exchanges -------------------------------------------------------

/// A workflow whose `asker` may call `lookup` - two parameters - beside
/// `second`, which is ready at the same time, and `after`,
/// which consumes the asker's output. `designated` names the result.
#[cfg(test)]
fn calling(designated: &str) -> WorkflowDefinition {
    let types = vec![
        node_type("ask", &[], "note"),
        node_type("lookup", &[("query", "note"), ("scope", "note")], "note"),
        node_type("other", &[], "note"),
        node_type("pass", &[("input", "note")], "note"),
    ];
    let instances = vec![
        instance("asker", "ask", &[]).with_calls(&["lookup"]),
        instance("second", "other", &[]),
        instance("after", "pass", &[("input", "asker")]),
    ];
    definition(types, instances, &[designated])
}

/// A call to `lookup` filling both required parameters, `scope` first.
#[cfg(test)]
fn lookup_call(source: &mut IdSource, id: &str) -> (Call, Context, Context) {
    let query = ctx(source, "note");
    let scope = ctx(source, "note");
    let call = Call::new(id, "lookup")
        .input("scope", scope.clone())
        .input("query", query.clone());
    (call, query, scope)
}

#[cfg(test)]
#[test]
fn declared_call_is_offered_next() {
    let mut source = IdSource::new();
    let workflow = calling("second");
    let mut run =
        Run::<Infallible>::start(&workflow, Arguments::new(), 10, &mut source).expect("sound");

    let asking = offered(&mut run);
    assert_eq!((asking.instance(), asking.call()), ("asker", None));
    let window = ctx(&mut source, "note");
    let (call, query, scope) = lookup_call(&mut source, "call_7");
    run.exchange(Exchange::new(window.clone(), ctx(&mut source, "note")).calling(call.clone()))
        .expect("the exchange that made the call");
    run.call(call).expect("a declared call, filled");

    // Offered next, before `second`, for the asker, with its inputs in the order
    // lookup declares them rather than the order the call gave them - and
    // counted.
    let called = offered(&mut run);
    assert_eq!(
        (called.instance(), called.node_type(), called.call()),
        ("asker", "lookup", Some("call_7"))
    );
    let inputs: Vec<(&str, ContextId)> = called
        .inputs()
        .iter()
        .map(|(parameter, given)| (parameter.as_str(), given.id()))
        .collect();
    assert_eq!(inputs, [("query", query.id()), ("scope", scope.id())]);
    assert_eq!(called.output().map(ContextType::as_str), Some("note"));
    assert_eq!(
        run.recorded().spent,
        2,
        "the call is an activation, counted"
    );

    // Once the called output is accepted, the same activation is outstanding
    // again - not offered anew - and its own output is its own.
    run.produced(ctx(&mut source, "note"))
        .expect("lookup's output");
    let again = offered(&mut run);
    assert_eq!((again.instance(), again.call()), ("asker", None));
    assert_eq!(run.recorded().spent, 2, "the asker is not offered anew");
    let kept: Vec<ContextId> = run.exchanges().iter().map(|e| e.window().id()).collect();
    assert_eq!(kept, [window.id()], "its exchange is still held with it");
    run.produced(ctx(&mut source, "note"))
        .expect("the asker's own output");
    assert_eq!(offered(&mut run).instance(), "second");
}

#[cfg(test)]
#[test]
fn call_output_goes_back_to_the_caller() {
    let mut source = IdSource::new();
    let workflow = calling("asker");
    let mut run =
        Run::<Infallible>::start(&workflow, Arguments::new(), 10, &mut source).expect("sound");

    offered(&mut run);
    let (call, query, _) = lookup_call(&mut source, "call_1");
    run.call(call).expect("declared");
    offered(&mut run);

    // A called node type handing back what it was called with would credit the
    // caller's context to it as well.
    assert_eq!(
        run.produced(query.clone()),
        Err(OutputRefusal::IdentifierHeld {
            instance: "asker".to_owned(),
            id: query.id(),
        })
    );
    let found = ctx(&mut source, "note");
    run.produced(found.clone()).expect("lookup's output");

    // Not the asker's output: the run has not completed on it, though the asker
    // is designated, and its consumer is not offered. The asker is.
    let again = offered(&mut run);
    assert_eq!((again.instance(), again.call()), ("asker", None));
    // The caller asks for it by the call's identifier, and for nothing else.
    assert!(run.called("call_1").is_some_and(|output| output.is(&found)));
    assert!(run.called("call_2").is_none());

    // Handed back as the asker's own, it would be credited to two producers.
    assert_eq!(
        run.produced(found.clone()),
        Err(OutputRefusal::IdentifierHeld {
            instance: "asker".to_owned(),
            id: found.id(),
        })
    );

    // Held by the run: a composition holding it is accepted, and is the result.
    let answer = Context::compose(&mut source, context_type("note"), [&found], "")
        .expect("a fresh source issues");
    run.produced(answer.clone())
        .expect("composing the called output");
    match run.step() {
        Step::Ended(RunEnding::Completed(result)) => assert!(result.is(&answer)),
        other => panic!("the asker's own output completes the run: {other:?}"),
    }
}

#[cfg(test)]
#[test]
fn called_output_from_its_own_pass() {
    let mut source = IdSource::new();
    // An asker reading its own output, declaring its first context: every pass is
    // another activation of one instance, whose model names its calls alike.
    // The designated instance reads it and comes after it, so it is never
    // offered while the asker is ready.
    let types = vec![
        node_type("ask", &[("seed", "note")], "note"),
        node_type("lookup", &[("query", "note"), ("scope", "note")], "note"),
        node_type("pass", &[("input", "note")], "note"),
    ];
    let instances = vec![
        instance("asker", "ask", &[("seed", "asker")])
            .first("seed", "")
            .with_calls(&["lookup"]),
        instance("after", "pass", &[("input", "asker")]),
    ];
    let workflow = definition(types, instances, &["after"]);
    let mut run =
        Run::<Infallible>::start(&workflow, Arguments::new(), 10, &mut source).expect("sound");

    // The first pass calls, is answered, and produces.
    offered(&mut run);
    let (call, _, _) = lookup_call(&mut source, "call_1");
    run.call(call).expect("declared");
    offered(&mut run);
    let found = ctx(&mut source, "note");
    run.produced(found.clone()).expect("lookup's output");
    assert!(run.called("call_1").is_some_and(|output| output.is(&found)));
    run.produced(ctx(&mut source, "note"))
        .expect("the first pass's own");

    // The second pass has made no call yet: the first pass's answer to a call
    // of the same name is not its.
    let second = offered(&mut run);
    assert_eq!((second.instance(), second.call()), ("asker", None));
    assert!(run.called("call_1").is_none());

    // Once it makes that call and is answered, it is given its own answer.
    let (call, _, _) = lookup_call(&mut source, "call_1");
    run.call(call).expect("declared");
    offered(&mut run);
    let again = ctx(&mut source, "note");
    run.produced(again.clone()).expect("lookup's output");
    assert!(run.called("call_1").is_some_and(|output| output.is(&again)));
}

#[cfg(test)]
#[test]
fn undeclared_call_is_refused() {
    let mut source = IdSource::new();
    let workflow = calling("second");
    let mut run =
        Run::<Infallible>::start(&workflow, Arguments::new(), 10, &mut source).expect("sound");

    // Nothing outstanding yet.
    let (call, ..) = lookup_call(&mut source, "early");
    assert_eq!(run.call(call), Err(CallRefusal::NothingOutstanding));

    offered(&mut run);
    // A node type the catalogue holds and the asker does not declare.
    assert_eq!(
        run.call(Call::new("call_1", "other")),
        Err(CallRefusal::Undeclared {
            instance: "asker".to_owned(),
            node_type: "other".to_owned(),
        })
    );
    assert_eq!(run.recorded().spent, 1, "a refused call spends nothing");
    assert_eq!(offered(&mut run).call(), None, "the asker is outstanding");

    // A call made during a called node type's activation, to what its caller
    // declares: calls go one deep.
    let (call, ..) = lookup_call(&mut source, "call_2");
    run.call(call).expect("declared");
    offered(&mut run);
    let (nested, ..) = lookup_call(&mut source, "call_3");
    assert_eq!(
        run.call(nested),
        Err(CallRefusal::CalledFromACall {
            instance: "asker".to_owned(),
            node_type: "lookup".to_owned(),
        })
    );
    assert_eq!(run.recorded().spent, 2);
    assert_eq!(
        offered(&mut run).call(),
        Some("call_2"),
        "the call is outstanding"
    );
}

#[cfg(test)]
#[test]
fn unfilled_call_is_refused() {
    let mut source = IdSource::new();
    let workflow = calling("second");
    let mut run =
        Run::<Infallible>::start(&workflow, Arguments::new(), 10, &mut source).expect("sound");
    offered(&mut run);

    // A parameter lookup does not declare, one of the wrong type, and a
    // required one left without a context - all three in one refusal.
    let unfilled = Call::new("call_1", "lookup")
        .input("extra", ctx(&mut source, "note"))
        .input("scope", ctx(&mut source, "draft"));
    assert_eq!(
        run.call(unfilled),
        Err(CallRefusal::Unfilled {
            instance: "asker".to_owned(),
            node_type: "lookup".to_owned(),
            faults: vec![
                CallFault::UndeclaredParameter {
                    parameter: "extra".to_owned()
                },
                CallFault::WrongType {
                    parameter: "scope".to_owned(),
                    declared: context_type("note"),
                    given: context_type("draft"),
                },
                CallFault::RequiredUnfilled {
                    parameter: "query".to_owned()
                },
            ],
        })
    );
    assert_eq!(run.recorded().spent, 1, "nothing offered or spent");
    assert_eq!(offered(&mut run).call(), None, "the asker is outstanding");

    // Every parameter filled with its declared type is a call as declared.
    let (call, ..) = lookup_call(&mut source, "call_2");
    run.call(call).expect("a call as declared");
}

#[cfg(test)]
#[test]
fn call_sharing_an_identifier_is_refused() {
    let mut source = IdSource::new();
    // A second source issues the identifiers the first did: a context from it
    // is a different context under an identifier the run holds.
    let mut second_source = IdSource::new();
    let workflow = calling("second");
    let mut run =
        Run::<Infallible>::start(&workflow, Arguments::new(), 10, &mut source).expect("sound");
    offered(&mut run);

    let window = ctx(&mut source, "note");
    let answer = ctx(&mut source, "note");
    run.exchange(Exchange::new(window.clone(), answer.clone()))
        .expect("a first exchange");

    let impostor = ctx(&mut second_source, "note");
    assert_eq!(
        impostor.id(),
        window.id(),
        "the stimulus: one identifier, two contexts"
    );
    let call = Call::new("call_1", "lookup")
        .input("query", impostor.clone())
        .input("scope", ctx(&mut source, "note"));
    assert_eq!(
        run.call(call),
        Err(CallRefusal::IdentifierShared {
            instance: "asker".to_owned(),
            id: window.id(),
        })
    );
    assert_eq!(
        run.exchange(Exchange::new(ctx(&mut source, "note"), impostor)),
        Err(ExchangeRefusal::IdentifierShared {
            instance: "asker".to_owned(),
            id: window.id(),
        })
    );
    assert_eq!(run.exchanges().len(), 1, "nothing of either is held");
    assert_eq!(offered(&mut run).call(), None, "the asker is outstanding");

    // A window composing the one before brings its parts again by reference,
    // each the very context held, and is accepted.
    let next = Context::compose(&mut source, context_type("note"), [&window, &answer], "")
        .expect("a fresh source issues");
    run.exchange(Exchange::new(next, ctx(&mut source, "note")))
        .expect("the earlier window's parts are the ones held");
    assert_eq!(run.exchanges().len(), 2);
}

#[cfg(test)]
#[test]
fn exchanges_held_with_their_activation() {
    let mut source = IdSource::new();
    let types = vec![
        node_type("ask", &[], "note"),
        node_type("lookup", &[("query", "note")], "note"),
    ];
    let workflow = definition(
        types,
        vec![
            instance("a", "ask", &[]).with_calls(&["lookup"]),
            instance("b", "ask", &[]).with_calls(&["lookup"]),
        ],
        &["b"],
    );
    let mut run =
        Run::<Infallible>::start(&workflow, Arguments::new(), 10, &mut source).expect("sound");

    assert_eq!(offered(&mut run).instance(), "a");
    let first = ctx(&mut source, "note");
    let second = ctx(&mut source, "note");
    let asked = ctx(&mut source, "note");
    let call = Call::new("call_1", "lookup").input("query", asked.clone());
    run.exchange(Exchange::new(ctx(&mut source, "note"), first.clone()).calling(call.clone()))
        .expect("an exchange that made a call");
    run.call(call).expect("declared");
    offered(&mut run);
    run.produced(ctx(&mut source, "note"))
        .expect("lookup's output");
    assert!(run.called("call_1").is_some(), "a's call, asked of by a");
    run.exchange(Exchange::new(ctx(&mut source, "note"), second.clone()))
        .expect("one that made none");
    let answers: Vec<ContextId> = run
        .exchanges()
        .iter()
        .map(|exchange| exchange.answer().id())
        .collect();
    assert_eq!(answers, [first.id(), second.id()], "in the order reported");
    let made = &run.exchanges()[0].calls()[0];
    assert_eq!((made.id(), made.node_type()), ("call_1", "lookup"));
    assert!(
        made.inputs()[0].1.is(&asked),
        "held whole, with its contexts"
    );

    // The asker's answer returned as its output is its own to return.
    run.produced(second.clone())
        .expect("an answer of its own activation");

    assert_eq!(offered(&mut run).instance(), "b");
    assert!(
        run.exchanges().is_empty(),
        "b's are b's, and it has none yet"
    );
    // A provider's identifier is unique to its answer, not to the run: b asking
    // for a call of the same identifier is not answered with a's output.
    assert!(run.called("call_1").is_none(), "a's call is not b's");
    let third = ctx(&mut source, "note");
    run.exchange(Exchange::new(ctx(&mut source, "note"), third.clone()))
        .expect("b's exchange");
    run.produced(ctx(&mut source, "note")).expect("b's output");

    let settled: Vec<Vec<ContextId>> = run
        .settled_exchanges
        .iter()
        .map(|exchanges| exchanges.iter().map(|e| e.answer().id()).collect())
        .collect();
    // lookup's activation settled first, having exchanged nothing; then a's
    // two, then b's one.
    assert_eq!(
        settled,
        [vec![], vec![first.id(), second.id()], vec![third.id()]]
    );

    // The run has completed; nothing is outstanding to hold another.
    assert!(matches!(run.step(), Step::Ended(RunEnding::Completed(_))));
    assert_eq!(
        run.exchange(Exchange::new(
            ctx(&mut source, "note"),
            ctx(&mut source, "note")
        )),
        Err(ExchangeRefusal::NothingOutstanding)
    );
}

#[cfg(test)]
#[test]
fn called_output_of_undeclared_type_is_refused() {
    let mut source = IdSource::new();
    let types = vec![
        node_type("ask", &[], "draft"),
        node_type("lookup", &[], "note"),
    ];
    let workflow = definition(
        types,
        vec![instance("asker", "ask", &[]).with_calls(&["lookup"])],
        &["asker"],
    );
    let mut run =
        Run::<Infallible>::start(&workflow, Arguments::new(), 10, &mut source).expect("sound");
    offered(&mut run);
    run.call(Call::new("call_1", "lookup")).expect("declared");
    offered(&mut run);

    // Checked against lookup's declaration, not the asker's.
    assert_eq!(
        run.produced(ctx(&mut source, "draft")),
        Err(OutputRefusal::UndeclaredType {
            instance: "asker".to_owned(),
            declared: context_type("note"),
            reported: context_type("draft"),
        })
    );
    assert_eq!(
        offered(&mut run).call(),
        Some("call_1"),
        "still outstanding"
    );
    run.produced(ctx(&mut source, "note"))
        .expect("of lookup's declared type");
}

#[cfg(test)]
proptest! {
    /// However many calls the instances of a run make, the activations the run
    /// offers - the called ones counted - never exceed its budget, and a call
    /// reported with the budget spent ends the run as over budget without its
    /// activation being offered. Each instance's calls are to one node type.
    #[test]
    fn activations_with_calls_never_exceed_budget(
        budget in 0..10usize,
        calls in proptest::collection::vec(0..4usize, 1..=3),
    ) {
        let mut source = IdSource::new();
        let types = vec![node_type("ask", &[], "note"), node_type("lookup", &[], "note")];
        let names: Vec<String> = (0..calls.len()).map(|n| format!("n{n}")).collect();
        let instances = names
            .iter()
            .map(|name| instance(name, "ask", &[]).with_calls(&["lookup"]))
            .collect();
        let last = names.last().cloned().unwrap_or_default();
        let workflow = definition(types, instances, &[&last]);

        let mut run = Run::<Infallible>::start(&workflow, Arguments::new(), budget, &mut source).expect("sound");
        let mut offers = 0;
        let mut seen = HashSet::new();
        let mut made: HashMap<String, usize> = HashMap::new();
        let ending = loop {
            match run.step() {
                Step::Gather(instance) => unreachable!("no binding here is taken part by part, and {instance} gathers"),
                Step::Ended(ending) => break ending,
                Step::Activate(activation) => {
                    let key = (activation.instance().to_owned(), activation.call().map(str::to_owned));
                    if seen.insert(key) {
                        offers += 1;
                    }
                    prop_assert!(offers <= budget, "{} offered on a budget of {}", offers, budget);
                    let index: usize = activation.instance()[1..].parse().expect("n<index>");
                    let so_far = made.entry(activation.instance().to_owned()).or_default();
                    if activation.call().is_none() && *so_far < calls[index] {
                        *so_far += 1;
                        let id = format!("{}-{}", activation.instance(), so_far);
                        run.call(Call::new(&id, "lookup")).expect("declared");
                        if offers == budget {
                            // The budget is spent: the call's activation is not
                            // offered, and the run ends as over budget.
                            let over = matches!(
                                run.step(),
                                Step::Ended(RunEnding::BudgetExceeded { .. })
                            );
                            prop_assert!(over, "a call with the budget spent ends the run");
                        }
                        continue;
                    }
                    run.produced(ctx(&mut source, "note")).expect("an activation was offered");
                }
            }
        };

        let wanted: usize = calls.iter().map(|made| made + 1).sum();
        if wanted <= budget {
            prop_assert!(matches!(ending, RunEnding::Completed(_)), "{:?}", ending);
            prop_assert_eq!(offers, wanted);
        } else {
            prop_assert!(matches!(ending, RunEnding::BudgetExceeded { .. }), "{:?}", ending);
            prop_assert_eq!(offers, budget);
        }
    }
}

#[cfg(test)]
#[test]
fn refused_calls_held() {
    let mut source = IdSource::new();
    let mut second_source = IdSource::new();
    let workflow = calling("second");
    let mut run =
        Run::<Infallible>::start(&workflow, Arguments::new(), 10, &mut source).expect("sound");
    offered(&mut run);

    // An answer making one call and one the performer refused, beside it.
    let arguments = ctx(&mut source, "note");
    let refusal = ctx(&mut source, "note");
    let (call, ..) = lookup_call(&mut source, "call_1");
    run.exchange(
        Exchange::new(ctx(&mut source, "note"), ctx(&mut source, "note"))
            .calling(call)
            .refusing(RefusedCall::new(
                "call_2",
                "bash",
                arguments.clone(),
                refusal.clone(),
            )),
    )
    .expect("an exchange holding a refused call");
    let held = &run.exchanges()[0];
    assert_eq!(held.calls().len(), 1);
    let refused: Vec<(&str, &str, ContextId, ContextId)> = held
        .refused()
        .iter()
        .map(|r| (r.id(), r.node_type(), r.arguments().id(), r.answer().id()))
        .collect();
    assert_eq!(
        refused,
        [("call_2", "bash", arguments.id(), refusal.id())],
        "the refused call held whole"
    );

    // A refused call bringing a different context under an identifier the run
    // holds is refused with its exchange, as a call's would be.
    let impostor = ctx(&mut second_source, "note");
    assert_eq!(
        impostor.id(),
        arguments.id(),
        "the stimulus: one identifier, two contexts"
    );
    assert_eq!(
        run.exchange(
            Exchange::new(ctx(&mut source, "note"), ctx(&mut source, "note")).refusing(
                RefusedCall::new("call_3", "bash", impostor, ctx(&mut source, "note"))
            )
        ),
        Err(ExchangeRefusal::IdentifierShared {
            instance: "asker".to_owned(),
            id: arguments.id(),
        })
    );
    assert_eq!(run.exchanges().len(), 1, "nothing of it is held");
}

// --- activations spent elsewhere ----------------------------------------------

#[cfg(test)]
#[test]
fn activations_numbered() {
    let mut source = IdSource::new();
    let workflow = calling("after");
    let mut run =
        Run::<Infallible>::start(&workflow, Arguments::new(), 20, &mut source).expect("sound");

    let asking = offered(&mut run);
    assert_eq!((asking.instance(), asking.number()), ("asker", 1));
    // Offered again while outstanding: the same activation, not counted again.
    assert_eq!(offered(&mut run).number(), 1);
    assert_eq!(run.recorded().spent, 1);

    let (call, _, _) = lookup_call(&mut source, "call_1");
    run.call(call).expect("declared");
    let called = offered(&mut run);
    assert_eq!((called.call(), called.number()), (Some("call_1"), 2));
    run.produced(ctx(&mut source, "note"))
        .expect("lookup's output");

    // The caller resumed after its call keeps its own number.
    let resumed = offered(&mut run);
    assert_eq!(
        (resumed.instance(), resumed.call(), resumed.number()),
        ("asker", None, 1)
    );
    run.spent_elsewhere(3, "elsewhere").expect("outstanding");
    run.produced(ctx(&mut source, "note"))
        .expect("the asker's own output");

    let second = offered(&mut run);
    assert_eq!((second.instance(), second.number()), ("second", 6));
    run.produced(ctx(&mut source, "note"))
        .expect("second's output");
    let after = offered(&mut run);
    assert_eq!((after.instance(), after.number()), ("after", 7));
}

#[cfg(test)]
#[test]
fn elsewhere_counted() {
    let mut source = IdSource::new();

    // Budget 4: one activation and three spent elsewhere for it leave nothing
    // for the next.
    let workflow = chain(2);
    let mut run =
        Run::<Infallible>::start(&workflow, Arguments::new(), 4, &mut source).expect("sound");
    offered(&mut run);
    run.spent_elsewhere(3, "run.toml.invoked/1-n0.toml")
        .expect("outstanding");
    run.produced(ctx(&mut source, "note")).expect("n0's output");
    match run.step() {
        Step::Ended(RunEnding::BudgetExceeded { budget }) => assert_eq!(budget, 4),
        other => panic!("the spending counts against the budget: {other:?}"),
    }

    // The same spending on an output that is the result completes the run.
    let single = chain(1);
    let mut run =
        Run::<Infallible>::start(&single, Arguments::new(), 4, &mut source).expect("sound");
    offered(&mut run);
    run.spent_elsewhere(3, "there").expect("outstanding");
    let result = ctx(&mut source, "note");
    run.produced(result.clone()).expect("n0's output");
    match run.step() {
        Step::Ended(RunEnding::Completed(done)) => assert!(done.is(&result)),
        other => panic!("completion is asked before the budget: {other:?}"),
    }

    // Budget 5 leaves one, numbered past the spending, and the place is kept
    // with the activation it was spent for, before its output.
    let mut run =
        Run::<Infallible>::start(&workflow, Arguments::new(), 5, &mut source).expect("sound");
    offered(&mut run);
    run.spent_elsewhere(3, "a place").expect("outstanding");
    run.produced(ctx(&mut source, "note")).expect("n0's output");
    assert_eq!(offered(&mut run).number(), 5);
    let log: Vec<String> = run
        .recorded()
        .log
        .iter()
        .map(|event| match event {
            Event::Elsewhere {
                instance,
                activations,
                place,
                ..
            } => format!("{instance} spent {activations} at {place}"),
            Event::Output { activation, .. } => format!("{} produced", activation.instance()),
            _ => "other".to_owned(),
        })
        .collect();
    assert_eq!(log, ["n0 spent 3 at a place", "n0 produced"]);
}

#[cfg(test)]
#[test]
fn elsewhere_without_activation_refused() {
    let mut source = IdSource::new();
    let workflow = chain(2);
    let mut run =
        Run::<Infallible>::start(&workflow, Arguments::new(), 10, &mut source).expect("sound");

    assert_eq!(run.spent_elsewhere(2, "early"), Err(NothingOutstanding));
    offered(&mut run);
    run.produced(ctx(&mut source, "note")).expect("n0's output");
    assert_eq!(run.spent_elsewhere(2, "late"), Err(NothingOutstanding));
    assert_eq!(offered(&mut run).number(), 2, "nothing was counted");
    assert!(
        !run.recorded()
            .log
            .iter()
            .any(|event| matches!(event, Event::Elsewhere { .. })),
        "nothing was recorded"
    );

    let unstarted =
        Run::<Infallible>::start(&workflow, Arguments::new(), 10, &mut source).expect("sound");
    assert_eq!(unstarted.over_budget().err(), Some(NothingOutstanding));
}

#[cfg(test)]
#[test]
fn over_budget_elsewhere() {
    let mut source = IdSource::new();
    let workflow = chain(2);
    let mut run =
        Run::<Infallible>::start(&workflow, Arguments::new(), 7, &mut source).expect("sound");
    offered(&mut run);
    match run.over_budget() {
        Ok(RunEnding::BudgetExceeded { budget }) => assert_eq!(budget, 7),
        other => panic!("a budget run out elsewhere ends the run over its budget: {other:?}"),
    }
}

// --- an instance run once for each part ----------------------------------------

/// `split` making a list of `item`s, `seed` a note, `work` taking the list part
/// by part beside the note, and `after`, designated, reading what `work` gives
/// back.
#[cfg(test)]
fn each_workflow() -> WorkflowDefinition {
    let types = vec![
        node_type("Src", &[], "item"),
        node_type("Note", &[], "note"),
        node_type("Work", &[("item", "item"), ("brief", "note")], "done"),
        node_type("After", &[("all", "done")], "done"),
    ];
    let instances = vec![
        instance("split", "Src", &[]),
        instance("seed", "Note", &[]),
        instance("work", "Work", &[("item", "split"), ("brief", "seed")]).each("item"),
        instance("after", "After", &[("all", "work")]),
    ];
    definition(types, instances, &["after"])
}

/// A list of `count` texts of type `item`, joined by `separator`.
#[cfg(test)]
fn list(source: &mut IdSource, count: usize, separator: &str) -> Context {
    let parts: Vec<Context> = (0..count)
        .map(|k| {
            Context::text(source, context_type("item"), format!("item {k}"))
                .expect("a fresh source issues")
        })
        .collect();
    Context::compose(source, context_type("item"), &parts, separator)
        .expect("a fresh source issues")
}

/// How a run of [`each_workflow`] went: what each activation of `work` was
/// given for `item` with its number and its output, the instances gathered, what
/// `after` was given, the ending and the activations spent.
#[cfg(test)]
struct EachRun {
    given: Vec<(Context, usize, Context)>,
    gathered: Vec<String>,
    after: Option<Context>,
    ending: RunEnding<Infallible>,
    spent: usize,
}

/// Drive [`each_workflow`] to its ending with `made` as the list, answering
/// every other activation with a fresh output and gathering when asked.
#[cfg(test)]
fn drive_each(made: Context, budget: Option<usize>, source: &mut IdSource) -> EachRun {
    let workflow = each_workflow();
    let mut run =
        Run::<Infallible>::start(&workflow, Arguments::new(), budget, source).expect("sound");
    let (mut given, mut gathered, mut after) = (Vec::new(), Vec::new(), None);
    let mut made = Some(made);
    loop {
        match run.step() {
            Step::Ended(ending) => {
                let spent = run.recorded().spent;
                return EachRun {
                    given,
                    gathered,
                    after,
                    ending,
                    spent,
                };
            }
            Step::Gather(instance) => {
                gathered.push(instance);
                run.gather(source)
                    .expect("a gathering was just handed over");
            }
            Step::Activate(activation) => {
                let output = match activation.instance() {
                    "split" => made.take().expect("split runs once"),
                    "work" => {
                        let output = ctx(source, "done");
                        let item = activation.inputs()[0].1.clone();
                        given.push((item, activation.number(), output.clone()));
                        output
                    }
                    "after" => {
                        after = Some(activation.inputs()[0].1.clone());
                        ctx(source, "done")
                    }
                    _ => ctx(source, "note"),
                };
                run.produced(output)
                    .expect("an output of the declared type");
            }
        }
    }
}

#[cfg(test)]
#[test]
fn each_part_activates_once() {
    let mut source = IdSource::new();
    let made = list(&mut source, 3, " | ");
    let parts = made.parts().to_vec();
    let run = drive_each(made, None, &mut source);

    // One activation for each part, given that part alone and in order, each
    // numbered as any activation is; one gathering, numbered by nothing, so
    // `after` is the sixth.
    assert_eq!(run.given.len(), 3);
    for (k, (item, _, _)) in run.given.iter().enumerate() {
        assert!(item.is(&parts[k]), "part {k} is given on a pass of its own");
    }
    let numbers: Vec<usize> = run.given.iter().map(|(_, number, _)| *number).collect();
    assert_eq!(numbers, [3, 4, 5], "split and seed come first");
    assert_eq!(run.gathered, ["work"]);
    assert_eq!(run.spent, 6);
    assert!(
        matches!(run.ending, RunEnding::Completed(_)),
        "{:?}",
        run.ending
    );

    // `after` was given the outputs composed in the parts' order, joined as
    // the list was, under the type `work` declares.
    let composed = run.after.expect("after ran");
    assert_eq!(composed.declared_type().as_str(), "done");
    assert_eq!(composed.separator(), Some(" | "));
    let outputs: Vec<&Context> = run.given.iter().map(|(_, _, output)| output).collect();
    assert_eq!(composed.parts().len(), outputs.len());
    for (part, output) in composed.parts().iter().zip(outputs) {
        assert!(part.is(output));
    }
}

#[cfg(test)]
#[test]
fn empty_list_gathers_without_activation() {
    let mut source = IdSource::new();
    let made = list(&mut source, 0, ", ");
    let run = drive_each(made, None, &mut source);
    assert!(run.given.is_empty(), "no part, no activation");
    assert_eq!(run.gathered, ["work"]);
    assert!(
        matches!(run.ending, RunEnding::Completed(_)),
        "{:?}",
        run.ending
    );
    assert_eq!(run.spent, 3, "split, seed and after, and nothing for work");
    let composed = run.after.expect("after ran");
    assert!(composed.parts().is_empty());
    assert_eq!(composed.render(), "");
    assert_eq!(composed.separator(), Some(", "));
}

#[cfg(test)]
#[test]
fn lists_in_sequence() {
    // `first` takes `split`'s list part by part, and `second` takes what `first`
    // gives back part by part: each of `first`'s outputs is a part, not a list.
    let types = vec![
        node_type("Src", &[], "item"),
        node_type("Step", &[("item", "item")], "item"),
    ];
    let instances = vec![
        instance("split", "Src", &[]),
        instance("first", "Step", &[("item", "split")]).each("item"),
        instance("second", "Step", &[("item", "first")]).each("item"),
    ];
    let workflow = definition(types, instances, &["second"]);
    let mut source = IdSource::new();
    let mut run =
        Run::<Infallible>::start(&workflow, Arguments::new(), None, &mut source).expect("sound");
    let (mut gathered, mut firsts, mut seconds) = (Vec::new(), Vec::new(), Vec::new());
    let mut made = Some(list(&mut source, 3, "\n"));
    let ending = loop {
        match run.step() {
            Step::Ended(ending) => break ending,
            Step::Gather(instance) => {
                gathered.push(instance);
                run.gather(&mut source)
                    .expect("a gathering was just handed over");
            }
            Step::Activate(activation) => {
                let output = match activation.instance() {
                    "split" => made.take().expect("split runs once"),
                    name => {
                        let output = ctx(&mut source, "item");
                        let given = activation.inputs()[0].1.clone();
                        if name == "first" {
                            firsts.push(output.clone());
                        } else {
                            seconds.push((given, output.clone()));
                        }
                        output
                    }
                };
                run.produced(output).expect("a part is accepted");
            }
        }
    };
    let RunEnding::Completed(result) = ending else {
        panic!("expected the run completed, got {ending:?}");
    };
    assert_eq!(gathered, ["first", "second"]);
    assert_eq!(
        run.recorded().spent,
        7,
        "split, three parts, three parts again"
    );
    assert_eq!(seconds.len(), 3);
    for ((given, _), first) in seconds.iter().zip(&firsts) {
        assert!(
            given.is(first),
            "second is given first's outputs, one by one, in order"
        );
    }
    assert_eq!(result.parts().len(), 3);
}

#[cfg(test)]
proptest! {
    /// For a list of any length and separator, the instance taking it part by
    /// part runs once for each part, given that part, and its reader is given
    /// their outputs in order, joined as the list was.
    #[test]
    fn each_runs_once_per_part(count in 0..8usize, separator in "[ ,;|\n]{0,3}") {
        let mut source = IdSource::new();
        let made = list(&mut source, count, &separator);
        let parts = made.parts().to_vec();
        let run = drive_each(made, None, &mut source);
        prop_assert_eq!(run.given.len(), count);
        for (k, (item, _, _)) in run.given.iter().enumerate() {
            prop_assert!(item.is(&parts[k]));
        }
        let composed = run.after.expect("after ran");
        prop_assert_eq!(composed.separator(), Some(separator.as_str()));
        prop_assert_eq!(composed.parts().len(), count);
        for (part, (_, _, output)) in composed.parts().iter().zip(&run.given) {
            prop_assert!(part.is(output));
        }
        prop_assert_eq!(run.spent, count + 3);
    }
}

#[cfg(test)]
#[test]
fn not_a_list_refused() {
    let mut source = IdSource::new();
    let workflow = each_workflow();
    let mut run =
        Run::<Infallible>::start(&workflow, Arguments::new(), None, &mut source).expect("sound");
    assert_eq!(offered(&mut run).instance(), "split");

    // A text has no part: refused, the activation outstanding and counted once.
    let text = Context::text(&mut source, context_type("item"), "a\nb").expect("issues");
    let refusal = run.produced(text).expect_err("a text is no list");
    assert_eq!(
        refusal,
        OutputRefusal::NotAList {
            instance: "split".to_owned(),
            reader: "work".to_owned(),
            parameter: "item".to_owned(),
        }
    );
    assert!(
        refusal
            .to_string()
            .contains("a list is a composition of its items"),
        "{refusal}"
    );
    assert_eq!(offered(&mut run).number(), 1, "counted once");

    // A part of another type than the parameter: refused naming that part.
    let fine = Context::text(&mut source, context_type("item"), "a").expect("issues");
    let other = Context::text(&mut source, context_type("note"), "b").expect("issues");
    let mixed =
        Context::compose(&mut source, context_type("item"), [&fine, &other], ",").expect("issues");
    let refusal = run.produced(mixed).expect_err("a part of another type");
    assert_eq!(
        refusal,
        OutputRefusal::PartNotOfItsType {
            instance: "split".to_owned(),
            reader: "work".to_owned(),
            parameter: "item".to_owned(),
            part: other.id(),
        }
    );
    assert!(
        refusal
            .to_string()
            .contains("which is not of the type work takes part by part for item"),
        "{refusal}"
    );
    assert!(run.recorded().log.is_empty(), "nothing recorded");
    assert_eq!(run.recorded().spent, 1);

    // The control: a list of items is taken.
    run.produced(list(&mut source, 1, ","))
        .expect("a list of the parameter's type");
}

#[cfg(test)]
#[test]
fn gathering_spends_no_budget() {
    // split, seed, three parts and after are six activations: a budget of six
    // completes, the gathering spending none of it.
    let mut source = IdSource::new();
    let made = list(&mut source, 3, ",");
    let run = drive_each(made, Some(6), &mut source);
    assert_eq!(run.given.len(), 3);
    assert!(
        matches!(run.ending, RunEnding::Completed(_)),
        "{:?}",
        run.ending
    );

    // Four stops before the last part, and before any gathering.
    let made = list(&mut source, 3, ",");
    let run = drive_each(made, Some(4), &mut source);
    assert_eq!(run.given.len(), 2);
    assert!(run.gathered.is_empty());
    assert!(
        matches!(run.ending, RunEnding::BudgetExceeded { budget: 4 }),
        "{:?}",
        run.ending
    );

    // The instance taken part by part as the designated output: the list and
    // its three parts spend the whole budget of four, and the gathering after
    // the last part still completes the run.
    let types = vec![
        node_type("Src", &[], "item"),
        node_type("Step", &[("item", "item")], "done"),
    ];
    let instances = vec![
        instance("split", "Src", &[]),
        instance("work", "Step", &[("item", "split")]).each("item"),
    ];
    let workflow = definition(types, instances, &["work"]);
    let mut run =
        Run::<Infallible>::start(&workflow, Arguments::new(), Some(4), &mut source).expect("sound");
    let mut made = Some(list(&mut source, 3, ","));
    let ending = loop {
        match run.step() {
            Step::Ended(ending) => break ending,
            Step::Gather(_) => run.gather(&mut source).expect("due"),
            Step::Activate(activation) => {
                let output = match activation.instance() {
                    "split" => made.take().expect("split runs once"),
                    _ => ctx(&mut source, "done"),
                };
                run.produced(output).expect("declared");
            }
        }
    };
    assert!(matches!(ending, RunEnding::Completed(_)), "{ending:?}");
    assert_eq!(run.recorded().spent, 4);
}

#[cfg(test)]
#[test]
fn gathering_alone_does_not_go_round() {
    // `p` takes an empty list part by part and reads its own last result: on
    // that cycle nothing is ever activated. `done` needs an activation.
    let types = vec![
        node_type("Src", &[], "item"),
        node_type("Pair", &[("left", "item"), ("right", "item")], "item"),
    ];
    let instances = vec![
        instance("empty", "Src", &[]),
        instance("p", "Pair", &[("left", "empty"), ("right", "p")])
            .each("left")
            .first("right", ""),
        instance("done", "Src", &[]),
    ];
    let workflow = definition(types, instances, &["done"]);
    assert_eq!(validate_wiring(&workflow), Vec::new());
    let mut source = IdSource::new();
    let mut run =
        Run::<Infallible>::start(&workflow, Arguments::new(), None, &mut source).expect("sound");
    let mut gathered = 0;
    let ending = (0..50)
        .find_map(|_| match run.step() {
            Step::Ended(ending) => Some(ending),
            Step::Gather(_) => {
                gathered += 1;
                run.gather(&mut source).expect("due");
                None
            }
            Step::Activate(activation) => {
                let output = match activation.instance() {
                    "empty" => list(&mut source, 0, ""),
                    _ => ctx(&mut source, "item"),
                };
                run.produced(output).expect("declared");
                None
            }
        })
        .expect("the run ends within fifty steps");
    assert!(matches!(ending, RunEnding::Completed(_)), "{ending:?}");
    assert_eq!(gathered, 1, "p gathered once, then done ran");
}

#[cfg(test)]
#[test]
fn gather_refused_when_nothing_is_due() {
    let mut source = IdSource::new();
    let workflow = each_workflow();
    let mut run =
        Run::<Infallible>::start(&workflow, Arguments::new(), None, &mut source).expect("sound");
    assert_eq!(run.gather(&mut source), Err(GatherRefusal::NothingDue));
    assert_eq!(offered(&mut run).instance(), "split");
    assert_eq!(
        run.gather(&mut source),
        Err(GatherRefusal::NothingDue),
        "an activation is outstanding"
    );
    run.produced(list(&mut source, 0, "")).expect("a list");
    assert_eq!(offered(&mut run).instance(), "seed");
    run.produced(ctx(&mut source, "note")).expect("a note");

    // Due now; a source with nothing left to issue composes nothing, and the
    // gathering stays due.
    assert!(matches!(run.step(), Step::Gather(instance) if instance == "work"));
    let mut exhausted = IdSource::resumed_at(None);
    assert_eq!(
        run.gather(&mut exhausted),
        Err(GatherRefusal::SourceExhausted)
    );
    assert!(matches!(run.step(), Step::Gather(instance) if instance == "work"));
    run.gather(&mut source).expect("due, with a source");
    assert_eq!(offered(&mut run).instance(), "after");
}

#[cfg(test)]
#[test]
fn quiescence_names_an_instance_gathered_without_activating() {
    // `work` gathers an empty list without ever activating; `d` is never
    // reached, as the router names nowhere.
    let types = vec![
        node_type("Src", &[], "item"),
        node_type("Work", &[("item", "item")], "done"),
        node_type("Route", &[("draft", "item")], "item").routing(),
        node_type("Take", &[("input", "item")], "item"),
    ];
    let instances = vec![
        instance("split", "Src", &[]),
        instance("work", "Work", &[("item", "split")]).each("item"),
        instance("r", "Route", &[("draft", "split")]).branching(&[("on", &["d"])]),
        instance("d", "Take", &[]).taking("input", "r", "draft"),
    ];
    let workflow = definition(types, instances, &["d"]);
    let mut source = IdSource::new();
    let mut run =
        Run::<Infallible>::start(&workflow, Arguments::new(), None, &mut source).expect("sound");
    let ending = loop {
        match run.step() {
            Step::Ended(ending) => break ending,
            Step::Gather(_) => run.gather(&mut source).expect("due"),
            Step::Activate(activation) => match activation.instance() {
                "split" => run.produced(list(&mut source, 0, "")).expect("a list"),
                "r" => run.routed(Vec::new()).expect("nowhere"),
                other => panic!("{other} is not reached"),
            },
        }
    };
    let RunEnding::Quiescent { waiting } = ending else {
        panic!("the run is stuck: {ending:?}")
    };
    assert_eq!(waiting, ["work", "d"]);
}

// --- an item's failure taken as its result -------------------------------------

/// [`each_workflow`] with `work`'s binding taking a failed part as a `lost`, and `work` declaring
/// a call to `probe`.
#[cfg(test)]
fn failing_workflow() -> WorkflowDefinition {
    let mut workflow = each_workflow();
    workflow
        .node_types
        .push(node_type("probe", &[("query", "note")], "note"));
    let work = workflow.instances.remove(2);
    workflow
        .instances
        .insert(2, work.failing("item", "lost").with_calls(&["probe"]));
    workflow
}

#[cfg(test)]
#[test]
fn item_failure_kept_in_its_place() {
    let workflow = failing_workflow();
    let mut source = IdSource::new();
    let made = list(&mut source, 3, " | ");
    let mut made = Some(made);
    let mut run =
        Run::<Infallible>::start(&workflow, Arguments::new(), None, &mut source).expect("sound");
    let (mut outputs, mut after, mut parts_given) = (Vec::new(), None, 0);
    let ending = loop {
        match run.step() {
            Step::Ended(ending) => break ending,
            Step::Gather(_) => run.gather(&mut source).expect("due"),
            Step::Activate(activation) => match activation.instance() {
                "split" => run.produced(made.take().expect("once")).expect("a list"),
                // The second part fails; the others give their outputs.
                "work" if parts_given == 1 => {
                    parts_given += 1;
                    run.fail_item("it broke", &mut source)
                        .expect("work's binding takes its failures");
                }
                "work" => {
                    parts_given += 1;
                    let output = ctx(&mut source, "done");
                    outputs.push(output.clone());
                    run.produced(output).expect("declared");
                }
                "after" => {
                    after = Some(activation.inputs()[0].1.clone());
                    run.produced(ctx(&mut source, "done")).expect("declared");
                }
                _ => run.produced(ctx(&mut source, "note")).expect("declared"),
            },
        }
    };

    // The run goes on to the third part and completes; the failed part's activation counts.
    assert!(matches!(ending, RunEnding::Completed(_)), "{ending:?}");
    assert_eq!(parts_given, 3);
    assert_eq!(run.recorded().spent, 6);

    // What `work` gives back holds the failure second, a text of its own type, beside the two
    // outputs in their places.
    let composed = after.expect("after ran");
    let parts = composed.parts();
    assert_eq!(parts.len(), 3);
    assert!(parts[0].is(&outputs[0]) && parts[2].is(&outputs[1]));
    assert_eq!(parts[1].declared_type().as_str(), "lost");
    assert_eq!(parts[1].render(), "it broke");
    assert_eq!(parts[1].separator(), None);

    // The log holds the failure with the item it was given, and no output for it.
    let failed: Vec<(String, String)> = run
        .log
        .iter()
        .filter_map(|event| match event {
            Event::Failed {
                activation,
                performing: None,
                failure,
            } => Some((
                activation.inputs()[0].1.render().into_owned(),
                failure.render().into_owned(),
            )),
            _ => None,
        })
        .collect();
    assert_eq!(failed, [("item 1".to_owned(), "it broke".to_owned())]);
    assert!(
        !run.log.iter().any(
            |event| matches!(event, Event::Output { activation, output, .. }
            if activation.instance() == "work" && output.declared_type().as_str() == "lost")
        ),
        "the failure is no output"
    );
}

#[cfg(test)]
#[test]
fn failed_item_call_not_the_next_parts() {
    let workflow = failing_workflow();
    let mut source = IdSource::new();
    let mut run =
        Run::<Infallible>::start(&workflow, Arguments::new(), None, &mut source).expect("sound");
    let made = list(&mut source, 2, ", ");
    let mut made = Some(made);
    loop {
        match run.step() {
            Step::Activate(activation) if activation.instance() == "work" => break,
            Step::Activate(activation) if activation.instance() == "split" => {
                run.produced(made.take().expect("once")).expect("a list");
            }
            Step::Activate(_) => run.produced(ctx(&mut source, "note")).expect("declared"),
            other => panic!("work is reached first: {other:?}"),
        }
    }

    // The first part's call is answered, and then the part fails.
    let query = ctx(&mut source, "note");
    run.call(Call::new("call_1", "probe").input("query", query))
        .expect("work declares the call");
    let Step::Activate(_) = run.step() else {
        panic!("the call is offered")
    };
    run.produced(ctx(&mut source, "note"))
        .expect("the call's output");
    assert!(run.called("call_1").is_some(), "the first part's own call");
    run.fail_item("it broke", &mut source).expect("an item");

    // The second part, asking for a call of the same name, is given none of the first part's.
    let Step::Activate(second) = run.step() else {
        panic!("the second part is offered")
    };
    assert_eq!(second.inputs()[0].1.render(), "item 1");
    assert!(
        run.called("call_1").is_none(),
        "a call a failed part made is not the next part's"
    );
}

#[cfg(test)]
#[test]
fn item_failure_settles_its_call() {
    let workflow = failing_workflow();
    let mut source = IdSource::new();
    let mut run =
        Run::<Infallible>::start(&workflow, Arguments::new(), None, &mut source).expect("sound");
    let made = list(&mut source, 2, ", ");
    let mut made = Some(made);
    let first = loop {
        match run.step() {
            Step::Activate(activation) if activation.instance() == "work" => break activation,
            Step::Activate(activation) if activation.instance() == "split" => {
                run.produced(made.take().expect("once")).expect("a list");
            }
            Step::Activate(_) => run.produced(ctx(&mut source, "note")).expect("declared"),
            other => panic!("work is reached first: {other:?}"),
        }
    };

    // The first part calls `probe`, and the call's activation fails: the part fails with it.
    let query = ctx(&mut source, "note");
    run.call(Call::new("call_1", "probe").input("query", query))
        .expect("work declares the call");
    let Step::Activate(called) = run.step() else {
        panic!("the call is offered")
    };
    assert_eq!(called.call(), Some("call_1"));
    run.fail_item("the probe broke", &mut source)
        .expect("the call's failure is the item's");

    // Nothing of the part or its call is outstanding: the second part comes next, numbered on.
    let Step::Activate(second) = run.step() else {
        panic!("the second part is offered")
    };
    assert_eq!(second.instance(), "work");
    assert_eq!(second.call(), None);
    assert_eq!(second.inputs()[0].1.render(), "item 1");
    assert_eq!(second.number(), first.number() + 2);
    assert!(run.called.is_none() && run.suspended.is_none());
    let Some(Event::Failed {
        activation,
        performing,
        failure,
    }) = run.log.last()
    else {
        panic!("the failure is logged last")
    };
    assert_eq!(activation.number(), first.number());
    assert_eq!(performing.as_deref(), Some("call_1"));
    assert_eq!(failure.render(), "the probe broke");
}

#[cfg(test)]
#[test]
fn item_failure_refused_where_no_item_takes_it() {
    let mut source = IdSource::new();

    // Nothing outstanding yet.
    let failing = failing_workflow();
    let mut run =
        Run::<Infallible>::start(&failing, Arguments::new(), None, &mut source).expect("sound");
    assert_eq!(
        run.fail_item("x", &mut source),
        Err(ItemRefusal::NothingOutstanding)
    );

    // An activation of an instance taking nothing part by part: refused, and the run as it was,
    // still failing as a run does.
    let Step::Activate(split) = run.step() else {
        panic!("split is offered")
    };
    assert_eq!(
        run.fail_item("x", &mut source),
        Err(ItemRefusal::NotAnItem {
            instance: "split".to_owned()
        })
    );
    let Step::Activate(again) = run.step() else {
        panic!("split is offered again")
    };
    assert_eq!(
        (again.instance(), again.number()),
        (split.instance(), split.number())
    );

    // A part whose binding says nothing of a failed part: refused, and the run as it was.
    let plain = each_workflow();
    let mut run = Run::<()>::start(&plain, Arguments::new(), None, &mut source).expect("sound");
    let made = list(&mut source, 2, ", ");
    let mut made = Some(made);
    let work = loop {
        match run.step() {
            Step::Activate(activation) if activation.instance() == "work" => break activation,
            Step::Activate(activation) if activation.instance() == "split" => {
                run.produced(made.take().expect("once")).expect("a list");
            }
            Step::Activate(_) => run.produced(ctx(&mut source, "note")).expect("declared"),
            other => panic!("work is reached: {other:?}"),
        }
    };
    let held = run.held.len();
    assert_eq!(
        run.fail_item("x", &mut source),
        Err(ItemRefusal::NotAnItem {
            instance: "work".to_owned()
        })
    );
    assert_eq!(run.held.len(), held, "nothing is held of it");
    let Step::Activate(same) = run.step() else {
        panic!("the part is offered again")
    };
    assert_eq!(same.number(), work.number());
    match run.fail(()) {
        Ok(RunEnding::NodeFailed { instance, .. }) => assert_eq!(instance, "work"),
        other => panic!("a failure no binding takes ends the run: {other:?}"),
    }

    // A source with nothing left to issue: refused, the part still outstanding.
    let mut run =
        Run::<Infallible>::start(&failing, Arguments::new(), None, &mut source).expect("sound");
    let made = list(&mut source, 1, "");
    let mut made = Some(made);
    loop {
        match run.step() {
            Step::Activate(activation) if activation.instance() == "work" => break,
            Step::Activate(activation) if activation.instance() == "split" => {
                run.produced(made.take().expect("once")).expect("a list");
            }
            Step::Activate(_) => run.produced(ctx(&mut source, "note")).expect("declared"),
            other => panic!("work is reached: {other:?}"),
        }
    }
    let mut spent = IdSource::resumed_at(None);
    assert_eq!(
        run.fail_item("x", &mut spent),
        Err(ItemRefusal::SourceExhausted)
    );
    assert!(
        run.outstanding()
            .is_some_and(|part| part.instance() == "work")
    );
    assert_eq!(
        ItemRefusal::NotAnItem {
            instance: "work".to_owned()
        }
        .to_string(),
        "the activation of 'work' was given no item whose failure its binding takes, and its instance declares no failure of its own"
    );
}

#[cfg(test)]
#[test]
fn pass_failure_declared_unfailed_runs_as_before() {
    let mut source = IdSource::new();
    let types = vec![
        node_type("Src", &[], "note"),
        node_type("Verdict", &[("goal", "note"), ("previous", "note")], "note"),
        node_type("Judge", &[("goal", "note"), ("state", "note")], "note").routing(),
        node_type("Take", &[("input", "note")], "note"),
        node_type("Mend", &[("input", "lost")], "note"),
    ];
    // The loop of loop_state_passed_back_by_a_router, `verdict` declaring its failure: the
    // judge takes its output or its failure, whichever came, and `mend` its failure alone.
    let instances = vec![
        instance("g", "Src", &[]),
        instance("verdict", "Verdict", &[("goal", "g")])
            .taking("previous", "judge", "state")
            .first("previous", "start")
            .failed_as("lost"),
        instance("judge", "Judge", &[("goal", "g")])
            .taking_failures("state", &[("verdict", false), ("verdict", true)])
            .branching(&[("again", &["verdict"]), ("done", &["out"])]),
        instance("out", "Take", &[]).taking("input", "judge", "goal"),
        instance("mend", "Mend", &[]).taking_failures("input", &[("verdict", true)]),
    ];
    let workflow = definition(types, instances, &["out"]);
    assert_eq!(validate_wiring(&workflow), Vec::new());

    let mut run = Run::<Infallible>::start(&workflow, Arguments::new(), 20, &mut source)
        .expect("a loop its first context starts");
    let goal = ctx(&mut source, "note");
    assert_eq!(offered(&mut run).instance(), "g");
    run.produced(goal.clone()).expect("the goal");

    let mut made: Vec<Context> = Vec::new();
    for pass in 0..3 {
        let judging = offered(&mut run);
        assert_eq!(judging.instance(), "verdict");
        let previous = &judging.inputs()[1].1;
        match pass {
            0 => assert_eq!(previous.render(), "start"),
            _ => assert!(previous.is(&made[pass - 1])),
        }
        let state = ctx(&mut source, "note");
        made.push(state.clone());
        run.produced(state).expect("the state");

        let routing = offered(&mut run);
        assert_eq!(routing.instance(), "judge", "pass {pass}");
        assert!(routing.inputs()[1].1.is(&made[pass]));
        let route = if pass < 2 { "verdict" } else { "out" };
        run.routed(vec![route.to_owned()]).expect("a branch");
    }
    let last = offered(&mut run);
    assert_eq!(last.instance(), "out", "mend is never offered");
    run.produced(ctx(&mut source, "note")).expect("the result");
    assert!(matches!(run.step(), Step::Ended(RunEnding::Completed(_))));
}

/// A loop whose `verdict` declares its failure: `judge` takes its output or its failure and goes
/// round until "pass 3", `seen` reads its output alone, `mend` its failure alone, and `out` the
/// state `judge` passes on. `verdict` may call `probe`.
#[cfg(test)]
pub(crate) fn failing_loop() -> WorkflowDefinition {
    let types = vec![
        node_type("Src", &[], "note"),
        node_type("Verdict", &[("goal", "note"), ("previous", "note")], "note"),
        node_type("Judge", &[("goal", "note"), ("state", "note")], "note").routing(),
        node_type("Take", &[("input", "note")], "note"),
        node_type("Mend", &[("input", "lost")], "note"),
        node_type("probe", &[("query", "note")], "note"),
    ];
    let instances = vec![
        instance("g", "Src", &[]),
        instance("verdict", "Verdict", &[("goal", "g")])
            .taking("previous", "judge", "state")
            .first("previous", "start")
            .failed_as("lost")
            .with_calls(&["probe"]),
        instance("seen", "Take", &[("input", "verdict")]),
        instance("mend", "Mend", &[]).taking_failures("input", &[("verdict", true)]),
        instance("judge", "Judge", &[("goal", "g")])
            .taking_failures("state", &[("verdict", false), ("verdict", true)])
            .branching(&[("again", &["verdict"]), ("done", &["out"])]),
        instance("out", "Take", &[]).taking("input", "judge", "state"),
    ];
    definition(types, instances, &["out"])
}

/// The pass a state of [`failing_loop`] is the result of: "pass 1" and its failure "pass 2
/// broke" give 1 and 2, the first context 0.
#[cfg(test)]
fn pass_said(state: &Context) -> usize {
    state
        .render()
        .split_whitespace()
        .nth(1)
        .and_then(|number| number.parse().ok())
        .unwrap_or(0)
}

/// Drive a run of [`failing_loop`] to its ending, `verdict` failing on its second pass, handing
/// `keep` a record after each report: the ending, and each activation offered with its inputs.
#[cfg(test)]
pub(crate) fn drive_failing_loop<F: fmt::Debug>(
    run: &mut Run<'_, F>,
    source: &mut IdSource,
    keep: &mut dyn FnMut(String),
) -> (RunEnding<F>, Vec<(String, Vec<Context>)>) {
    let note = |source: &mut IdSource, text: &str| {
        Context::text(source, context_type("note"), text).expect("a fresh source issues")
    };
    let mut offered = Vec::new();
    let ending = loop {
        let activation = match run.step() {
            Step::Ended(ending) => break ending,
            Step::Gather(instance) => unreachable!("nothing here gathers, and {instance} does"),
            Step::Activate(activation) => activation,
        };
        let given: Vec<Context> = activation
            .inputs()
            .iter()
            .map(|(_, given)| given.clone())
            .collect();
        offered.push((activation.instance().to_owned(), given.clone()));
        match activation.instance() {
            "verdict" => match pass_said(&given[1]) + 1 {
                2 => run
                    .fail_item("pass 2 broke", source)
                    .expect("verdict declares its failure"),
                pass => run
                    .produced(note(source, &format!("pass {pass}")))
                    .expect("declared"),
            },
            "judge" => {
                let next = if pass_said(&given[1]) < 3 {
                    "verdict"
                } else {
                    "out"
                };
                run.routed(vec![next.to_owned()]).expect("a branch");
            }
            "out" => run
                .produced(note(source, &given[0].render()))
                .expect("declared"),
            other => run.produced(note(source, other)).expect("declared"),
        }
        keep(run.record(source));
    };
    (ending, offered)
}

#[cfg(test)]
#[test]
fn pass_failure_taken_as_the_pass_result() {
    let workflow = failing_loop();
    assert_eq!(validate_wiring(&workflow), Vec::new());
    let mut source = IdSource::new();
    let mut run = Run::<Infallible>::start(&workflow, Arguments::new(), 20, &mut source)
        .expect("a loop its first context starts");
    let (ending, offered) = drive_failing_loop(&mut run, &mut source, &mut |_| {});

    // The loop goes on past the failed pass to the third, and completes with what it made there.
    match &ending {
        RunEnding::Completed(result) => assert_eq!(result.render(), "pass 3"),
        other => panic!("the run completes: {other:?}"),
    }
    let order: Vec<&str> = offered
        .iter()
        .map(|(instance, _)| instance.as_str())
        .collect();
    assert_eq!(
        order,
        [
            "g", "verdict", "seen", "judge", "verdict", "mend", "judge", "verdict", "seen",
            "judge", "out"
        ]
    );
    assert_eq!(run.recorded().spent, 11, "the failed pass stays counted");

    // The failure is a text of its declared type, logged once as verdict's own.
    let failures: Vec<&Context> = run
        .log
        .iter()
        .filter_map(|event| match event {
            Event::Failed {
                activation,
                performing: None,
                failure,
            } if activation.instance() == "verdict" => Some(failure),
            _ => None,
        })
        .collect();
    let [failure] = failures[..] else {
        panic!("one failure is logged: {failures:?}")
    };
    assert_eq!(
        (failure.declared_type().as_str(), failure.render().as_ref()),
        ("lost", "pass 2 broke")
    );

    // Each reader is given what it binds of each of verdict's passes: the judge both, the failure
    // on the failed pass; seen the outputs alone, on passes 1 and 3; mend the failure alone.
    let given = |name: &str, at: usize| -> Vec<Context> {
        offered
            .iter()
            .filter(|(instance, _)| instance == name)
            .map(|(_, given)| given[at].clone())
            .collect()
    };
    let said = |contexts: &[Context]| -> Vec<String> {
        contexts
            .iter()
            .map(|context| context.render().into_owned())
            .collect()
    };
    let judged = given("judge", 1);
    assert_eq!(said(&judged), ["pass 1", "pass 2 broke", "pass 3"]);
    assert!(judged[1].is(failure), "the failure itself, on its own pass");
    assert_eq!(said(&given("seen", 0)), ["pass 1", "pass 3"]);
    let mended = given("mend", 0);
    assert!(mended.len() == 1 && mended[0].is(failure), "{mended:?}");
    let previous = given("verdict", 1);
    assert_eq!(said(&previous), ["start", "pass 1", "pass 2 broke"]);
    assert!(previous[2].is(failure), "the judge passes the failure on");
}

#[cfg(test)]
#[test]
fn pass_failure_settles_its_call() {
    let workflow = failing_loop();
    let mut source = IdSource::new();
    let mut run = Run::<Infallible>::start(&workflow, Arguments::new(), 20, &mut source)
        .expect("a loop its first context starts");
    assert_eq!(offered(&mut run).instance(), "g");
    run.produced(ctx(&mut source, "note")).expect("the goal");
    let first = offered(&mut run);
    assert_eq!(first.instance(), "verdict");

    // The first pass's call is answered; a second call's activation then fails, and the pass with it.
    let query = ctx(&mut source, "note");
    run.call(Call::new("call_1", "probe").input("query", query.clone()))
        .expect("verdict declares the call");
    assert_eq!(offered(&mut run).call(), Some("call_1"));
    run.produced(ctx(&mut source, "note"))
        .expect("the call's output");
    run.call(Call::new("call_2", "probe").input("query", query))
        .expect("verdict declares the call");
    assert_eq!(offered(&mut run).call(), Some("call_2"));
    run.fail_item("the probe broke", &mut source)
        .expect("the call's failure is the pass's");
    let Some(Event::Failed {
        activation,
        performing,
        failure,
    }) = run.log.last()
    else {
        panic!("the failure is logged last")
    };
    assert_eq!(activation.number(), first.number());
    assert_eq!(performing.as_deref(), Some("call_2"));
    assert_eq!(failure.declared_type().as_str(), "lost");
    assert!(run.called.is_none() && run.suspended.is_none());

    // Nothing of the pass is outstanding: mend and the judge take its failure, and verdict's next
    // pass, asking for a call of the same name, is given none of the failed pass's.
    let mending = offered(&mut run);
    assert_eq!(mending.instance(), "mend");
    run.produced(ctx(&mut source, "note")).expect("declared");
    let judging = offered(&mut run);
    assert_eq!(judging.instance(), "judge");
    assert_eq!(judging.inputs()[1].1.render(), "the probe broke");
    run.routed(vec!["verdict".to_owned()]).expect("a branch");
    let next = offered(&mut run);
    assert_eq!(
        (next.instance(), next.number()),
        ("verdict", first.number() + 5)
    );
    assert!(
        run.called("call_1").is_none(),
        "a call a failed pass made is not the next pass's"
    );
}

#[cfg(test)]
#[test]
fn pass_failure_in_a_plain_cycle_goes_on() {
    // `a` reads what `b` made on the pass before, and `b` either of a's output and its failure:
    // a cycle no router is on, `out` never reached before the budget.
    let types = vec![
        node_type("A", &[("previous", "note")], "note"),
        node_type("B", &[("state", "note")], "note"),
        node_type("Take", &[("input", "note")], "note"),
    ];
    let instances = vec![
        instance("a", "A", &[("previous", "b")])
            .first("previous", "start")
            .failed_as("lost"),
        instance("b", "B", &[]).taking_failures("state", &[("a", false), ("a", true)]),
        instance("out", "Take", &[("input", "b")]),
    ];
    let workflow = definition(types, instances, &["out"]);
    assert_eq!(validate_wiring(&workflow), Vec::new());
    let mut source = IdSource::new();
    let mut run = Run::<Infallible>::start(&workflow, Arguments::new(), 6, &mut source)
        .expect("a cycle its first context starts");
    let mut given = Vec::new();
    let ending = loop {
        match run.step() {
            Step::Ended(ending) => break ending,
            Step::Activate(activation) if activation.instance() == "a" && given.len() == 2 => {
                run.fail_item("a broke", &mut source)
                    .expect("a declares it");
            }
            Step::Activate(activation) => {
                given.push(activation.inputs()[0].1.render().into_owned());
                let made = Context::text(&mut source, context_type("note"), "made")
                    .expect("a fresh source issues");
                run.produced(made).expect("declared");
            }
            Step::Gather(instance) => unreachable!("nothing gathers, and {instance} does"),
        }
    };

    // The cycle goes on past a's failed second pass, b given the failure on it, until the budget.
    assert!(
        matches!(ending, RunEnding::BudgetExceeded { budget: 6 }),
        "{ending:?}"
    );
    assert_eq!(given, ["start", "made", "a broke", "made", "made"]);
}

// --- an instance ordered after another -------------------------------------------

/// What a run of `workflow` driven to completion did in order: each activation as its instance and
/// parameters, each gathering as `gathered <instance>`; answered with fresh outputs, `list` for the
/// instance it names, and a router's k-th activation with the k-th route `routes` names for it.
#[cfg(test)]
fn walked(
    workflow: &WorkflowDefinition,
    list: Option<(&str, Context)>,
    routes: &[(&str, &[&str])],
    source: &mut IdSource,
) -> Vec<String> {
    let mut run = Run::<Infallible>::start(workflow, Arguments::new(), 50, source).expect("sound");
    let mut list = list;
    let mut taken: HashMap<String, usize> = HashMap::new();
    let mut walked = Vec::new();
    loop {
        match run.step() {
            Step::Ended(ending) => {
                assert!(matches!(ending, RunEnding::Completed(_)), "{ending:?}");
                return walked;
            }
            Step::Gather(instance) => {
                walked.push(format!("gathered {instance}"));
                run.gather(source)
                    .expect("a gathering was just handed over");
            }
            Step::Activate(activation) => {
                let name = activation.instance().to_owned();
                let given: Vec<&str> = activation
                    .inputs()
                    .iter()
                    .map(|(parameter, _)| parameter.as_str())
                    .collect();
                walked.push(format!("{name}|{}", given.join(",")));
                let Some(declared) = activation.output() else {
                    let at = taken.entry(name.clone()).or_default();
                    let (_, route) = routes
                        .iter()
                        .filter(|(router, _)| *router == name)
                        .nth(*at)
                        .expect("a route for each pass of the router");
                    *at += 1;
                    run.routed(route.iter().map(|&named| named.to_owned()).collect())
                        .expect("the route is accepted");
                    continue;
                };
                let made = if list.as_ref().is_some_and(|(named, _)| *named == name) {
                    list.take().expect("just found").1
                } else {
                    Context::text(source, declared.clone(), "made").expect("a fresh source issues")
                };
                run.produced(made).expect("an output of the declared type");
            }
        }
    }
}

#[cfg(test)]
#[test]
fn ordered_after_another() {
    // The shape measured: b and a read nothing, b written first and coming after a, and c
    // joining them; in the document's order and reversed.
    let shape = |ordered: bool, reversed: bool| {
        let types = vec![
            node_type("Src", &[], "note"),
            node_type("Pair", &[("left", "note"), ("right", "note")], "note"),
        ];
        let b = instance("b", "Src", &[]);
        let b = if ordered { b.coming_after(&["a"]) } else { b };
        let mut instances = vec![
            b,
            instance("a", "Src", &[]),
            instance("c", "Pair", &[("left", "a"), ("right", "b")]),
        ];
        if reversed {
            instances.reverse();
        }
        definition(types, instances, &["c"])
    };
    let walk = |workflow: &WorkflowDefinition| walked(workflow, None, &[], &mut IdSource::new());

    // a comes first either way, and b is given nothing of it.
    for reversed in [false, true] {
        assert_eq!(walk(&shape(true, reversed)), ["a|", "b|", "c|left,right"]);
    }
    // The control: with no order, b written first comes first.
    assert_eq!(walk(&shape(false, false)), ["b|", "a|", "c|left,right"]);
}

#[cfg(test)]
#[test]
fn ordered_pass_by_pass() {
    // y, written first, comes after x, which the router r sends round twice: y runs after each
    // pass of x, never twice on one.
    let types = vec![
        node_type("Src", &[], "note"),
        node_type("Take", &[("input", "note")], "note"),
        node_type("Route", &[("x", "note")], "note").routing(),
    ];
    let instances = vec![
        instance("y", "Src", &[]).coming_after(&["x"]),
        instance("x", "Take", &[])
            .taking("input", "r", "x")
            .first("input", ""),
        instance("r", "Route", &[("x", "x")]).branching(&[("again", &["x"]), ("done", &["out"])]),
        instance("out", "Take", &[]).taking("input", "r", "x"),
    ];
    let workflow = definition(types, instances, &["out"]);
    assert_eq!(validate_wiring(&workflow), Vec::new());
    let routes: &[(&str, &[&str])] = &[("r", &["x"]), ("r", &["x"]), ("r", &["out"])];
    assert_eq!(
        walked(&workflow, None, routes, &mut IdSource::new()),
        [
            "x|input",
            "y|",
            "r|x",
            "x|input",
            "y|",
            "r|x",
            "x|input",
            "y|",
            "r|x",
            "out|input"
        ]
    );
}

#[cfg(test)]
#[test]
fn ordered_after_a_router() {
    // y comes after the router r and takes nothing of it: it runs where r takes the branch naming
    // it, which the run accepts, and not where r takes the other.
    let types = vec![
        node_type("Src", &[], "note"),
        node_type("Take", &[("input", "note")], "note"),
        node_type("Route", &[("x", "note")], "note").routing(),
    ];
    let instances = vec![
        instance("s", "Src", &[]),
        instance("r", "Route", &[("x", "s")]).branching(&[("go", &["y"]), ("stop", &["n"])]),
        instance("y", "Src", &[]).coming_after(&["r"]),
        instance("n", "Take", &[]).taking("input", "r", "x"),
        instance("out", "Take", &[]).either("input", &[("y", None), ("n", None)]),
    ];
    let workflow = definition(types, instances, &["out"]);
    assert_eq!(validate_wiring(&workflow), Vec::new());
    assert_eq!(
        walked(&workflow, None, &[("r", &["y"])], &mut IdSource::new()),
        ["s|", "r|x", "y|", "out|input"]
    );
    assert_eq!(
        walked(&workflow, None, &[("r", &["n"])], &mut IdSource::new()),
        ["s|", "r|x", "n|input", "out|input"]
    );
}

#[cfg(test)]
#[test]
fn ordered_on_passes_of_another() {
    // A loop of x round the router r, w on r's branch back. y reads every pass of x and comes
    // after s, made once: y runs on each pass, the order kept by s's one pass. z, written before
    // w, comes after w and runs after each of w's own passes.
    let types = vec![
        node_type("Src", &[], "note"),
        node_type("Take", &[("input", "note")], "note"),
        node_type("Route", &[("x", "note")], "note").routing(),
    ];
    let instances = vec![
        instance("s", "Src", &[]),
        instance("z", "Src", &[]).coming_after(&["w"]),
        instance("y", "Take", &[("input", "x")]).coming_after(&["s"]),
        instance("x", "Take", &[])
            .taking("input", "r", "x")
            .first("input", ""),
        instance("r", "Route", &[("x", "x")])
            .branching(&[("again", &["x", "w"]), ("done", &["out"])]),
        instance("w", "Take", &[]).taking("input", "r", "x"),
        instance("out", "Take", &[]).taking("input", "r", "x"),
    ];
    let workflow = definition(types, instances, &["out"]);
    assert_eq!(validate_wiring(&workflow), Vec::new());
    let routes: &[(&str, &[&str])] = &[("r", &["x", "w"]), ("r", &["x", "w"]), ("r", &["out"])];
    assert_eq!(
        walked(&workflow, None, routes, &mut IdSource::new()),
        [
            "s|",
            "x|input",
            "y|input",
            "r|x",
            "x|input",
            "y|input",
            "r|x",
            "x|input",
            "y|input",
            "r|x",
            "w|input",
            "z|",
            "w|input",
            "z|",
            "out|input"
        ]
    );
}

/// `split` making a list of items, `work` taking it part by part and coming after `later`, and
/// `out` reading what `work` gives back; each written first in turn, `later` its own.
#[cfg(test)]
fn ordered_list(
    first: crate::workflow::NodeInstance,
    later: Option<crate::workflow::NodeInstance>,
) -> WorkflowDefinition {
    let types = vec![
        node_type("Src", &[], "item"),
        node_type("Note", &[], "note"),
        node_type("Work", &[("item", "item")], "done"),
        node_type("All", &[("all", "done")], "done"),
    ];
    let work = instance("work", "Work", &[("item", "split")]).each("item");
    let work = match &later {
        Some(later) => work.coming_after(&[later.name.as_str()]),
        None => work,
    };
    let mut instances = vec![first, instance("split", "Src", &[])];
    instances.extend(later);
    instances.push(work);
    instances.push(instance("out", "All", &[("all", "work")]));
    definition(types, instances, &["out"])
}

#[cfg(test)]
#[test]
fn ordered_after_a_list() {
    // z, written first, comes after work, which takes a list of two part by part: z waits for the
    // gathering, not for the first part.
    let workflow = ordered_list(instance("z", "Note", &[]).coming_after(&["work"]), None);
    assert_eq!(validate_wiring(&workflow), Vec::new());
    let mut source = IdSource::new();
    let made = list(&mut source, 2, " | ");
    assert_eq!(
        walked(&workflow, Some(("split", made)), &[], &mut source),
        [
            "split|",
            "work|item",
            "work|item",
            "gathered work",
            "z|",
            "out|all"
        ]
    );
}

#[cfg(test)]
#[test]
fn gathering_waits_for_its_order() {
    // work, over an empty list, comes after late: its gathering, which would otherwise come before
    // any activation, waits for late.
    let workflow = ordered_list(
        instance("seed", "Note", &[]),
        Some(instance("late", "Note", &[])),
    );
    assert_eq!(validate_wiring(&workflow), Vec::new());
    let mut source = IdSource::new();
    let made = list(&mut source, 0, " | ");
    assert_eq!(
        walked(&workflow, Some(("split", made)), &[], &mut source),
        ["seed|", "split|", "late|", "gathered work", "out|all"]
    );
}

// --- a list taken in rounds ---------------------------------------------------------

/// The measured shapes: `candidates` lists items from `seed` and what it reads back, `look` takes
/// that list part by part in at most `cap` rounds, and `decide`, written first, reads `look`; with
/// `answering`, `answer` reads `look` and is what `candidates` and `decide` read instead.
#[cfg(test)]
fn rounds_shape(cap: u64, answering: bool) -> WorkflowDefinition {
    let back = if answering { "answer" } else { "look" };
    let types = vec![
        node_type("Src", &[], "note"),
        node_type(
            "Candidates",
            &[("brief", "note"), ("more", "found")],
            "item",
        ),
        node_type("Look", &[("item", "item")], "found"),
        node_type("Answer", &[("said", "found")], "found"),
        node_type("Decide", &[("facts", "found")], "note"),
    ];
    let mut look = instance("look", "Look", &[("item", "candidates")]).each("item");
    look.bindings[0].rounds = Some(cap);
    let mut instances = vec![
        instance("decide", "Decide", &[("facts", back)]),
        instance("seed", "Src", &[]),
        instance(
            "candidates",
            "Candidates",
            &[("brief", "seed"), ("more", back)],
        )
        .first("more", ""),
        look,
    ];
    if answering {
        instances.push(instance("answer", "Answer", &[("said", "look")]));
    }
    definition(types, instances, &["decide"])
}

/// [`rounds_recorded`] with its records dropped.
#[cfg(test)]
fn rounds_walked(
    workflow: &WorkflowDefinition,
    lists: &[&[&str]],
    failing: Option<&str>,
) -> (Vec<String>, Option<String>, RunEnding<Infallible>) {
    rounds_recorded(workflow, lists, failing, &mut Vec::new())
}

/// `workflow` run to its end, `candidates` given `lists` in turn and every other activation its
/// first input's text after its name: what happened, what `decide` was given and the ending, with
/// the record before each step pushed onto `records`.
#[cfg(test)]
fn rounds_recorded(
    workflow: &WorkflowDefinition,
    lists: &[&[&str]],
    failing: Option<&str>,
    records: &mut Vec<String>,
) -> (Vec<String>, Option<String>, RunEnding<Infallible>) {
    let mut source = IdSource::new();
    let mut run =
        Run::<Infallible>::start(workflow, Arguments::new(), 100, &mut source).expect("sound");
    let (mut walked, mut decided, mut listed) = (Vec::new(), None, 0);
    loop {
        records.push(run.record(&source));
        match run.step() {
            Step::Ended(ending) => return (walked, decided, ending),
            Step::Gather(instance) => {
                walked.push(format!("gathered {instance}"));
                run.gather(&mut source).expect("due");
            }
            Step::Activate(activation) => {
                let name = activation.instance().to_owned();
                walked.push(name.clone());
                let given = activation
                    .inputs()
                    .first()
                    .map(|(_, context)| context.render().into_owned())
                    .unwrap_or_default();
                if name == "decide" {
                    decided = Some(given.clone());
                }
                if name == "look" && failing == Some(given.as_str()) {
                    run.fail_item("missed", &mut source).expect("declared");
                    continue;
                }
                let declared = activation.output().expect("no router here").clone();
                let made = if name == "candidates" {
                    let items: Vec<Context> = lists
                        .get(listed)
                        .copied()
                        .unwrap_or(&[])
                        .iter()
                        .map(|&item| {
                            Context::text(&mut source, context_type("item"), item).expect("issues")
                        })
                        .collect();
                    listed += 1;
                    Context::compose(&mut source, declared, &items, " ").expect("issues")
                } else {
                    Context::text(&mut source, declared, format!("{name}({given})"))
                        .expect("issues")
                };
                // With endings, an item with a dash reaches the first and any other the second.
                let at = usize::from(!given.starts_with('-'));
                match run.endings_of(activation.node_type()).get(at) {
                    Some(ending) => run.produced_ending(made, ending),
                    None => run.produced(made),
                }
                .expect("declared");
            }
        }
    }
}

#[cfg(test)]
#[test]
fn rounds_until_a_list_is_empty() {
    // a and b, then c, then d, then nothing: three rounds, each giving every part so far, and
    // decide given all four once the rounds have ended; baseline, ordered after look and
    // written before everything, runs then too.
    let mut workflow = rounds_shape(5, false);
    workflow
        .instances
        .insert(0, instance("baseline", "Src", &[]).coming_after(&["look"]));
    assert_eq!(validate_wiring(&workflow), Vec::new());
    let (walked, decided, ending) =
        rounds_walked(&workflow, &[&["a", "b"], &["c"], &["d"], &[]], None);
    assert!(matches!(ending, RunEnding::Completed(_)), "{ending:?}");
    assert_eq!(
        walked,
        [
            "seed",
            "candidates",
            "look",
            "look",
            "gathered look",
            "candidates",
            "look",
            "gathered look",
            "candidates",
            "look",
            "gathered look",
            "candidates",
            "baseline",
            "decide"
        ]
    );
    assert_eq!(decided.as_deref(), Some("look(a) look(b) look(c) look(d)"));

    // Written in the reverse order, the same, but decide is offered before baseline and its
    // output, the run's, completes the run.
    workflow.instances.reverse();
    let (reversed, again, _) = rounds_walked(&workflow, &[&["a", "b"], &["c"], &["d"], &[]], None);
    let mut expected = walked;
    expected.retain(|step| step != "baseline");
    assert_eq!((reversed, again), (expected, decided));
}

#[cfg(test)]
#[test]
fn rounds_end_at_their_cap() {
    // Fed back from a step after the loop, which always names something: two rounds, the cap,
    // and decide given the answer of the second; candidates runs no third time. The same written
    // in the reverse order.
    let workflow = rounds_shape(2, true);
    assert_eq!(validate_wiring(&workflow), Vec::new());
    let lists: &[&[&str]] = &[&["q1"], &["q2"], &["q3"]];
    let mut reversed = workflow.clone();
    reversed.instances.reverse();
    let (walked, decided, ending) = rounds_walked(&workflow, lists, None);
    let (walked_reversed, decided_reversed, _) = rounds_walked(&reversed, lists, None);
    assert_eq!((&walked_reversed, &decided_reversed), (&walked, &decided));
    assert!(matches!(ending, RunEnding::Completed(_)), "{ending:?}");
    assert_eq!(
        walked,
        [
            "seed",
            "candidates",
            "look",
            "gathered look",
            "answer",
            "candidates",
            "look",
            "gathered look",
            "answer",
            "decide"
        ]
    );
    assert_eq!(decided.as_deref(), Some("answer(look(q1) look(q2))"));
}

#[cfg(test)]
#[test]
fn rounds_with_an_empty_first_list() {
    // An empty first list is gathered empty, as any list is; the next pass lists nothing new
    // either, and decide is given the empty gathering.
    let workflow = rounds_shape(5, false);
    let (walked, decided, ending) = rounds_walked(&workflow, &[&[], &[]], None);
    assert!(matches!(ending, RunEnding::Completed(_)), "{ending:?}");
    assert_eq!(
        walked,
        [
            "seed",
            "candidates",
            "gathered look",
            "candidates",
            "decide"
        ]
    );
    assert_eq!(decided.as_deref(), Some(""));
}

#[cfg(test)]
#[test]
fn rounds_of_a_list_step_listing_everything_again() {
    // A list step listing the same items each time is ended by the cap, every round kept; with
    // decide written last, the list step is not run a fourth time first.
    let mut workflow = rounds_shape(3, false);
    workflow.instances.rotate_left(1);
    let (walked, decided, ending) =
        rounds_walked(&workflow, &[&["a"], &["a"], &["a"], &["a"]], None);
    assert!(matches!(ending, RunEnding::Completed(_)), "{ending:?}");
    assert_eq!(walked.iter().filter(|step| *step == "look").count(), 3);
    assert_eq!(
        walked.iter().filter(|step| *step == "candidates").count(),
        3
    );
    assert_eq!(decided.as_deref(), Some("look(a) look(a) look(a)"));
}

#[cfg(test)]
#[test]
fn rounds_resumed() {
    // Every record a run in rounds hands over resumes, in both measured shapes: one taken
    // mid-round offers what the run did next, and the last ends as the run did.
    let ended_by_a_list: &[&[&str]] = &[&["a", "b"], &["c"], &["d"], &[]];
    let ended_by_the_cap: &[&[&str]] = &[&["q1"], &["q2"], &["q3"]];
    for (workflow, lists) in [
        (rounds_shape(5, false), ended_by_a_list),
        (rounds_shape(2, true), ended_by_the_cap),
    ] {
        let mut records = Vec::new();
        let (walked, decided, _) = rounds_recorded(&workflow, lists, None, &mut records);
        let gathers = walked
            .iter()
            .position(|step| step == "gathered look")
            .expect("a round gathered");
        for (at, record) in records.iter().enumerate() {
            let (mut run, _) = Run::<Infallible>::resume(&workflow, record).expect("it resumes");
            let next = match run.step() {
                Step::Activate(activation) => activation.instance().to_owned(),
                Step::Gather(instance) => format!("gathered {instance}"),
                Step::Ended(RunEnding::Completed(output)) => {
                    assert_eq!(at, records.len() - 1, "ended early");
                    let decided = decided.as_deref().expect("decide ran");
                    assert_eq!(output.render(), format!("decide({decided})"));
                    continue;
                }
                Step::Ended(ending) => panic!("record {at}: {ending:?}"),
            };
            // A record taken while an activation was outstanding offers it again.
            let expected = walked.get(at).expect("a step for each record");
            assert_eq!(&next, expected, "record {at}");
            if at == gathers + 1 {
                let answering = workflow.instances.iter().any(|node| node.name == "answer");
                let goes_on = if answering { "answer" } else { "candidates" };
                assert_eq!(expected, goes_on, "the first round goes on");
            }
        }
    }
}

#[cfg(test)]
#[test]
fn rounds_keep_a_failed_item() {
    // c fails in the second round and is kept in its place as the failure the binding declares.
    let mut workflow = rounds_shape(5, false);
    workflow.instances[3].bindings[0].failed = Some(context_type("missed"));
    let (_, decided, ending) = rounds_walked(&workflow, &[&["a"], &["c"], &[]], Some("c"));
    assert!(matches!(ending, RunEnding::Completed(_)), "{ending:?}");
    assert_eq!(decided.as_deref(), Some("look(a) missed"));
}

#[cfg(test)]
#[test]
fn rounds_other_than_recorded_refused() {
    use crate::record::{Divergence, ResumeRefusal};
    // A record of two rounds ended by their cap, resumed where the cap would end them sooner or
    // later: refused at the first report the run would not have made, naming what it offers.
    let mut records = Vec::new();
    let lists: &[&[&str]] = &[&["q1"], &["q2"], &["q3"]];
    rounds_recorded(&rounds_shape(2, true), lists, None, &mut records);
    let last = records.last().expect("a record");
    for (cap, report, recorded, offered) in [
        (1, 5, "candidates", "decide"),
        (3, 9, "decide", "candidates"),
    ] {
        match Run::<Infallible>::resume(&rounds_shape(cap, true), last) {
            Err(ResumeRefusal::Diverged {
                report: at,
                instance,
                divergence: Divergence::OtherOffered { offered: instead },
            }) => assert_eq!(
                (at, instance.as_str(), instead.as_str()),
                (report, recorded, offered)
            ),
            other => panic!("cap {cap}: expected a divergence, got {other:?}"),
        }
    }

    // Rounds ended by an empty list before any cap resume alike under a cap they never reach.
    let lists: &[&[&str]] = &[&["a", "b"], &["c"], &["d"], &[]];
    let mut records = Vec::new();
    rounds_recorded(&rounds_shape(5, false), lists, None, &mut records);
    let last = records.last().expect("a record");
    for cap in [4, 9] {
        let workflow = rounds_shape(cap, false);
        let (mut run, _) = Run::<Infallible>::resume(&workflow, last)
            .unwrap_or_else(|refused| panic!("cap {cap}: {refused:?}"));
        assert!(
            matches!(run.step(), Step::Ended(RunEnding::Completed(_))),
            "cap {cap}"
        );
    }
}

#[cfg(test)]
#[test]
fn rounds_read_twice_by_a_binding_declaring_its_first() {
    // decide's binding from the loop declares its first context, and out reads decide and look:
    // decide runs on its first pass with that context, then once with every round's results.
    let mut workflow = rounds_shape(5, false);
    workflow.instances[0] = workflow.instances[0].clone().first("facts", "");
    workflow.node_types.push(node_type(
        "Out",
        &[("decided", "note"), ("facts", "found")],
        "note",
    ));
    workflow.instances.push(instance(
        "out",
        "Out",
        &[("decided", "decide"), ("facts", "look")],
    ));
    workflow.designated_outputs = vec!["out".to_owned()];
    assert_eq!(validate_wiring(&workflow), Vec::new());
    let (walked, decided, ending) = rounds_walked(&workflow, &[&["a"], &["b"], &["c"], &[]], None);
    assert_eq!(
        walked,
        [
            "decide",
            "seed",
            "candidates",
            "look",
            "gathered look",
            "candidates",
            "look",
            "gathered look",
            "candidates",
            "look",
            "gathered look",
            "candidates",
            "decide",
            "out"
        ]
    );
    assert_eq!(decided.as_deref(), Some("look(a) look(b) look(c)"));
    let RunEnding::Completed(output) = ending else {
        panic!("{ending:?}")
    };
    assert_eq!(output.render(), "out(decide())");
}

// --- a workflow's named endings -------------------------------------------------------

/// `seed`, then `gate` routing to `done` or `early` and each ending there; `after`, reading
/// `done`, comes after it and would run if the run went on.
#[cfg(test)]
fn endings_shape() -> WorkflowDefinition {
    let types = vec![
        node_type("Src", &[], "note"),
        node_type("Take", &[("input", "note")], "note"),
        node_type("Route", &[("input", "note")], "note").routing(),
    ];
    let workflow = definition(
        types,
        vec![
            instance("seed", "Src", &[]),
            instance("gate", "Route", &[("input", "seed")])
                .branching(&[("go", &["done"]), ("stop", &["early"])]),
            instance("done", "Take", &[]).taking("input", "gate", "input"),
            instance("early", "Take", &[]).taking("input", "gate", "input"),
            instance("after", "Take", &[("input", "done")]),
        ],
        &[],
    );
    crate::workflow::ending_at(workflow, &[("done", "done"), ("early", "early")])
}

/// `workflow` run with `gate` taking `route`: what ran, the ending and every record on the way.
#[cfg(test)]
fn ended(
    workflow: &WorkflowDefinition,
    route: &str,
) -> (Vec<String>, RunEnding<Infallible>, Vec<String>) {
    let mut source = IdSource::new();
    let mut run =
        Run::<Infallible>::start(workflow, Arguments::new(), 20, &mut source).expect("sound");
    let (mut walked, mut records) = (Vec::new(), Vec::new());
    loop {
        records.push(run.record(&source));
        match run.step() {
            Step::Ended(ending) => return (walked, ending, records),
            Step::Gather(_) => panic!("no list here"),
            Step::Activate(activation) => {
                let name = activation.instance().to_owned();
                walked.push(name.clone());
                if name == "gate" {
                    run.routed(vec![route.to_owned()]).expect("a branch");
                    continue;
                }
                let declared = activation.output().expect("not a router").clone();
                run.produced(Context::text(&mut source, declared, name).expect("issues"))
                    .expect("declared");
            }
        }
    }
}

#[cfg(test)]
#[test]
fn runs_end_at_their_endings() {
    // Each route ends the run at its ending, with that instance's output, before `after` runs;
    // the same written in the reverse order. The last record names the ending.
    let workflow = endings_shape();
    assert_eq!(validate_wiring(&workflow), Vec::new());
    let mut reversed = workflow.clone();
    reversed.instances.reverse();
    for (route, at) in [("done", "done"), ("early", "early")] {
        for workflow in [&workflow, &reversed] {
            let (walked, ending, records) = ended(workflow, route);
            assert_eq!(walked, ["seed", "gate", at], "{route}");
            let RunEnding::CompletedAt { ending, result } = ending else {
                panic!("{ending:?}")
            };
            assert_eq!((ending.as_str(), result.render().as_ref()), (at, at));
            let last = records.last().expect("a record");
            assert!(last.contains(&format!("ending = \"{at}\"")), "{last}");
            assert!(
                records[..records.len() - 1]
                    .iter()
                    .all(|record| !record.contains("ending =")),
                "named only once ended"
            );
        }
    }
}

#[cfg(test)]
#[test]
fn runs_at_their_endings_resumed() {
    // Every record of a run ending at `early` resumes to what the run did next, and the finished
    // one ends there again; a record naming another ending is resumed to the one the run reaches.
    let workflow = endings_shape();
    let (walked, _, records) = ended(&workflow, "early");
    for (at, record) in records.iter().enumerate() {
        let (mut run, _) = Run::<Infallible>::resume(&workflow, record).expect("it resumes");
        match run.step() {
            Step::Activate(activation) => assert_eq!(activation.instance(), walked[at]),
            Step::Ended(RunEnding::CompletedAt { ending, .. }) => {
                assert_eq!((at, ending.as_str()), (records.len() - 1, "early"));
            }
            other => panic!("record {at}: {other:?}"),
        }
    }
    let last = records.last().expect("a record");
    let renamed = last.replace("ending = \"early\"", "ending = \"done\"");
    assert_ne!(&renamed, last);
    let (mut run, _) = Run::<Infallible>::resume(&workflow, &renamed).expect("it resumes");
    let Step::Ended(RunEnding::CompletedAt { ending, .. }) = run.step() else {
        panic!("ended")
    };
    assert_eq!(ending, "early");
    assert!(run.record(&IdSource::new()).contains("ending = \"early\""));
}

// --- a node type's endings ----------------------------------------------------------------

/// `check` ends at `pass` or `fail`; `ok` takes what it makes at `pass` and `bad` at `fail`;
/// the workflow ends at `fine` with `ok`'s output, or at `broken` where `check` fails, passed on.
#[cfg(test)]
fn node_endings_shape() -> WorkflowDefinition {
    let types = vec![
        node_type("Src", &[], "note"),
        node_type("Check", &[("input", "note")], "note").ending_in(&["pass", "fail"]),
        node_type("Take", &[("input", "note")], "note"),
    ];
    let workflow = definition(
        types,
        vec![
            instance("seed", "Src", &[]),
            instance("check", "Check", &[("input", "seed")]),
            instance("ok", "Take", &[]).at_ending("input", "check", "pass"),
            instance("bad", "Take", &[]).at_ending("input", "check", "fail"),
        ],
        &[],
    );
    let mut workflow = crate::workflow::ending_at(workflow, &[("fine", "ok"), ("broken", "check")]);
    workflow.endings[1].ending = Some("fail".to_owned());
    workflow
}

/// `workflow` run to its end, each instance with endings that `reach` names, by its name or its
/// first input's text, reporting that ending, a router that branch; each output is its name after
/// that text, and each `list` makes its parts: what ran, the ending and every record on the way.
#[cfg(test)]
fn reaching(
    workflow: &WorkflowDefinition,
    reach: &[(&str, &str)],
    list: &[&str],
) -> (Vec<String>, RunEnding<Infallible>, Vec<String>) {
    let mut source = IdSource::new();
    let run = Run::<Infallible>::start(workflow, Arguments::new(), 40, &mut source).expect("sound");
    reaching_from(run, source, reach, list)
}

/// `run` driven on to its end, its contexts made from `source`, answered as [`reaching`] says.
#[cfg(test)]
fn reaching_from(
    mut run: Run<'_, Infallible>,
    mut source: IdSource,
    reach: &[(&str, &str)],
    list: &[&str],
) -> (Vec<String>, RunEnding<Infallible>, Vec<String>) {
    let (mut walked, mut records) = (Vec::new(), Vec::new());
    loop {
        records.push(run.record(&source));
        match run.step() {
            Step::Ended(ending) => return (walked, ending, records),
            Step::Gather(instance) => {
                walked.push(format!("gathered {instance}"));
                run.gather(&mut source).expect("due");
            }
            Step::Activate(activation) => {
                let name = activation.instance().to_owned();
                let given = activation
                    .inputs()
                    .first()
                    .map(|(_, context)| context.render().into_owned())
                    .unwrap_or_default();
                walked.push(format!("{name}({given})"));
                let forks = activation.output().is_none()
                    || !run.endings_of(activation.node_type()).is_empty();
                let at = reach
                    .iter()
                    .find(|(who, _)| forks && (*who == name || *who == given))
                    .map(|(_, ending)| *ending);
                let Some(declared) = activation.output().cloned() else {
                    run.routed_to_branch(at.expect("a branch for the router"))
                        .expect("accepted");
                    continue;
                };
                let made = if name == "list" {
                    let parts: Vec<Context> = list
                        .iter()
                        .map(|&part| {
                            Context::text(&mut source, context_type("item"), part).expect("issues")
                        })
                        .collect();
                    Context::compose(&mut source, declared, &parts, " ").expect("issues")
                } else {
                    Context::text(&mut source, declared, format!("{name}({given})"))
                        .expect("issues")
                };
                match at {
                    Some(ending) => run.produced_ending(made, ending),
                    None => run.produced(made),
                }
                .expect("accepted");
            }
        }
    }
}

#[cfg(test)]
#[test]
fn readers_take_the_ending_reached() {
    // At `pass`, `ok` is given what `check` made and the run ends at `fine`; at `fail`, the
    // ending passed on ends the run at `broken` with `check`'s output, `bad` never run. The same
    // written in the reverse order.
    let workflow = node_endings_shape();
    assert_eq!(validate_wiring(&workflow), Vec::new());
    let mut reversed = workflow.clone();
    reversed.instances.reverse();
    for workflow in [&workflow, &reversed] {
        let (walked, ending, records) = reaching(workflow, &[("check", "pass")], &[]);
        assert_eq!(walked, ["seed()", "check(seed())", "ok(check(seed()))"]);
        let RunEnding::CompletedAt { ending, result } = ending else {
            panic!("{ending:?}")
        };
        assert_eq!(
            (ending.as_str(), result.render().as_ref()),
            ("fine", "ok(check(seed()))")
        );
        assert!(
            records
                .last()
                .expect("a record")
                .contains("ending = \"pass\""),
            "the output's ending recorded"
        );
        let (walked, ending, _) = reaching(workflow, &[("check", "fail")], &[]);
        assert_eq!(walked, ["seed()", "check(seed())"]);
        let RunEnding::CompletedAt { ending, result } = ending else {
            panic!("{ending:?}")
        };
        assert_eq!(
            (ending.as_str(), result.render().as_ref()),
            ("broken", "check(seed())")
        );
    }

    // Two endings of the workflow passing on each of `check`'s: the run ends at the one whose
    // ending `check` reached, whichever is named first.
    let mut both = workflow.clone();
    both.instances.truncate(2);
    both.endings[0].instance = "check".to_owned();
    both.endings[0].ending = Some("pass".to_owned());
    assert_eq!(validate_wiring(&both), Vec::new());
    for (reached, expected) in [("pass", "fine"), ("fail", "broken")] {
        let (_, ending, _) = reaching(&both, &[("check", reached)], &[]);
        assert!(
            matches!(&ending, RunEnding::CompletedAt { ending, .. } if ending == expected),
            "{ending:?}"
        );
    }
}

#[cfg(test)]
#[test]
fn an_ending_reported_unfit_is_refused() {
    // Reported without an ending, or with one its node type does not declare, an output of
    // `check` is refused and stays outstanding; an ending reported for `seed`, which declares
    // none, is refused too.
    let workflow = node_endings_shape();
    let mut source = IdSource::new();
    let mut run =
        Run::<Infallible>::start(&workflow, Arguments::new(), 10, &mut source).expect("sound");
    let note = |source: &mut IdSource, text: &str| {
        Context::text(source, context_type("note"), text).expect("issues")
    };
    let Step::Activate(_) = run.step() else {
        panic!("seed offered")
    };
    let refused = run
        .produced_ending(note(&mut source, "seed"), "pass")
        .expect_err("seed declares no ending");
    assert_eq!(
        refused.to_string(),
        "seed was reported ending at 'pass', and its node type declares no endings"
    );
    run.produced(note(&mut source, "seed")).expect("accepted");
    let Step::Activate(activation) = run.step() else {
        panic!("check offered")
    };
    assert_eq!(activation.instance(), "check");
    for (ending, said) in [
        (
            None,
            "check was reported ending at none of its endings, and its node type declares the endings 'pass', 'fail'",
        ),
        (
            Some("maybe"),
            "check was reported ending at 'maybe', and its node type declares the endings 'pass', 'fail'",
        ),
    ] {
        let made = note(&mut source, "check");
        let refused = match ending {
            Some(ending) => run.produced_ending(made, ending),
            None => run.produced(made),
        }
        .expect_err("refused");
        assert_eq!(refused.to_string(), said);
        let Step::Activate(again) = run.step() else {
            panic!("check offered again")
        };
        assert_eq!(again.instance(), "check");
    }
}

/// `list` makes a list `judge` takes part by part, each part ending at `fixed` or
/// `code_wrong`; `next` takes the parts gathered at `fixed`, `wrong` a part ending at
/// `code_wrong`, and each ends the workflow.
#[cfg(test)]
fn judged_shape() -> WorkflowDefinition {
    let types = vec![
        node_type("List", &[], "item"),
        node_type("Judge", &[("item", "item")], "note").ending_in(&["fixed", "code_wrong"]),
        node_type("Take", &[("input", "note")], "note"),
    ];
    let workflow = definition(
        types,
        vec![
            instance("list", "List", &[]),
            instance("judge", "Judge", &[("item", "list")]).each("item"),
            instance("next", "Take", &[]).at_ending("input", "judge", "fixed"),
            instance("wrong", "Take", &[]).at_ending("input", "judge", "code_wrong"),
        ],
        &[],
    );
    crate::workflow::ending_at(workflow, &[("done", "next"), ("wrong", "wrong")])
}

#[cfg(test)]
#[test]
fn a_part_ending_elsewhere_stops_its_list() {
    // Every part at `fixed`: gathered, and `next` given them all. `b` at `code_wrong`: `c` never
    // run, nothing gathered, and `wrong` given what `b` made.
    let workflow = judged_shape();
    assert_eq!(validate_wiring(&workflow), Vec::new());
    let fixed = [("a", "fixed"), ("b", "fixed"), ("c", "fixed")];
    let (walked, ending, _) = reaching(&workflow, &fixed, &["a", "b", "c"]);
    assert_eq!(
        walked,
        [
            "list()",
            "judge(a)",
            "judge(b)",
            "judge(c)",
            "gathered judge",
            "next(judge(a) judge(b) judge(c))"
        ]
    );
    assert!(
        matches!(ending, RunEnding::CompletedAt { ref ending, .. } if ending == "done"),
        "{ending:?}"
    );

    let stopped = [("a", "fixed"), ("b", "code_wrong"), ("c", "fixed")];
    let (walked, ending, records) = reaching(&workflow, &stopped, &["a", "b", "c"]);
    assert_eq!(
        walked,
        ["list()", "judge(a)", "judge(b)", "wrong(judge(b))"]
    );
    let RunEnding::CompletedAt { ending, result } = ending else {
        panic!("{ending:?}")
    };
    assert_eq!(
        (ending.as_str(), result.render().as_ref()),
        ("wrong", "wrong(judge(b))")
    );

    // Every record of the stopped run resumes to what it did next, the last to its ending.
    for (at, record) in records.iter().enumerate() {
        let (mut run, _) = Run::<Infallible>::resume(&workflow, record).expect("it resumes");
        match run.step() {
            Step::Activate(activation) => {
                assert!(walked[at].starts_with(activation.instance()), "record {at}");
            }
            Step::Ended(RunEnding::CompletedAt { ending, .. }) => {
                assert_eq!((at, ending.as_str()), (records.len() - 1, "wrong"));
            }
            other => panic!("record {at}: {other:?}"),
        }
    }
}

#[cfg(test)]
#[test]
fn a_loop_through_an_ending_goes_round() {
    // `judge` ends at `again`, which `work` takes and `judge` reads back, or at `done`, which
    // `out` takes: `work` runs on the passes `judge` ended at `again` alone, and `out` once.
    let types = vec![
        node_type("Judge", &[("input", "note")], "note").ending_in(&["again", "done"]),
        node_type("Work", &[("input", "note")], "note"),
    ];
    let workflow = definition(
        types,
        vec![
            instance("judge", "Judge", &[("input", "work")]).first("input", "start"),
            instance("work", "Work", &[]).at_ending("input", "judge", "again"),
            instance("out", "Work", &[]).at_ending("input", "judge", "done"),
        ],
        &["out"],
    );
    assert_eq!(validate_wiring(&workflow), Vec::new());
    let reach = [
        ("start", "again"),
        ("work(judge(start))", "again"),
        ("work(judge(work(judge(start))))", "done"),
    ];
    let (walked, ending, _) = reaching(&workflow, &reach, &[]);
    assert_eq!(
        walked,
        [
            "judge(start)",
            "work(judge(start))",
            "judge(work(judge(start)))",
            "work(judge(work(judge(start))))",
            "judge(work(judge(work(judge(start)))))",
            "out(judge(work(judge(work(judge(start))))))",
        ]
    );
    assert!(
        matches!(&ending, RunEnding::Completed(result)
            if result.render() == "out(judge(work(judge(work(judge(start))))))"),
        "{ending:?}"
    );
}

// --- global contexts ----------------------------------------------------------------

/// `workflow`, each of its node types also reading `issue`, which an instance written last
/// supplies, and `policy`, which no instance does.
#[cfg(test)]
fn reading_everywhere(mut workflow: WorkflowDefinition) -> WorkflowDefinition {
    for declared in &mut workflow.node_types {
        declared.globals = vec![context_type("issue"), context_type("policy")];
    }
    workflow.node_types.push(node_type("Read", &[], "issue"));
    workflow.instances.push(instance("read", "Read", &[]));
    supplying(workflow, &[("issue", "read")])
}

/// One activation as it was offered: the instance and its inputs by identifier.
#[cfg(test)]
type Offered = (String, Vec<(String, ContextId)>);

/// Drive `run` to its end, adding each activation to `seen` and each record, with how many
/// activations it holds, to `records`. The k-th activation of an instance `answers` names is
/// answered with its k-th text: the instance a router names, or a list's items.
#[cfg(test)]
fn driven(
    run: &mut Run<'_, Infallible>,
    source: &mut IdSource,
    seen: &mut Vec<Offered>,
    answers: &[(&str, &[&str])],
    records: &mut Vec<(String, usize)>,
) -> Option<ContextId> {
    loop {
        records.push((run.record(source), seen.len()));
        let activation = match run.step() {
            Step::Ended(RunEnding::Completed(result)) => return Some(result.id()),
            Step::Ended(_) => return None,
            Step::Gather(_) => {
                run.gather(source).expect("due");
                continue;
            }
            Step::Activate(activation) => activation,
        };
        records.push((run.record(source), seen.len()));
        let name = activation.instance().to_owned();
        let nth = seen.iter().filter(|(earlier, _)| *earlier == name).count();
        let inputs = activation.inputs().iter();
        let inputs = inputs.map(|(input, context)| (input.clone(), context.id()));
        seen.push((name.clone(), inputs.collect()));
        let answer = answers.iter().find(|(named, _)| *named == name);
        let answer = answer.map(|(_, texts)| texts[nth]);
        let Some(declared) = activation.output().cloned() else {
            run.routed(vec![answer.expect("a route").to_owned()])
                .expect("a declared branch");
            continue;
        };
        let made = match answer {
            Some(items) => {
                let items: Vec<Context> = items
                    .split_whitespace()
                    .map(|item| Context::text(source, declared.clone(), item).expect("issues"))
                    .collect();
                Context::compose(source, declared, &items, " ").expect("issues")
            }
            None => ctx(source, declared.as_str()),
        };
        run.produced(made).expect("of the declared type");
    }
}

#[cfg(test)]
#[test]
fn one_global_for_every_activation() {
    // A loop of three passes through a router, and a list taken part by part in rounds: every
    // activation of either reads a global an instance written last supplies and one given.
    let types = vec![
        node_type("Take", &[("seed", "note")], "note"),
        node_type("Route", &[("x", "note")], "note").routing(),
    ];
    let instances = vec![
        instance("out", "Take", &[]).taking("seed", "gate", "x"),
        instance("draft", "Take", &[])
            .taking("seed", "gate", "x")
            .first("seed", "start"),
        instance("gate", "Route", &[("x", "draft")])
            .branching(&[("again", &["draft"]), ("done", &["out"])]),
    ];
    let looped = definition(types, instances, &["out"]);
    let routes: &[(&str, &[&str])] = &[("gate", &["draft", "draft", "out"])];
    let lists: &[(&str, &[&str])] = &[("candidates", &["a b", "c", ""])];
    for (workflow, answers, activated) in [
        (looped, routes, vec![("draft", 3), ("gate", 3), ("out", 1)]),
        (
            rounds_shape(5, false),
            lists,
            vec![("seed", 1), ("candidates", 3), ("look", 3), ("decide", 1)],
        ),
    ] {
        let workflow = reading_everywhere(workflow);
        assert_eq!(validate_wiring(&workflow), Vec::new());
        let mut source = IdSource::new();
        let policy = ctx(&mut source, "policy");
        let arguments = Arguments::new().supply_global(policy.clone());
        let mut run =
            Run::<Infallible>::start(&workflow, arguments, 50, &mut source).expect("sound");
        let (mut seen, mut records) = (Vec::new(), Vec::new());
        let ended = driven(&mut run, &mut source, &mut seen, answers, &mut records);
        assert!(ended.is_some(), "{seen:?}");

        // The supplier runs once and first, and every other activation is given what it made
        // and the argument, after its parameters.
        assert_eq!(seen[0], ("read".to_owned(), Vec::new()));
        let issue = run.passes.latest("read").expect("made").id();
        let globals = [
            ("issue".to_owned(), issue),
            ("policy".to_owned(), policy.id()),
        ];
        for (instance, inputs) in &seen[1..] {
            assert!(inputs.ends_with(&globals), "{instance}: {inputs:?}");
        }
        for (instance, times) in activated {
            let activated = seen.iter().filter(|(name, _)| name == instance).count();
            assert_eq!(activated, times, "{instance}");
        }

        // Resumed from every record, the rest is offered the same and ends the same.
        for (record, done) in &records {
            let (mut run, mut source) = Run::<Infallible>::resume(&workflow, record)
                .unwrap_or_else(|refusal| panic!("{refusal}\n{record}"));
            let mut again = seen[..*done].to_vec();
            let end = driven(&mut run, &mut source, &mut again, answers, &mut Vec::new());
            assert_eq!((again, end), (seen.clone(), ended), "after {done}");
        }
    }
}

#[cfg(test)]
#[test]
fn called_type_given_its_globals() {
    let mut source = IdSource::new();
    let mut workflow = calling("asker");
    workflow.node_types[1] = workflow.node_types[1]
        .clone()
        .with_globals(&["policy", "issue"]);
    workflow.node_types.push(node_type("Read", &[], "issue"));
    workflow.instances.push(instance("read", "Read", &[]));
    let workflow = supplying(workflow, &[("issue", "read")]);
    let policy = ctx(&mut source, "policy");
    let arguments = Arguments::new().supply_global(policy.clone());
    let mut run = Run::<Infallible>::start(&workflow, arguments, 10, &mut source).expect("sound");

    // The asker, written first, waits for what the step it may call reads, and is given none.
    assert_eq!(offered(&mut run).instance(), "second");
    run.produced(ctx(&mut source, "note")).expect("declared");
    assert_eq!(offered(&mut run).instance(), "read");
    let issue = ctx(&mut source, "issue");
    run.produced(issue.clone()).expect("declared");
    let asking = offered(&mut run);
    assert_eq!((asking.instance(), asking.inputs().len()), ("asker", 0));

    // A call filling a global as if it were a parameter is refused naming it.
    let (call, ..) = lookup_call(&mut source, "call_1");
    let filled = call.input("issue", ctx(&mut source, "issue"));
    assert_eq!(
        run.call(filled),
        Err(CallRefusal::Unfilled {
            instance: "asker".to_owned(),
            node_type: "lookup".to_owned(),
            faults: vec![CallFault::UndeclaredParameter {
                parameter: "issue".to_owned()
            }],
        })
    );

    // Called as declared, it is given both after its parameters.
    let (call, query, scope) = lookup_call(&mut source, "call_2");
    run.call(call).expect("as declared");
    let called = offered(&mut run);
    let given: Vec<(&str, ContextId)> = called
        .inputs()
        .iter()
        .map(|(input, context)| (input.as_str(), context.id()))
        .collect();
    assert_eq!(
        given,
        [
            ("query", query.id()),
            ("scope", scope.id()),
            ("policy", policy.id()),
            ("issue", issue.id()),
        ]
    );
}

#[cfg(test)]
#[test]
fn gathering_waits_for_a_global() {
    // work, over an empty list, reads what read, written last, supplies: its gathering, which
    // would otherwise come before any activation, waits for read.
    let mut workflow = ordered_list(instance("seed", "Note", &[]), None);
    workflow.node_types[2] = workflow.node_types[2].clone().with_globals(&["issue"]);
    workflow.node_types.push(node_type("Read", &[], "issue"));
    workflow.instances.push(instance("read", "Read", &[]));
    let workflow = supplying(workflow, &[("issue", "read")]);
    assert_eq!(validate_wiring(&workflow), Vec::new());
    let mut source = IdSource::new();
    let made = list(&mut source, 0, " | ");
    assert_eq!(
        walked(&workflow, Some(("split", made)), &[], &mut source),
        ["seed|", "split|", "read|", "gathered work", "out|all"]
    );
}

#[cfg(test)]
#[test]
fn global_gathered_from_a_list() {
    // seed, written first, reads what work makes of a list of two part by part: it waits for the
    // gathering, not for the first part.
    let mut workflow = ordered_list(instance("seed", "Note", &[]), None);
    workflow.node_types[1] = workflow.node_types[1].clone().with_globals(&["done"]);
    let workflow = supplying(workflow, &[("done", "work")]);
    assert_eq!(validate_wiring(&workflow), Vec::new());
    let mut source = IdSource::new();
    let made = list(&mut source, 2, " | ");
    assert_eq!(
        walked(&workflow, Some(("split", made)), &[], &mut source),
        [
            "split|",
            "work|item",
            "work|item",
            "gathered work",
            "seed|done",
            "out|all"
        ]
    );
}

#[cfg(test)]
#[test]
fn globals_given_amiss_refused() {
    // `issue` is supplied by an instance; `policy` is read by six instances and through a call,
    // and by none supplied.
    let types = vec![
        node_type("Read", &[], "issue"),
        node_type("Ruled", &[], "note").with_globals(&["issue", "policy"]),
        node_type("ask", &[], "note"),
        node_type("Given", &[("seed", "note")], "note"),
    ];
    let mut instances = vec![instance("read", "Read", &[])];
    instances.push(instance("asker", "ask", &[]).with_calls(&["Ruled"]));
    for at in 1..=6 {
        instances.push(instance(&format!("r{at}"), "Ruled", &[]));
    }
    let mut workflow = supplying(definition(types, instances, &["r1"]), &[("issue", "read")]);
    assert_eq!(validate_wiring(&workflow), Vec::new());
    let mut source = IdSource::new();
    let mut said = |workflow: &WorkflowDefinition, given: &[&str]| -> Vec<String> {
        let mut arguments = Arguments::new();
        for global in given {
            arguments = arguments.supply_global(ctx(&mut source, global));
        }
        match Run::<Infallible>::start(workflow, arguments, 10, &mut source) {
            Ok(_) => Vec::new(),
            Err(refusal) => signature(refusal).iter().map(|f| f.to_string()).collect(),
        }
    };
    let unfilled = "the global policy, read by asker, r1, r2, r3, r4 and 2 more, is supplied by \
                    no instance and no argument gives it";
    let twice = "the global policy was given more than one argument";
    let unread =
        "the global secret was given as an argument, and nothing in this workflow reads it";
    let supplied = "the global issue was given as an argument, and read supplies it";

    // Each alone, once however often it is given, and the control given it exactly once.
    assert_eq!(said(&workflow, &["policy"]), Vec::<String>::new());
    assert_eq!(said(&workflow, &[]), [unfilled]);
    assert_eq!(said(&workflow, &["policy", "policy", "policy"]), [twice]);
    assert_eq!(said(&workflow, &["policy", "secret"]), [unread]);
    assert_eq!(said(&workflow, &["policy", "issue"]), [supplied]);

    // All at once, after the parameters nothing binds.
    workflow.instances.push(instance("e", "Given", &[]));
    let every = said(&workflow, &["secret", "issue", "secret"]);
    assert_eq!(
        every,
        [
            "e.seed is declared for note and no argument fills it",
            unfilled,
            unread,
            supplied,
            "the global secret was given more than one argument",
        ]
    );
}

#[cfg(test)]
#[test]
fn global_sharing_an_identifier_refused() {
    let types = vec![node_type("Given", &[("seed", "note")], "note").with_globals(&["policy"])];
    let workflow = definition(types, vec![instance("e", "Given", &[])], &["e"]);
    // Two sources, one identifier: the global's and the parameter's.
    let (mut one, mut two) = (IdSource::new(), IdSource::new());
    let (seed, policy) = (ctx(&mut one, "note"), ctx(&mut two, "policy"));
    assert_eq!(seed.id(), policy.id());
    let started = |seed: Context, policy: Context| {
        let arguments = Arguments::new()
            .supply("e", "seed", seed)
            .supply_global(policy);
        Run::<Infallible>::start(&workflow, arguments, 10, &mut IdSource::new()).map(|_| ())
    };
    assert_eq!(
        started(seed.clone(), policy.clone()),
        Err(StartRefusal::SharedIdentifiers(vec![seed.id()]))
    );
    // Under identifiers of their own, they start it.
    let later = ctx(&mut two, "note");
    assert_eq!(started(later, policy), Ok(()));
}

#[cfg(test)]
#[test]
fn a_list_is_asked_of_the_ending_its_reader_takes() {
    // `fix` takes part by part what `judge` makes at `found`: a text at `none` goes to `next`, and
    // one at `found` is refused as no list, the activation outstanding, until a list comes.
    let types = vec![
        node_type("Judge", &[], "note").ending_in(&["none", "found"]),
        node_type("Take", &[("input", "note")], "note"),
    ];
    let workflow = definition(
        types,
        vec![
            instance("judge", "Judge", &[]),
            instance("next", "Take", &[]).at_ending("input", "judge", "none"),
            instance("fix", "Take", &[])
                .at_ending("input", "judge", "found")
                .each("input"),
        ],
        &[],
    );
    let workflow = crate::workflow::ending_at(workflow, &[("next", "next"), ("fix", "fix")]);
    assert_eq!(validate_wiring(&workflow), Vec::new());
    let (walked, ending, _) = reaching(&workflow, &[("judge", "none")], &[]);
    assert_eq!(walked, ["judge()", "next(judge())"]);
    assert!(
        matches!(&ending, RunEnding::CompletedAt { ending, .. } if ending == "next"),
        "{ending:?}"
    );

    let mut source = IdSource::new();
    let mut run =
        Run::<Infallible>::start(&workflow, Arguments::new(), None, &mut source).expect("sound");
    assert_eq!(offered(&mut run).instance(), "judge");
    let note = |source: &mut IdSource, text: &str| {
        Context::text(source, context_type("note"), text).expect("issues")
    };
    let text = note(&mut source, "one");
    let refusal = run
        .produced_ending(text, "found")
        .expect_err("a text is no list");
    assert!(
        matches!(&refusal, OutputRefusal::NotAList { instance, reader, .. }
            if instance == "judge" && reader == "fix"),
        "{refusal:?}"
    );
    let parts = [note(&mut source, "one"), note(&mut source, "two")];
    let made = Context::compose(&mut source, context_type("note"), &parts, " ").expect("issues");
    assert_eq!(offered(&mut run).instance(), "judge");
    run.produced_ending(made, "found").expect("a list");
    assert_eq!(offered(&mut run).inputs()[0].1.render(), "one");

    // A part ending its list is handed on as it is: taken part by part, it is to be a list.
    let mut judged = judged_shape();
    judged.instances[3] = judged.instances[3].clone().each("input");
    assert_eq!(validate_wiring(&judged), Vec::new());
    let mut run =
        Run::<Infallible>::start(&judged, Arguments::new(), None, &mut source).expect("sound");
    assert_eq!(offered(&mut run).instance(), "list");
    let items: Vec<Context> = ["a", "b"]
        .iter()
        .map(|&item| Context::text(&mut source, context_type("item"), item).expect("issues"))
        .collect();
    let made = Context::compose(&mut source, context_type("item"), &items, " ").expect("issues");
    run.produced(made).expect("a list");
    assert_eq!(offered(&mut run).instance(), "judge");
    let text = note(&mut source, "wrong");
    let refusal = run
        .produced_ending(text, "code_wrong")
        .expect_err("the part that stops the list is no list");
    assert!(
        matches!(&refusal, OutputRefusal::NotAList { instance, reader, .. }
            if instance == "judge" && reader == "wrong"),
        "{refusal:?}"
    );
    let text = note(&mut source, "fixed");
    run.produced_ending(text, "fixed")
        .expect("a part of the gathering is no list");
}

// --- an order after an ending -------------------------------------------------------------

/// Every record of a run of `workflow` that `reaching` drove with `reach` and `list`, resumed and
/// driven on with the same answers, ends with the very record that run ended with.
#[cfg(test)]
fn resumed_alike(
    workflow: &WorkflowDefinition,
    reach: &[(&str, &str)],
    list: &[&str],
    records: &[String],
) {
    let last = records.last().expect("a run hands over a record");
    for (at, record) in records.iter().enumerate() {
        let (run, source) = Run::<Infallible>::resume(workflow, record)
            .unwrap_or_else(|refusal| panic!("record {at} does not resume: {refusal}\n{record}"));
        let (_, _, after) = reaching_from(run, source, reach, list);
        assert_eq!(after.last(), Some(last), "record {at} goes on otherwise");
    }
}

#[cfg(test)]
#[test]
fn ordered_after_an_ending() {
    // `next` comes after `judge` where it ended at `none`, `tidy` after it however it ended, and
    // `fix` takes `failed`. In the document's order and reversed, from every record.
    let shape = || {
        let types = vec![
            node_type("Judge", &[], "note").ending_in(&["none", "failed"]),
            node_type("Src", &[], "note"),
            node_type("Take", &[("input", "note")], "note"),
            node_type("Pair", &[("input", "note"), ("tidied", "note")], "note"),
        ];
        let workflow = definition(
            types,
            vec![
                instance("next", "Src", &[]).after_ending("judge", "none"),
                instance("tidy", "Src", &[]).coming_after(&["judge"]),
                instance("judge", "Judge", &[]),
                instance("fix", "Take", &[]).at_ending("input", "judge", "failed"),
                instance("went", "Pair", &[("input", "next"), ("tidied", "tidy")]),
                instance("fixed", "Pair", &[("input", "fix"), ("tidied", "tidy")]),
            ],
            &[],
        );
        crate::workflow::ending_at(workflow, &[("went", "went"), ("fixed", "fixed")])
    };
    let mut reversed = shape();
    reversed.instances.reverse();
    for workflow in [shape(), reversed] {
        assert_eq!(validate_wiring(&workflow), Vec::new());
        for (at, runs, never, ends) in [
            ("none", "next()", "fix(", "went"),
            ("failed", "fix(judge())", "next(", "fixed"),
        ] {
            let reach = [("judge", at)];
            let (walked, ending, records) = reaching(&workflow, &reach, &[]);
            assert_eq!(walked[0], "judge()", "{walked:?}");
            assert_eq!(walked.len(), 4, "{walked:?}");
            for ran in [runs, "tidy()"] {
                assert!(walked.iter().any(|walked| walked == ran), "{walked:?}");
            }
            assert!(
                !walked.iter().any(|walked| walked.starts_with(never)),
                "an order after an ending not reached is never kept: {walked:?}"
            );
            assert!(
                matches!(&ending, RunEnding::CompletedAt { ending, .. } if ending == ends),
                "{ending:?}"
            );
            resumed_alike(&workflow, &reach, &[], &records);
        }
    }
}

#[cfg(test)]
#[test]
fn ordered_after_an_ending_pass_by_pass() {
    // `judge` ends at `again` twice and then at `done`: `log`, written first and after `again`,
    // runs once after each of those passes and not after the last.
    let types = vec![
        node_type("Src", &[], "note"),
        node_type("Judge", &[("input", "note")], "note").ending_in(&["again", "done"]),
        node_type("Work", &[("input", "note")], "note"),
    ];
    let workflow = definition(
        types,
        vec![
            instance("log", "Src", &[]).after_ending("judge", "again"),
            instance("judge", "Judge", &[("input", "work")]).first("input", "s"),
            instance("work", "Work", &[]).at_ending("input", "judge", "again"),
            instance("out", "Work", &[]).at_ending("input", "judge", "done"),
        ],
        &["out"],
    );
    assert_eq!(validate_wiring(&workflow), Vec::new());
    let reach = [
        ("s", "again"),
        ("work(judge(s))", "again"),
        ("work(judge(work(judge(s))))", "done"),
    ];
    let (walked, _, records) = reaching(&workflow, &reach, &[]);
    let names: Vec<&str> = walked
        .iter()
        .filter_map(|walked| walked.split('(').next())
        .collect();
    assert_eq!(
        names,
        [
            "judge", "log", "work", "judge", "log", "work", "judge", "out"
        ]
    );
    resumed_alike(&workflow, &reach, &[], &records);

    // The way round led by an order alone: `work` reads nothing and comes after `again`.
    let mut ordered = workflow.clone();
    ordered.instances[2] = instance("work", "Src", &[]).after_ending("judge", "again");
    assert_eq!(validate_wiring(&ordered), Vec::new());
    let reach = [("s", "again"), ("work()", "done")];
    let (walked, _, records) = reaching(&ordered, &reach, &[]);
    assert_eq!(
        walked,
        [
            "judge(s)",
            "log()",
            "work()",
            "judge(work())",
            "out(judge(work()))"
        ]
    );
    resumed_alike(&ordered, &reach, &[], &records);
}

#[cfg(test)]
#[test]
fn ordered_after_an_ending_of_a_list() {
    // `next` comes after the list `judge` takes where its every part was fixed, once it is
    // gathered, and `wrong` where a part stopped it.
    let mut workflow = judged_shape();
    workflow.node_types.push(node_type("Src", &[], "note"));
    workflow.instances[2] = instance("next", "Src", &[]).after_ending("judge", "fixed");
    workflow.instances[3] = instance("wrong", "Src", &[]).after_ending("judge", "code_wrong");
    assert_eq!(validate_wiring(&workflow), Vec::new());
    let reach = [("a", "fixed"), ("b", "fixed"), ("c", "code_wrong")];
    let (walked, _, records) = reaching(&workflow, &reach, &["a", "b"]);
    assert_eq!(
        walked,
        ["list()", "judge(a)", "judge(b)", "gathered judge", "next()"]
    );
    resumed_alike(&workflow, &reach, &["a", "b"], &records);
    let (walked, _, records) = reaching(&workflow, &reach, &["a", "c", "b"]);
    assert_eq!(walked, ["list()", "judge(a)", "judge(c)", "wrong()"]);
    resumed_alike(&workflow, &reach, &["a", "c", "b"], &records);
}

// --- a workflow ending on a router's branch --------------------------------------------------

/// `seed` and `other` given to `ask`, which stops, skips or goes on to `go`; the workflow ends on
/// `stop` with what `other` made, and with what `go` makes.
#[cfg(test)]
pub(crate) fn asking_shape() -> WorkflowDefinition {
    let types = vec![
        node_type("Src", &[], "note"),
        node_type("Ask", &[("q", "note"), ("failed", "note")], "note").routing(),
        node_type("Take", &[("input", "note")], "note"),
    ];
    let workflow = definition(
        types,
        vec![
            instance("seed", "Src", &[]),
            instance("other", "Src", &[]),
            instance("ask", "Ask", &[("q", "seed"), ("failed", "other")]).branching(&[
                ("stop", &[]),
                ("skip", &[]),
                ("on", &["go"]),
            ]),
            instance("go", "Take", &[]).taking("input", "ask", "q"),
        ],
        &[],
    );
    let workflow = crate::workflow::ending_at(workflow, &[("went", "go")]);
    crate::workflow::ending_on(workflow, "stopped", "ask", "stop", "failed")
}

#[cfg(test)]
#[test]
fn a_run_ends_on_a_branch() {
    // On `stop` the run ends there with the very context `ask` was given for `failed`; on `on` it
    // goes on; on `skip`, which names nothing either, it goes nowhere. Each resumes alike.
    let workflow = asking_shape();
    assert_eq!(validate_wiring(&workflow), Vec::new());
    let asked = ["seed()", "other()", "ask(seed())"];

    let (walked, ending, records) = reaching(&workflow, &[("ask", "stop")], &[]);
    assert_eq!(walked, asked);
    let RunEnding::CompletedAt { ending, result } = ending else {
        panic!("{ending:?}")
    };
    assert_eq!(
        (ending.as_str(), result.render().as_ref(), result.id()),
        ("stopped", "other()", ContextId::resumed(1)),
    );
    let last = records.last().expect("a record");
    assert!(last.contains("ending = \"stopped\""), "{last}");
    resumed_alike(&workflow, &[("ask", "stop")], &[], &records);

    let (walked, ending, records) = reaching(&workflow, &[("ask", "on")], &[]);
    assert_eq!(walked[3..], ["go(seed())"]);
    assert!(
        matches!(&ending, RunEnding::CompletedAt { ending, .. } if ending == "went"),
        "{ending:?}"
    );
    resumed_alike(&workflow, &[("ask", "on")], &[], &records);

    let (walked, ending, records) = reaching(&workflow, &[("ask", "skip")], &[]);
    assert_eq!(walked, asked);
    assert!(
        matches!(&ending, RunEnding::Quiescent { waiting } if waiting == &["go"]),
        "{ending:?}"
    );
    resumed_alike(&workflow, &[("ask", "skip")], &[], &records);
}

#[cfg(test)]
#[test]
fn a_loop_ends_on_a_branch() {
    // `ask` sends `work` round twice and then stops: the run ends with what `ask` was given on the
    // pass it stopped on.
    let types = vec![
        node_type("Work", &[("input", "note")], "note"),
        node_type("Ask", &[("q", "note")], "note").routing(),
    ];
    let mut workflow = definition(
        types,
        vec![
            instance("work", "Work", &[])
                .taking("input", "ask", "q")
                .first("input", "s"),
            instance("ask", "Ask", &[("q", "work")])
                .branching(&[("again", &["work"]), ("stop", &[])]),
        ],
        &[],
    );
    workflow = crate::workflow::ending_on(workflow, "stopped", "ask", "stop", "q");
    assert_eq!(validate_wiring(&workflow), Vec::new());
    let reach = [
        ("work(s)", "again"),
        ("work(work(s))", "again"),
        ("work(work(work(s)))", "stop"),
    ];
    let (walked, ending, records) = reaching(&workflow, &reach, &[]);
    assert_eq!(walked.len(), 6, "{walked:?}");
    assert!(
        matches!(&ending, RunEnding::CompletedAt { ending, result }
            if ending == "stopped" && result.render() == "work(work(work(s)))"),
        "{ending:?}"
    );
    resumed_alike(&workflow, &reach, &[], &records);
}

#[cfg(test)]
#[test]
fn a_branch_is_taken_by_its_name() {
    // `asking_shape` stopped at `ask`: what it may be reported as, each refusal leaving it
    // outstanding, counted once.
    let workflow = asking_shape();
    let mut source = IdSource::new();
    let mut run =
        Run::<Infallible>::start(&workflow, Arguments::new(), 10, &mut source).expect("sound");
    let refusal = |refused: Result<(), OutputRefusal>| refused.expect_err("refused").to_string();
    assert_eq!(
        refusal(run.routed_to_branch("stop")),
        "no activation is outstanding"
    );
    assert_eq!(offered(&mut run).instance(), "seed");
    assert_eq!(
        refusal(run.routed_to_branch("stop")),
        "seed was reported naming instances to go on to, and its activation is not a router's own"
    );
    for _ in 0..2 {
        let declared = offered(&mut run).output().expect("declared").clone();
        run.produced(Context::text(&mut source, declared, "x").expect("issues"))
            .expect("accepted");
    }
    assert_eq!(offered(&mut run).instance(), "ask");
    let declared = "stop, naming no instance; skip, naming no instance; on = go";
    assert_eq!(
        refusal(run.routed_to_branch("halt")),
        format!("ask named the branch halt, which is not one of its branches: {declared}")
    );
    assert_eq!(
        refusal(run.routed(Vec::new())),
        format!(
            "ask named no instance, and more than one of its branches names none; name the branch it takes: {declared}"
        )
    );
    assert_eq!(offered(&mut run).number(), 3);

    // A branch naming instances taken by its name is the route of those instances.
    run.routed_to_branch("on").expect("a branch");
    let record = run.record(&source);
    assert!(record.contains("route = [\"go\"]"), "{record}");
    assert!(!record.contains("branch = "), "{record}");
    assert_eq!(offered(&mut run).instance(), "go");

    // Where one branch names none, naming nothing takes it.
    let mut one = asking_shape();
    one.instances[2].branches.remove(1);
    let (_, _, records) = reaching(&one, &[("ask", "stop")], &[]);
    let (mut run, source) = Run::<Infallible>::resume(&one, &records[2]).expect("it resumes");
    assert_eq!(offered(&mut run).instance(), "ask");
    run.routed(Vec::new()).expect("the one branch naming none");
    assert_eq!(&run.record(&source), records.last().expect("a record"));
}

#[cfg(test)]
#[test]
fn a_run_ends_once_its_rounds_have() {
    // `look`, taking its list in rounds, is the workflow's output, then its ending, and so is
    // `answer`, on the cycle after it: the run ends with every round's results, at the empty list
    // and at the cap, and every record of it resumes to the same end.
    let lists: &[&[&str]] = &[&["a", "b"], &["c"], &[]];
    for (cap, rounds, found) in [(5, 2, "look(a) look(b) look(c)"), (1, 1, "look(a) look(b)")] {
        for (answering, made_by) in [(false, "look"), (true, "look"), (true, "answer")] {
            let mut shape = rounds_shape(cap, answering);
            shape.instances.remove(0);
            let ending = crate::workflow::ending_at(shape.clone(), &[("found", made_by)]);
            shape.designated_outputs = vec![made_by.to_owned()];
            for workflow in [&shape, &ending] {
                assert_eq!(validate_wiring(workflow), Vec::new());
                let mut records = Vec::new();
                let (walked, _, ended) = rounds_recorded(workflow, lists, None, &mut records);
                let gathered = walked.iter().filter(|walked| *walked == "gathered look");
                assert_eq!(gathered.count(), rounds, "{walked:?}");
                let result = match &ended {
                    RunEnding::Completed(result) => result.render(),
                    RunEnding::CompletedAt { ending, result } if ending == "found" => {
                        result.render()
                    }
                    other => panic!("{other:?}"),
                };
                let expected = match made_by {
                    "look" => found.to_owned(),
                    _ => format!("answer({found})"),
                };
                assert_eq!(result, expected);
                for (at, record) in records.iter().enumerate() {
                    let (mut run, _) =
                        Run::<Infallible>::resume(workflow, record).expect("it resumes");
                    let done = matches!(
                        run.step(),
                        Step::Ended(RunEnding::Completed(_) | RunEnding::CompletedAt { .. })
                    );
                    assert_eq!(done, at == records.len() - 1, "record {at}");
                }
            }
        }
    }
}

// --- a list that goes on past an ending --------------------------------------------------------

/// `judge` takes `list` part by part, each ending at `none`, at `kept`, where the list goes on, or
/// at `halted`: `dropped` and `kept` read the first two, `pair` both, `again` the kept part by part
/// and `all` that, `halt` the third. The workflow ends with `last`, reading the rest, or `halt`.
#[cfg(test)]
fn sorted_shape() -> WorkflowDefinition {
    let types = vec![
        node_type("List", &[], "item"),
        node_type("Judge", &[("item", "item")], "note").ending_in(&["none", "kept", "halted"]),
        node_type("Take", &[("input", "note")], "note"),
        node_type("Pair", &[("input", "note"), ("also", "note")], "note"),
    ];
    let workflow = definition(
        types,
        vec![
            instance("list", "List", &[]),
            instance("judge", "Judge", &[("item", "list")]).going_on("item", &["kept"]),
            instance("dropped", "Take", &[]).at_ending("input", "judge", "none"),
            instance("kept", "Take", &[]).at_ending("input", "judge", "kept"),
            instance("pair", "Pair", &[])
                .at_ending("input", "judge", "kept")
                .at_ending("also", "judge", "none"),
            instance("again", "Take", &[])
                .at_ending("input", "judge", "kept")
                .each("input"),
            instance("all", "Pair", &[("input", "again"), ("also", "dropped")]),
            instance("last", "Pair", &[("input", "all"), ("also", "pair")]).coming_after(&["kept"]),
            instance("halt", "Take", &[]).at_ending("input", "judge", "halted"),
        ],
        &[],
    );
    crate::workflow::ending_at(workflow, &[("sorted", "last"), ("halted", "halt")])
}

#[cfg(test)]
#[test]
fn a_list_goes_on_at_an_ending_it_names() {
    let workflow = sorted_shape();
    assert_eq!(validate_wiring(&workflow), Vec::new());
    let mut reversed = workflow.clone();
    reversed.instances.reverse();
    let reach = [
        ("a", "none"),
        ("b", "kept"),
        ("c", "none"),
        ("d", "kept"),
        ("x", "halted"),
    ];
    let run = |workflow: &WorkflowDefinition, list: &[&str]| {
        let (mut walked, ending, records) = reaching(workflow, &reach, list);
        resumed_alike(workflow, &reach, list, &records);
        let RunEnding::CompletedAt { ending, result } = ending else {
            panic!("{ending:?}")
        };
        walked.sort();
        (walked, ending, result.render().into_owned())
    };
    let ran = |of: &[&str]| -> Vec<String> {
        let mut ran: Vec<String> = of.iter().map(|&walked| walked.to_owned()).collect();
        ran.sort();
        ran
    };
    for workflow in [&workflow, &reversed] {
        // The second and fourth end where the list goes on: every part judged, each reader given
        // the parts that ended at its ending, in the parts' order, a step reading both run once.
        let (walked, ending, _) = run(workflow, &["a", "b", "c", "d"]);
        assert_eq!(ending, "sorted");
        assert_eq!(
            walked,
            ran(&[
                "list()",
                "judge(a)",
                "judge(b)",
                "judge(c)",
                "judge(d)",
                "gathered judge",
                "dropped(judge(a) judge(c))",
                "kept(judge(b) judge(d))",
                "pair(judge(b) judge(d))",
                "again(judge(b))",
                "again(judge(d))",
                "gathered again",
                "all(again(judge(b)) again(judge(d)))",
                "last(all(again(judge(b)) again(judge(d))))",
            ])
        );

        // None ends there, or there is no part at all: its readers run all the same, given a list
        // of none, and what takes it part by part runs for none.
        for (list, dropped, judged) in [
            (
                &["a", "c"][..],
                "judge(a) judge(c)",
                &["judge(a)", "judge(c)"][..],
            ),
            (&[][..], "", &[][..]),
        ] {
            let (walked, ending, _) = run(workflow, list);
            assert_eq!(ending, "sorted");
            let dropped = format!("dropped({dropped})");
            let mut of = vec!["list()", "gathered judge", &dropped, "kept()", "pair()"];
            of.extend(["gathered again", "all()", "last(all())"]);
            of.extend(judged);
            assert_eq!(walked, ran(&of));
        }

        // One that stops the list, after one it went on past: nothing after it is judged, and
        // its reader alone runs.
        let (walked, ending, result) = run(workflow, &["a", "b", "x", "d"]);
        assert_eq!(
            walked,
            ran(&[
                "list()",
                "judge(a)",
                "judge(b)",
                "judge(x)",
                "halt(judge(x))"
            ])
        );
        assert_eq!(
            (ending.as_str(), result.as_str()),
            ("halted", "halt(judge(x))")
        );
    }
}

#[cfg(test)]
#[test]
fn an_ending_gone_on_at_is_passed_on() {
    // The workflow ends at `kept` once the list was gone through, with the parts that ended there,
    // none among them, and at `halted` where a part stopped it; a failed part, kept as its
    // result, stands among the first ending's.
    let types = vec![
        node_type("List", &[], "item"),
        node_type("Judge", &[("item", "item")], "note").ending_in(&["none", "kept", "halted"]),
    ];
    let judge = instance("judge", "Judge", &[("item", "list")])
        .going_on("item", &["kept"])
        .failing("item", "lost");
    let mut workflow = definition(types, vec![instance("list", "List", &[]), judge], &[]);
    workflow = crate::workflow::ending_at(workflow, &[("kept", "judge"), ("halted", "judge")]);
    for ending in &mut workflow.endings {
        ending.ending = Some(ending.name.clone());
    }
    assert_eq!(validate_wiring(&workflow), Vec::new());
    let reach = [("a", "none"), ("b", "kept"), ("x", "halted")];
    for (list, at, with) in [
        (&["a", "b"][..], "kept", "judge(b)"),
        (&["a"][..], "kept", ""),
        (&["b", "x", "b"][..], "halted", "judge(x)"),
    ] {
        let mut reversed = workflow.clone();
        reversed.endings.reverse();
        for workflow in [&workflow, &reversed] {
            let (_, ending, records) = reaching(workflow, &reach, list);
            assert!(
                matches!(&ending, RunEnding::CompletedAt { ending, result } if ending == at && result.render() == with),
                "{ending:?}"
            );
            resumed_alike(workflow, &reach, list, &records);
        }
    }

    let mut taken = workflow.clone();
    taken.endings[0].ending = Some("none".to_owned());
    let mut source = IdSource::new();
    let mut run =
        Run::<Infallible>::start(&taken, Arguments::new(), None, &mut source).expect("sound");
    assert_eq!(offered(&mut run).instance(), "list");
    let made = list(&mut source, 2, "/");
    run.produced(made).expect("a list");
    assert_eq!(offered(&mut run).instance(), "judge");
    run.fail_item("broke", &mut source)
        .expect("kept as its result");
    assert_eq!(offered(&mut run).instance(), "judge");
    let kept = Context::text(&mut source, context_type("note"), "fine").expect("issues");
    run.produced_ending(kept, "kept").expect("declared");

    // A source with one identifier left cannot issue both compositions: nothing is taken, and
    // the gathering stays due.
    assert!(matches!(run.step(), Step::Gather(_)));
    let mut last = IdSource::resumed_at(Some(u64::MAX));
    assert_eq!(run.gather(&mut last), Err(GatherRefusal::SourceExhausted));
    assert!(matches!(run.step(), Step::Gather(_)));
    run.gather(&mut source).expect("due");
    assert!(
        matches!(run.step(), Step::Ended(RunEnding::CompletedAt { result, .. }) if result.render() == "broke")
    );
}

#[cfg(test)]
proptest! {
    /// Round a loop of lists whose parts end anywhere, each reader is given on each pass what a
    /// plain sort of the parts taken gives its ending, until one stops a list or the passes are
    /// done; and a run cut at any record on the way goes on to the same last record.
    #[test]
    fn a_list_is_sorted_by_its_endings(
        passes in proptest::collection::vec(proptest::collection::vec(0..7usize, 0..5), 1..4),
        most in 1..6usize,
        cut in any::<proptest::sample::Index>(),
    ) {
        let types = vec![
            node_type("List", &[("back", "note")], "item"),
            node_type("Judge", &[("item", "item")], "note")
                .ending_in(&["none", "halted", "kept", "asked"]),
            node_type("Pair", &[("none", "note"), ("kept", "note"), ("asked", "note")], "note"),
            node_type("Take", &[("input", "note")], "note"),
            node_type("Route", &[("v", "note")], "note").routing(),
        ];
        let workflow = definition(
            types,
            vec![
                instance("list", "List", &[]).taking("back", "ask", "v").first("back", ""),
                instance("judge", "Judge", &[("item", "list")]).going_on("item", &["asked", "kept"]),
                instance("sorted", "Pair", &[])
                    .at_ending("none", "judge", "none")
                    .at_ending("kept", "judge", "kept")
                    .at_ending("asked", "judge", "asked"),
                instance("ask", "Route", &[("v", "sorted")])
                    .branching(&[("again", &["list"]), ("stop", &[])]),
                instance("halt", "Take", &[]).at_ending("input", "judge", "halted"),
            ],
            &[],
        );
        let workflow = crate::workflow::ending_at(workflow, &[("halted", "halt")]);
        let mut workflow = crate::workflow::ending_on(workflow, "done", "ask", "stop", "v");
        workflow.instances[1].bindings[0].most = Some(most as u64);
        prop_assert_eq!(validate_wiring(&workflow), Vec::new());

        // 0 halts, and the others are shared out among the three the list goes on at.
        let name = |part: usize| ["halted", "none", "kept", "asked"][if part == 0 { 0 } else { 1 + part % 3 }];
        let mut expected = Vec::new();
        for (pass, parts) in passes.iter().enumerate() {
            let parts = &parts[..parts.len().min(most)];
            let halts = parts.iter().position(|&part| part == 0);
            if let Some(at) = halts {
                expected.push(format!("halted: {pass}.{at}"));
                break;
            }
            let at = |ending: &str| -> String {
                let there = parts.iter().enumerate().filter(|(_, part)| name(**part) == ending);
                there.map(|(at, _)| format!("{pass}.{at}")).collect::<Vec<_>>().join(" ")
            };
            expected.push(format!("{}|{}|{}", at("none"), at("kept"), at("asked")));
        }

        // Each part's text says its pass and its place, so what a run is asked says how to answer.
        let drive = |mut run: Run<'_, Infallible>, mut source: IdSource| {
            let mut records = Vec::new();
            let mut listed = run.recorded().log.iter().filter(|event| {
                matches!(event, Event::Output { activation, .. } if activation.instance() == "list")
            }).count();
            loop {
                records.push(run.record(&source));
                let activation = match run.step() {
                    Step::Ended(ending) => return (ending, records),
                    Step::Gather(_) => {
                        run.gather(&mut source).expect("due");
                        continue;
                    }
                    Step::Activate(activation) => activation,
                };
                let given: Vec<String> = activation
                    .inputs()
                    .iter()
                    .map(|(_, context)| context.render().into_owned())
                    .collect();
                let mut text = |declared: &str, text: &str| {
                    Context::text(&mut source, context_type(declared), text).expect("issues")
                };
                match activation.instance() {
                    "list" => {
                        let items: Vec<Context> = (0..passes[listed].len())
                            .map(|at| text("item", &format!("{listed}.{at}")))
                            .collect();
                        listed += 1;
                        let made = Context::compose(&mut source, context_type("item"), &items, " ");
                        run.produced(made.expect("issues")).expect("a list");
                    }
                    "judge" => {
                        let (pass, at) = given[0].split_once('.').expect("a pass and a place");
                        let part = passes[pass.parse::<usize>().expect("a pass")]
                            [at.parse::<usize>().expect("a place")];
                        let made = text("note", &given[0]);
                        run.produced_ending(made, name(part)).expect("declared");
                    }
                    "sorted" => {
                        let made = text("note", &given.join("|"));
                        run.produced(made).expect("a note");
                    }
                    "ask" => {
                        let at = if listed < passes.len() { "again" } else { "stop" };
                        run.routed_to_branch(at).expect("a branch");
                    }
                    _ => {
                        let made = text("note", &format!("halted: {}", given[0]));
                        run.produced(made).expect("a note");
                    }
                }
            }
        };
        let mut source = IdSource::new();
        let run = Run::<Infallible>::start(&workflow, Arguments::new(), None, &mut source)
            .expect("sound");
        let (ending, records) = drive(run, source);
        let last = records.last().expect("a record").clone();
        let made: Vec<String> = {
            let (run, _) = Run::<Infallible>::resume(&workflow, &last).expect("it resumes");
            let log = run.recorded().log.to_vec();
            log.into_iter()
                .filter_map(|event| match event {
                    Event::Output { activation, output, .. }
                        if ["sorted", "halt"].contains(&activation.instance()) =>
                    {
                        Some(output.render().into_owned())
                    }
                    _ => None,
                })
                .collect()
        };
        prop_assert_eq!(&made, &expected);
        let halted = expected.last().is_some_and(|last| last.starts_with("halted"));
        let at = if halted { "halted" } else { "done" };
        prop_assert!(
            matches!(&ending, RunEnding::CompletedAt { ending, result }
                if ending == at && Some(&result.render().into_owned()) == expected.last()),
            "{:?}", ending
        );
        let record = &records[cut.index(records.len())];
        let (run, source) = Run::<Infallible>::resume(&workflow, record).expect("it resumes");
        let (_, after) = drive(run, source);
        prop_assert_eq!(after.last(), Some(&last));
    }
}

#[cfg(test)]
#[test]
fn rounds_of_a_list_that_never_stops() {
    // `look` ends at `missed` or `found`, going on at both; `candidates` reads back what was found,
    // `decide` reads it once the rounds have ended, and `rest` what was missed: each round gives
    // each ending every round's parts so far. An item with a dash is missed.
    let shape = |cap: u64| {
        let mut workflow = rounds_shape(cap, false);
        workflow.node_types[2] =
            node_type("Look", &[("item", "item")], "found").ending_in(&["missed", "found"]);
        let look = instance("look", "Look", &[("item", "candidates")]).going_on("item", &["found"]);
        workflow.instances[3] = look;
        workflow.instances[3].bindings[0].rounds = Some(cap);
        workflow.instances[0] =
            instance("decide", "Decide", &[]).at_ending("facts", "look", "found");
        workflow.instances[2] = instance("candidates", "Candidates", &[("brief", "seed")])
            .at_ending("more", "look", "found")
            .first("more", "");
        workflow.node_types.push(node_type(
            "Rest",
            &[("facts", "found"), ("decided", "note")],
            "note",
        ));
        workflow.instances.push(
            instance("rest", "Rest", &[("decided", "decide")]).at_ending("facts", "look", "missed"),
        );
        workflow.designated_outputs = vec!["rest".to_owned()];
        workflow
    };
    let lists: &[&[&str]] = &[&["a", "-b"], &["-c"], &["d"], &[]];
    for (cap, found, missed) in [
        (5, "look(a) look(d)", "look(-b) look(-c)"),
        (2, "look(a)", "look(-b) look(-c)"),
    ] {
        let workflow = shape(cap);
        assert_eq!(validate_wiring(&workflow), Vec::new());
        let mut records = Vec::new();
        let (walked, decided, ending) = rounds_recorded(&workflow, lists, None, &mut records);
        assert_eq!(decided.as_deref(), Some(found), "{walked:?}");
        let expected = format!("rest({missed})");
        assert!(
            matches!(&ending, RunEnding::Completed(result) if result.render() == expected),
            "{ending:?}"
        );
        for record in &records {
            Run::<Infallible>::resume(&workflow, record).expect("it resumes");
        }
        let last = records.last().expect("a record");
        let (run, _) = Run::<Infallible>::resume(&workflow, last).expect("it resumes");
        let log = run.recorded().log.iter();
        let read_back: Vec<String> = log
            .filter_map(|event| match event {
                Event::Output { activation, .. } if activation.instance() == "candidates" => {
                    Some(activation.inputs()[1].1.render().into_owned())
                }
                _ => None,
            })
            .collect();
        let each_round = ["", "look(a)", "look(a)", "look(a) look(d)"];
        assert_eq!(read_back, each_round[..read_back.len()]);
        assert_eq!(read_back.len(), if cap == 5 { 4 } else { 2 });

        // A workflow passing on what was found ends with it once the rounds have ended.
        let mut passing = workflow.clone();
        passing
            .instances
            .retain(|own| own.name != "decide" && own.name != "rest");
        passing = crate::workflow::ending_at(passing, &[("facts", "look")]);
        passing.endings[0].ending = Some("found".to_owned());
        assert_eq!(validate_wiring(&passing), Vec::new());
        let (_, _, ending) = rounds_recorded(&passing, lists, None, &mut Vec::new());
        assert!(
            matches!(&ending, RunEnding::CompletedAt { result, .. } if result.render() == found),
            "{ending:?}"
        );
    }
}

#[cfg(test)]
#[test]
fn a_list_that_never_stops_is_read_by_its_endings() {
    // `judge` ends at `none` or `kept` and goes on at both, so nothing it does is a branch: each
    // reader lies on the list's own pass and is given what ended at its ending, one coming after
    // an ending runs, and what is on no branch joins them.
    let types = vec![
        node_type("List", &[], "item"),
        node_type("Judge", &[("item", "item")], "note").ending_in(&["none", "kept"]),
        node_type("Take", &[("input", "note")], "note"),
        node_type("Pair", &[("input", "note"), ("also", "note")], "note"),
        node_type("Src", &[], "note"),
    ];
    let workflow = definition(
        types,
        vec![
            instance("list", "List", &[]),
            instance("judge", "Judge", &[("item", "list")]).going_on("item", &["kept"]),
            instance("dropped", "Take", &[]).at_ending("input", "judge", "none"),
            instance("kept", "Take", &[]).at_ending("input", "judge", "kept"),
            instance("after", "Src", &[]).after_ending("judge", "kept"),
            instance("aside", "Src", &[]),
            instance("pair", "Pair", &[("input", "dropped"), ("also", "kept")])
                .coming_after(&["after", "aside"]),
        ],
        &["pair"],
    );
    assert_eq!(validate_wiring(&workflow), Vec::new());
    let reach = [("a", "none"), ("b", "kept"), ("c", "kept")];
    for (list, dropped, kept) in [
        (&["b", "a", "c"][..], "judge(a)", "judge(b) judge(c)"),
        (&["a"][..], "judge(a)", ""),
        (&[][..], "", ""),
    ] {
        let (walked, ending, records) = reaching(&workflow, &reach, list);
        for ran in [
            format!("dropped({dropped})"),
            format!("kept({kept})"),
            "after()".to_owned(),
            format!("pair(dropped({dropped}))"),
        ] {
            assert!(walked.contains(&ran), "{ran} of {walked:?}");
        }
        assert!(matches!(ending, RunEnding::Completed(_)), "{ending:?}");
        resumed_alike(&workflow, &reach, list, &records);
    }
}

#[cfg(test)]
#[test]
fn a_list_is_taken_no_further_than_its_most() {
    // `judge` takes the first three parts of its list and leaves the rest, which its record says;
    // a list of three or fewer is taken whole, and one a part stops is left there, nothing said.
    let mut workflow = judged_shape();
    let judge = instance("judge", "Judge", &[("item", "list")]);
    workflow.instances[1] = judge.at_most("item", 3);
    assert_eq!(validate_wiring(&workflow), Vec::new());
    let reach = |name: &'static str| {
        let at = if name == "x" { "code_wrong" } else { "fixed" };
        (name, at)
    };
    let reach = ["a", "b", "c", "d", "e", "x"].map(reach);
    for (list, judged, next, short) in [
        (
            &["a", "b", "c", "d", "e"][..],
            3,
            "next(judge(a) judge(b) judge(c))",
            Some("short = { taken = \"3\", of = \"5\" }"),
        ),
        (
            &["a", "b", "c"][..],
            3,
            "next(judge(a) judge(b) judge(c))",
            None,
        ),
        (&["a"][..], 1, "next(judge(a))", None),
        (&[][..], 0, "next()", None),
        (&["a", "x", "c", "d", "e"][..], 2, "wrong(judge(x))", None),
        (
            &["a", "b", "c", "x"][..],
            3,
            "next(judge(a) judge(b) judge(c))",
            Some("short = { taken = \"3\", of = \"4\" }"),
        ),
    ] {
        let (walked, _, records) = reaching(&workflow, &reach, list);
        let items = walked.iter().filter(|walked| walked.starts_with("judge("));
        assert_eq!(items.count(), judged, "{walked:?}");
        assert_eq!(walked.last().map(String::as_str), Some(next));
        let last = records.last().expect("a record");
        match short {
            Some(short) => assert!(last.contains(short), "{last}"),
            None => assert!(!last.contains("short"), "{last}"),
        }
        resumed_alike(&workflow, &reach, list, &records);
    }
}

#[cfg(test)]
#[test]
fn endings_gone_on_at_meet_alternatives() {
    // `last` reads whichever was made: what `judge` kept where its list was gone through, or the
    // part that halted it; then, `judge` never halted and itself on a branch of `gate`, what it
    // kept or what `other` made on the branch beside it.
    let source = |instance: &str, ending: Option<&str>| crate::workflow::Source {
        instance: instance.to_owned(),
        input: None,
        failure: false,
        ending: ending.map(str::to_owned),
    };
    let types = |endings: &[&str]| {
        vec![
            node_type("Src", &[], "note"),
            node_type("List", &[], "item"),
            node_type("Judge", &[("item", "item")], "note").ending_in(endings),
            node_type("Take", &[("input", "note")], "note"),
            node_type("Route", &[("v", "note")], "note").routing(),
        ]
    };
    let judge = || instance("judge", "Judge", &[("item", "list")]).going_on("item", &["kept"]);
    let mut last = instance("last", "Take", &[]).at_ending("input", "judge", "kept");
    last.bindings[0].alternatives = vec![source("judge", Some("halted"))];
    let halting = definition(
        types(&["none", "kept", "halted"]),
        vec![instance("list", "List", &[]), judge(), last.clone()],
        &["last"],
    );
    last.bindings[0].alternatives = vec![source("other", None)];
    let on_a_branch = definition(
        types(&["none", "kept"]),
        vec![
            instance("seed", "Src", &[]),
            instance("gate", "Route", &[("v", "seed")])
                .branching(&[("sort", &["list"]), ("not", &["other"])]),
            instance("list", "List", &[]).coming_after(&["gate"]),
            judge(),
            instance("other", "Take", &[]).taking("input", "gate", "v"),
            last,
        ],
        &["last"],
    );
    let reach = |gate: &'static str| {
        let items = [("a", "none"), ("b", "kept"), ("x", "halted")];
        items
            .into_iter()
            .chain([("gate", gate)])
            .collect::<Vec<_>>()
    };
    for (workflow, gate, list, given) in [
        (&halting, "", &["b", "a", "b"][..], "judge(b) judge(b)"),
        (&halting, "", &["b", "x", "b"][..], "judge(x)"),
        (&on_a_branch, "sort", &["a", "b"][..], "judge(b)"),
        (&on_a_branch, "sort", &["a"][..], ""),
        (&on_a_branch, "not", &["a", "b"][..], "other(seed())"),
    ] {
        assert_eq!(validate_wiring(workflow), Vec::new());
        let (_, ending, records) = reaching(workflow, &reach(gate), list);
        let expected = format!("last({given})");
        assert!(
            matches!(&ending, RunEnding::Completed(result) if result.render() == expected),
            "{ending:?}"
        );
        resumed_alike(workflow, &reach(gate), list, &records);
    }
}

/// `asker`, whose script may call `lookup` and `gate`, which ends in two ways, and whose model may
/// call `lookup` and `other`; `after` reads the asker's output, which is the result.
#[cfg(test)]
pub(crate) fn using(failed: bool) -> WorkflowDefinition {
    let types = vec![
        node_type("ask", &[], "note"),
        node_type("lookup", &[("query", "note"), ("scope", "note")], "note"),
        node_type("gate", &[("query", "note")], "note").ending_in(&["passed", "failed"]),
        node_type("other", &[], "note"),
        node_type("pass", &[("input", "note")], "note"),
        node_type("mend", &[("input", "trouble")], "note"),
    ];
    let mut asker = instance("asker", "ask", &[])
        .with_uses(&["lookup", "gate"])
        .with_calls(&["lookup", "other"]);
    let mut instances = vec![instance("after", "pass", &[("input", "asker")])];
    if failed {
        asker = asker.failed_as("trouble");
        instances.push(instance("sorry", "mend", &[]).taking_failures("input", &[("asker", true)]));
    }
    instances.insert(0, asker);
    definition(types, instances, &["after"])
}

/// A script's call to `gate` with a query of its own, named `id`.
#[cfg(test)]
pub(crate) fn gate_call(source: &mut IdSource, id: &str) -> Call {
    Call::new(id, "gate")
        .input("query", ctx(source, "note"))
        .by_the_script()
}

/// An exchange of `run`'s activation in progress, calling `call` where one is given, and its answer.
#[cfg(test)]
fn exchanged(run: &mut Run<'_, Infallible>, source: &mut IdSource, call: Option<&Call>) -> Context {
    let answer = ctx(source, "note");
    let mut exchange = Exchange::new(ctx(source, "note"), answer.clone());
    if let Some(call) = call {
        exchange = exchange.calling(call.clone());
    }
    run.exchange(exchange).expect("an exchange held");
    answer
}

#[cfg(test)]
#[test]
fn let_go_offers_another_activation() {
    let workflow = chain(2);
    let mut source = IdSource::new();
    let mut run =
        Run::<Infallible>::start(&workflow, Arguments::new(), 3, &mut source).expect("sound");
    offered(&mut run);
    run.produced(ctx(&mut source, "note")).expect("n0's own");

    // Nothing is let go of a step that holds no answer and no call: it is offered as it was.
    assert!(!run.let_go(), "nothing is in progress");
    let first = offered(&mut run);
    assert!(!run.let_go(), "nothing was answered");
    let same = offered(&mut run);
    assert_eq!((same.instance(), same.number()), ("n1", 2));

    // Let go, its instance is offered another, given the same contexts and numbered and counted
    // as one more, which holds none of what the first was answered.
    let answer = exchanged(&mut run, &mut source, None);
    assert!(run.let_go());
    let second = offered(&mut run);
    let given = |activation: &Activation| -> Vec<(String, ContextId)> {
        let inputs = activation.inputs().iter();
        inputs
            .map(|(name, given)| (name.clone(), given.id()))
            .collect()
    };
    assert_eq!((second.instance(), second.number()), ("n1", 3));
    assert_eq!(given(&second), given(&first));
    assert!(run.exchanges().is_empty() && run.used().is_empty());

    // What the first was answered is still the run's: no output may take its identifier.
    assert!(matches!(
        run.produced(answer.clone()),
        Err(OutputRefusal::IdentifierHeld { id, .. }) if id == answer.id()
    ));

    // Its budget of three is spent: let go again, it is offered none.
    exchanged(&mut run, &mut source, None);
    assert!(run.let_go());
    assert!(matches!(
        run.step(),
        Step::Ended(RunEnding::BudgetExceeded { budget: 3 })
    ));
}

#[cfg(test)]
#[test]
fn let_go_beneath_a_call() {
    let mut source = IdSource::new();
    let workflow = calling("after");
    let mut run =
        Run::<Infallible>::start(&workflow, Arguments::new(), None, &mut source).expect("sound");

    // Let go while a call its model made is performed, the step goes whole, and what an earlier
    // call of the name gave is not the next activation's.
    let (kept, ..) = lookup_call(&mut source, "call_1");
    let (failing, ..) = lookup_call(&mut source, "call_2");
    offered(&mut run);
    exchanged(&mut run, &mut source, Some(&kept));
    run.call(kept).expect("declared");
    offered(&mut run);
    run.produced(ctx(&mut source, "note")).expect("performed");
    assert!(run.called("call_1").is_some());
    exchanged(&mut run, &mut source, Some(&failing));
    run.call(failing).expect("declared");
    assert_eq!(offered(&mut run).call(), Some("call_2"));
    assert!(run.let_go());

    let anew = offered(&mut run);
    assert_eq!((anew.instance(), anew.call()), ("asker", None));
    assert_eq!(anew.number(), 4, "three were spent");
    let (again, ..) = lookup_call(&mut source, "call_1");
    exchanged(&mut run, &mut source, Some(&again));
    assert!(
        run.called("call_1").is_none(),
        "asked for by the step let go"
    );
    run.call(again).expect("declared");
    offered(&mut run);
    let output = ctx(&mut source, "note");
    run.produced(output.clone()).expect("performed");
    assert_eq!(
        run.called("call_1").map(Context::id),
        Some(output.id()),
        "its own"
    );

    // A call its script made alone is enough to let go, and goes with it.
    let workflow = using(false);
    let mut run =
        Run::<Infallible>::start(&workflow, Arguments::new(), None, &mut source).expect("sound");
    offered(&mut run);
    run.call(gate_call(&mut source, "script-1")).expect("used");
    offered(&mut run);
    assert!(run.let_go());
    let anew = offered(&mut run);
    assert_eq!((anew.instance(), anew.number()), ("asker", 3));
    assert!(run.used().is_empty());
}

#[cfg(test)]
#[test]
fn scripts_call_offered_and_given_back() {
    let mut source = IdSource::new();
    let workflow = using(false);
    let mut run =
        Run::<Infallible>::start(&workflow, Arguments::new(), 10, &mut source).expect("sound");
    offered(&mut run);
    assert!(run.used().is_empty());

    // Offered next for the asker, as a model's is, and counted.
    let (call, query, scope) = lookup_call(&mut source, "script-1");
    run.call(call.by_the_script()).expect("named under uses");
    let called = offered(&mut run);
    assert_eq!(
        (called.instance(), called.node_type(), called.call()),
        ("asker", "lookup", Some("script-1"))
    );
    assert!(called.called_by_script());
    let inputs: Vec<ContextId> = called
        .inputs()
        .iter()
        .map(|(_, given)| given.id())
        .collect();
    assert_eq!(inputs, [query.id(), scope.id()], "in the order declared");
    assert_eq!(run.recorded().spent, 2);
    assert!(run.used().is_empty(), "the call's own activation made none");

    // An ending where its node type declares none, and none where it declares some, are refused.
    let found = ctx(&mut source, "note");
    assert!(matches!(
        run.produced_ending(found.clone(), "passed"),
        Err(OutputRefusal::EndingUnfit { .. })
    ));
    run.produced(found.clone()).expect("lookup's output");
    offered(&mut run);
    run.call(gate_call(&mut source, "script-2"))
        .expect("named under uses");
    offered(&mut run);
    let failed = ctx(&mut source, "note");
    match run.produced(failed.clone()) {
        Err(OutputRefusal::EndingUnfit {
            reported: None,
            declared,
            ..
        }) => assert_eq!(declared, ["passed", "failed"]),
        other => panic!("expected an ending asked for, got {other:?}"),
    }
    run.produced_ending(failed.clone(), "failed")
        .expect("one of its endings");

    // Given back in the order made, to the asker alone.
    let again = offered(&mut run);
    assert_eq!((again.instance(), again.call()), ("asker", None));
    let given: Vec<(&str, &str, ContextId, Option<&str>)> = run
        .used()
        .iter()
        .map(|used| {
            let (output, ending) = used.given_back().expect("performed");
            (
                used.call().id(),
                used.call().node_type(),
                output.id(),
                ending,
            )
        })
        .collect();
    assert_eq!(
        given,
        [
            ("script-1", "lookup", found.id(), None),
            ("script-2", "gate", failed.id(), Some("failed")),
        ]
    );

    // What a call gave may be the asker's own output, and no other activation's after it.
    run.produced(found.clone()).expect("the asker's own output");
    let after = offered(&mut run);
    assert_eq!(after.instance(), "after");
    assert!(after.inputs()[0].1.is(&found));
    assert!(run.used().is_empty());
    assert!(matches!(
        run.produced(failed),
        Err(OutputRefusal::IdentifierHeld { .. })
    ));
}

#[cfg(test)]
#[test]
fn call_not_used_is_refused() {
    let mut source = IdSource::new();
    let workflow = using(false);
    let mut run =
        Run::<Infallible>::start(&workflow, Arguments::new(), 10, &mut source).expect("sound");
    offered(&mut run);

    // What its model may call is not its script's to call, nor the other way round.
    let refused = run
        .call(Call::new("script-1", "other").by_the_script())
        .expect_err("named under calls alone");
    assert_eq!(
        refused.to_string(),
        "asker does not name other under uses, so its script may not call it"
    );
    let query = ctx(&mut source, "note");
    assert_eq!(
        run.call(Call::new("c1", "gate").input("query", query)),
        Err(CallRefusal::Undeclared {
            instance: "asker".to_owned(),
            node_type: "gate".to_owned(),
        })
    );
    assert!(matches!(
        run.call(Call::new("script-1", "gate").by_the_script()),
        Err(CallRefusal::Unfilled { .. })
    ));
    assert_eq!(run.recorded().spent, 1, "a refused call spends nothing");
    assert!(run.used().is_empty());

    // A called node type's script calls nothing in turn.
    run.call(gate_call(&mut source, "script-1")).expect("used");
    offered(&mut run);
    assert!(matches!(
        run.call(gate_call(&mut source, "script-1")),
        Err(CallRefusal::CalledFromACall { .. })
    ));

    // A model naming its call as the script's was is given its own back.
    run.produced_ending(ctx(&mut source, "note"), "passed")
        .expect("the gate's output");
    offered(&mut run);
    assert!(run.called("script-1").is_none(), "no model's call yet");
    let (call, _, _) = lookup_call(&mut source, "script-1");
    run.call(call).expect("a model's call");
    offered(&mut run);
    let found = ctx(&mut source, "note");
    run.produced(found.clone()).expect("lookup's output");
    assert!(
        run.called("script-1")
            .is_some_and(|output| output.is(&found))
    );
    assert_eq!(run.used().len(), 1);
}

#[cfg(test)]
#[test]
fn failed_scripts_call_fails_its_step() {
    let mut source = IdSource::new();
    let workflow = using(true);
    let mut run =
        Run::<Infallible>::start(&workflow, Arguments::new(), 10, &mut source).expect("sound");
    offered(&mut run);
    run.call(gate_call(&mut source, "script-1")).expect("used");
    offered(&mut run);
    run.produced_ending(ctx(&mut source, "note"), "passed")
        .expect("the first gate");
    offered(&mut run);
    run.call(gate_call(&mut source, "script-2")).expect("used");
    offered(&mut run);

    // The failure of the second call is the asker's pass's result, both calls held behind it.
    run.fail_item("no answer", &mut source).expect("kept");
    let sorry = offered(&mut run);
    assert_eq!(
        (sorry.instance(), sorry.inputs()[0].1.render().as_ref()),
        ("sorry", "no answer")
    );
    let record = run.record(&source);
    let (resumed, _) = Run::<Infallible>::resume(&workflow, &record).expect("it resumes");
    assert_eq!(resumed.record(&source), record);
}

#[cfg(test)]
#[test]
fn scripts_call_given_its_globals() {
    let mut source = IdSource::new();
    let mut workflow = using(false);
    let gate = workflow
        .node_types
        .iter()
        .position(|declared| declared.name == "gate")
        .expect("carried");
    workflow.node_types[gate] = workflow.node_types[gate]
        .clone()
        .with_globals(&["policy", "issue"]);
    workflow.node_types.push(node_type("Read", &[], "issue"));
    workflow.instances.push(instance("read", "Read", &[]));
    let workflow = supplying(workflow, &[("issue", "read")]);
    assert_eq!(
        validate_wiring(&workflow),
        Vec::new(),
        "each global is read"
    );

    // The step whose script may call the gate is told as reading what the run is not given.
    let refused = Run::<Infallible>::start(&workflow, Arguments::new(), 10, &mut source)
        .expect_err("no policy given");
    assert!(refused.to_string().contains("read by asker"), "{refused}");

    // It waits for what the gate reads, though written first, and is given none of it.
    let policy = ctx(&mut source, "policy");
    let arguments = Arguments::new().supply_global(policy.clone());
    let mut run = Run::<Infallible>::start(&workflow, arguments, 10, &mut source).expect("sound");
    assert_eq!(offered(&mut run).instance(), "read");
    let issue = ctx(&mut source, "issue");
    run.produced(issue.clone()).expect("declared");
    let asking = offered(&mut run);
    assert_eq!((asking.instance(), asking.inputs().len()), ("asker", 0));

    run.call(gate_call(&mut source, "script-1")).expect("used");
    let called = offered(&mut run);
    let given: Vec<&str> = called
        .inputs()
        .iter()
        .map(|(input, _)| input.as_str())
        .collect();
    assert_eq!(given, ["query", "policy", "issue"]);
    assert!(called.inputs()[1].1.is(&policy) && called.inputs()[2].1.is(&issue));
    run.produced_ending(ctx(&mut source, "note"), "passed")
        .expect("the gate's output");
    offered(&mut run);
    // What is held of the call is what the script gave, and the record resumes to the same.
    assert_eq!(run.used()[0].call().inputs().len(), 1);
    let record = run.record(&source);
    let (resumed, _) = Run::<Infallible>::resume(&workflow, &record).expect("it resumes");
    assert_eq!(resumed.record(&source), record);
}

// --- an input of any step ----------------------------------------------------------------------

/// `run` driven to its end from `source`: what each step was given, as `name(first; second)`, each
/// output its step's name and which it was, `list` making the lists of `lists` in turn, a fork at
/// what `reach` says of that output, its step or its first input; the ending and every record.
#[cfg(test)]
fn handed(
    mut run: Run<'_, Infallible>,
    mut source: IdSource,
    reach: &[(&str, &str)],
    lists: &[&[&str]],
) -> (Vec<String>, RunEnding<Infallible>, Vec<String>) {
    let (mut walked, mut records) = (Vec::new(), Vec::new());
    let mut made_by: HashMap<String, usize> = HashMap::new();
    for event in run.recorded().log {
        if let Event::Output { activation, .. }
        | Event::Routed { activation, .. }
        | Event::Failed { activation, .. } = event
        {
            *made_by.entry(activation.instance().to_owned()).or_default() += 1;
        }
    }
    loop {
        records.push(run.record(&source));
        let activation = match run.step() {
            Step::Ended(ending) => return (walked, ending, records),
            Step::Gather(_) => {
                run.gather(&mut source).expect("due");
                continue;
            }
            Step::Activate(activation) => activation,
        };
        let name = activation.instance().to_owned();
        let inputs = activation.inputs().iter();
        let given: Vec<String> = inputs.map(|(_, own)| own.render().into_owned()).collect();
        walked.push(format!("{name}({})", given.join("; ")));
        let count = made_by.entry(name.clone()).or_default();
        *count += 1;
        let made = format!("{name}{count}");
        let asked = [Some(&made), given.first(), Some(&name)];
        let at = asked.into_iter().flatten().find_map(|asked| {
            let mut said = reach.iter().filter(|(who, _)| who == asked);
            said.next().map(|(_, at)| *at)
        });
        if at == Some("lost") {
            match run.fail_item(&format!("{made} failed"), &mut source) {
                Ok(()) => continue,
                Err(refusal) => panic!("{refusal:?}"),
            }
        }
        let Some(declared) = activation.output().cloned() else {
            let branch = at.expect("a branch for the router");
            run.routed_to_branch(branch).expect("a branch of it");
            continue;
        };
        let output = if name == "list" {
            let texts = lists.get(*count - 1).copied().unwrap_or(&[]).iter();
            let parts: Vec<Context> = texts
                .map(|&part| Context::text(&mut source, declared.clone(), part).expect("issues"))
                .collect();
            Context::compose(&mut source, declared, &parts, " ").expect("issues")
        } else {
            Context::text(&mut source, declared, made).expect("issues")
        };
        let endings = run.endings_of(activation.node_type());
        match at.or(endings.first().map(String::as_str)) {
            Some(ending) if !endings.is_empty() => run.produced_ending(output, ending),
            _ => run.produced(output),
        }
        .expect("accepted");
    }
}

/// `workflow` checked, run as [`handed`] says, and resumed from every record handed over: the steps
/// left are given the same and it ends with the same record. What was given and the ending.
#[cfg(test)]
fn handed_and_resumed(
    workflow: &WorkflowDefinition,
    arguments: &[(&str, &str, &str)],
    reach: &[(&str, &str)],
    lists: &[&[&str]],
) -> (Vec<String>, String) {
    assert_eq!(validate_wiring(workflow), Vec::new());
    let mut source = IdSource::new();
    let given = arguments
        .iter()
        .fold(Arguments::new(), |given, (instance, parameter, text)| {
            let text = Context::text(&mut source, context_type("note"), *text).expect("issues");
            given.supply(instance, parameter, text)
        });
    let run = Run::<Infallible>::start(workflow, given, 60, &mut source).expect("it starts");
    let (walked, ending, records) = handed(run, source, reach, lists);
    let said = |ending: &RunEnding<Infallible>| match ending {
        RunEnding::Completed(result) => result.render().into_owned(),
        RunEnding::CompletedAt { ending, result } => format!("{ending}: {}", result.render()),
        other => format!("{other:?}"),
    };
    let last = records.last().expect("a record");
    for (at, record) in records.iter().enumerate() {
        let (run, source) = Run::<Infallible>::resume(workflow, record)
            .unwrap_or_else(|refusal| panic!("record {at} does not resume: {refusal}\n{record}"));
        let (after, _, on) = handed(run, source, reach, lists);
        assert!(
            walked.ends_with(&after),
            "record {at}: {after:?} of {walked:?}"
        );
        assert_eq!(on.last(), Some(last), "record {at} goes on otherwise");
    }
    (walked, said(&ending))
}

/// Node types for steps handing inputs on: `Two` takes `x` and `y`, `Three` also `z`.
#[cfg(test)]
fn handing_types() -> Vec<crate::NodeType> {
    let note = |names: &[&'static str]| -> Vec<(&'static str, &'static str)> {
        names.iter().map(|&name| (name, "note")).collect()
    };
    vec![
        node_type("Src", &[], "note"),
        node_type("One", &note(&["x"]), "note"),
        node_type("Two", &note(&["x", "y"]), "note"),
        node_type("Three", &note(&["x", "y", "z"]), "note"),
        node_type("Fork", &note(&["x", "y"]), "note").ending_in(&["yes", "no"]),
        node_type("Route", &note(&["x"]), "note").routing(),
    ]
}

#[cfg(test)]
#[test]
fn an_input_is_read_once_its_step_has_run() {
    // Written last first: `review` reads `check` and what it was given, which `check` read of what
    // `edit` was given: the item `seed` made and the hint, an argument of the run.
    let workflow = definition(
        handing_types(),
        vec![
            instance("review", "Three", &[("y", "check")])
                .taking("x", "check", "x")
                .taking("z", "check", "y"),
            instance("check", "Two", &[])
                .taking("x", "edit", "x")
                .taking("y", "edit", "y"),
            instance("edit", "Two", &[("x", "seed")]),
            instance("seed", "Src", &[]),
        ],
        &["review"],
    );
    let (walked, ended) = handed_and_resumed(&workflow, &[("edit", "y", "hint")], &[], &[]);
    assert_eq!(
        walked,
        [
            "seed()",
            "edit(seed1; hint)",
            "check(seed1; hint)",
            "review(seed1; check1; hint)"
        ]
    );
    assert_eq!(ended, "review1");
}

#[cfg(test)]
#[test]
fn an_input_is_read_of_its_pass_round_a_loop() {
    // `edit` is tried again until `gate` goes on; `judge` reads the item and the history `edit` was
    // given on the pass that passed, and `edit` its history back from what `gate` was given.
    let workflow = definition(
        handing_types(),
        vec![
            instance("seed", "Src", &[]),
            instance("edit", "Two", &[("x", "seed")])
                .taking("y", "gate", "x")
                .first("y", "none"),
            instance("gate", "Route", &[("x", "edit")])
                .branching(&[("again", &["edit"]), ("on", &["judge"])]),
            instance("judge", "Three", &[])
                .taking("x", "gate", "x")
                .taking("y", "edit", "x")
                .taking("z", "edit", "y"),
        ],
        &["judge"],
    );
    for (tries, given) in [
        (1, "judge(edit1; seed1; none)"),
        (3, "judge(edit3; seed1; edit2)"),
    ] {
        let passed = format!("edit{tries}");
        let reach = [(passed.as_str(), "on"), ("gate", "again")];
        let (walked, ended) = handed_and_resumed(&workflow, &[], &reach, &[]);
        assert_eq!(walked.last().map(String::as_str), Some(given), "{walked:?}");
        assert_eq!(ended, "judge1");
    }
}

#[cfg(test)]
#[test]
fn an_input_is_read_where_its_step_ended() {
    // `run` ends at `yes` or `no`: `seen` reads what it was given where it ended at `yes`, `why`
    // where at `no`, and `both` whichever it was, each beside what was made there.
    let workflow = definition(
        handing_types(),
        vec![
            instance("seed", "Src", &[]),
            instance("what", "One", &[("x", "seed")]),
            instance("run", "Fork", &[("x", "seed"), ("y", "what")]),
            instance("seen", "Two", &[])
                .at_ending("x", "run", "yes")
                .taking("y", "run", "y")
                .input_ending("y", "yes"),
            instance("why", "One", &[])
                .taking("x", "run", "x")
                .input_ending("x", "no"),
            instance("both", "Two", &[])
                .taking("x", "run", "y")
                .taking("y", "run", "x"),
        ],
        &[],
    );
    let workflow = crate::workflow::ending_at(
        workflow,
        &[("seen", "seen"), ("why", "why"), ("both", "both")],
    );
    for (ending, given, not) in [
        ("yes", "seen(run1; what1)", "why("),
        ("no", "why(seed1)", "seen("),
    ] {
        let (walked, ended) = handed_and_resumed(&workflow, &[], &[("run", ending)], &[]);
        assert!(walked.iter().any(|step| step == given), "{walked:?}");
        assert!(
            !walked.iter().any(|step| step.starts_with(not)),
            "{walked:?}"
        );
        assert!(
            ended.starts_with(given.split('(').next().expect("a name")),
            "{ended}"
        );
        // `both` runs whichever was reached: the workflow ending with it alone.
        let mut alone = workflow.clone();
        alone.endings.remove(2);
        alone.instances.truncate(5);
        let taking = instance("both", "Two", &[])
            .taking("x", "run", "y")
            .taking("y", "run", "x");
        alone.instances.insert(0, taking);
        let (walked, _) = handed_and_resumed(&alone, &[], &[("run", ending)], &[]);
        assert!(
            walked.contains(&"both(what1; seed1)".to_owned()),
            "{walked:?}"
        );
    }
}

#[cfg(test)]
#[test]
fn a_list_taken_part_by_part_is_read_whole() {
    // `judge` takes a list part by part, going on at `kept` and stopped at `halted`: whatever reads
    // the list of it is given all of it, on the pass it came to, beside the other input.
    let types = |endings: &[&str]| {
        let mut types = handing_types();
        types.push(node_type("List", &[], "note"));
        types.push(
            node_type("Judge", &[("item", "note"), ("about", "note")], "note").ending_in(endings),
        );
        types
    };
    let judge = |goes_on: &[&str]| {
        let mut own = instance("judge", "Judge", &[("item", "list"), ("about", "seed")]);
        own = own.each("item");
        own.bindings[0].goes_on = goes_on.iter().map(|&ending| ending.to_owned()).collect();
        own
    };
    let first = |own: crate::NodeInstance| {
        vec![
            instance("seed", "Src", &[]),
            instance("list", "List", &[]),
            own,
        ]
    };
    let reading = |ending: Option<&str>| {
        let mut own = instance("pair", "Three", &[])
            .taking("x", "judge", "item")
            .taking("y", "judge", "about");
        own = match ending {
            None => own.bound("z", "judge"),
            Some(at) => own
                .input_ending("x", at)
                .input_ending("y", at)
                .at_ending("z", "judge", at),
        };
        own
    };

    // With no endings, of a list with parts, one taken short, and an empty one no part of which ran.
    let mut plain = first(judge(&[]));
    plain.push(reading(None));
    let plain = definition(types(&[]), plain, &["pair"]);
    for (list, most, given) in [
        (&["a", "b"][..], None, "pair(a b; seed1; judge1 judge2)"),
        (&["a", "b", "c"][..], Some(1), "pair(a b c; seed1; judge1)"),
        (&[][..], None, "pair(; seed1; )"),
    ] {
        let mut workflow = plain.clone();
        workflow.instances[2].bindings[0].most = most;
        let (walked, _) = handed_and_resumed(&workflow, &[], &[], &[list]);
        assert_eq!(walked.last().map(String::as_str), Some(given));
    }

    // At an ending the list goes on at, at the first, and at the one stopping it.
    let sorted = |at: &str| {
        let mut own = first(judge(&["kept"]));
        own.push(reading(Some(at)));
        let other = if at == "halted" { "kept" } else { "halted" };
        own.push(instance("other", "One", &[]).at_ending("x", "judge", other));
        let workflow = definition(types(&["none", "kept", "halted"]), own, &[]);
        crate::workflow::ending_at(workflow, &[("pair", "pair"), ("other", "other")])
    };
    let reach = [("a", "none"), ("k", "kept"), ("h", "halted")];
    for (at, list, given) in [
        (
            "kept",
            &["a", "k", "k"][..],
            "pair(a k k; seed1; judge2 judge3)",
        ),
        ("kept", &["a"][..], "pair(a; seed1; )"),
        ("halted", &["a", "h", "k"][..], "pair(a h k; seed1; judge2)"),
    ] {
        let (walked, ended) = handed_and_resumed(&sorted(at), &[], &reach, &[list]);
        assert_eq!(walked.last().map(String::as_str), Some(given));
        assert_eq!(ended, "pair: pair1");
    }

    // An item failing is a part of what came back, and the list read is the list.
    let mut workflow = plain;
    workflow.instances[2] = workflow.instances[2].clone().failing("item", "lost");
    let (walked, _) = handed_and_resumed(&workflow, &[], &[("b", "lost")], &[&["a", "b"]]);
    assert!(
        walked
            .last()
            .is_some_and(|step| step.starts_with("pair(a b; seed1; judge1 ")),
        "{walked:?}"
    );
}

#[cfg(test)]
#[test]
fn an_input_of_a_step_on_rounds_is_read_once_they_ended() {
    // `list` asks again until it finds nothing, `seen` read back; `answer`, off the loop, reads the
    // question `list` was given and what it read back last, beside what `look` found in all rounds.
    let mut types = handing_types();
    types.push(node_type(
        "Ask",
        &[("find", "note"), ("seen", "note")],
        "note",
    ));
    let mut look = instance("look", "One", &[("x", "list")]).each("x");
    look.bindings[0].rounds = Some(4);
    let mut workflow = definition(
        types,
        vec![
            instance("answer", "Three", &[("z", "look")])
                .taking("x", "list", "find")
                .taking("y", "list", "seen"),
            instance("seed", "Src", &[]),
            instance("list", "Ask", &[("find", "seed"), ("seen", "look")]).first("seen", "none"),
            look,
        ],
        &["answer"],
    );
    let (walked, _) = handed_and_resumed(&workflow, &[], &[], &[&["a", "b"], &["c"]]);
    assert_eq!(
        walked,
        [
            "seed()",
            "list(seed1; none)",
            "look(a)",
            "look(b)",
            "list(seed1; look1 look2)",
            "look(c)",
            "list(seed1; look1 look2 look3)",
            "answer(seed1; look1 look2 look3; look1 look2 look3)"
        ]
    );

    // The loop closed through an input alone: `list` reads back what `look` was given for `about`,
    // which `mid` made of the round's list.
    workflow.node_types.push(node_type(
        "Look",
        &[("x", "note"), ("about", "note")],
        "note",
    ));
    workflow.instances[3].node_type = "Look".to_owned();
    workflow.instances[3] = workflow.instances[3].clone().bound("about", "mid");
    workflow
        .instances
        .push(instance("mid", "One", &[("x", "list")]));
    workflow.instances[2] = instance("list", "Ask", &[("find", "seed")])
        .taking("seen", "look", "about")
        .first("seen", "none");
    let (walked, _) = handed_and_resumed(&workflow, &[], &[], &[&["a"], &["b"]]);
    let listed: Vec<&String> = walked
        .iter()
        .filter(|step| step.starts_with("list"))
        .collect();
    assert_eq!(
        listed,
        [
            "list(seed1; none)",
            "list(seed1; mid1)",
            "list(seed1; mid2)"
        ]
    );
    assert_eq!(
        walked.last().map(String::as_str),
        Some("answer(seed1; mid2; look1 look2)")
    );
}

#[cfg(test)]
#[test]
fn a_loop_goes_back_on_an_input_at_an_ending() {
    // `judge` goes through the items beside the plan; one ending at `again` leads back to `plan`,
    // which reads the plan `judge` was given there, and the last round's plan is the result.
    let mut types = handing_types();
    types.push(node_type("List", &[("plan", "note")], "note"));
    types.push(
        node_type("Judge", &[("item", "note"), ("plan", "note")], "note")
            .ending_in(&["fine", "again"]),
    );
    let mut workflow = definition(
        types,
        vec![
            instance("plan", "One", &[])
                .taking("x", "judge", "plan")
                .input_ending("x", "again")
                .first("x", "none"),
            instance("list", "List", &[("plan", "plan")]),
            instance("judge", "Judge", &[("item", "list"), ("plan", "plan")]).each("item"),
        ],
        &[],
    );
    workflow = crate::workflow::ending_at(workflow, &[("settled", "judge")]);
    workflow.endings[0].ending = Some("fine".to_owned());
    workflow.endings[0].input = Some("plan".to_owned());
    let reach = [("w", "again")];
    let lists: &[&[&str]] = &[&["a", "w", "b"], &["w"], &["a", "b"]];
    let (walked, ended) = handed_and_resumed(&workflow, &[], &reach, lists);
    let planned: Vec<&String> = walked
        .iter()
        .filter(|step| step.starts_with("plan"))
        .collect();
    assert_eq!(planned, ["plan(none)", "plan(plan1)", "plan(plan2)"]);
    assert_eq!(ended, "settled: plan3");
}

#[cfg(test)]
#[test]
fn an_input_is_one_of_several_sources() {
    // `last` reads whichever was made: the item `edit` was given on one branch of `gate`; on the
    // other what `run` was given where it ended at `yes`, and what it made where at `no`.
    let source =
        |instance: &str, input: Option<&str>, ending: Option<&str>| crate::workflow::Source {
            instance: instance.to_owned(),
            input: input.map(str::to_owned),
            failure: false,
            ending: ending.map(str::to_owned),
        };
    let mut last = instance("last", "One", &[]).taking("x", "edit", "y");
    last.bindings[0].alternatives = vec![
        source("run", Some("y"), Some("yes")),
        source("run", None, Some("no")),
    ];
    let workflow = definition(
        handing_types(),
        vec![
            instance("seed", "Src", &[]),
            instance("gate", "Route", &[("x", "seed")])
                .branching(&[("edit", &["edit"]), ("run", &["run"])]),
            instance("edit", "Two", &[("y", "seed")]).taking("x", "gate", "x"),
            instance("run", "Fork", &[])
                .taking("x", "gate", "x")
                .taking("y", "gate", "x"),
            last.clone(),
        ],
        &["last"],
    );
    for (reach, given) in [
        (&[("gate", "edit")][..], "last(seed1)"),
        (&[("gate", "run"), ("run", "yes")][..], "last(seed1)"),
        (&[("gate", "run"), ("run", "no")][..], "last(run1)"),
    ] {
        let reach: Vec<_> = [("seed1", reach[0].1)]
            .into_iter()
            .chain(reach.iter().copied())
            .collect();
        let reach: Vec<_> = reach
            .into_iter()
            .filter(|(who, _)| *who != "seed1")
            .collect();
        let (walked, _) = handed_and_resumed(&workflow, &[], &reach, &[]);
        assert_eq!(walked.last().map(String::as_str), Some(given), "{walked:?}");
    }

    // A step keeping its failure: what it was given where it made its output, its failure where not.
    let mut types = handing_types();
    types.push(node_type("Told", &[("x", "note")], "note"));
    let mut told = instance("told", "Told", &[]).taking("x", "work", "x");
    told.bindings[0].alternatives = vec![crate::workflow::Source {
        failure: true,
        ..source("work", None, None)
    }];
    let workflow = definition(
        types,
        vec![
            instance("seed", "Src", &[]),
            instance("work", "One", &[("x", "seed")]).failed_as("lost"),
            told,
        ],
        &["told"],
    );
    let (walked, _) = handed_and_resumed(&workflow, &[], &[], &[]);
    assert_eq!(walked.last().map(String::as_str), Some("told(seed1)"));
    let (walked, _) = handed_and_resumed(&workflow, &[], &[("work", "lost")], &[]);
    assert_ne!(
        walked.last().map(String::as_str),
        Some("told(seed1)"),
        "{walked:?}"
    );
}

#[cfg(test)]
#[test]
fn a_run_ends_with_an_input() {
    // `proves` says yes or no of a case: the workflow gives back the case proven, or what `proves`
    // said against it. `gate`, a step with no endings, gives back what it was given.
    let mut workflow = definition(
        handing_types(),
        vec![
            instance("seed", "Src", &[]),
            instance("case", "One", &[("x", "seed")]),
            instance("proves", "Fork", &[("x", "case"), ("y", "seed")]),
        ],
        &[],
    );
    workflow = crate::workflow::ending_at(workflow, &[("proven", "proves"), ("not", "proves")]);
    for (at, ending, input) in [(0, "yes", Some("x")), (1, "no", None)] {
        workflow.endings[at].ending = Some(ending.to_owned());
        workflow.endings[at].input = input.map(str::to_owned);
    }
    let (_, ended) = handed_and_resumed(&workflow, &[], &[("proves", "yes")], &[]);
    assert_eq!(ended, "proven: case1");
    let (_, ended) = handed_and_resumed(&workflow, &[], &[("proves", "no")], &[]);
    assert_eq!(ended, "not: proves1");

    let mut workflow = definition(
        handing_types(),
        vec![
            instance("seed", "Src", &[]),
            instance("gate", "One", &[("x", "seed")]),
        ],
        &[],
    );
    workflow = crate::workflow::ending_at(workflow, &[("given", "gate")]);
    workflow.endings[0].input = Some("x".to_owned());
    let (walked, ended) = handed_and_resumed(&workflow, &[], &[], &[]);
    assert_eq!((walked.len(), ended.as_str()), (2, "given: seed1"));
}

#[cfg(test)]
proptest! {
    /// Of any steps reading what earlier ones made or were given, or taking an argument, each is
    /// given the very text found by following its bindings back.
    #[test]
    fn inputs_followed_back_give_what_was_made(
        drawn in proptest::collection::vec(proptest::collection::vec((any::<bool>(), any::<proptest::sample::Index>(), 0..2usize), 2), 1..9),
        reversed in any::<bool>(),
    ) {
        let name = |at: usize| format!("s{at}");
        let parameter = |at: usize| ["x", "y"][at];
        let (mut instances, mut arguments): (Vec<crate::NodeInstance>, Vec<(String, usize)>) = Default::default();
        // What each step is given for each parameter, by following the draw back.
        let mut expected: Vec<Vec<String>> = Vec::new();
        for (at, drawn) in drawn.iter().enumerate() {
            let mut own = instance(&name(at), "Two", &[]);
            let mut given = Vec::new();
            for (which, (input, source, of)) in drawn.iter().enumerate() {
                if at == 0 {
                    arguments.push((name(at), which));
                    given.push(format!("argument{which}"));
                    continue;
                }
                let source = source.index(at);
                if *input {
                    own = own.taking(parameter(which), &name(source), parameter(*of));
                    given.push(expected[source][*of].clone());
                } else {
                    own = own.bound(parameter(which), &name(source));
                    given.push(format!("{}1", name(source)));
                }
            }
            expected.push(given);
            instances.push(own);
        }
        let last = name(drawn.len() - 1);
        // Every step is read by the last, so that all of them run before the run ends.
        let every = instance("every", "Src", &[]);
        let names: Vec<String> = (0..drawn.len()).map(name).collect();
        let every = every.coming_after(&names.iter().map(String::as_str).collect::<Vec<_>>());
        instances.push(every);
        if reversed {
            instances.reverse();
        }
        let workflow = definition(handing_types(), instances, &["every"]);
        let texts: Vec<String> = arguments.iter().map(|(_, which)| format!("argument{which}")).collect();
        let arguments: Vec<(&str, &str, &str)> = arguments
            .iter()
            .zip(&texts)
            .map(|((instance, which), text)| (instance.as_str(), parameter(*which), text.as_str()))
            .collect();
        let (walked, _) = handed_and_resumed(&workflow, &arguments, &[], &[]);
        for (at, given) in expected.iter().enumerate() {
            let step = format!("{}({})", name(at), given.join("; "));
            prop_assert!(walked.contains(&step), "{step} of {walked:?}");
        }
        prop_assert!(walked.iter().any(|step| step.starts_with(&last)));
    }
}

#[cfg(test)]
#[test]
fn an_input_round_a_failing_step_is_read_of_its_pass() {
    // `work` keeps its failure, which `mend` takes and leads back; `told` reads what `work` was
    // given on the pass it made its output, counted past those it failed on.
    let mut types = handing_types();
    types.push(node_type("Mend", &[("x", "lost")], "note"));
    let mend = instance("mend", "Mend", &[]).taking_failures("x", &[("work", true)]);
    let workflow = definition(
        types,
        vec![
            instance("told", "Two", &[("y", "work")]).taking("x", "work", "x"),
            instance("work", "One", &[("x", "mend")])
                .first("x", "go")
                .failed_as("lost"),
            mend,
        ],
        &["told"],
    );
    for (reach, given) in [
        (&[][..], "told(go; work1)"),
        (&[("work1", "lost")][..], "told(mend1; work2)"),
        (
            &[("work1", "lost"), ("work2", "lost")][..],
            "told(mend2; work3)",
        ),
    ] {
        let (walked, _) = handed_and_resumed(&workflow, &[], reach, &[]);
        assert_eq!(walked.last().map(String::as_str), Some(given), "{walked:?}");
    }
}

// --- the workflow's argument taken part by part ---------------------------------------

/// `judge` takes its `item` from the workflow's argument part by part, and `about` from the router
/// after it, which goes back to it or on to `all`, whose output is the result.
#[cfg(test)]
fn argument_shape() -> WorkflowDefinition {
    let types = vec![
        node_type("Judge", &[("item", "item"), ("about", "note")], "note"),
        node_type("Route", &[("input", "note")], "note").routing(),
        node_type("Take", &[("input", "note")], "note"),
    ];
    let judge = instance("judge", "Judge", &[])
        .each_argument("item")
        .taking("about", "again", "input")
        .first("about", "go");
    let again = instance("again", "Route", &[("input", "judge")])
        .branching(&[("more", &["judge"]), ("done", &["all"])]);
    let all = instance("all", "Take", &[]).taking("input", "again", "input");
    definition(types, vec![judge, again, all], &["all"])
}

/// A list of `items`, each of the type `item`.
#[cfg(test)]
fn items(source: &mut IdSource, items: &[&str]) -> Context {
    let items: Vec<Context> = items
        .iter()
        .map(|item| Context::text(source, context_type("item"), *item).expect("issues"))
        .collect();
    Context::compose(source, context_type("item"), &items, " ").expect("issues")
}

#[cfg(test)]
#[test]
fn argument_gone_through_on_every_pass() {
    let workflow = argument_shape();
    assert_eq!(validate_wiring(&workflow), Vec::new());
    for (given, twice) in [(&["a", "b"][..], true), (&["a"], false), (&[], true)] {
        let mut source = IdSource::new();
        let list = items(&mut source, given);
        let arguments = Arguments::new().supply("judge", "item", list.clone());
        let mut run =
            Run::<Infallible>::start(&workflow, arguments, 50, &mut source).expect("a list");
        let answers: &[(&str, &[&str])] = if twice {
            &[("again", &["judge", "all"])]
        } else {
            &[("again", &["all"])]
        };
        let (mut seen, mut records) = (Vec::new(), Vec::new());
        let ended = driven(&mut run, &mut source, &mut seen, answers, &mut records);
        assert!(ended.is_some(), "{seen:?}");

        // Each pass goes through the whole list, one part a run, in order.
        let judged: Vec<ContextId> = seen
            .iter()
            .filter(|(name, _)| name == "judge")
            .map(|(_, inputs)| inputs[0].1)
            .collect();
        let parts: Vec<ContextId> = list.parts().iter().map(Context::id).collect();
        let passes = if twice { 2 } else { 1 };
        assert_eq!(judged, parts.repeat(passes), "{given:?}");

        // Resumed from every record, it goes on to the same.
        let last = run.record(&source);
        for (record, before) in &records {
            let (mut resumed, mut from) =
                Run::<Infallible>::resume(&workflow, record).expect("it resumes");
            let mut again = seen[..*before].to_vec();
            driven(
                &mut resumed,
                &mut from,
                &mut again,
                answers,
                &mut Vec::new(),
            );
            assert_eq!(again, seen);
            assert_eq!(resumed.record(&from), last);
        }
    }
}

#[cfg(test)]
#[test]
fn argument_that_is_no_list_refused() {
    let workflow = argument_shape();
    let mut source = IdSource::new();
    let told = |workflow: &WorkflowDefinition, given: Option<Context>, source: &mut IdSource| {
        let mut arguments = Arguments::new();
        if let Some(given) = given {
            arguments = arguments.supply("judge", "item", given);
        }
        match Run::<Infallible>::start(workflow, arguments, 50, source) {
            Err(StartRefusal::Signature(faults)) => {
                let told: Vec<String> = faults.iter().map(ToString::to_string).collect();
                told.join("; ")
            }
            Err(other) => panic!("expected a signature fault, got {other}"),
            Ok(_) => String::new(),
        }
    };
    let list = items(&mut source, &["a"]);
    let text = ctx(&mut source, "item");
    let note = ctx(&mut source, "note");
    let mixed = [list.parts()[0].clone(), note.clone()];
    let mixed = Context::compose(&mut source, context_type("item"), &mixed, " ").expect("issues");
    let named = "judge.item takes its argument part by part, as a list of item, and was given ";
    assert_eq!(
        told(&workflow, Some(text.clone()), &mut source),
        format!("{named}a text, which has no parts")
    );
    assert_eq!(
        told(&workflow, Some(mixed), &mut source),
        format!("{named}a list with a part of the type note")
    );
    // Its other faults are any parameter's.
    assert_eq!(
        told(&workflow, None, &mut source),
        "judge.item is declared for item and no argument fills it"
    );
    assert_eq!(
        told(&workflow, Some(note), &mut source),
        "judge.item is declared for item and was given note"
    );

    // Said without parts it is a parameter nothing binds, and takes either.
    let mut whole = workflow.clone();
    whole.instances[0].bindings[0].each = false;
    assert_eq!(validate_wiring(&whole), Vec::new());
    let mut unsaid = whole.clone();
    unsaid.instances[0].bindings.remove(0);
    for given in [&list, &text] {
        assert_eq!(told(&whole, Some(given.clone()), &mut source), "");
        let started = |workflow: &WorkflowDefinition| {
            let arguments = Arguments::new().supply("judge", "item", given.clone());
            let mut source = IdSource::resumed_at(Some(100));
            let mut run = Run::<Infallible>::start(workflow, arguments, 50, &mut source)
                .expect("either is an argument");
            let offered = offered(&mut run);
            assert!(offered.inputs()[0].1.is(given));
            run.record(&source)
        };
        assert_eq!(started(&whole), started(&unsaid));
    }
    // A run's record holding a text is none a workflow taking parts would have made.
    let arguments = Arguments::new().supply("judge", "item", text);
    let run = Run::<Infallible>::start(&whole, arguments, 50, &mut source).expect("a text");
    let record = run.record(&source);
    match Run::<Infallible>::resume(&workflow, &record) {
        Err(refusal) => assert!(refusal.to_string().contains(named), "{refusal}"),
        Ok(_) => panic!("expected the record refused"),
    }
}

#[cfg(test)]
#[test]
fn argument_taken_no_further_than_its_most() {
    let mut workflow = argument_shape();
    workflow.instances[0] = workflow.instances[0].clone().at_most("item", 2);
    // An instance of no name reads what `judge` made and makes a text: `judge`, whose argument comes
    // from no source, is on no cycle with it and does not take that text for its list.
    workflow
        .node_types
        .push(node_type("Src", &[("input", "note")], "item"));
    let unnamed = instance("", "Src", &[("input", "judge")]);
    workflow.instances.insert(0, unnamed);
    let mut source = IdSource::new();
    let list = items(&mut source, &["a", "b", "c"]);
    let arguments = Arguments::new().supply("judge", "item", list);
    let mut run = Run::<Infallible>::start(&workflow, arguments, 50, &mut source).expect("a list");
    let mut seen = Vec::new();
    let answers: &[(&str, &[&str])] = &[("again", &["all"])];
    driven(&mut run, &mut source, &mut seen, answers, &mut Vec::new());
    let names: Vec<&str> = seen.iter().map(|(name, _)| name.as_str()).collect();
    assert_eq!(names, ["judge", "judge", "", "again", "all"]);
}
