//! The run record: a run written down as text while it is under way, and a run
//! taken up again from the text in another process.
//!
//! A record is a TOML document holding the run's budget, the activations it
//! spent, the position of the identifier source its contexts came from, its
//! arguments, the first contexts its bindings declare, every event the run
//! accepted in the order it accepted them, and
//! every context those hold, once each, in a table keyed by identifier - a
//! composition naming its parts. Every number is a decimal string. A run is
//! resumed by reporting each recorded event to it in turn, and nothing here
//! opens a file.

use std::collections::HashMap;
use std::fmt;
use std::ops::Range;

use toml_edit::{ArrayOfTables, Document, DocumentMut, InlineTable, Item, Table, TableLike, value};

use crate::context::{Context, ContextType, InvalidTypeName};
use crate::id::{ContextId, IdSource};
use crate::reader::line_and_column;
use crate::run::{
    Arguments, Call, CallRefusal, Event, Exchange, OutputRefusal, RefusedCall, Run, StartRefusal,
    Step, Texts, Tokens, declared_texts,
};
use crate::workflow::WorkflowDefinition;

/// The version of the record this module writes, and the only one it reads.
// @Records at version 17,TRACE_RECORD_VERSION,trace,[],[DEC_LET_GO_RECORDED, DEC_SCRIPT_CALL_IS_AN_ACTIVATION, DEC_RECORD_HOLDS_WHAT_A_LIST_CAME_TO, DEC_ENDING_NAMED_BESIDE_THE_RESULT, DEC_RECORD_HOLDS_EXCHANGES, DEC_RECORD_HOLDS_REFUSED_CALLS, DEC_RECORD_IN_TOML, DEC_RECORD_IN_CORE, DEC_FIRST_CONTEXT_DECLARED, DEC_ROUTE_RECORDED_ALONE, DEC_ONE_BUDGET_OR_NONE_FOR_AN_INVOCATION, DEC_RECORD_HOLDS_THE_MODEL, DEC_NO_BUDGET_RECORDED, DEC_RECORD_HOLDS_REASONING_AND_TIME, DEC_RECORD_HOLDS_GATHERINGS, DEC_FAILED_ITEM_RECORDED, DEC_PASS_FAILURE_RECORDED, DEC_GLOBAL_ARGUMENTS_RECORDED_APART]
const VERSION: &str = "17";

/// What a record says of a source that has issued every identifier it has.
const EXHAUSTED: &str = "exhausted";

/// The keys a record holds at its top, and nothing else.
const TOP: [&str; 11] = [
    "version",
    "budget",
    "spent",
    "source",
    "ending",
    "argument",
    "global",
    "first",
    "otherwise",
    "event",
    "context",
];

/// Why a record was not resumed, asked in the order a caller fixes them.
// @Refusals asked in the order they are fixed,TRACE_RECORD_REFUSAL,trace,[],[NOTE_RECORD_REFUSAL_ORDER, DEC_FAILURES_NON_EXHAUSTIVE]
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ResumeRefusal {
    /// The text is not a record this version writes.
    Unreadable(RecordFault),
    /// A run of the workflow with the recorded arguments would not start, and
    /// this is the refusal its start gives.
    Start(StartRefusal),
    /// The record's first context for a binding is not the one the workflow
    /// declares for it: another text or type, or none where it declares one,
    /// or one where it declares none.
    FirstDiffers {
        /// The instance the binding fills a parameter of.
        instance: String,
        /// The parameter it fills.
        parameter: String,
    },
    /// The record's text for what a binding reads where its sources are not made is not the one the
    /// workflow declares for it: another text or type, or one on one side alone.
    OtherwiseDiffers {
        /// The instance the binding fills a parameter of.
        instance: String,
        /// The parameter it fills.
        parameter: String,
    },
    /// The workflow would not have produced this record: the first recorded
    /// report - an output, or a router's route - it disagrees with.
    Diverged {
        /// Where that report stands among the recorded ones, the first being 0.
        report: usize,
        /// The instance the record says made it.
        instance: String,
        /// How the workflow disagrees.
        divergence: Divergence,
    },
    /// A recorded call the workflow would not accept from the activation that
    /// made it, and the run's refusal of it.
    CallRefused {
        /// The instance whose activation the record says made it.
        instance: String,
        /// The call, by the provider's identifier the record holds.
        call: String,
        /// Why the run refuses it.
        refusal: CallRefusal,
    },
    /// The activations recorded as spent are not what a run with the recorded
    /// events could have spent: fewer than its reports, or more than the
    /// activations it would have outstanding afterwards - the one performing,
    /// and the one waiting on its call - where the workflow would offer
    /// nothing more.
    SpentDisagrees {
        /// The activations the record says were spent.
        spent: usize,
        /// The reports it holds: its outputs and its routes.
        reports: usize,
    },
}

/// How a workflow disagrees with one recorded report.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Divergence {
    /// The run offered another instance at that point.
    OtherOffered {
        /// The instance it offered.
        offered: String,
    },
    /// The run offered nothing at that point, having ended.
    NothingOffered,
    /// The run offered the instance with other inputs: a workflow bound
    /// differently. Each list is a parameter and the identifier of its context,
    /// ordered by parameter.
    InputsDiffer {
        /// What the record says the activation was given.
        recorded: Vec<(String, ContextId)>,
        /// What the run would give it.
        offered: Vec<(String, ContextId)>,
    },
    /// The run refused the recorded report, for the reason it gives.
    Refused(OutputRefusal),
    /// The recorded composition is not the one the run gathers there: another
    /// type, separator or parts, or an identifier the run holds.
    GatheredOtherwise,
    /// The recorded route took another branch than the run takes there: the one recorded names
    /// instances now, or a route naming none takes one it did not.
    RoutedOtherwise,
    /// The recorded failure is not one the run takes there: neither its instance's binding nor its
    /// instance declares a failure, the failure is of another type or composed, or the run holds it.
    FailedOtherwise,
    /// The activation recorded as let go is not the one in progress there, or that one holds no
    /// exchange and no call to be let go.
    LetGoOtherwise,
}

/// Text that cannot be resumed as a run's record, and where in it: a line and
/// a column counted from one, the column in characters, as the topology reader
/// counts them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecordFault {
    line: usize,
    column: usize,
    kind: RecordFaultKind,
}

impl RecordFault {
    /// The line of the fault, counting the first line as 1.
    pub fn line(&self) -> usize {
        self.line
    }

    /// The column of the fault in characters, counting the first as 1.
    pub fn column(&self) -> usize {
        self.column
    }

    /// What is wrong at that place.
    pub fn kind(&self) -> &RecordFaultKind {
        &self.kind
    }
}

/// What makes a text not a record.
///
/// Every key is given from the top of the record down, an entry of an array
/// named by its place in it counting from 0.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum RecordFaultKind {
    /// The text is not TOML.
    Syntax {
        /// The parser's own account of the fault, without its place.
        message: String,
    },
    /// The record is of another version, or says of none.
    Version {
        /// The version it says it is.
        found: String,
    },
    /// A key a record holds is absent.
    MissingKey {
        /// The absent key.
        key: Vec<String>,
    },
    /// A key no record holds, refused rather than passed over.
    UnexpectedKey {
        /// The key.
        key: Vec<String>,
    },
    /// A value is not of the kind its key holds.
    WrongType {
        /// The key holding the value.
        key: Vec<String>,
        /// The kind that key holds, as toml_edit names kinds.
        expected: &'static str,
        /// The kind it holds instead.
        found: &'static str,
    },
    /// A number not written as the decimal a record writes: digits alone,
    /// without a leading zero, within `u64`. Identifiers, the budget, the count
    /// and the source's position are all numbers.
    NotANumber {
        /// The key holding it, or naming it when the number is the key itself.
        key: Vec<String>,
        /// What is written there.
        found: String,
    },
    /// A context type name the model refuses.
    InvalidContextType {
        /// The key holding the name.
        key: Vec<String>,
        /// Why the model refuses it.
        reason: InvalidTypeName,
    },
    /// An identifier naming no context the record holds.
    UnknownContext {
        /// The key naming it.
        key: Vec<String>,
        /// The identifier.
        id: u64,
    },
    /// A composition holding itself, directly or through its parts, which no
    /// context can: a part exists before what is composed of it.
    ComposedOfItself {
        /// The context table where the circle was found closing.
        key: Vec<String>,
    },
    /// An identifier at or past the recorded source's position, which that
    /// source could not have issued.
    NotIssued {
        /// The context table carrying it.
        key: Vec<String>,
    },
    /// A context nothing the run holds reaches: no argument, output or part of
    /// either. A record holds what its run held and nothing besides.
    HeldByNothing {
        /// The context table.
        key: Vec<String>,
    },
}

impl fmt::Display for ResumeRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unreadable(fault) => write!(f, "not a run record: {fault}"),
            Self::Start(refusal) => refusal.fmt(f),
            Self::FirstDiffers {
                instance,
                parameter,
            } => write!(
                f,
                "the recorded first context of {instance}.{parameter} is not the one the workflow declares"
            ),
            Self::OtherwiseDiffers {
                instance,
                parameter,
            } => write!(
                f,
                "the recorded text {instance}.{parameter} reads otherwise is not the one the workflow declares"
            ),
            Self::Diverged {
                report,
                instance,
                divergence,
            } => write!(
                f,
                "recorded report {report}, of {instance}, is not one the workflow would have produced: {divergence}"
            ),
            Self::CallRefused {
                instance,
                call,
                refusal,
            } => write!(
                f,
                "recorded call {call}, of {instance}, is not one the workflow would accept: {refusal}"
            ),
            Self::SpentDisagrees { spent, reports } => write!(
                f,
                "{spent} activations recorded as spent for {reports} outputs and routes, which no run of the workflow could have spent"
            ),
        }
    }
}

impl std::error::Error for ResumeRefusal {}

impl fmt::Display for Divergence {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::OtherOffered { offered } => write!(f, "the run offers {offered} there"),
            Self::NothingOffered => f.write_str("the run offers nothing there"),
            Self::InputsDiffer { recorded, offered } => {
                write!(f, "it was given {recorded:?} and the run gives {offered:?}")
            }
            Self::Refused(refusal) => write!(f, "the run refuses it: {refusal}"),
            Self::GatheredOtherwise => {
                f.write_str("the run gathers the outputs of its parts otherwise there")
            }
            Self::RoutedOtherwise => {
                f.write_str("the run takes another branch there than the one recorded")
            }
            Self::FailedOtherwise => f.write_str("the run takes no such failure there"),
            Self::LetGoOtherwise => f.write_str("the run lets no such activation go there"),
        }
    }
}

impl fmt::Display for RecordFault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}: {}", self.line, self.column, self.kind)
    }
}

impl fmt::Display for RecordFaultKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Syntax { message } => write!(f, "not TOML: {message}"),
            Self::Version { found } => {
                write!(f, "version '{found}', where this reads version {VERSION}")
            }
            Self::MissingKey { key } => write!(f, "'{}' is missing", key.join(".")),
            Self::UnexpectedKey { key } => write!(f, "'{}' is not in a record", key.join(".")),
            Self::WrongType {
                key,
                expected,
                found,
            } => write!(
                f,
                "'{}' is of type {found}, where type {expected} is expected",
                key.join(".")
            ),
            Self::NotANumber { key, found } => write!(
                f,
                "'{}' holds '{found}', which is not a number as a record writes one",
                key.join(".")
            ),
            Self::InvalidContextType { key, reason } => {
                write!(f, "'{}' is not a context type: {reason}", key.join("."))
            }
            Self::UnknownContext { key, id } => {
                write!(
                    f,
                    "'{}' names context {id}, which the record does not hold",
                    key.join(".")
                )
            }
            Self::ComposedOfItself { key } => {
                write!(f, "'{}' is composed of itself", key.join("."))
            }
            Self::NotIssued { key } => write!(
                f,
                "'{}' is an identifier the recorded source had not issued",
                key.join(".")
            ),
            Self::HeldByNothing { key } => {
                write!(f, "'{}' is held by nothing the run holds", key.join("."))
            }
        }
    }
}

impl std::error::Error for RecordFault {}

impl<'a, F> Run<'a, F> {
    /// This run written down as text, whole, with the position of `source`, which
    /// must be the source its contexts are being made from. Contexts are written
    /// in the order of their identifiers; a run with no budget is written without one.
    // @A run written down whole,IMPL_RECORD_WRITE,impl,[CREQ_RECORD_HOLDS_THE_RUN],[DEC_RECORD_WRITTEN_WHOLE, DEC_NO_BUDGET_RECORDED]
    pub fn record(&self, source: &IdSource) -> String {
        let state = self.recorded();
        let mut record = DocumentMut::new();
        record["version"] = value(VERSION);
        if let Some(budget) = state.budget {
            record["budget"] = value(budget.to_string());
        }
        record["spent"] = value(state.spent.to_string());
        // @The ending a run reached written at its top,IMPL_RECORD_ENDING,impl,[CREQ_RECORD_NAMES_THE_ENDING],[DEC_ENDING_NAMED_BESIDE_THE_RESULT]
        if let Some(crate::RunEnding::CompletedAt { ending, .. }) = self.result() {
            record["ending"] = value(ending);
        }
        record["source"] = value(match source.position() {
            Some(next) => next.to_string(),
            None => EXHAUSTED.to_owned(),
        });

        let mut arguments = ArrayOfTables::new();
        for (instance, parameter, context) in state.arguments.iter() {
            let mut argument = Table::new();
            argument["instance"] = value(instance);
            argument["parameter"] = value(parameter);
            argument["context"] = value(context.id().value().to_string());
            arguments.push(argument);
        }
        record["argument"] = Item::ArrayOfTables(arguments);

        // @Globals given as arguments written apart from the parameters',IMPL_RECORD_GLOBALS,impl,[CREQ_RECORD_HOLDS_GLOBALS],[DEC_GLOBAL_ARGUMENTS_RECORDED_APART]
        let mut globals = ArrayOfTables::new();
        for context in state.arguments.globals() {
            let mut global = Table::new();
            global["context"] = value(context.id().value().to_string());
            globals.push(global);
        }
        record["global"] = Item::ArrayOfTables(globals);

        // @First contexts written apart from the arguments,IMPL_RECORD_FIRSTS,impl,[CREQ_RECORD_HOLDS_FIRSTS],[DEC_FIRST_CONTEXT_DECLARED]
        record["first"] = written_texts(state.firsts);
        // @What bindings read otherwise written where one does,IMPL_RECORD_OTHERWISE,impl,[CREQ_RECORD_HOLDS_OTHERWISE],[DEC_OTHERWISE_RECORDED_AS_A_FIRST]
        record["otherwise"] = written_texts(state.otherwise);

        let mut events = ArrayOfTables::new();
        for event in state.log {
            events.push(written_event(event));
        }
        record["event"] = Item::ArrayOfTables(events);

        let held: HashMap<ContextId, &Context> = state
            .held
            .iter()
            .flat_map(|contexts| contexts.iter())
            .map(|(id, context)| (*id, context))
            .collect();
        let mut ids: Vec<ContextId> = held.keys().copied().collect();
        ids.sort_by_key(|id| id.value());
        let mut contexts = Table::new();
        contexts.set_implicit(true);
        for id in ids {
            let context = held[&id];
            let mut written = Table::new();
            written["type"] = value(context.declared_type().as_str());
            match context.separator() {
                None => written["text"] = value(context.render().as_ref()),
                Some(separator) => {
                    let parts: toml_edit::Array = context
                        .parts()
                        .iter()
                        .map(|part| part.id().value().to_string())
                        .collect();
                    written["parts"] = value(parts);
                    written["separator"] = value(separator);
                }
            }
            contexts.insert(&id.value().to_string(), Item::Table(written));
        }
        record["context"] = Item::Table(contexts);

        record.to_string()
    }

    /// The run `record` is a record of, resumed against `definition`, together
    /// with a source standing where the recorded one stood - or why it cannot
    /// be.
    ///
    /// The run is started from the recorded arguments, first contexts and
    /// budget, each first context the one the workflow declares, and handed
    /// each recorded event in turn, in the activation the record says it
    /// happened in: an output, which the run must offer the recorded activation
    /// with the recorded inputs for and accept; a call, which it must accept
    /// from that activation; and an exchange, which it holds with the
    /// activation. Then whatever was outstanding when the record was taken is
    /// offered again, counted once. Nothing is performed.
    // @A record replayed through the run,IMPL_RECORD_RESUME,impl,[CREQ_RECORD_CONTINUES_THE_RUN, CREQ_RECORD_RESUMES_WITHOUT_A_BUDGET, CREQ_RECORD_REFUSES_DIVERGENCE, CREQ_RECORD_REFUSES_WHAT_START_REFUSES, CREQ_RECORD_KEEPS_EXCHANGES, CREQ_RECORD_REFUSES_UNDECLARED_CALL, CREQ_RECORD_REFUSES_CHANGED_FIRST],[DEC_RESUME_REPLAYS_CALLS, DEC_RECORD_CARRIES_THE_SOURCE, DEC_FIRST_CONTEXT_DECLARED, DEC_NO_BUDGET_RECORDED]
    pub fn resume(
        definition: &'a WorkflowDefinition,
        record: &str,
    ) -> Result<(Self, IdSource), ResumeRefusal> {
        let read = Reading::new(record)
            .read()
            .map_err(ResumeRefusal::Unreadable)?;

        let reports = read
            .events
            .iter()
            .filter(|event| {
                matches!(
                    event.what,
                    Happened::Output { .. }
                        | Happened::Routed { .. }
                        | Happened::Failed { .. }
                        | Happened::LetGo { .. }
                )
            })
            .count();
        let disagrees = ResumeRefusal::SpentDisagrees {
            spent: read.spent,
            reports,
        };
        if read.spent < reports {
            return Err(disagrees);
        }

        let mut arguments = Arguments::new();
        for (instance, parameter, id) in &read.arguments {
            arguments = arguments.supply(instance, parameter, read.contexts[id].clone());
        }
        // @A resumed run given the recorded globals,IMPL_RECORD_RESUMES_GLOBALS,impl,[CREQ_RECORD_HOLDS_GLOBALS],[DEC_GLOBAL_ARGUMENTS_RECORDED_APART]
        for id in &read.globals {
            arguments = arguments.supply_global(read.contexts[id].clone());
        }
        Run::<F>::checked(definition, &arguments).map_err(ResumeRefusal::Start)?;
        let firsts = declared_texts(definition, |binding| binding.first.as_ref());
        let firsts =
            recorded_texts(&firsts, &read.firsts, &read).map_err(|(instance, parameter)| {
                ResumeRefusal::FirstDiffers {
                    instance,
                    parameter,
                }
            })?;
        // @A record of another text read otherwise refused,IMPL_RECORD_OTHERWISE_DIFFERS,impl,[CREQ_RECORD_REFUSES_CHANGED_OTHERWISE],[DEC_OTHERWISE_RECORDED_AS_A_FIRST]
        let otherwise = declared_texts(definition, |binding| binding.otherwise.as_ref());
        let otherwise = recorded_texts(&otherwise, &read.otherwise, &read).map_err(
            |(instance, parameter)| ResumeRefusal::OtherwiseDiffers {
                instance,
                parameter,
            },
        )?;
        let mut run = Run::begun(definition, arguments, firsts, otherwise, read.budget)
            .map_err(ResumeRefusal::Start)?;

        let mut replayed = 0;
        for recorded in &read.events {
            let diverged = |divergence| ResumeRefusal::Diverged {
                report: replayed,
                instance: recorded.instance.clone(),
                divergence,
            };
            // A gathering is no activation's: it is taken where the run hands it over.
            if let Happened::Gathered {
                context,
                going_on,
                short,
            } = &recorded.what
            {
                let going_on: Vec<(String, Context)> = going_on
                    .iter()
                    .map(|(ending, id)| (ending.clone(), read.contexts[id].clone()))
                    .collect();
                let output = &read.contexts[context];
                run.regather(&recorded.instance, output, &going_on, *short)
                    .map_err(diverged)?;
                replayed += 1;
                continue;
            }
            let activation = run
                .reached(&recorded.instance, recorded.performing.as_deref())
                .map_err(diverged)?;

            match &recorded.what {
                Happened::Gathered { .. } => unreachable!("a gathering is taken above"),
                Happened::Output { inputs, .. } | Happened::Routed { inputs, .. } => {
                    let mut offered: Vec<(String, ContextId)> = activation
                        .inputs()
                        .iter()
                        .map(|(parameter, context)| (parameter.clone(), context.id()))
                        .collect();
                    offered.sort_by(|a, b| a.0.cmp(&b.0));
                    if offered != *inputs {
                        return Err(diverged(Divergence::InputsDiffer {
                            recorded: inputs.clone(),
                            offered,
                        }));
                    }
                    match &recorded.what {
                        // @An output's recorded ending reported on replay,IMPL_RECORD_REPLAYS_ENDING,impl,[CREQ_RECORD_HOLDS_THE_ENDING_REACHED],[DEC_ENDING_NAMED_BESIDE_THE_RESULT]
                        Happened::Output {
                            context,
                            ending: Some(ending),
                            ..
                        } => run.produced_ending(read.contexts[context].clone(), ending),
                        Happened::Output { context, .. } => {
                            run.produced(read.contexts[context].clone())
                        }
                        // @A recorded branch naming no instance taken again by its name,IMPL_RECORD_REPLAYS_BRANCH,impl,[CREQ_RECORD_HOLDS_THE_BRANCH],[DEC_RECORD_HOLDS_WHAT_A_LIST_CAME_TO]
                        Happened::Routed {
                            branch: Some(branch),
                            ..
                        } => run.routed_to_branch(branch),
                        Happened::Routed { route, .. } => run.routed(route.clone()),
                        _ => unreachable!("matched as an output or a route"),
                    }
                    .map_err(|refusal| diverged(Divergence::Refused(refusal)))?;
                    if let Happened::Routed { route, branch, .. } = &recorded.what {
                        if run.last_route() != Some((route.as_slice(), branch.as_deref())) {
                            return Err(diverged(Divergence::RoutedOtherwise));
                        }
                    }
                    replayed += 1;
                }
                // @A recorded failure taken only where the run takes exactly it,IMPL_RECORD_REFAILED,impl,[CREQ_RECORD_HOLDS_ITEM_FAILURES, CREQ_RECORD_HOLDS_PASS_FAILURES],[DEC_FAILED_ITEM_RECORDED, DEC_PASS_FAILURE_RECORDED]
                Happened::Failed { context, inputs } => {
                    let mut offered: Vec<(String, ContextId)> = run
                        .item_activation()
                        .map(|item| {
                            item.inputs()
                                .iter()
                                .map(|(parameter, context)| (parameter.clone(), context.id()))
                                .collect()
                        })
                        .unwrap_or_default();
                    offered.sort_by(|a, b| a.0.cmp(&b.0));
                    if offered != *inputs {
                        return Err(diverged(Divergence::InputsDiffer {
                            recorded: inputs.clone(),
                            offered,
                        }));
                    }
                    if !run.refailed(&read.contexts[context]) {
                        return Err(diverged(Divergence::FailedOtherwise));
                    }
                    replayed += 1;
                }
                // @A recorded letting go repeated only for the activation it names,IMPL_RECORD_LET_GO_AGAIN,impl,[CREQ_RECORD_HOLDS_ACTIVATIONS_LET_GO],[DEC_LET_GO_RECORDED]
                Happened::LetGo { number } => {
                    let named = run
                        .item_activation()
                        .is_some_and(|item| item.number() == *number);
                    if !named || !run.let_go() {
                        return Err(diverged(Divergence::LetGoOtherwise));
                    }
                    replayed += 1;
                }
                Happened::Call(call) => {
                    run.call(call.clone())
                        .map_err(|refusal| ResumeRefusal::CallRefused {
                            instance: recorded.instance.clone(),
                            call: call.id().to_owned(),
                            refusal,
                        })?;
                }
                Happened::Exchange(exchange) => {
                    if let Err(refusal) = run.exchange(exchange.clone()) {
                        // An activation is outstanding - it was just reached -
                        // and every context of a record is the one context under
                        // its identifier, so the run has nothing to refuse.
                        unreachable!("a record's exchange is refused: {refusal}");
                    }
                }
                // @Activations spent elsewhere counted again in their activation,IMPL_RECORD_ELSEWHERE_REPLAYED,impl,[CREQ_RECORD_HOLDS_ELSEWHERE],[DEC_ONE_BUDGET_OR_NONE_FOR_AN_INVOCATION]
                Happened::Elsewhere { activations, place } => {
                    if let Err(refusal) = run.spent_elsewhere(*activations, place) {
                        // An activation is outstanding: it was just reached.
                        unreachable!("a record's spending elsewhere is refused: {refusal}");
                    }
                }
            }
        }

        // Whatever was outstanding when the record was taken is offered again,
        // counted once as it was: the activation performing, and the call it was
        // waiting on. Each step has to offer something new.
        while run.recorded().spent < read.spent {
            let before = run.recorded().spent;
            if !matches!(run.step(), Step::Activate(_)) || run.recorded().spent == before {
                return Err(disagrees);
            }
        }
        if run.recorded().spent != read.spent {
            return Err(disagrees);
        }

        // Asked last, once every argument and event has been brought in.
        let held = run.recorded().held;
        let holds = |id: &ContextId| held.iter().any(|contexts| contexts.contains_key(id));
        if let Some(stray) = read.order.iter().find(|id| !holds(id)) {
            let key = context_key(*stray);
            return Err(ResumeRefusal::Unreadable(read.reading.fault(
                read.spans[stray].clone(),
                RecordFaultKind::HeldByNothing { key },
            )));
        }

        Ok((run, IdSource::resumed_at(read.source)))
    }
}

/// The activations the record `record` says its run spent, its own and those
/// reported spent elsewhere - or why it cannot be read as a record. Nothing is
/// resumed, so the record is not checked against any workflow.
// @What a record says its run spent read alone,TRACE_RECORD_SPENT_IN,trace,[],[DEC_ONE_BUDGET_OR_NONE_FOR_AN_INVOCATION]
pub fn spent_in(record: &str) -> Result<usize, RecordFault> {
    Reading::new(record).read().map(|read| read.spent)
}

/// The budget the record `record` holds its run to, `None` when it holds none -
/// or why it cannot be read as a record. Nothing is resumed.
// @What a record says its run is held to read alone,TRACE_RECORD_BUDGET_IN,trace,[],[DEC_NO_BUDGET_RECORDED, DEC_ONE_BUDGET_OR_NONE_FOR_AN_INVOCATION]
pub fn budget_in(record: &str) -> Result<Option<usize>, RecordFault> {
    Reading::new(record).read().map(|read| read.budget)
}

/// A list a run took no further than the most parts its binding names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShortList {
    /// The instance taking it.
    pub instance: String,
    /// The parts taken, its first ones.
    pub taken: usize,
    /// The parts it has.
    pub of: usize,
}

/// Every list `record` says its run took short, in the order they were gathered - or why it
/// cannot be read as a record. Nothing is resumed.
// @What a record says of lists taken short read alone,IMPL_RECORD_SHORT_LISTS_IN,impl,[CREQ_RECORD_HOLDS_LISTS_TAKEN_SHORT],[DEC_SHORT_LIST_TOLD_WHERE_THE_RUN_STOPS]
pub fn short_lists_in(record: &str) -> Result<Vec<ShortList>, RecordFault> {
    let read = Reading::new(record).read()?;
    let short = read
        .events
        .into_iter()
        .filter_map(|event| match event.what {
            Happened::Gathered {
                short: Some((taken, of)),
                ..
            } => Some(ShortList {
                instance: event.instance,
                taken,
                of,
            }),
            _ => None,
        });
    Ok(short.collect())
}

/// Every model the exchanges of `record` name, in order: each that refused a
/// request with no tokens, then the one that answered with its tokens, if any.
// @What a record says its model calls took read alone,IMPL_RECORD_TOKENS_IN,impl,[CREQ_RECORD_HOLDS_TOKENS, CREQ_RECORD_HOLDS_THE_MODEL, CREQ_RECORD_HOLDS_THE_OUTGROWN],[DEC_RECORD_HOLDS_THE_MODEL, DEC_RECORD_HOLDS_THE_REFUSERS]
pub fn tokens_in(record: &str) -> Result<Vec<(String, Option<Tokens>)>, RecordFault> {
    let read = Reading::new(record).read()?;
    let mut named = Vec::new();
    for event in &read.events {
        if let Happened::Exchange(exchange) = &event.what {
            named.extend(
                exchange
                    .outgrown()
                    .iter()
                    .map(|model| (model.clone(), None)),
            );
            if let Some(model) = exchange.model() {
                named.push((model.to_owned(), exchange.tokens()));
            }
        }
    }
    Ok(named)
}

/// `texts` as a record's tables, each its instance, its parameter and its context.
fn written_texts(texts: &[(String, String, Context)]) -> Item {
    let mut written = ArrayOfTables::new();
    for (instance, parameter, context) in texts {
        let mut text = Table::new();
        text["instance"] = value(instance);
        text["parameter"] = value(parameter);
        text["context"] = value(context.id().value().to_string());
        written.push(text);
    }
    Item::ArrayOfTables(written)
}

/// The contexts `recorded` names, each matched to the binding declaring its text among `declared`,
/// in their order - or the instance and parameter of the first binding whose recorded context is
/// not the text and type it declares, or that has one recorded and declares none.
fn recorded_texts(
    declared: &[(&str, &str, ContextType, &str)],
    recorded: &[(String, String, ContextId)],
    read: &Read<'_>,
) -> Result<Texts, (String, String)> {
    let differs = |instance: &str, parameter: &str| (instance.to_owned(), parameter.to_owned());
    let mut texts = Vec::new();
    for (instance, parameter, context_type, text) in declared {
        let context = recorded
            .iter()
            .find(|(at, filling, _)| at == instance && filling == parameter)
            .map(|(_, _, id)| &read.contexts[id])
            .filter(|context| {
                context.separator().is_none()
                    && context.declared_type() == context_type
                    && context.render().as_ref() == *text
            })
            .ok_or_else(|| differs(instance, parameter))?;
        texts.push((instance.to_string(), parameter.to_string(), context.clone()));
    }
    if let Some((instance, parameter, _)) = recorded.iter().find(|(at, filling, _)| {
        !declared
            .iter()
            .any(|(instance, parameter, _, _)| instance == at && parameter == filling)
    }) {
        return Err(differs(instance, parameter));
    }
    Ok(texts)
}

impl<F> Run<'_, F> {
    /// The activation for `instance` performing `performing` - outstanding
    /// already, or offered by the next step - or how the run disagrees.
    fn reached(
        &mut self,
        instance: &str,
        performing: Option<&str>,
    ) -> Result<crate::Activation, Divergence> {
        let is_it = |activation: &crate::Activation| {
            activation.instance() == instance && activation.call() == performing
        };
        if let Some(outstanding) = self.outstanding() {
            return if is_it(outstanding) {
                Ok(outstanding.clone())
            } else {
                Err(Divergence::OtherOffered {
                    offered: outstanding.instance().to_owned(),
                })
            };
        }
        match self.step() {
            Step::Activate(activation) if is_it(&activation) => Ok(activation),
            Step::Activate(activation) => Err(Divergence::OtherOffered {
                offered: activation.instance().to_owned(),
            }),
            Step::Gather(instance) => Err(Divergence::OtherOffered { offered: instance }),
            Step::Ended(_) => Err(Divergence::NothingOffered),
        }
    }

    /// The recorded composition `recorded`, with `going_on` for the endings its list goes on at
    /// and what `short` says was taken of it, taken as the gathering of `instance` the next step
    /// hands over, or how the run disagrees.
    // @A recorded gathering taken only where the run gathers exactly it,IMPL_RECORD_REGATHERED,impl,[CREQ_RECORD_HOLDS_GATHERINGS],[DEC_RECORD_HOLDS_GATHERINGS]
    fn regather(
        &mut self,
        instance: &str,
        recorded: &Context,
        going_on: &[(String, Context)],
        short: Option<(usize, usize)>,
    ) -> Result<(), Divergence> {
        match self.step() {
            Step::Gather(gathering) if gathering == instance => {}
            Step::Gather(offered) => return Err(Divergence::OtherOffered { offered }),
            Step::Activate(activation) => {
                return Err(Divergence::OtherOffered {
                    offered: activation.instance().to_owned(),
                });
            }
            Step::Ended(_) => return Err(Divergence::NothingOffered),
        }
        if self.regathered(instance, recorded, going_on, short) {
            Ok(())
        } else {
            Err(Divergence::GatheredOtherwise)
        }
    }
}

/// One event as a record writes it: the instance its activation is for, the call
/// that activation performs when it is a call's, and what happened - an output
/// with its activation's inputs, an exchange, or a call - every context by
/// identifier, a window included, and a call's identifier as the provider issued
/// it.
// @Exchanges and calls and outputs written in the order accepted,IMPL_RECORD_EVENTS,impl,[CREQ_RECORD_HOLDS_EXCHANGES, CREQ_RECORD_WRITES_REFUSED_CALLS, CREQ_RECORD_HOLDS_THE_RUN],[NOTE_RUN_ONE_EVENT_LIST]
fn written_event(event: &Event) -> Table {
    let id = |context: &Context| context.id().value().to_string();
    let inputs = |given: &[(String, Context)]| {
        let mut inputs = InlineTable::new();
        for (parameter, context) in given {
            inputs.insert(parameter, id(context).into());
        }
        inputs
    };

    let mut entry = Table::new();
    match event {
        Event::Output {
            activation,
            output,
            ending,
        } => {
            entry["instance"] = value(activation.instance());
            if let Some(call) = activation.call() {
                entry["performing"] = value(call);
            }
            entry["output"] = value(id(output));
            // @An output's ending written with it,IMPL_RECORD_OUTPUT_ENDING,impl,[CREQ_RECORD_HOLDS_THE_ENDING_REACHED],[DEC_ENDING_NAMED_BESIDE_THE_RESULT]
            if let Some(ending) = ending {
                entry["ending"] = value(ending);
            }
            entry["inputs"] = value(inputs(activation.inputs()));
        }
        // @A router's route written as its entry,IMPL_RECORD_ROUTES,impl,[CREQ_RECORD_HOLDS_ROUTES],[DEC_ROUTE_RECORDED_ALONE]
        Event::Routed {
            activation,
            route,
            branch,
        } => {
            entry["instance"] = value(activation.instance());
            let named: toml_edit::Array = route.iter().map(String::as_str).collect();
            entry["route"] = value(named);
            // @A branch naming no instance written with its route,IMPL_RECORD_BRANCH,impl,[CREQ_RECORD_HOLDS_THE_BRANCH],[DEC_RECORD_HOLDS_WHAT_A_LIST_CAME_TO]
            if let Some(branch) = branch {
                entry["branch"] = value(branch);
            }
            entry["inputs"] = value(inputs(activation.inputs()));
        }
        Event::Exchange {
            instance,
            performing,
            exchange,
        } => {
            entry["instance"] = value(instance);
            if let Some(call) = performing {
                entry["performing"] = value(call);
            }
            let mut written = InlineTable::new();
            let offer: toml_edit::Array = exchange.offer().iter().map(id).collect();
            written.insert("offer", offer.into());
            written.insert("window", id(exchange.window()).into());
            written.insert("answer", id(exchange.answer()).into());
            let mut calls = toml_edit::Array::new();
            for call in exchange.calls() {
                calls.push(written_call(call));
            }
            written.insert("calls", calls.into());
            if !exchange.refused().is_empty() {
                let mut refused = toml_edit::Array::new();
                for call in exchange.refused() {
                    let mut entry = InlineTable::new();
                    entry.insert("id", call.id().into());
                    entry.insert("node_type", call.node_type().into());
                    entry.insert("arguments", id(call.arguments()).into());
                    entry.insert("answer", id(call.answer()).into());
                    refused.push(entry);
                }
                written.insert("refused", refused.into());
            }
            // @The role and the model and the tokens of an exchange written beside it,IMPL_RECORD_TOKENS,impl,[CREQ_RECORD_HOLDS_TOKENS, CREQ_RECORD_HOLDS_THE_MODEL, CREQ_RECORD_HOLDS_THE_OUTGROWN],[DEC_RECORD_HOLDS_THE_MODEL, DEC_RECORD_HOLDS_THE_REFUSERS]
            if let Some(role) = exchange.role() {
                written.insert("role", role.into());
            }
            if let Some(model) = exchange.model() {
                written.insert("model", model.into());
            }
            if !exchange.outgrown().is_empty() {
                let outgrown: toml_edit::Array =
                    exchange.outgrown().iter().map(String::as_str).collect();
                written.insert("outgrown", outgrown.into());
            }
            if let Some(tokens) = exchange.tokens() {
                let pair: toml_edit::Array = [tokens.input, tokens.output]
                    .into_iter()
                    .map(|count| count.to_string())
                    .collect();
                written.insert("tokens", pair.into());
            }
            // @The time and the reasoning of an exchange written beside it,IMPL_RECORD_REASONING,impl,[CREQ_RECORD_HOLDS_REASONING_AND_TIME],[DEC_RECORD_HOLDS_REASONING_AND_TIME]
            if let Some(milliseconds) = exchange.milliseconds() {
                written.insert("milliseconds", milliseconds.to_string().into());
            }
            if let Some(reasoning) = exchange.reasoning() {
                written.insert("reasoning", reasoning.into());
            }
            entry["exchange"] = value(written);
        }
        Event::Call { instance, call } => {
            entry["instance"] = value(instance);
            // @A script's call written apart from a model's,IMPL_RECORD_SCRIPT_CALLS,impl,[CREQ_RECORD_HOLDS_SCRIPT_CALLS],[DEC_SCRIPT_CALL_IS_AN_ACTIVATION]
            let made = if call.made_by_script() {
                "script_call"
            } else {
                "call"
            };
            entry[made] = value(written_call(call));
        }
        // @A failure written with its inputs and the call it was performing,IMPL_RECORD_FAILED,impl,[CREQ_RECORD_HOLDS_ITEM_FAILURES, CREQ_RECORD_HOLDS_PASS_FAILURES],[DEC_FAILED_ITEM_RECORDED, DEC_PASS_FAILURE_RECORDED]
        Event::Failed {
            activation,
            performing,
            failure,
        } => {
            entry["instance"] = value(activation.instance());
            if let Some(call) = performing {
                entry["performing"] = value(call);
            }
            entry["failed"] = value(id(failure));
            entry["inputs"] = value(inputs(activation.inputs()));
        }
        // @An activation let go written by its number,IMPL_RECORD_LET_GO,impl,[CREQ_RECORD_HOLDS_ACTIVATIONS_LET_GO],[DEC_LET_GO_RECORDED]
        Event::LetGo {
            instance,
            performing,
            number,
        } => {
            entry["instance"] = value(instance);
            if let Some(call) = performing {
                entry["performing"] = value(call);
            }
            entry["let_go"] = value(number.to_string());
        }
        // @A gathering written as its instance and its composition,IMPL_RECORD_GATHERINGS,impl,[CREQ_RECORD_HOLDS_GATHERINGS],[DEC_RECORD_HOLDS_GATHERINGS]
        Event::Gathered {
            instance,
            output,
            going_on,
            short,
        } => {
            entry["instance"] = value(instance);
            entry["gathered"] = value(id(output));
            // @The composition of each ending a list goes on at written with the gathering,IMPL_RECORD_GOING_ON,impl,[CREQ_RECORD_HOLDS_ENDINGS_GONE_ON],[DEC_RECORD_HOLDS_WHAT_A_LIST_CAME_TO]
            if !going_on.is_empty() {
                entry["going_on"] = value(inputs(going_on));
            }
            // @How much of a list was taken written where it was taken short,IMPL_RECORD_SHORT,impl,[CREQ_RECORD_HOLDS_LISTS_TAKEN_SHORT],[DEC_RECORD_HOLDS_WHAT_A_LIST_CAME_TO]
            if let Some((taken, of)) = short {
                let mut written = InlineTable::new();
                written.insert("taken", taken.to_string().into());
                written.insert("of", of.to_string().into());
                entry["short"] = value(written);
            }
        }
        // @Activations spent elsewhere written with their place,IMPL_RECORD_ELSEWHERE,impl,[CREQ_RECORD_HOLDS_ELSEWHERE],[DEC_ONE_BUDGET_OR_NONE_FOR_AN_INVOCATION]
        Event::Elsewhere {
            instance,
            performing,
            activations,
            place,
        } => {
            entry["instance"] = value(instance);
            if let Some(call) = performing {
                entry["performing"] = value(call);
            }
            let mut written = InlineTable::new();
            written.insert("activations", activations.to_string().into());
            written.insert("place", place.as_str().into());
            entry["elsewhere"] = value(written);
        }
    }
    entry
}

/// One call as a record writes it: the provider's identifier, the node type and
/// each parameter's context by identifier.
fn written_call(call: &Call) -> InlineTable {
    let mut inputs = InlineTable::new();
    for (parameter, context) in call.inputs() {
        inputs.insert(parameter, context.id().value().to_string().into());
    }
    let mut written = InlineTable::new();
    written.insert("id", call.id().into());
    written.insert("node_type", call.node_type().into());
    written.insert("inputs", inputs.into());
    written
}

/// A record's content once read: its values, and every context it holds made.
struct Read<'t> {
    reading: Reading<'t>,
    budget: Option<usize>,
    spent: usize,
    source: Option<u64>,
    arguments: Vec<(String, String, ContextId)>,
    globals: Vec<ContextId>,
    firsts: Vec<(String, String, ContextId)>,
    otherwise: Vec<(String, String, ContextId)>,
    events: Vec<Recorded>,
    contexts: HashMap<ContextId, Context>,
    /// The contexts' identifiers in the order the record writes them, so that a
    /// fault found among several names the first.
    order: Vec<ContextId>,
    /// Where each context's table is written.
    spans: HashMap<ContextId, Option<Range<usize>>>,
}

/// How a record's reader turns an item naming a context into its identifier,
/// refusing one the record does not hold.
type Known<'k> = dyn Fn(&Item, &[&str]) -> Result<ContextId, RecordFault> + 'k;

/// One recorded event: the activation it belongs to - the instance it is for, and
/// the call it performs when it is a call's - and what happened.
struct Recorded {
    instance: String,
    performing: Option<String>,
    what: Happened,
}

/// What one recorded event says happened.
enum Happened {
    /// An output, and its activation's inputs ordered by parameter.
    Output {
        context: ContextId,
        inputs: Vec<(String, ContextId)>,
        ending: Option<String>,
    },
    /// The instances a router named, the branch taken where they are none, and its activation's
    /// inputs ordered by parameter.
    Routed {
        inputs: Vec<(String, ContextId)>,
        route: Vec<String>,
        branch: Option<String>,
    },
    /// An exchange, its contexts made.
    Exchange(Exchange),
    /// A call, its contexts made.
    Call(Call),
    /// Activations spent elsewhere, and the place named for them.
    Elsewhere { activations: usize, place: String },
    /// The composition of the outputs of every part of a pass, taken as the instance's output for
    /// it, that of each ending its list goes on at, by the ending's name, and where the list was
    /// taken short how many parts were taken and how many it has.
    Gathered {
        context: ContextId,
        going_on: Vec<(String, ContextId)>,
        short: Option<(usize, usize)>,
    },
    /// An item's failure taken as its part's output, and its activation's inputs ordered by
    /// parameter.
    Failed {
        context: ContextId,
        inputs: Vec<(String, ContextId)>,
    },
    /// The activation numbered so let go.
    LetGo { number: usize },
}

/// One context as the record writes it, before it is made.
enum Written {
    Text(String),
    Composed {
        parts: Vec<(u64, Option<Range<usize>>)>,
        separator: String,
    },
}

/// Where a context stands while the contexts are made.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Making {
    Started,
    Made,
}

/// The key of a context's table.
fn context_key(id: ContextId) -> Vec<String> {
    vec!["context".to_owned(), id.value().to_string()]
}

/// `text` as the number a record writes: digits alone, without a leading zero,
/// within `u64`.
fn number(text: &str) -> Option<u64> {
    let canonical = text == "0"
        || (text.starts_with(|c: char| ('1'..='9').contains(&c))
            && text.bytes().all(|b| b.is_ascii_digit()));
    canonical.then(|| text.parse().ok()).flatten()
}

/// One record being read, and the text every fault in it is located against.
#[derive(Clone, Copy)]
struct Reading<'t> {
    text: &'t str,
}

impl<'t> Reading<'t> {
    fn new(text: &'t str) -> Self {
        Self { text }
    }

    fn fault(&self, span: Option<Range<usize>>, kind: RecordFaultKind) -> RecordFault {
        let (line, column) = line_and_column(self.text, span.map_or(0, |span| span.start));
        RecordFault { line, column, kind }
    }

    /// Everything the record holds, every context made, or the first fault.
    // @A record read strictly and located,IMPL_RECORD_READ,impl,[CREQ_RECORD_REFUSES_UNREADABLE]
    fn read(self) -> Result<Read<'t>, RecordFault> {
        let parsed = Document::parse(self.text).map_err(|refused| {
            self.fault(
                refused.span(),
                RecordFaultKind::Syntax {
                    message: refused.message().to_owned(),
                },
            )
        })?;
        let top = parsed.as_table();

        // The version first.
        let version = self.needed(top, None, &["version"])?;
        let written = self.string(version, &["version"])?;
        if written != VERSION {
            return Err(self.fault(
                version.span(),
                RecordFaultKind::Version {
                    found: written.to_owned(),
                },
            ));
        }
        self.only(top, &[], &TOP)?;

        let budget = top
            .get("budget")
            .map(|budget| self.count(budget, &["budget"]))
            .transpose()?;
        let spent = self.count(self.needed(top, None, &["spent"])?, &["spent"])?;
        if let Some(ending) = top.get("ending") {
            self.string(ending, &["ending"])?;
        }
        let source = self.needed(top, None, &["source"])?;
        let source = match self.string(source, &["source"])? {
            EXHAUSTED => None,
            _ => Some(self.number(source, &["source"])?),
        };

        let (contexts, order, spans) = self.contexts(top.get("context"), source)?;
        let known = |item: &Item, key: &[&str]| -> Result<ContextId, RecordFault> {
            let id = ContextId::resumed(self.number(item, key)?);
            if contexts.contains_key(&id) {
                Ok(id)
            } else {
                Err(self.fault(
                    item.span(),
                    RecordFaultKind::UnknownContext {
                        key: owned(key),
                        id: id.value(),
                    },
                ))
            }
        };

        let arguments = self.given(top, "argument", &known)?;
        let firsts = self.given(top, "first", &known)?;
        let otherwise = self.given(top, "otherwise", &known)?;
        let mut globals = Vec::new();
        for (index, entry) in self.entries(top.get("global"), "global")? {
            let at = index.to_string();
            self.only(entry, &["global", &at], &["context"])?;
            let key = ["global", &at, "context"];
            globals.push(known(self.needed(entry, entry.span(), &key)?, &key)?);
        }

        let mut events = Vec::new();
        for (index, event) in self.entries(top.get("event"), "event")? {
            events.push(self.event(index, event, &known, &contexts)?);
        }

        Ok(Read {
            reading: self,
            budget,
            spent,
            source,
            arguments,
            globals,
            firsts,
            otherwise,
            events,
            contexts,
            order,
            spans,
        })
    }

    /// Each `[[name]]` entry: the instance and the parameter a context is given
    /// to, and that context.
    fn given(
        &self,
        top: &Table,
        name: &str,
        known: &Known<'_>,
    ) -> Result<Vec<(String, String, ContextId)>, RecordFault> {
        let mut given = Vec::new();
        for (index, entry) in self.entries(top.get(name), name)? {
            let at = index.to_string();
            let place = entry.span();
            self.only(entry, &[name, &at], &["instance", "parameter", "context"])?;
            let instance = self.needed(entry, place.clone(), &[name, &at, "instance"])?;
            let parameter = self.needed(entry, place.clone(), &[name, &at, "parameter"])?;
            let context = self.needed(entry, place, &[name, &at, "context"])?;
            given.push((
                self.string(instance, &[name, &at, "instance"])?.to_owned(),
                self.string(parameter, &[name, &at, "parameter"])?
                    .to_owned(),
                known(context, &[name, &at, "context"])?,
            ));
        }
        Ok(given)
    }

    /// One `[[event]]` entry: the instance, the call it performs if any, and
    /// exactly one of an output with its inputs, an exchange, or a call.
    fn event(
        &self,
        index: usize,
        event: &Table,
        known: &Known<'_>,
        contexts: &HashMap<ContextId, Context>,
    ) -> Result<Recorded, RecordFault> {
        let at = index.to_string();
        let at = at.as_str();
        let place = event.span();
        let instance = self.needed(event, place.clone(), &["event", at, "instance"])?;
        let instance = self
            .string(instance, &["event", at, "instance"])?
            .to_owned();
        let performing = match event.get("performing") {
            None => None,
            Some(item) => Some(self.string(item, &["event", at, "performing"])?.to_owned()),
        };
        let inputs_of =
            |item: &Item, key: &[&str]| -> Result<Vec<(String, ContextId)>, RecordFault> {
                let mut inputs = Vec::new();
                for (parameter, given) in self.table(item, key)?.iter() {
                    let mut key = key.to_vec();
                    key.push(parameter);
                    inputs.push((parameter.to_owned(), known(given, &key)?));
                }
                Ok(inputs)
            };

        let what = if let Some(output) = event.get("output") {
            self.only(
                event,
                &["event", at],
                &["instance", "performing", "output", "ending", "inputs"],
            )?;
            let written = self.needed(event, place, &["event", at, "inputs"])?;
            let mut inputs = inputs_of(written, &["event", at, "inputs"])?;
            inputs.sort_by(|a, b| a.0.cmp(&b.0));
            let ending = event
                .get("ending")
                .map(|ending| {
                    self.string(ending, &["event", at, "ending"])
                        .map(str::to_owned)
                })
                .transpose()?;
            Happened::Output {
                context: known(output, &["event", at, "output"])?,
                inputs,
                ending,
            }
        } else if event.get("route").is_some() {
            let written = self.needed(event, place, &["event", at, "inputs"])?;
            let mut inputs = inputs_of(written, &["event", at, "inputs"])?;
            inputs.sort_by(|a, b| a.0.cmp(&b.0));
            let mut route = Vec::new();
            for (position, item) in self.strings(event.get("route"), &["event", at, "route"])? {
                let position = position.to_string();
                route.push(
                    self.string(&item, &["event", at, "route", position.as_str()])?
                        .to_owned(),
                );
            }
            // A branch stands beside a route naming no instance alone.
            let keys: &[&str] = match route.is_empty() {
                true => &["instance", "route", "branch", "inputs"],
                false => &["instance", "route", "inputs"],
            };
            self.only(event, &["event", at], keys)?;
            let branch = event
                .get("branch")
                .map(|branch| {
                    self.string(branch, &["event", at, "branch"])
                        .map(str::to_owned)
                })
                .transpose()?;
            Happened::Routed {
                inputs,
                route,
                branch,
            }
        } else if let Some(written) = event.get("exchange") {
            self.only(
                event,
                &["event", at],
                &["instance", "performing", "exchange"],
            )?;
            let key = ["event", at, "exchange"];
            let fields = self.table(written, &key)?;
            self.only(
                fields,
                &key,
                &[
                    "offer",
                    "window",
                    "answer",
                    "calls",
                    "refused",
                    "role",
                    "model",
                    "outgrown",
                    "tokens",
                    "milliseconds",
                    "reasoning",
                ],
            )?;
            let window =
                self.needed(fields, written.span(), &["event", at, "exchange", "window"])?;
            let answer =
                self.needed(fields, written.span(), &["event", at, "exchange", "answer"])?;
            let mut exchange = Exchange::new(
                contexts[&known(window, &["event", at, "exchange", "window"])?].clone(),
                contexts[&known(answer, &["event", at, "exchange", "answer"])?].clone(),
            );
            let mut offer = Vec::new();
            for (position, item) in
                self.strings(fields.get("offer"), &["event", at, "exchange", "offer"])?
            {
                let position = position.to_string();
                let key = ["event", at, "exchange", "offer", position.as_str()];
                offer.push(contexts[&known(&item, &key)?].clone());
            }
            exchange = exchange.offering(offer);
            for (position, item) in
                self.strings(fields.get("calls"), &["event", at, "exchange", "calls"])?
            {
                let position = position.to_string();
                let key = ["event", at, "exchange", "calls", position.as_str()];
                exchange = exchange.calling(self.call(&item, &key, known, contexts)?);
            }
            for (position, item) in
                self.strings(fields.get("refused"), &["event", at, "exchange", "refused"])?
            {
                let position = position.to_string();
                let key = ["event", at, "exchange", "refused", position.as_str()];
                exchange = exchange.refusing(self.refused(&item, &key, known, contexts)?);
            }
            if let Some(role) = fields.get("role") {
                exchange = exchange.by(self.string(role, &["event", at, "exchange", "role"])?);
            }
            if let Some(model) = fields.get("model") {
                let model = self.string(model, &["event", at, "exchange", "model"])?;
                exchange = exchange.answered_by(model);
            }
            for (position, item) in self.strings(
                fields.get("outgrown"),
                &["event", at, "exchange", "outgrown"],
            )? {
                let position = position.to_string();
                let key = ["event", at, "exchange", "outgrown", position.as_str()];
                exchange = exchange.outgrowing(self.string(&item, &key)?);
            }
            if let Some(tokens) = fields.get("tokens") {
                exchange =
                    exchange.taking(self.tokens(tokens, &["event", at, "exchange", "tokens"])?);
            }
            // @The time and the reasoning of an exchange read back as written,IMPL_RECORD_READS_REASONING,impl,[CREQ_RECORD_HOLDS_REASONING_AND_TIME],[DEC_RECORD_HOLDS_REASONING_AND_TIME]
            if let Some(milliseconds) = fields.get("milliseconds") {
                let key = ["event", at, "exchange", "milliseconds"];
                exchange = exchange.lasting(self.number(milliseconds, &key)?);
            }
            if let Some(reasoning) = fields.get("reasoning") {
                let key = ["event", at, "exchange", "reasoning"];
                exchange = exchange.thinking(self.string(reasoning, &key)?);
            }
            Happened::Exchange(exchange)
        } else if let Some(written) = event.get("call") {
            self.only(event, &["event", at], &["instance", "performing", "call"])?;
            Happened::Call(self.call(written, &["event", at, "call"], known, contexts)?)
        } else if let Some(written) = event.get("script_call") {
            self.only(event, &["event", at], &["instance", "script_call"])?;
            let call = self.call(written, &["event", at, "script_call"], known, contexts)?;
            Happened::Call(call.by_the_script())
        } else if let Some(gathered) = event.get("gathered") {
            self.only(
                event,
                &["event", at],
                &["instance", "gathered", "going_on", "short"],
            )?;
            let short = event
                .get("short")
                .map(|written| self.short(written, &["event", at, "short"]))
                .transpose()?;
            let going_on = event
                .get("going_on")
                .map(|written| inputs_of(written, &["event", at, "going_on"]))
                .transpose()?;
            Happened::Gathered {
                context: known(gathered, &["event", at, "gathered"])?,
                going_on: going_on.unwrap_or_default(),
                short,
            }
        } else if let Some(failed) = event.get("failed") {
            self.only(
                event,
                &["event", at],
                &["instance", "performing", "failed", "inputs"],
            )?;
            let written = self.needed(event, place, &["event", at, "inputs"])?;
            let mut inputs = inputs_of(written, &["event", at, "inputs"])?;
            inputs.sort_by(|a, b| a.0.cmp(&b.0));
            Happened::Failed {
                context: known(failed, &["event", at, "failed"])?,
                inputs,
            }
        } else if let Some(written) = event.get("let_go") {
            let key = ["event", at, "let_go"];
            self.only(event, &["event", at], &["instance", "performing", "let_go"])?;
            Happened::LetGo {
                number: self.count(written, &key)?,
            }
        } else if let Some(written) = event.get("elsewhere") {
            self.only(
                event,
                &["event", at],
                &["instance", "performing", "elsewhere"],
            )?;
            let key = ["event", at, "elsewhere"];
            let fields = self.table(written, &key)?;
            self.only(fields, &key, &["activations", "place"])?;
            let under = |name: &'static str| [&key[..], &[name]].concat();
            let activations = self.needed(fields, written.span(), &under("activations"))?;
            let spent = self.number(activations, &under("activations"))?;
            let activations = usize::try_from(spent).map_err(|_| {
                self.fault(
                    activations.span(),
                    RecordFaultKind::NotANumber {
                        key: owned(&under("activations")),
                        found: spent.to_string(),
                    },
                )
            })?;
            let place = self.needed(fields, written.span(), &under("place"))?;
            Happened::Elsewhere {
                activations,
                place: self.string(place, &under("place"))?.to_owned(),
            }
        } else {
            return Err(self.fault(
                place,
                RecordFaultKind::MissingKey {
                    key: owned(&["event", at, "output"]),
                },
            ));
        };

        Ok(Recorded {
            instance,
            performing,
            what,
        })
    }

    /// What `item`, written under `key`, says was taken of a list: its `taken` parts and those it
    /// has, `of`, each a number and nothing else beside them.
    fn short(&self, item: &Item, key: &[&str]) -> Result<(usize, usize), RecordFault> {
        let fields = self.table(item, key)?;
        self.only(fields, key, &["taken", "of"])?;
        let number = |name: &str| -> Result<usize, RecordFault> {
            let at = [key, &[name]].concat();
            let written = self.needed(fields, item.span(), &at)?;
            let read = self.number(written, &at)?;
            usize::try_from(read).map_err(|_| {
                let found = read.to_string();
                let key = owned(&at);
                self.fault(written.span(), RecordFaultKind::NotANumber { key, found })
            })
        };
        Ok((number("taken")?, number("of")?))
    }

    /// One call written under `key`: its identifier, node type and inputs.
    fn call(
        &self,
        written: &Item,
        key: &[&str],
        known: &Known<'_>,
        contexts: &HashMap<ContextId, Context>,
    ) -> Result<Call, RecordFault> {
        let fields = self.table(written, key)?;
        self.only(fields, key, &["id", "node_type", "inputs"])?;
        let under = |name: &'static str| [key, &[name]].concat();
        let id = self.needed(fields, written.span(), &under("id"))?;
        let node_type = self.needed(fields, written.span(), &under("node_type"))?;
        let inputs = self.needed(fields, written.span(), &under("inputs"))?;
        let mut call = Call::new(
            self.string(id, &under("id"))?,
            self.string(node_type, &under("node_type"))?,
        );
        let inputs_key = under("inputs");
        for (parameter, given) in self.table(inputs, &inputs_key)?.iter() {
            let mut at = inputs_key.clone();
            at.push(parameter);
            call = call.input(parameter, contexts[&known(given, &at)?].clone());
        }
        Ok(call)
    }

    /// One refused call written under `key`: its identifier, the node type it
    /// named, and its arguments and answer.
    // @A refused call read back as written,IMPL_RECORD_REFUSED_CALL,impl,[CREQ_RECORD_KEEPS_REFUSED_CALLS],[DEC_RECORD_HOLDS_REFUSED_CALLS]
    fn refused(
        &self,
        written: &Item,
        key: &[&str],
        known: &Known<'_>,
        contexts: &HashMap<ContextId, Context>,
    ) -> Result<RefusedCall, RecordFault> {
        let fields = self.table(written, key)?;
        self.only(fields, key, &["id", "node_type", "arguments", "answer"])?;
        let under = |name: &'static str| [key, &[name]].concat();
        let id = self.needed(fields, written.span(), &under("id"))?;
        let node_type = self.needed(fields, written.span(), &under("node_type"))?;
        let arguments = self.needed(fields, written.span(), &under("arguments"))?;
        let answer = self.needed(fields, written.span(), &under("answer"))?;
        Ok(RefusedCall::new(
            self.string(id, &under("id"))?,
            self.string(node_type, &under("node_type"))?,
            contexts[&known(arguments, &under("arguments"))?].clone(),
            contexts[&known(answer, &under("answer"))?].clone(),
        ))
    }

    /// The items of an array the record may leave out, each with its place.
    fn strings(
        &self,
        item: Option<&Item>,
        key: &[&str],
    ) -> Result<Vec<(usize, Item)>, RecordFault> {
        let Some(item) = item else {
            return Ok(Vec::new());
        };
        let Some(array) = item.as_array() else {
            return Err(self.wrong_type(item.span(), key, "array", item.type_name()));
        };
        Ok(array
            .iter()
            .map(|value| Item::Value(value.clone()))
            .enumerate()
            .collect())
    }

    /// Every context the record holds, made - each once, however many hold it -
    /// with the order they are written in and where. A part is made before what
    /// holds it, with a stack of the module's own; a part still being made when
    /// it is reached again is a composition holding itself.
    #[allow(clippy::type_complexity)]
    // @Each context made once and without recursion,IMPL_RECORD_CONTEXTS,impl,[CREQ_RECORD_KEEPS_CONTEXTS, CREQ_RECORD_REFUSES_UNREADABLE],[NOTE_CONTEXT_NO_RECURSION]
    fn contexts(
        &self,
        table: Option<&Item>,
        source: Option<u64>,
    ) -> Result<
        (
            HashMap<ContextId, Context>,
            Vec<ContextId>,
            HashMap<ContextId, Option<Range<usize>>>,
        ),
        RecordFault,
    > {
        let mut written: HashMap<u64, (ContextType, Written)> = HashMap::new();
        let mut order = Vec::new();
        let mut spans = HashMap::new();

        if let Some(table) = table {
            let table = self.table(table, &["context"])?;
            for (key, entry) in table.iter() {
                let span = table.key(key).and_then(|written| written.span());
                let Some(id) = number(key) else {
                    return Err(self.fault(
                        span,
                        RecordFaultKind::NotANumber {
                            key: vec!["context".to_owned(), key.to_owned()],
                            found: key.to_owned(),
                        },
                    ));
                };
                let at = ["context", key];
                // @An identifier only beside a source past it,IMPL_RECORD_SOURCE,impl,[CREQ_RECORD_SOURCE_CONTINUES]
                if source.is_some_and(|next| id >= next) {
                    return Err(self.fault(span, RecordFaultKind::NotIssued { key: owned(&at) }));
                }
                let fields = self.table(entry, &at)?;
                let place = entry.span();
                let declared = self.needed(fields, place.clone(), &["context", key, "type"])?;
                let declared = self.string(declared, &["context", key, "type"])?;
                let declared = ContextType::new(declared).map_err(|reason| {
                    self.fault(
                        fields.get("type").and_then(Item::span),
                        RecordFaultKind::InvalidContextType {
                            key: owned(&["context", key, "type"]),
                            reason,
                        },
                    )
                })?;
                let content = if fields.contains_key("text") {
                    self.only(fields, &at, &["type", "text"])?;
                    let text = self.needed(fields, place, &["context", key, "text"])?;
                    Written::Text(self.string(text, &["context", key, "text"])?.to_owned())
                } else {
                    self.only(fields, &at, &["type", "parts", "separator"])?;
                    let separator =
                        self.needed(fields, place.clone(), &["context", key, "separator"])?;
                    let separator = self
                        .string(separator, &["context", key, "separator"])?
                        .to_owned();
                    let listed = self.needed(fields, place, &["context", key, "parts"])?;
                    let Some(listed) = listed.as_array() else {
                        return Err(self.wrong_type(
                            listed.span(),
                            &["context", key, "parts"],
                            "array",
                            listed.type_name(),
                        ));
                    };
                    let mut parts = Vec::new();
                    for (index, part) in listed.iter().enumerate() {
                        let index = index.to_string();
                        let part_key = ["context", key, "parts", index.as_str()];
                        let Some(text) = part.as_str() else {
                            return Err(self.wrong_type(
                                part.span(),
                                &part_key,
                                "string",
                                part.type_name(),
                            ));
                        };
                        let Some(part_id) = number(text) else {
                            return Err(self.fault(
                                part.span(),
                                RecordFaultKind::NotANumber {
                                    key: owned(&part_key),
                                    found: text.to_owned(),
                                },
                            ));
                        };
                        parts.push((part_id, part.span()));
                    }
                    Written::Composed { parts, separator }
                };
                written.insert(id, (declared, content));
                order.push(ContextId::resumed(id));
                spans.insert(ContextId::resumed(id), span);
            }
        }

        let mut made: HashMap<ContextId, Context> = HashMap::new();
        let mut making: HashMap<u64, Making> = HashMap::new();
        for root in &order {
            let mut stack = vec![(root.value(), false)];
            while let Some((id, parts_made)) = stack.pop() {
                let (declared, content) = &written[&id];
                let key = ["context".to_owned(), id.to_string()];
                match (content, parts_made) {
                    _ if making.get(&id) == Some(&Making::Made) => {}
                    (Written::Text(text), _) => {
                        let context = Context::resumed_text(
                            ContextId::resumed(id),
                            declared.clone(),
                            text.clone(),
                        );
                        made.insert(context.id(), context);
                        making.insert(id, Making::Made);
                    }
                    (Written::Composed { parts, .. }, false) => {
                        if making.insert(id, Making::Started).is_some() {
                            return Err(self.fault(
                                spans[&ContextId::resumed(id)].clone(),
                                RecordFaultKind::ComposedOfItself { key: key.to_vec() },
                            ));
                        }
                        stack.push((id, true));
                        for (index, (part, span)) in parts.iter().enumerate() {
                            if !written.contains_key(part) {
                                let mut part_key = key.to_vec();
                                part_key.extend(["parts".to_owned(), index.to_string()]);
                                return Err(self.fault(
                                    span.clone(),
                                    RecordFaultKind::UnknownContext {
                                        key: part_key,
                                        id: *part,
                                    },
                                ));
                            }
                            match making.get(part) {
                                Some(Making::Made) => {}
                                Some(Making::Started) => {
                                    return Err(self.fault(
                                        spans[&ContextId::resumed(id)].clone(),
                                        RecordFaultKind::ComposedOfItself { key: key.to_vec() },
                                    ));
                                }
                                None => stack.push((*part, false)),
                            }
                        }
                    }
                    (Written::Composed { parts, separator }, true) => {
                        let parts = parts
                            .iter()
                            .map(|(part, _)| made[&ContextId::resumed(*part)].clone())
                            .collect();
                        let context = Context::resumed_composed(
                            ContextId::resumed(id),
                            declared.clone(),
                            parts,
                            separator,
                        );
                        made.insert(context.id(), context);
                        making.insert(id, Making::Made);
                    }
                }
            }
        }

        Ok((made, order, spans))
    }

    /// The entries of an array of tables the record may leave out, each with
    /// its place in the array.
    fn entries<'i>(
        &self,
        item: Option<&'i Item>,
        key: &str,
    ) -> Result<Vec<(usize, &'i Table)>, RecordFault> {
        let Some(item) = item else {
            return Ok(Vec::new());
        };
        let Some(entries) = item.as_array_of_tables() else {
            return Err(self.wrong_type(item.span(), &[key], "array of tables", item.type_name()));
        };
        Ok(entries.iter().enumerate().collect())
    }

    /// Refuse the first key of `table` not among `allowed`.
    fn only(
        &self,
        table: &dyn TableLike,
        at: &[&str],
        allowed: &[&str],
    ) -> Result<(), RecordFault> {
        for (key, _) in table.iter() {
            if !allowed.contains(&key) {
                let mut full = owned(at);
                full.push(key.to_owned());
                return Err(self.fault(
                    table.key(key).and_then(|written| written.span()),
                    RecordFaultKind::UnexpectedKey { key: full },
                ));
            }
        }
        Ok(())
    }

    /// The value under the last part of `key` in `table`, or a fault naming
    /// it placed at `place` - the table's own place, where it has one.
    fn needed<'i>(
        &self,
        table: &'i dyn TableLike,
        place: Option<Range<usize>>,
        key: &[&str],
    ) -> Result<&'i Item, RecordFault> {
        let last = key.last().expect("a key has a last part");
        table
            .get(last)
            .ok_or_else(|| self.fault(place, RecordFaultKind::MissingKey { key: owned(key) }))
    }

    fn string<'i>(&self, item: &'i Item, key: &[&str]) -> Result<&'i str, RecordFault> {
        item.as_str()
            .ok_or_else(|| self.wrong_type(item.span(), key, "string", item.type_name()))
    }

    fn number(&self, item: &Item, key: &[&str]) -> Result<u64, RecordFault> {
        let text = self.string(item, key)?;
        number(text).ok_or_else(|| {
            self.fault(
                item.span(),
                RecordFaultKind::NotANumber {
                    key: owned(key),
                    found: text.to_owned(),
                },
            )
        })
    }

    /// The tokens `item`, under `key`, gives as two numbers, those read and
    /// those written.
    // @The tokens of an exchange read back as two numbers,IMPL_RECORD_READS_TOKENS,impl,[CREQ_RECORD_HOLDS_TOKENS],[DEC_RECORD_HOLDS_THE_MODEL]
    fn tokens(&self, item: &Item, key: &[&str]) -> Result<Tokens, RecordFault> {
        let counts = self.strings(Some(item), key)?;
        let mut numbers = Vec::new();
        for (position, count) in &counts {
            let position = position.to_string();
            let at = [key, &[position.as_str()]].concat();
            numbers.push(self.number(count, &at)?);
        }
        match numbers[..] {
            [input, output] => Ok(Tokens { input, output }),
            _ => Err(self.wrong_type(item.span(), key, "array of two numbers", "another array")),
        }
    }

    fn count(&self, item: &Item, key: &[&str]) -> Result<usize, RecordFault> {
        let value = self.number(item, key)?;
        usize::try_from(value).map_err(|_| {
            self.fault(
                item.span(),
                RecordFaultKind::NotANumber {
                    key: owned(key),
                    found: value.to_string(),
                },
            )
        })
    }

    fn table<'i>(&self, item: &'i Item, key: &[&str]) -> Result<&'i dyn TableLike, RecordFault> {
        item.as_table_like()
            .ok_or_else(|| self.wrong_type(item.span(), key, "table", item.type_name()))
    }

    fn wrong_type(
        &self,
        span: Option<Range<usize>>,
        key: &[&str],
        expected: &'static str,
        found: &'static str,
    ) -> RecordFault {
        self.fault(
            span,
            RecordFaultKind::WrongType {
                key: owned(key),
                expected,
                found,
            },
        )
    }
}

fn owned(key: &[&str]) -> Vec<String> {
    key.iter().map(|part| (*part).to_owned()).collect()
}

// --- tests -------------------------------------------------------------------
// Bare functions named after their test cases.

#[cfg(test)]
use crate::wiring::well_formed_definition;
#[cfg(test)]
use crate::workflow::{context_type, definition, instance, node_type, supplying};
#[cfg(test)]
use proptest::prelude::*;

/// A text context of type `note` holding `text`.
#[cfg(test)]
fn note(source: &mut IdSource, text: &str) -> Context {
    Context::text(source, context_type("note"), text).expect("a fresh source issues")
}

/// A chain of `count` instances: `n0` taking `input` from the run, each later one
/// bound to the one before, the last designated. Every type is `note`.
#[cfg(test)]
fn chain(count: usize) -> WorkflowDefinition {
    let types = vec![
        node_type("Src", &[("input", "note")], "note"),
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

/// A context for `activation`: its first input composed with a word, twice -
/// so that a part is held by one composition in two places - or a word alone
/// when it is given nothing.
#[cfg(test)]
fn answer(source: &mut IdSource, activation: &crate::Activation) -> Context {
    let declared = activation
        .output()
        .expect("an activation of a type declaring an output")
        .clone();
    let word = Context::text(source, declared.clone(), "w").expect("a fresh source issues");
    match activation.inputs().first() {
        Some((_, input)) => Context::compose(source, declared, [input, &word, input], " ")
            .expect("a fresh source issues"),
        None => word,
    }
}

/// How a run ended, as something two endings can be compared by.
#[cfg(test)]
fn ending(ending: &crate::RunEnding<()>) -> String {
    match ending {
        crate::RunEnding::Completed(result) => format!("completed {:?}", result.id()),
        crate::RunEnding::CompletedAt { ending, result } => {
            format!("completed at {ending} {:?}", result.id())
        }
        crate::RunEnding::NodeFailed { instance, .. } => format!("failed {instance}"),
        crate::RunEnding::BudgetExceeded { budget } => format!("budget {budget}"),
        crate::RunEnding::Quiescent { waiting } => format!("quiescent {waiting:?}"),
    }
}

/// One activation as it was offered and answered: the instance, its inputs by
/// identifier, and the identifier of the output it was given.
#[cfg(test)]
type Answered = (String, Vec<(String, ContextId)>, ContextId);

/// Drive `run` to its ending, answering each activation with [`answer`], and
/// hand `each` a record before every step and again while an activation is
/// outstanding. Returns what was answered and how the run ended.
#[cfg(test)]
fn drive(
    run: &mut Run<'_, ()>,
    source: &mut IdSource,
    each: &mut dyn FnMut(String, usize),
) -> (Vec<Answered>, String) {
    let mut answered = Vec::new();
    loop {
        each(run.record(source), answered.len());
        match run.step() {
            Step::Ended(end) => return (answered, ending(&end)),
            Step::Gather(_) => run.gather(source).expect("a fresh source issues"),
            Step::Activate(activation) => {
                each(run.record(source), answered.len());
                let output = answer(source, &activation);
                let inputs = activation
                    .inputs()
                    .iter()
                    .map(|(parameter, context)| (parameter.clone(), context.id()))
                    .collect();
                answered.push((activation.instance().to_owned(), inputs, output.id()));
                run.produced(output)
                    .expect("an answer of the declared type");
            }
        }
    }
}

/// The arguments filling every parameter nothing binds and giving every global no instance supplies.
#[cfg(test)]
fn filled(workflow: &WorkflowDefinition, source: &mut IdSource) -> Arguments {
    let mut arguments = Arguments::new();
    for global in workflow.globals_needed() {
        let given = Context::text(source, global.context_type, "x").expect("a fresh source issues");
        arguments = arguments.supply_global(given);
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
            let supplied = Context::text(source, parameter.context_type.clone(), "x")
                .expect("a fresh source issues");
            arguments = arguments.supply(&node.name, &parameter.name, supplied);
        }
    }
    arguments
}

/// A record of `chain(3)` after `n0` and `n1` have produced, with a context
/// made and dropped first so that the source stands past every identifier
/// held, and the source it was taken with.
#[cfg(test)]
fn two_of_three(workflow: &WorkflowDefinition) -> (String, IdSource) {
    let mut source = IdSource::new();
    let argument = note(&mut source, "hello");
    let _dropped = note(&mut source, "dropped");
    let mut run = Run::<()>::start(
        workflow,
        Arguments::new().supply("n0", "input", argument),
        5,
        &mut source,
    )
    .expect("a sound chain starts");
    for _ in 0..2 {
        let Step::Activate(activation) = run.step() else {
            panic!("a chain of three offers three")
        };
        let output = answer(&mut source, &activation);
        run.produced(output).expect("accepted");
    }
    (run.record(&source), source)
}

/// The fault a refusal carries, or a panic naming what came instead.
#[cfg(test)]
fn fault(resumed: Result<(Run<'_, ()>, IdSource), ResumeRefusal>) -> RecordFault {
    match resumed {
        Err(ResumeRefusal::Unreadable(fault)) => fault,
        Err(other) => panic!("expected an unreadable record, got {other:?}"),
        Ok(_) => panic!("expected an unreadable record, and it resumed"),
    }
}

/// The version `offset` away from the one this module writes, as text.
#[cfg(test)]
fn version_from(offset: i64) -> String {
    let version: i64 = VERSION.parse().expect("the version is a number");
    (version + offset).to_string()
}

/// The line saying a record is of `version`, as a record writes it.
#[cfg(test)]
fn version_line(version: &str) -> String {
    format!("version = \"{version}\"")
}

#[cfg(test)]
#[test]
fn no_budget_recorded_and_resumed() {
    // `x` reads its own output and runs again on every one.
    let types = vec![node_type("Take", &[("seed", "note")], "note")];
    let instances = vec![
        instance("x", "Take", &[("seed", "x")]).first("seed", ""),
        instance("after", "Take", &[("seed", "x")]),
    ];
    let workflow = definition(types, instances, &["after"]);
    let mut source = IdSource::new();
    let mut run = Run::<()>::start(&workflow, Arguments::new(), None, &mut source).expect("starts");
    for _ in 0..3 {
        let Step::Activate(_) = run.step() else {
            panic!("a run with no budget ended")
        };
        run.produced(note(&mut source, "again")).expect("accepted");
    }
    let record = run.record(&source);
    let written: DocumentMut = record.parse().expect("the record is TOML");
    assert!(written.get("budget").is_none(), "{record}");
    assert_eq!(written["spent"].as_str(), Some("3"));

    let (mut resumed, mut source) = Run::<()>::resume(&workflow, &record).expect("resumes");
    assert_eq!(resumed.recorded().budget, None);
    for number in 4..=60 {
        let Step::Activate(activation) = resumed.step() else {
            panic!("the resumed run ended at activation {number}")
        };
        assert_eq!(activation.number(), number);
        resumed
            .produced(note(&mut source, "again"))
            .expect("accepted");
    }
    let again: DocumentMut = resumed.record(&source).parse().expect("TOML");
    assert!(again.get("budget").is_none());
}

#[cfg(test)]
#[test]
fn holds_the_run() {
    let workflow = chain(3);
    let mut source = IdSource::new();
    let argument = note(&mut source, "hello");
    let mut run = Run::<()>::start(
        &workflow,
        Arguments::new().supply("n0", "input", argument),
        7,
        &mut source,
    )
    .expect("a sound chain starts");
    for _ in 0..2 {
        let Step::Activate(activation) = run.step() else {
            panic!("a chain of three offers three")
        };
        let output = answer(&mut source, &activation);
        run.produced(output).expect("accepted");
    }
    let Step::Activate(_) = run.step() else {
        panic!("the third is offered")
    };

    // Read back as TOML rather than resumed, so that what is asserted is what
    // the text holds and not what a reader makes of it.
    let text = run.record(&source);
    let record: DocumentMut = text.parse().expect("a record is TOML");
    assert_eq!(record["version"].as_str(), Some(VERSION));
    assert_eq!(record["budget"].as_str(), Some("7"));
    // Two outputs and one activation outstanding.
    assert_eq!(record["spent"].as_str(), Some("3"));
    assert_eq!(record["source"].as_str(), Some("5"));

    let arguments = record["argument"].as_array_of_tables().expect("arguments");
    assert_eq!(arguments.len(), 1);
    let argument = arguments.get(0).expect("one");
    assert_eq!(argument["instance"].as_str(), Some("n0"));
    assert_eq!(argument["parameter"].as_str(), Some("input"));
    assert_eq!(argument["context"].as_str(), Some("0"));

    let events = record["event"].as_array_of_tables().expect("events");
    let outputs: Vec<(&str, &str, &str)> = events
        .iter()
        .map(|event| {
            (
                event["instance"].as_str().expect("an instance"),
                event["output"].as_str().expect("an output"),
                event["inputs"]["input"].as_str().expect("an input"),
            )
        })
        .collect();
    assert_eq!(outputs, [("n0", "2", "0"), ("n1", "4", "2")]);

    // Every context the run holds, once each, keyed by identifier; a
    // composition names its parts - one of them twice - and holds none.
    let contexts = record["context"].as_table().expect("contexts");
    let keys: Vec<&str> = contexts.iter().map(|(key, _)| key).collect();
    assert_eq!(keys, ["0", "1", "2", "3", "4"]);
    let parts: Vec<Option<&str>> = contexts["4"]["parts"]
        .as_array()
        .expect("parts are listed")
        .iter()
        .map(|part| part.as_str())
        .collect();
    assert_eq!(parts, [Some("2"), Some("3"), Some("2")]);
    assert_eq!(contexts["4"]["separator"].as_str(), Some(" "));
    assert_eq!(contexts["0"]["text"].as_str(), Some("hello"));
    assert_eq!(text.matches("[context.2]").count(), 1);
}

#[cfg(test)]
proptest! {
    /// For any well-formed workflow and budget, a run recorded at any point
    /// and resumed offers what the uninterrupted run offered after that point,
    /// with the same inputs, and ends the same way.
    #[test]
    fn resumed_run_ends_alike(workflow in well_formed_definition(), budget in 0..6usize) {
        let mut source = IdSource::new();
        let arguments = filled(&workflow, &mut source);
        let mut run = Run::<()>::start(&workflow, arguments, budget, &mut source).expect("sound");
        let mut records = Vec::new();
        let (answered, ended) = drive(&mut run, &mut source, &mut |record, done| records.push((record, done)));
        prop_assert!(!records.is_empty());

        for (record, done) in records {
            let (mut resumed, mut again) = Run::<()>::resume(&workflow, &record)
                .map_err(|refusal| TestCaseError::fail(format!("{refusal}\n{record}")))?;
            let (rest, resumed_end) = drive(&mut resumed, &mut again, &mut |_, _| {});
            prop_assert_eq!(&rest[..], &answered[done..], "after {} outputs", done);
            prop_assert_eq!(&resumed_end, &ended);
        }
    }
}

#[cfg(test)]
#[test]
fn outstanding_not_charged_again() {
    let workflow = chain(3);
    let mut source = IdSource::new();
    let argument = note(&mut source, "hello");
    let mut run = Run::<()>::start(
        &workflow,
        Arguments::new().supply("n0", "input", argument),
        3,
        &mut source,
    )
    .expect("a sound chain starts");
    let mut last = None;
    for _ in 0..3 {
        let Step::Activate(activation) = run.step() else {
            panic!("a budget of three offers three")
        };
        if activation.instance() == "n2" {
            last = Some(activation);
            break;
        }
        let output = answer(&mut source, &activation);
        run.produced(output).expect("accepted");
    }
    let last = last.expect("n2 is offered third");
    let record = run.record(&source);

    let (mut resumed, mut again) = Run::<()>::resume(&workflow, &record).expect("resumes");
    let Step::Activate(offered) = resumed.step() else {
        panic!("the outstanding activation is offered again, not the budget exhausted")
    };
    assert_eq!(offered.instance(), "n2");
    assert_eq!(offered.inputs()[0].1.id(), last.inputs()[0].1.id());
    let output = answer(&mut again, &offered);
    resumed.produced(output).expect("accepted");
    let Step::Ended(crate::RunEnding::Completed(_)) = resumed.step() else {
        panic!("a budget of exactly three completes a chain of three")
    };
    // Offered again and not counted again: the resumed record says three.
    assert!(resumed.record(&again).contains("spent = \"3\""));
}

/// Texts a format is likeliest to change, and anything else.
#[cfg(test)]
fn awkward_text() -> impl Strategy<Value = String> {
    prop_oneof![
        Just(String::new()),
        Just("\r\n".to_owned()),
        Just("a\rb".to_owned()),
        Just("\0\u{1}\u{7f}".to_owned()),
        Just("\u{feff}\u{2028}".to_owned()),
        Just("'''\"\"\"\\".to_owned()),
        Just("\n\n  an answer, spaced \n\n".to_owned()),
        any::<String>(),
    ]
}

#[cfg(test)]
proptest! {
    /// Any texts, composed any way - parts shared, repeated, or none - come
    /// back from a record as the contexts they were, and a part two
    /// compositions hold as one value.
    #[test]
    fn contexts_kept(
        texts in proptest::collection::vec(awkward_text(), 1..6),
        shapes in proptest::collection::vec(proptest::collection::vec(0..6usize, 0..4), 1..4),
        separator in awkward_text(),
    ) {
        let mut source = IdSource::new();
        let mut made: Vec<Context> = texts.iter().map(|text| note(&mut source, text)).collect();
        for shape in &shapes {
            let parts: Vec<&Context> = shape.iter().map(|index| &made[index % made.len()]).collect();
            let composed = Context::compose(&mut source, context_type("note"), parts, &separator)
                .expect("a fresh source issues");
            made.push(composed);
        }
        let everything = Context::compose(&mut source, context_type("note"), made.iter(), &separator)
            .expect("a fresh source issues");

        let workflow = definition(vec![node_type("Take", &[("input", "note")], "note")], vec![instance("only", "Take", &[])], &["only"]);
        let run = Run::<()>::start(&workflow, Arguments::new().supply("only", "input", everything.clone()), 1, &mut source)
            .expect("starts");
        let (mut resumed, _) = Run::<()>::resume(&workflow, &run.record(&source)).expect("resumes");
        let Step::Activate(activation) = resumed.step() else { panic!("offered") };
        let back = activation.inputs()[0].1.clone();

        let mut originals: Vec<&Context> = everything.lineage();
        originals.push(&everything);
        let mut resumed_ones: Vec<&Context> = back.lineage();
        resumed_ones.push(&back);
        prop_assert_eq!(originals.len(), resumed_ones.len());
        for original in &originals {
            let found = resumed_ones.iter().find(|c| c.id() == original.id()).expect("same identifiers");
            prop_assert_eq!(found.declared_type(), original.declared_type());
            prop_assert_eq!(found.render(), original.render());
            prop_assert_eq!(found.separator(), original.separator());
            let ids = |c: &Context| c.parts().iter().map(Context::id).collect::<Vec<_>>();
            prop_assert_eq!(ids(found), ids(original));
        }
        // One value per identifier, wherever it is held.
        for holder in &resumed_ones {
            for part in holder.parts() {
                let other = resumed_ones.iter().find(|c| c.id() == part.id()).expect("held");
                prop_assert!(part.is(other), "{:?} came back as two values", part.id());
            }
        }
    }
}

#[cfg(test)]
#[test]
fn deep_composition_kept() {
    const DEPTH: u64 = 100_000;
    // Each level from a source of its own standing below its part's, so that
    // identifiers fall outward and making the outermost goes down every level.
    let mut deep = note(&mut IdSource::resumed_at(Some(DEPTH)), "x");
    for level in (0..DEPTH).rev() {
        let mut source = IdSource::resumed_at(Some(level));
        deep = Context::compose(&mut source, context_type("note"), [&deep], "")
            .expect("a fresh source issues");
    }
    let mut source = IdSource::resumed_at(Some(DEPTH + 1));
    let workflow = definition(
        vec![node_type("Take", &[("input", "note")], "note")],
        vec![instance("only", "Take", &[])],
        &["only"],
    );
    let run = Run::<()>::start(
        &workflow,
        Arguments::new().supply("only", "input", deep.clone()),
        1,
        &mut source,
    )
    .expect("starts");
    let record = run.record(&source);

    // A stack a recursive walk of this depth overflows many times over.
    let resumed = std::thread::Builder::new()
        .stack_size(256 << 10)
        .spawn(move || {
            let (mut resumed, _) = Run::<()>::resume(&workflow, &record).expect("resumes");
            let Step::Activate(activation) = resumed.step() else {
                panic!("offered")
            };
            let back = activation.inputs()[0].1.clone();
            (back.id(), back.render().into_owned())
        })
        .expect("a thread")
        .join()
        .expect("resumed without overflowing");
    assert_eq!(resumed, (deep.id(), "x".to_owned()));
}

#[cfg(test)]
proptest! {
    /// However many contexts were made and dropped before a run was recorded,
    /// the source that comes back with it issues none of the identifiers the
    /// recorded source had.
    #[test]
    fn source_continues(before in 0..40usize, after in 0..5usize, later in 1..20usize) {
        let workflow = chain(2);
        let mut source = IdSource::new();
        let mut issued = std::collections::HashSet::new();
        for _ in 0..before {
            issued.insert(note(&mut source, "dropped").id());
        }
        let argument = note(&mut source, "hello");
        issued.insert(argument.id());
        // Made after everything the run holds, and dropped: only the source's
        // position says they were issued.
        for _ in 0..after {
            issued.insert(note(&mut source, "dropped").id());
        }
        let run = Run::<()>::start(&workflow, Arguments::new().supply("n0", "input", argument), 3, &mut source)
            .expect("starts");
        let record = run.record(&source);
        let (_, mut again) = Run::<()>::resume(&workflow, &record).expect("resumes");
        for _ in 0..later {
            let id = note(&mut again, "later").id();
            prop_assert!(!issued.contains(&id), "{:?} was issued before the record", id);
        }

        // Recorded exhausted, it comes back exhausted rather than fresh.
        let exhausted = run.record(&IdSource::resumed_at(None));
        prop_assert!(exhausted.contains("source = \"exhausted\""));
        let (_, mut again) = Run::<()>::resume(&workflow, &exhausted).expect("resumes");
        prop_assert_eq!(again.issue(), Err(crate::SourceExhausted));
    }
}

#[cfg(test)]
#[test]
fn order_kept_by_the_events() {
    // The shape measured: b and a read nothing, b written first, c joining them. Made with b
    // after a, the record resumes; made without, b's event first, it is refused against the
    // workflow ordering b after a, at b, where the run offers a.
    let shape = |ordered: bool| {
        let types = vec![
            node_type("Src", &[], "note"),
            node_type("Pair", &[("left", "note"), ("right", "note")], "note"),
        ];
        let b = instance("b", "Src", &[]);
        let b = if ordered { b.coming_after(&["a"]) } else { b };
        let instances = vec![
            b,
            instance("a", "Src", &[]),
            instance("c", "Pair", &[("left", "a"), ("right", "b")]),
        ];
        definition(types, instances, &["c"])
    };
    let record_of = |workflow: &WorkflowDefinition| {
        let mut source = IdSource::new();
        let mut run =
            Run::<()>::start(workflow, Arguments::new(), 10, &mut source).expect("starts");
        let (answered, _) = drive(&mut run, &mut source, &mut |_, _| {});
        let walked: Vec<String> = answered.into_iter().map(|(name, _, _)| name).collect();
        (run.record(&source), walked)
    };
    let ordered = shape(true);
    let (record, walked) = record_of(&ordered);
    assert_eq!(walked, ["a", "b", "c"]);
    assert!(
        Run::<()>::resume(&ordered, &record).is_ok(),
        "the control resumes"
    );
    let (broken, walked) = record_of(&shape(false));
    assert_eq!(walked, ["b", "a", "c"]);
    match Run::<()>::resume(&ordered, &broken) {
        Err(ResumeRefusal::Diverged {
            report,
            instance,
            divergence,
        }) => {
            assert_eq!((report, instance.as_str()), (0, "b"));
            assert_eq!(
                divergence,
                Divergence::OtherOffered {
                    offered: "a".to_owned()
                }
            );
        }
        Err(other) => panic!("expected a divergence, got {other:?}"),
        Ok(_) => panic!("expected a divergence, and it resumed"),
    }
}

#[cfg(test)]
#[test]
fn diverged_record_refused() {
    // The measured shape: x and y entries, s bound to x, t bound to s - and the
    // same with s bound to y.
    let bound = |source: &str, order: &[&str]| {
        let types = vec![
            node_type("Src", &[("input", "note")], "note"),
            node_type("Step", &[("input", "note")], "note"),
        ];
        let all = [
            instance("x", "Src", &[]),
            instance("y", "Src", &[]),
            instance("s", "Step", &[("input", source)]),
            instance("t", "Step", &[("input", "s")]),
        ];
        let instances = order
            .iter()
            .map(|name| {
                all.iter()
                    .find(|node| node.name == *name)
                    .expect("named")
                    .clone()
            })
            .collect();
        definition(types, instances, &["t"])
    };
    let original = bound("x", &["x", "y", "s", "t"]);
    let mut source = IdSource::new();
    let (ax, ay) = (note(&mut source, "x"), note(&mut source, "y"));
    let arguments = Arguments::new()
        .supply("x", "input", ax)
        .supply("y", "input", ay);
    let mut run = Run::<()>::start(&original, arguments, 10, &mut source).expect("starts");
    for _ in 0..3 {
        let Step::Activate(activation) = run.step() else {
            panic!("offered")
        };
        let output = answer(&mut source, &activation);
        run.produced(output).expect("accepted");
    }
    let record = run.record(&source);
    assert!(
        Run::<()>::resume(&original, &record).is_ok(),
        "the control resumes"
    );

    let refused =
        |workflow: &WorkflowDefinition, record: &str| match Run::<()>::resume(workflow, record) {
            Err(ResumeRefusal::Diverged {
                report,
                instance,
                divergence,
            }) => (report, instance, divergence),
            Err(other) => panic!("expected a divergence, got {other:?}"),
            Ok(_) => panic!("expected a divergence, and it resumed"),
        };

    // Bound to another input: the instance is offered, its inputs differ.
    let (output, instance_name, divergence) = refused(&bound("y", &["x", "y", "s", "t"]), &record);
    assert_eq!((output, instance_name.as_str()), (2, "s"));
    let Divergence::InputsDiffer { recorded, offered } = divergence else {
        panic!("expected inputs to differ, got {divergence:?}")
    };
    assert_ne!(recorded, offered);

    // The same instances in another order.
    let (output, instance_name, divergence) = refused(&bound("x", &["y", "x", "s", "t"]), &record);
    assert_eq!((output, instance_name.as_str()), (0, "x"));
    assert_eq!(
        divergence,
        Divergence::OtherOffered {
            offered: "y".to_owned()
        }
    );

    // An output for an instance the workflow does not have, and one after its
    // designated output: a complete chain of three against chains of two.
    let three = chain(3);
    let mut source = IdSource::new();
    let argument = note(&mut source, "hello");
    let mut run = Run::<()>::start(
        &three,
        Arguments::new().supply("n0", "input", argument),
        5,
        &mut source,
    )
    .expect("starts");
    let (_, _) = drive(&mut run, &mut source, &mut |_, _| {});
    let complete = run.record(&source);
    let (output, instance_name, divergence) = refused(&chain(2), &complete);
    assert_eq!((output, instance_name.as_str()), (2, "n2"));
    assert_eq!(divergence, Divergence::NothingOffered);
    let mut renamed = chain(3);
    renamed.instances[1].name = "m1".to_owned();
    renamed.instances[2].bindings[0].source = "m1".to_owned();
    let (output, instance_name, divergence) = refused(&renamed, &complete);
    assert_eq!((output, instance_name.as_str()), (1, "n1"));
    assert_eq!(
        divergence,
        Divergence::OtherOffered {
            offered: "m1".to_owned()
        }
    );

    // An output of a type the workflow no longer declares for its instance.
    let mut retyped = chain(3);
    retyped
        .node_types
        .push(node_type("End", &[("input", "note")], "summary"));
    retyped.instances[2].node_type = "End".to_owned();
    let (output, instance_name, divergence) = refused(&retyped, &complete);
    assert_eq!((output, instance_name.as_str()), (2, "n2"));
    assert!(
        matches!(
            divergence,
            Divergence::Refused(OutputRefusal::UndeclaredType { .. })
        ),
        "{divergence:?}"
    );

    // Activations spent below the outputs, two above them, and one above them
    // where the workflow would offer nothing more.
    for (spent, expected) in [("2", 2), ("5", 5), ("4", 4)] {
        let altered = complete.replace("spent = \"3\"", &format!("spent = \"{spent}\""));
        assert_ne!(altered, complete, "the edit landed");
        assert_eq!(
            Run::<()>::resume(&three, &altered).err(),
            Some(ResumeRefusal::SpentDisagrees {
                spent: expected,
                reports: 3
            })
        );
    }
}

#[test]
fn routes_kept() {
    // A router given a source's output, each branch taking its input; it
    // names the first.
    let workflow = definition(
        vec![
            node_type("Src", &[], "note"),
            node_type("route", &[("draft", "note")], "note").routing(),
            node_type("Take", &[("seed", "note")], "note"),
        ],
        vec![
            instance("d", "Src", &[]),
            instance("r", "route", &[("draft", "d")]).branching(&[
                ("revise", &["revise"]),
                ("close", &["close"]),
                ("end", &["out"]),
            ]),
            instance("revise", "Take", &[]).taking("seed", "r", "draft"),
            instance("close", "Take", &[]).taking("seed", "r", "draft"),
            instance("out", "Take", &[]).taking("seed", "r", "draft"),
        ],
        &["out"],
    );
    let mut source = IdSource::new();
    let mut run = Run::<()>::start(&workflow, Arguments::new(), 10, &mut source).expect("starts");
    for _ in 0..2 {
        let Step::Activate(activation) = run.step() else {
            panic!("offered")
        };
        if activation.instance() == "r" {
            run.routed(vec!["revise".to_owned()]).expect("routed");
        } else {
            let output = answer(&mut source, &activation);
            run.produced(output).expect("accepted");
        }
    }
    let record = run.record(&source);
    assert!(record.contains("route = [\"revise\"]"), "{record}");
    // The router's entry is its names and inputs, and holds no output.
    let parsed: toml_edit::DocumentMut = record.parse().expect("a record is TOML");
    let events = parsed["event"].as_array_of_tables().expect("events");
    let routed = events
        .iter()
        .find(|event| event["instance"].as_str() == Some("r"))
        .expect("the router's entry");
    let mut keys: Vec<&str> = routed.iter().map(|(key, _)| key).collect();
    keys.sort_unstable();
    assert_eq!(keys, ["inputs", "instance", "route"], "{record}");

    // Resumed, the branch named is offered, and after it nothing: the other was
    // never walked.
    let (mut resumed, mut source) = Run::<()>::resume(&workflow, &record).expect("it resumes");
    let Step::Activate(next) = resumed.step() else {
        panic!("the branch named is offered")
    };
    assert_eq!(next.instance(), "revise");
    let output = answer(&mut source, &next);
    resumed.produced(output).expect("accepted");
    assert!(matches!(
        resumed.step(),
        Step::Ended(crate::RunEnding::Quiescent { .. })
    ));

    // A record naming an instance the workflow no longer has is refused as
    // diverging, at the router's report.
    let renamed = record.replace("route = [\"revise\"]", "route = [\"gone\"]");
    match Run::<()>::resume(&workflow, &renamed) {
        Err(ResumeRefusal::Diverged {
            report: 1,
            instance,
            divergence: Divergence::Refused(OutputRefusal::NoEdgeTo { named, .. }),
        }) => assert_eq!((instance.as_str(), named.as_str()), ("r", "gone")),
        other => panic!("expected the router's route refused, got {other:?}"),
    }

    // An output written beside the router's route is no entry a record holds:
    // refused where it is written.
    let with_output = record.replacen(
        "route = [\"revise\"]",
        "route = [\"revise\"]\noutput = \"c1\"",
        1,
    );
    assert_ne!(with_output, record, "the edit landed");
    match Run::<()>::resume(&workflow, &with_output) {
        Err(ResumeRefusal::Unreadable(fault)) => assert!(
            matches!(fault.kind(), RecordFaultKind::UnexpectedKey { key } if key[0] == "event"),
            "{fault:?}"
        ),
        other => panic!("expected the entry refused, got {other:?}"),
    }

    // Fewer activations recorded as spent than the record holds reports for,
    // its route counted beside its output: refused before anything is
    // replayed.
    let underspent = record.replace("spent = \"2\"", "spent = \"1\"");
    assert_ne!(underspent, record, "the edit landed");
    assert_eq!(
        Run::<()>::resume(&workflow, &underspent).err(),
        Some(ResumeRefusal::SpentDisagrees {
            spent: 1,
            reports: 2
        })
    );
}

/// A loop whose router `gate` sends each pass to `y` or straight to `tally`,
/// which reads `y`'s output or the router's input, then `more` goes round again.
#[cfg(test)]
fn gated_loop() -> WorkflowDefinition {
    definition(
        vec![
            node_type("Take", &[("seed", "note")], "note"),
            node_type("Route", &[("x", "note")], "note").routing(),
        ],
        vec![
            instance("d", "Take", &[])
                .taking("seed", "more", "x")
                .first("seed", "start"),
            instance("gate", "Route", &[("x", "d")])
                .branching(&[("yes", &["y"]), ("no", &["tally"])]),
            instance("y", "Take", &[]).taking("seed", "gate", "x"),
            instance("tally", "Take", &[]).either("seed", &[("y", None), ("gate", Some("x"))]),
            instance("more", "Route", &[("x", "tally")])
                .branching(&[("again", &["d"]), ("done", &["out"])]),
            instance("out", "Take", &[]).taking("seed", "more", "x"),
        ],
        &["out"],
    )
}

/// One activation as it was offered: the instance and its inputs by identifier.
#[cfg(test)]
type Offered = (String, Vec<(String, ContextId)>);

/// Drive `run` to its ending, routing each router's activation as `route` says and
/// answering every other with [`answer`]; `each` is handed a record before every
/// step and while an activation is outstanding. Returns what was offered, and the end.
#[cfg(test)]
fn drive_routed(
    run: &mut Run<'_, ()>,
    source: &mut IdSource,
    route: &mut dyn FnMut(&crate::Activation) -> Vec<String>,
    each: &mut dyn FnMut(String, usize),
) -> (Vec<Offered>, String) {
    let mut seen = Vec::new();
    loop {
        each(run.record(source), seen.len());
        match run.step() {
            Step::Ended(end) => return (seen, ending(&end)),
            Step::Gather(instance) => {
                unreachable!("no binding here is taken part by part, and {instance} gathers")
            }
            Step::Activate(activation) => {
                each(run.record(source), seen.len());
                let inputs = activation
                    .inputs()
                    .iter()
                    .map(|(parameter, context)| (parameter.clone(), context.id()))
                    .collect();
                seen.push((activation.instance().to_owned(), inputs));
                if activation.output().is_none() {
                    run.routed(route(&activation)).expect("a declared branch");
                } else {
                    let output = answer(source, &activation);
                    run.produced(output)
                        .expect("an answer of the declared type");
                }
            }
        }
    }
}

#[test]
fn resumes_alternatives() {
    // Three passes, the second straight to the tally: every record taken on the
    // way resumes to the same activations with the same inputs, and the same end.
    let workflow = gated_loop();
    let mut source = IdSource::new();
    let mut run = Run::<()>::start(&workflow, Arguments::new(), 40, &mut source).expect("sound");
    let mut routes: HashMap<usize, Vec<String>> = HashMap::new();
    let (mut gates, mut mores) = (0, 0);
    let mut decide = |activation: &crate::Activation| {
        let route = if activation.instance() == "gate" {
            gates += 1;
            if gates == 2 { "tally" } else { "y" }
        } else {
            mores += 1;
            if mores < 3 { "d" } else { "out" }
        };
        routes.insert(activation.number(), vec![route.to_owned()]);
        vec![route.to_owned()]
    };
    let mut records = Vec::new();
    let (seen, ended) = drive_routed(&mut run, &mut source, &mut decide, &mut |record, done| {
        records.push((record, done));
    });
    assert!(ended.starts_with("completed"), "{ended}");
    let tallies: Vec<&(String, Vec<(String, ContextId)>)> = seen
        .iter()
        .filter(|(instance, _)| instance == "tally")
        .collect();
    assert_eq!(tallies.len(), 3);
    for (record, done) in &records {
        let (mut resumed, mut again) = Run::<()>::resume(&workflow, record)
            .unwrap_or_else(|refusal| panic!("{refusal}\n{record}"));
        let (rest, resumed_end) = drive_routed(
            &mut resumed,
            &mut again,
            &mut |activation| routes[&activation.number()].clone(),
            &mut |_, _| {},
        );
        assert_eq!(&rest[..], &seen[*done..], "after {done} activations");
        assert_eq!(resumed_end, ended);
    }

    // The second tally's input changed to the first's in the record: refused as
    // diverging at that activation.
    let (record, _) = records.last().expect("records were taken");
    let second = tallies[1].1[0].1.value();
    let first = tallies[0].1[0].1.value();
    let edited = record.replacen(
        &format!("inputs = {{ seed = \"{second}\" }}"),
        &format!("inputs = {{ seed = \"{first}\" }}"),
        1,
    );
    assert_ne!(&edited, record, "the edit landed");
    match Run::<()>::resume(&workflow, &edited) {
        Err(ResumeRefusal::Diverged {
            instance,
            divergence: Divergence::InputsDiffer { .. },
            ..
        }) => assert_eq!(instance, "tally"),
        other => panic!("expected the tally's inputs to differ, got {other:?}"),
    }
}

/// One instance reading its own output, declaring `first` as its first
/// context, then a router reading it whose one branch goes on to the output.
/// The instance is ready on every pass and comes first, so the router is
/// never offered while the instance is answered, and no run completes.
#[cfg(test)]
fn repeating(first: &str) -> WorkflowDefinition {
    definition(
        vec![
            node_type("Take", &[("seed", "note")], "note"),
            node_type("Route", &[("draft", "note")], "note").routing(),
        ],
        vec![
            instance("x", "Take", &[("seed", "x")]).first("seed", first),
            instance("r", "Route", &[("draft", "x")]).branching(&[("on", &["out"])]),
            instance("out", "Take", &[]).taking("seed", "r", "draft"),
        ],
        &["out"],
    )
}

#[test]
fn resumes_mid_repetition() {
    // One instance reading its own output, declaring its first context: each
    // pass is given the output of the one before.
    let workflow = repeating("first");
    let mut source = IdSource::new();
    let mut run = Run::<()>::start(&workflow, Arguments::new(), 10, &mut source).expect("starts");
    let mut outputs = Vec::new();
    let mut given = Vec::new();
    for _ in 0..2 {
        let Step::Activate(activation) = run.step() else {
            panic!("offered")
        };
        given.push(activation.inputs()[0].1.clone());
        let output = answer(&mut source, &activation);
        outputs.push(output.clone());
        run.produced(output).expect("accepted");
    }
    let first = given[0].clone();
    assert_eq!(first.render(), "first");
    let record = run.record(&source);

    // Resumed, the third pass is offered with the second's output: the edge's
    // place is rebuilt from the record, not started again.
    let (mut resumed, _) = Run::<()>::resume(&workflow, &record).expect("it resumes");
    let Step::Activate(third) = resumed.step() else {
        panic!("the third pass is offered")
    };
    assert_eq!(third.instance(), "x");
    assert_eq!(third.inputs()[0].1.id(), outputs[1].id());

    // A record saying the second pass was given the run's context again, as
    // taking the edge from its start would, is refused at that output.
    let at = format!("seed = \"{}\"", outputs[0].id().value());
    assert_eq!(record.matches(&at).count(), 1, "{record}");
    let altered = record.replace(&at, &format!("seed = \"{}\"", first.id().value()));
    match Run::<()>::resume(&workflow, &altered) {
        Err(ResumeRefusal::Diverged {
            report: 1,
            instance,
            divergence: Divergence::InputsDiffer { .. },
        }) => assert_eq!(instance, "x"),
        other => panic!("expected the second output refused, got {other:?}"),
    }
}

#[cfg(test)]
#[test]
fn firsts_recorded() {
    let workflow = repeating("first");
    let mut source = IdSource::new();
    let mut run = Run::<()>::start(&workflow, Arguments::new(), 10, &mut source).expect("starts");
    let Step::Activate(activation) = run.step() else {
        panic!("offered")
    };
    let first = activation.inputs()[0].1.clone();
    let record = run.record(&source);

    // The first context is written apart from the arguments, by its binding,
    // with the context it names; there are no arguments.
    let written = record.parse::<DocumentMut>().expect("TOML");
    assert!(written.get("argument").is_none(), "{record}");
    let firsts = written["first"]
        .as_array_of_tables()
        .expect("first contexts");
    assert_eq!(firsts.len(), 1);
    let entry = firsts.get(0).expect("one");
    let id = first.id().value().to_string();
    assert_eq!(
        [
            entry["instance"].as_str(),
            entry["parameter"].as_str(),
            entry["context"].as_str()
        ],
        [Some("x"), Some("seed"), Some(id.as_str())]
    );
    assert_eq!(written["context"][&id]["text"].as_str(), Some("first"));

    // Resumed, the outstanding first pass is given the context recorded, under
    // its identifier, not one made again under another.
    let (mut resumed, _) = Run::<()>::resume(&workflow, &record).expect("it resumes");
    let Step::Activate(again) = resumed.step() else {
        panic!("offered again")
    };
    assert_eq!(again.inputs()[0].1.id(), first.id());
    assert_eq!(again.inputs()[0].1.render(), "first");
}

/// `way` goes to `note` or past it, and `last` reads the note, or `text` where there is none.
#[cfg(test)]
fn passed_by(text: Option<&str>) -> WorkflowDefinition {
    let mut last = instance("last", "Take", &[("seed", "note")]);
    last.bindings[0].otherwise = text.map(str::to_owned);
    definition(
        vec![
            node_type("Src", &[], "note"),
            node_type("Take", &[("seed", "note")], "note"),
            node_type("Route", &[("draft", "note")], "note").routing(),
        ],
        vec![
            instance("src", "Src", &[]),
            instance("way", "Route", &[("draft", "src")])
                .branching(&[("in", &["note"]), ("past", &["other"])]),
            instance("note", "Take", &[]).taking("seed", "way", "draft"),
            instance("other", "Take", &[]).taking("seed", "way", "draft"),
            last,
        ],
        &["last"],
    )
}

/// `workflow` run past its note until `last` is offered: the identifier and the text it is given,
/// and the record then.
#[cfg(test)]
fn passed_by_recorded(workflow: &WorkflowDefinition) -> (ContextId, String, String) {
    let mut source = IdSource::new();
    let mut run = Run::<()>::start(workflow, Arguments::new(), 10, &mut source).expect("starts");
    loop {
        let Step::Activate(activation) = run.step() else {
            panic!("`last` is offered before the run ends")
        };
        match activation.instance() {
            "last" => {
                let given = &activation.inputs()[0].1;
                let record = run.record(&source);
                return (given.id(), given.render().into_owned(), record);
            }
            "way" => run.routed(vec!["other".to_owned()]).expect("a branch"),
            _ => {
                let made = Context::text(&mut source, crate::workflow::context_type("note"), "x")
                    .expect("issues");
                run.produced(made).expect("of the type");
            }
        }
    }
}

#[cfg(test)]
#[test]
fn otherwise_recorded() {
    let workflow = passed_by(Some("nothing"));
    let (id, text, record) = passed_by_recorded(&workflow);
    assert_eq!(text, "nothing");

    // Written in a table of its own, by its binding, with the context it names; not among the
    // first contexts, and the version is the one every record has.
    let written = record.parse::<DocumentMut>().expect("TOML");
    assert!(written.get("first").is_none(), "{record}");
    let texts = written["otherwise"].as_array_of_tables().expect("written");
    assert_eq!(texts.len(), 1);
    let (entry, id) = (texts.get(0).expect("one"), id.value().to_string());
    assert_eq!(
        ["instance", "parameter", "context"].map(|key| entry[key].as_str()),
        [Some("last"), Some("seed"), Some(id.as_str())]
    );
    assert_eq!(written["context"][&id]["text"].as_str(), Some("nothing"));
    assert_eq!(written["version"].as_str(), Some(VERSION));

    // Resumed, the step is given the very context recorded.
    let (mut resumed, _) = Run::<()>::resume(&workflow, &record).expect("it resumes");
    let Step::Activate(again) = resumed.step() else {
        panic!("offered again")
    };
    assert_eq!(again.inputs()[0].1.id().value().to_string(), id);

    // A workflow declaring none writes no such table.
    let repeating = repeating("first");
    let mut source = IdSource::new();
    let run = Run::<()>::start(&repeating, Arguments::new(), 10, &mut source).expect("starts");
    assert!(!run.record(&source).contains("otherwise"));
}

#[cfg(test)]
#[test]
fn changed_otherwise_refused() {
    let (_, _, record) = passed_by_recorded(&passed_by(Some("nothing")));
    let refused = |workflow: &WorkflowDefinition, record: &str| {
        Run::<()>::resume(workflow, record).expect_err("refused")
    };
    let differs = ResumeRefusal::OtherwiseDiffers {
        instance: "last".to_owned(),
        parameter: "seed".to_owned(),
    };
    // Another text or none declared since; another text or none recorded.
    assert_eq!(refused(&passed_by(Some("other")), &record), differs);
    assert_eq!(refused(&passed_by(None), &record), differs);
    let changed = record.replacen("text = \"nothing\"", "text = \"something\"", 1);
    assert_ne!(changed, record);
    assert_eq!(refused(&passed_by(Some("nothing")), &changed), differs);
    let dropped = record.replacen("[[otherwise]]", "[[first]]", 1);
    assert_eq!(
        refused(&passed_by(Some("nothing")), &dropped),
        ResumeRefusal::FirstDiffers {
            instance: "last".to_owned(),
            parameter: "seed".to_owned(),
        }
    );
    assert_eq!(
        differs.to_string(),
        "the recorded text last.seed reads otherwise is not the one the workflow declares"
    );
    // The control.
    assert!(Run::<()>::resume(&passed_by(Some("nothing")), &record).is_ok());
}

#[cfg(test)]
#[test]
fn changed_first_refused() {
    let workflow = repeating("first");
    let mut source = IdSource::new();
    let mut run = Run::<()>::start(&workflow, Arguments::new(), 10, &mut source).expect("starts");
    let _ = run.step();
    let record = run.record(&source);
    let differs = || ResumeRefusal::FirstDiffers {
        instance: "x".to_owned(),
        parameter: "seed".to_owned(),
    };
    let refused = |workflow: &WorkflowDefinition, record: &str| {
        Run::<()>::resume(workflow, record).expect_err("refused")
    };

    // The workflow declaring another text, or none, since the record was
    // taken.
    assert_eq!(refused(&repeating("other"), &record), differs());
    let mut none = repeating("first");
    none.instances[0].bindings[0].first = None;
    assert!(
        matches!(
            refused(&none, &record),
            ResumeRefusal::Start(StartRefusal::Wiring(_))
        ),
        "a self-loop declaring none is a cycle nothing starts"
    );
    // Off a cycle, a binding declaring none with one recorded.
    let off = |first: Option<&str>| {
        let mut later = instance("later", "Take", &[("seed", "src")]);
        later.bindings[0].first = first.map(str::to_owned);
        definition(
            vec![
                node_type("Src", &[], "note"),
                node_type("Take", &[("seed", "note")], "note"),
            ],
            vec![instance("src", "Src", &[]), later],
            &["later"],
        )
    };
    let declaring = off(Some("first"));
    let mut source = IdSource::new();
    let mut run = Run::<()>::start(&declaring, Arguments::new(), 10, &mut source).expect("starts");
    let _ = run.step();
    let taken = run.record(&source);
    assert!(Run::<()>::resume(&declaring, &taken).is_ok());
    assert_eq!(
        refused(&off(None), &taken),
        ResumeRefusal::FirstDiffers {
            instance: "later".to_owned(),
            parameter: "seed".to_owned(),
        }
    );

    // The record holding another text for it, another type, or no first
    // context at all.
    assert!(record.contains("text = \"first\""), "{record}");
    assert_eq!(
        refused(
            &workflow,
            &record.replacen("text = \"first\"", "text = \"firsts\"", 1)
        ),
        differs()
    );
    let typed = record.replacen(
        "type = \"note\"\ntext = \"first\"",
        "type = \"other\"\ntext = \"first\"",
        1,
    );
    assert_ne!(typed, record);
    assert_eq!(refused(&workflow, &typed), differs());
    let at = record.find("[[first]]").expect("written");
    let end = record[at..]
        .find("\n\n")
        .map_or(record.len(), |end| at + end + 2);
    let dropped = format!("{}{}", &record[..at], &record[end..]);
    assert!(!dropped.contains("[[first]]"), "{dropped}");
    assert!(matches!(
        Run::<()>::resume(&workflow, &dropped),
        Err(ResumeRefusal::FirstDiffers { .. }) | Err(ResumeRefusal::Unreadable(_))
    ));

    // The control: the same record resumes against the same workflow.
    assert!(Run::<()>::resume(&workflow, &record).is_ok());
}

#[cfg(test)]
#[test]
fn start_refusal_carried() {
    let workflow = chain(3);
    let (record, _) = two_of_three(&workflow);
    let argument = || {
        let (resumed, _) = Run::<()>::resume(&workflow, &record).expect("the control resumes");
        resumed.recorded().arguments.clone()
    };

    // A wiring defect: a binding to an instance the workflow does not have.
    let mut defective = chain(3);
    defective.instances[2].bindings[0].source = "nowhere".to_owned();
    let started = Run::<()>::start(&defective, argument(), 5, &mut IdSource::new()).err();
    assert!(matches!(started, Some(StartRefusal::Wiring(_))));
    assert_eq!(
        Run::<()>::resume(&defective, &record).err(),
        started.map(ResumeRefusal::Start)
    );

    // A parameter nothing binds that the recorded argument does not fill.
    let mut renamed = chain(3);
    renamed.node_types[0].required[0].name = "prompt".to_owned();
    let started = Run::<()>::start(&renamed, argument(), 5, &mut IdSource::new()).err();
    assert!(matches!(started, Some(StartRefusal::Signature(_))));
    assert_eq!(
        Run::<()>::resume(&renamed, &record).err(),
        started.map(ResumeRefusal::Start)
    );
}

#[cfg(test)]
#[test]
fn unreadable_refused() {
    let workflow = chain(3);
    let (record, _) = two_of_three(&workflow);
    // Identifiers: the argument 0 and a dropped context 1, then for each of the
    // two outputs a word and the output composed of its input, the word and its
    // input again - 2 and 3, then 4 and 5. The source stands at 6.
    assert!(
        Run::<()>::resume(&workflow, &record).is_ok(),
        "the control resumes"
    );
    let damaged = |from: &str, to: &str| {
        assert!(record.contains(from), "{from:?} is in the record");
        fault(Run::<()>::resume(&workflow, &record.replacen(from, to, 1)))
    };
    let key = |parts: &[&str]| owned(parts);
    let line_of = |text: &str, needle: &str| {
        text.lines()
            .position(|line| line.contains(needle))
            .expect("present")
            + 1
    };

    let not_toml = fault(Run::<()>::resume(&workflow, "version = \"2\"\nbudget = \n"));
    assert!(
        matches!(not_toml.kind(), RecordFaultKind::Syntax { .. }),
        "{not_toml}"
    );
    assert_eq!(not_toml.line(), 2);

    assert_eq!(
        damaged(&version_line(VERSION), &version_line(&version_from(1))).kind(),
        &RecordFaultKind::Version {
            found: version_from(1)
        }
    );
    assert_eq!(
        damaged("spent = \"2\"\n", "").kind(),
        &RecordFaultKind::MissingKey {
            key: key(&["spent"])
        }
    );
    assert_eq!(
        damaged("spent = \"2\"\n", "spent = \"2\"\nextra = \"x\"\n").kind(),
        &RecordFaultKind::UnexpectedKey {
            key: key(&["extra"])
        }
    );
    assert_eq!(
        damaged("budget = \"5\"", "budget = 5").kind(),
        &RecordFaultKind::WrongType {
            key: key(&["budget"]),
            expected: "string",
            found: "integer"
        }
    );
    assert_eq!(
        damaged("[context.3]", "[context.03]").kind(),
        &RecordFaultKind::NotANumber {
            key: key(&["context", "03"]),
            found: "03".to_owned()
        }
    );
    assert_eq!(
        damaged(
            "parts = [\"3\", \"4\", \"3\"]",
            "parts = [\"3\", \"9\", \"3\"]"
        )
        .kind(),
        &RecordFaultKind::UnknownContext {
            key: key(&["context", "5", "parts", "1"]),
            id: 9
        }
    );
    // 3 made of 5, which is made of 3.
    let circle = damaged("parts = [\"0\", \"2\", \"0\"]", "parts = [\"5\"]");
    assert!(
        matches!(circle.kind(), RecordFaultKind::ComposedOfItself { .. }),
        "{circle}"
    );
    let at_source = damaged("source = \"6\"", "source = \"5\"");
    assert_eq!(
        at_source.kind(),
        &RecordFaultKind::NotIssued {
            key: key(&["context", "5"])
        }
    );
    assert_eq!(at_source.line(), line_of(&record, "[context.5]"));

    // A context nothing reaches: the dropped one, written in as if held.
    let stray = damaged(
        "[context.2]",
        "[context.1]\ntype = \"note\"\ntext = \"dropped\"\n\n[context.2]",
    );
    assert_eq!(
        stray.kind(),
        &RecordFaultKind::HeldByNothing {
            key: key(&["context", "1"])
        }
    );
}

#[cfg(test)]
#[test]
fn identifiers_only_with_a_source() {
    let workflow = chain(2);
    let mut source = IdSource::new();
    let argument = note(&mut source, "hello");
    let _ = note(&mut source, "dropped");
    let run = Run::<()>::start(
        &workflow,
        Arguments::new().supply("n0", "input", argument),
        3,
        &mut source,
    )
    .expect("starts");
    let record = run.record(&source);
    assert!(record.contains("source = \"2\""));

    // The argument moved to identifier 1, beside a source standing at 0: one
    // past it.
    let behind = record
        .replace("[context.0]", "[context.1]")
        .replace("context = \"0\"", "context = \"1\"");
    let behind = behind.replace("source = \"2\"", "source = \"0\"");
    assert_eq!(
        fault(Run::<()>::resume(&workflow, &behind)).kind(),
        &RecordFaultKind::NotIssued {
            key: owned(&["context", "1"])
        }
    );

    // The highest identifier there is, beside a source that has issued them
    // all: it resumes, and the source issues nothing.
    let highest = u64::MAX.to_string();
    let last = record
        .replace("[context.0]", &format!("[context.{highest}]"))
        .replace("context = \"0\"", &format!("context = \"{highest}\""))
        .replace("source = \"2\"", "source = \"exhausted\"");
    let (resumed, mut again) = Run::<()>::resume(&workflow, &last).expect("resumes");
    assert!(
        resumed
            .recorded()
            .held
            .iter()
            .flat_map(|held| held.keys())
            .any(|id| id.value() == u64::MAX)
    );
    assert_eq!(again.issue(), Err(crate::SourceExhausted));
}

// --- calls and exchanges -------------------------------------------------------

/// A workflow of instances that may each call `lookup`, which takes one `query`,
/// the last designated.
#[cfg(test)]
fn asking(instances: usize) -> WorkflowDefinition {
    let types = vec![
        node_type("ask", &[], "note"),
        node_type("lookup", &[("query", "note")], "note"),
    ];
    let names: Vec<String> = (0..instances).map(|n| format!("a{n}")).collect();
    let nodes = names
        .iter()
        .map(|name| instance(name, "ask", &[]).with_calls(&["lookup"]))
        .collect();
    definition(types, nodes, &[names.last().expect("one at least")])
}

/// The events of a record's text, read as TOML rather than resumed.
#[cfg(test)]
fn events_of(text: &str) -> Vec<Table> {
    let record: DocumentMut = text.parse().expect("a record is TOML");
    record["event"]
        .as_array_of_tables()
        .expect("events")
        .iter()
        .cloned()
        .collect()
}

#[cfg(test)]
#[test]
fn tokens_kept() {
    let workflow = asking(1);
    let mut source = IdSource::new();
    let mut run = Run::<()>::start(&workflow, Arguments::new(), 10, &mut source).expect("sound");
    let Step::Activate(_) = run.step() else {
        panic!("the asker is offered")
    };
    let taken = Tokens {
        input: 120_000_000_000,
        output: 34,
    };
    let first = Exchange::new(note(&mut source, "prompt"), note(&mut source, "first"))
        .by("worker")
        .answered_by("steps")
        .taking(taken);
    run.exchange(first).expect("a priced exchange");
    let second = Exchange::new(note(&mut source, "again"), note(&mut source, "second"))
        .by("judge")
        .answered_by("steps");
    run.exchange(second).expect("an exchange with no tokens");
    run.exchange(Exchange::new(
        note(&mut source, "bare"),
        note(&mut source, "third"),
    ))
    .expect("an exchange with neither");

    let text = run.record(&source);
    let events = events_of(&text);
    let first = &events[0]["exchange"];
    assert_eq!(first["role"].as_str(), Some("worker"));
    let written: Vec<&str> = first["tokens"]
        .as_array()
        .expect("tokens")
        .iter()
        .filter_map(|count| count.as_str())
        .collect();
    assert_eq!(written, ["120000000000", "34"]);
    assert!(events[1]["exchange"].get("tokens").is_none());
    assert!(events[2]["exchange"].get("role").is_none());

    assert_eq!(
        tokens_in(&text),
        Ok(vec![
            ("steps".to_owned(), Some(taken)),
            ("steps".to_owned(), None)
        ])
    );
    let (resumed, _) = Run::<()>::resume(&workflow, &text).expect("the record resumes");
    let kept: Vec<(Option<&str>, Option<Tokens>)> = resumed
        .exchanges()
        .iter()
        .map(|exchange| (exchange.role(), exchange.tokens()))
        .collect();
    assert_eq!(
        kept,
        [
            (Some("worker"), Some(taken)),
            (Some("judge"), None),
            (None, None)
        ]
    );

    let one = text.replace("\"120000000000\", \"34\"", "\"34\"");
    assert!(matches!(
        fault(Run::<()>::resume(&workflow, &one)).kind(),
        RecordFaultKind::WrongType { .. }
    ));
}

#[cfg(test)]
#[test]
fn model_kept() {
    let workflow = asking(1);
    let mut source = IdSource::new();
    let mut run = Run::<()>::start(&workflow, Arguments::new(), 10, &mut source).expect("sound");
    let Step::Activate(_) = run.step() else {
        panic!("the asker is offered")
    };
    let taken = Tokens {
        input: 70_024,
        output: 12,
    };
    let long = Exchange::new(note(&mut source, "prompt"), note(&mut source, "long"))
        .by("worker")
        .outgrowing("steps")
        .answered_by("long")
        .taking(taken);
    run.exchange(long)
        .expect("an exchange the second model answered");
    let unnamed = Exchange::new(note(&mut source, "again"), note(&mut source, "unnamed"))
        .by("worker")
        .taking(taken);
    run.exchange(unnamed).expect("an exchange naming no model");

    let text = run.record(&source);
    let events = events_of(&text);
    assert_eq!(events[0]["exchange"]["role"].as_str(), Some("worker"));
    assert_eq!(events[0]["exchange"]["model"].as_str(), Some("long"));
    assert!(events[1]["exchange"].get("model").is_none());
    let outgrown: Vec<&str> = events[0]["exchange"]["outgrown"]
        .as_array()
        .expect("the models that refused")
        .iter()
        .filter_map(|model| model.as_str())
        .collect();
    assert_eq!(outgrown, ["steps"]);
    assert!(events[1]["exchange"].get("outgrown").is_none());
    assert_eq!(
        tokens_in(&text),
        Ok(vec![
            ("steps".to_owned(), None),
            ("long".to_owned(), Some(taken))
        ])
    );

    let (resumed, _) = Run::<()>::resume(&workflow, &text).expect("the record resumes");
    assert_eq!(resumed.exchanges()[0].outgrown(), ["steps"]);
    let kept: Vec<(Option<&str>, Option<&str>)> = resumed
        .exchanges()
        .iter()
        .map(|exchange| (exchange.role(), exchange.model()))
        .collect();
    assert_eq!(
        kept,
        [(Some("worker"), Some("long")), (Some("worker"), None)]
    );

    let numbered = text.replace("model = \"long\"", "model = 2");
    assert!(matches!(
        fault(Run::<()>::resume(&workflow, &numbered)).kind(),
        RecordFaultKind::WrongType { .. }
    ));
    let unlisted = text.replace("outgrown = [\"steps\"]", "outgrown = \"steps\"");
    assert_ne!(unlisted, text, "the outgrown models are written as a list");
    assert!(matches!(
        fault(Run::<()>::resume(&workflow, &unlisted)).kind(),
        RecordFaultKind::WrongType { .. }
    ));
    let older = text.replacen(&version_line(VERSION), &version_line(&version_from(-1)), 1);
    assert!(matches!(
        fault(Run::<()>::resume(&workflow, &older)).kind(),
        RecordFaultKind::Version { .. }
    ));
}

#[cfg(test)]
#[test]
fn holds_exchanges() {
    let workflow = asking(1);
    let mut source = IdSource::new();
    let mut run = Run::<()>::start(&workflow, Arguments::new(), 10, &mut source).expect("sound");
    let Step::Activate(_) = run.step() else {
        panic!("the asker is offered")
    };

    // An answer that made no call, then a window composing the first exchange
    // and an answer making three calls under three providers' identifiers.
    let prompt = note(&mut source, "prompt");
    let first = note(&mut source, "first");
    run.exchange(Exchange::new(prompt.clone(), first.clone()))
        .expect("an exchange that made no call");
    let window = Context::compose(&mut source, context_type("note"), [&prompt, &first], "")
        .expect("a fresh source issues");
    let offer = note(&mut source, "lookup");
    let long = "9f".repeat(16);
    let ids = ["call_7", "toolu_7", long.as_str()];
    let mut exchange =
        Exchange::new(window.clone(), note(&mut source, "calls")).offering(vec![offer.clone()]);
    let calls: Vec<Call> = ids
        .iter()
        .map(|&id| Call::new(id, "lookup").input("query", note(&mut source, id)))
        .collect();
    for call in &calls {
        exchange = exchange.calling(call.clone());
    }
    run.exchange(exchange)
        .expect("an exchange that made three calls");
    for (call, id) in calls.into_iter().zip(ids) {
        run.call(call).expect("declared");
        let Step::Activate(called) = run.step() else {
            panic!("the call is offered")
        };
        assert_eq!(called.call(), Some(id));
        run.produced(note(&mut source, "found"))
            .expect("lookup's output");
    }

    let text = run.record(&source);
    let record: DocumentMut = text.parse().expect("a record is TOML");
    assert_eq!(record["version"].as_str(), Some(VERSION));
    let events = events_of(&text);
    let kinds: Vec<&str> = events
        .iter()
        .map(|event| {
            ["exchange", "call", "output"]
                .into_iter()
                .find(|kind| event.contains_key(kind))
                .expect("one kind each")
        })
        .collect();
    assert_eq!(
        kinds,
        [
            "exchange", "exchange", "call", "output", "call", "output", "call", "output"
        ]
    );

    let id = |context: &Context| context.id().value().to_string();
    let second = &events[1]["exchange"];
    assert_eq!(second["window"].as_str(), Some(id(&window).as_str()));
    let calls: Vec<(&str, &str)> = second["calls"]
        .as_array()
        .expect("calls")
        .iter()
        .filter_map(|call| call.as_inline_table())
        .map(|call| {
            (
                call["id"].as_str().expect("an identifier"),
                call["node_type"].as_str().expect("a node type"),
            )
        })
        .collect();
    let expected: Vec<(&str, &str)> = ids.iter().map(|&id| (id, "lookup")).collect();
    assert_eq!(
        calls, expected,
        "each call whole, its identifier as the provider gave it"
    );
    let offered: Vec<&str> = second["offer"]
        .as_array()
        .expect("an offer")
        .iter()
        .filter_map(|offered| offered.as_str())
        .collect();
    assert_eq!(offered, [id(&offer).as_str()]);
    for (event, id) in [
        (&events[2], "call_7"),
        (&events[4], "toolu_7"),
        (&events[6], long.as_str()),
    ] {
        assert_eq!(event["call"]["id"].as_str(), Some(id));
        assert_eq!(event["call"]["node_type"].as_str(), Some("lookup"));
    }
    for (event, id) in [
        (&events[3], "call_7"),
        (&events[5], "toolu_7"),
        (&events[7], long.as_str()),
    ] {
        assert_eq!(event["performing"].as_str(), Some(id));
    }

    // The window is its parts, not its rendering.
    let written = &record["context"][id(&window).as_str()];
    assert!(written.get("text").is_none(), "{written}");
    let parts: Vec<&str> = written["parts"]
        .as_array()
        .expect("parts")
        .iter()
        .filter_map(|part| part.as_str())
        .collect();
    assert_eq!(parts, [id(&prompt).as_str(), id(&first).as_str()]);
}

#[cfg(test)]
#[test]
fn version_one_refused() {
    // A record of version 1, as it was written before exchanges existed.
    let written = "version = \"1\"\nbudget = \"5\"\nspent = \"1\"\nsource = \"1\"\n\n\
                   [[argument]]\ninstance = \"n0\"\nparameter = \"input\"\ncontext = \"0\"\n\n\
                   [context.0]\ntype = \"note\"\ntext = \"hello\"\n";
    let refused = fault(Run::<()>::resume(&chain(2), written));
    assert_eq!(
        refused.kind(),
        &RecordFaultKind::Version {
            found: "1".to_owned()
        }
    );
    assert_eq!((refused.line(), refused.column()), (1, 11));

    // A record of version 2, as it was written before a binding declared its
    // first context, refused alike.
    let refused = fault(Run::<()>::resume(
        &chain(2),
        &written.replacen("\"1\"", "\"2\"", 1),
    ));
    assert_eq!(
        refused.kind(),
        &RecordFaultKind::Version {
            found: "2".to_owned()
        }
    );
}

#[cfg(test)]
#[test]
fn undeclared_call_refused() {
    let workflow = asking(1);
    let mut source = IdSource::new();
    let mut run = Run::<()>::start(&workflow, Arguments::new(), 10, &mut source).expect("sound");
    let Step::Activate(_) = run.step() else {
        panic!("the asker is offered")
    };
    let query = note(&mut source, "q");
    let call = Call::new("call_1", "lookup").input("query", query);
    run.exchange(
        Exchange::new(note(&mut source, "window"), note(&mut source, "answer"))
            .calling(call.clone()),
    )
    .expect("held");
    run.call(call).expect("declared");
    let Step::Activate(_) = run.step() else {
        panic!("the call is offered")
    };
    // Taken while the called node type is outstanding - performed by a person,
    // say - so its output is nowhere in the record.
    let record = run.record(&source);

    let mut undeclaring = workflow.clone();
    undeclaring.instances[0].calls.clear();
    match Run::<()>::resume(&undeclaring, &record) {
        Err(ResumeRefusal::CallRefused {
            instance,
            call,
            refusal,
        }) => {
            assert_eq!((instance.as_str(), call.as_str()), ("a0", "call_1"));
            assert_eq!(
                refusal,
                CallRefusal::Undeclared {
                    instance: "a0".to_owned(),
                    node_type: "lookup".to_owned(),
                }
            );
        }
        Err(other) => panic!("expected the call refused, got {other:?}"),
        Ok(_) => panic!("expected the call refused, and it resumed"),
    }

    // Against the workflow unchanged it resumes with the call outstanding,
    // counted once.
    let (mut resumed, _) = Run::<()>::resume(&workflow, &record).expect("resumes");
    assert_eq!(resumed.recorded().spent, 2);
    let Step::Activate(called) = resumed.step() else {
        panic!("the call is offered again")
    };
    assert_eq!((called.instance(), called.call()), ("a0", Some("call_1")));
    assert_eq!(resumed.recorded().spent, 2, "not counted again");
}

#[cfg(test)]
proptest! {
    /// For any run whose instances exchange and call - some calls exchanging in
    /// turn - resumed from every record it can be written as, the resumed run
    /// holds the same exchanges with the same activations in the same order: it
    /// is written again as the same text, byte for byte, and its outstanding
    /// activation holds the exchanges the recorded one held.
    #[test]
    fn exchanges_kept(
        plans in proptest::collection::vec(
            proptest::collection::vec((0..3usize, any::<bool>()), 0..=3),
            1..=2,
        ),
    ) {
        let workflow = asking(plans.len());
        let mut source = IdSource::new();
        let mut run = Run::<()>::start(&workflow, Arguments::new(), 50, &mut source).expect("sound");
        let mut records = Vec::new();
        let mut windows = Vec::new();

        let take = |run: &Run<'_, ()>, source: &IdSource| {
            let held: Vec<u64> = run.exchanges().iter().map(|e| e.window().id().value()).collect();
            (run.record(source), held)
        };
        records.push(take(&run, &source));
        for (instance, plan) in plans.iter().enumerate() {
            let Step::Activate(activation) = run.step() else {
                return Err(TestCaseError::fail("each instance is offered"));
            };
            prop_assert_eq!(activation.instance(), format!("a{instance}"));
            for (exchange, &(calls, callee_exchanges)) in plan.iter().enumerate() {
                let window = note(&mut source, "window");
                windows.push(window.clone());
                let mut made = Exchange::new(window, note(&mut source, "answer"));
                let calls: Vec<Call> = (0..calls)
                    .map(|call| {
                        let id = format!("a{instance}-{exchange}-{call}");
                        let query = note(&mut source, &id);
                        Call::new(&id, "lookup").input("query", query)
                    })
                    .collect();
                for call in &calls {
                    made = made.calling(call.clone());
                }
                run.exchange(made).expect("held");
                records.push(take(&run, &source));
                for call in calls {
                    run.call(call).expect("declared");
                    records.push(take(&run, &source));
                    let Step::Activate(_) = run.step() else {
                        return Err(TestCaseError::fail("the call is offered"));
                    };
                    records.push(take(&run, &source));
                    if callee_exchanges {
                        run.exchange(Exchange::new(note(&mut source, "w"), note(&mut source, "a")))
                            .expect("the callee's own");
                        records.push(take(&run, &source));
                    }
                    run.produced(note(&mut source, "found")).expect("lookup's output");
                    records.push(take(&run, &source));
                }
            }
            run.produced(note(&mut source, "output")).expect("the instance's output");
            records.push(take(&run, &source));
        }

        for (record, held) in &records {
            let (resumed, again) = Run::<()>::resume(&workflow, record)
                .map_err(|refused| TestCaseError::fail(format!("{refused}\n{record}")))?;
            prop_assert_eq!(&resumed.record(&again), record);
            let resumed_held: Vec<u64> = resumed.exchanges().iter().map(|e| e.window().id().value()).collect();
            prop_assert_eq!(&resumed_held, held);
        }
    }
}

/// Each refused call of `exchange`: its identifier, its node type, and its
/// arguments' and its answer's identifiers and renderings.
#[cfg(test)]
fn refused_of(exchange: &Exchange) -> Vec<[String; 6]> {
    exchange
        .refused()
        .iter()
        .map(|refused| {
            [
                refused.id().to_owned(),
                refused.node_type().to_owned(),
                refused.arguments().id().value().to_string(),
                refused.arguments().render().into_owned(),
                refused.answer().id().value().to_string(),
                refused.answer().render().into_owned(),
            ]
        })
        .collect()
}

#[cfg(test)]
proptest! {
    /// For any exchanges an activation makes, each with any number of refused
    /// calls whose arguments and answers are any text, the record resumes a run
    /// holding each refused call with its exchange, in order, with the same
    /// identifier, node type, arguments and answer, and is written again as the
    /// same text; a record of version 4 is refused naming its version.
    #[test]
    fn refused_calls_kept(
        exchanges in proptest::collection::vec(
            proptest::collection::vec((awkward_text(), awkward_text()), 0..=3),
            1..=3,
        ),
    ) {
        let workflow = asking(1);
        let mut source = IdSource::new();
        let mut run = Run::<()>::start(&workflow, Arguments::new(), 10, &mut source).expect("sound");
        let Step::Activate(_) = run.step() else {
            return Err(TestCaseError::fail("the asker is offered"));
        };
        let mut expected = Vec::new();
        for (exchange, refused) in exchanges.iter().enumerate() {
            let mut made = Exchange::new(note(&mut source, "window"), note(&mut source, "answer"));
            for (call, (arguments, answer)) in refused.iter().enumerate() {
                let id = format!("call_{exchange}_{call}");
                let refused = RefusedCall::new(
                    &id,
                    "bash",
                    note(&mut source, arguments),
                    note(&mut source, answer),
                );
                made = made.refusing(refused);
            }
            run.exchange(made).expect("held");
        }
        for exchange in run.exchanges() {
            expected.push(refused_of(exchange));
        }
        let record = run.record(&source);

        let (resumed, _) = Run::<()>::resume(&workflow, &record).expect("resumes");
        let kept: Vec<_> = resumed.exchanges().iter().map(refused_of).collect();
        prop_assert_eq!(&kept, &expected);
        let (again, source_again) = Run::<()>::resume(&workflow, &record).expect("resumes");
        prop_assert_eq!(again.record(&source_again), record.clone(), "written again byte for byte");

        prop_assert!(record.contains(&version_line(VERSION)), "the record says its version");
        let older = record.replacen(&version_line(VERSION), &version_line(&version_from(-1)), 1);
        let refused = fault(Run::<()>::resume(&workflow, &older));
        prop_assert_eq!(
            refused.kind(),
            &RecordFaultKind::Version { found: version_from(-1) }
        );
    }
}

/// A run of `chain(3)` whose `n0` reported two activations spent elsewhere,
/// at a place with a space and a slash in it, and then produced; the record
/// taken while `n0` was still outstanding, the record taken after, and the
/// source.
#[cfg(test)]
fn spent_elsewhere(workflow: &WorkflowDefinition) -> (String, String, IdSource) {
    let mut source = IdSource::new();
    let argument = note(&mut source, "hello");
    let mut run = Run::<()>::start(
        workflow,
        Arguments::new().supply("n0", "input", argument),
        10,
        &mut source,
    )
    .expect("a sound chain starts");
    let Step::Activate(activation) = run.step() else {
        panic!("a chain offers its first")
    };
    run.spent_elsewhere(2, "run.toml.invoked/1-n0 here.toml")
        .expect("outstanding");
    let during = run.record(&source);
    let output = answer(&mut source, &activation);
    run.produced(output).expect("accepted");
    (during, run.record(&source), source)
}

#[cfg(test)]
#[test]
fn elsewhere_replayed() {
    let workflow = chain(3);
    let (during, after, _) = spent_elsewhere(&workflow);
    assert!(after.contains(&version_line(VERSION)));
    assert!(
        after.contains("run.toml.invoked/1-n0 here.toml"),
        "the place is written: {after}"
    );

    // Taken after the output: written again the same, and the next activation
    // numbered past the spending, as the original's was.
    let (mut resumed, source) = Run::<()>::resume(&workflow, &after).expect("resumes");
    assert_eq!(
        resumed.record(&source),
        after,
        "written again byte for byte"
    );
    let Step::Activate(next) = resumed.step() else {
        panic!("n1 is offered")
    };
    assert_eq!((next.instance(), next.number()), ("n1", 4));

    // Taken while the activation it was spent for was outstanding: that
    // activation is offered again, the spending counted once.
    let (mut resumed, source) = Run::<()>::resume(&workflow, &during).expect("resumes");
    assert_eq!(
        resumed.record(&source),
        during,
        "written again byte for byte"
    );
    assert_eq!(resumed.recorded().spent, 3);
    let Step::Activate(again) = resumed.step() else {
        panic!("n0 is offered again")
    };
    assert_eq!((again.instance(), again.number()), ("n0", 1));
    assert_eq!(resumed.recorded().spent, 3, "not counted twice");

    // A call accepted and not yet offered when the record was taken is numbered
    // on resume as it would have been, and spending for a call's activation is
    // replayed in that activation.
    let calling = asking(1);
    let mut source = IdSource::new();
    let mut run = Run::<()>::start(&calling, Arguments::new(), 10, &mut source).expect("sound");
    let Step::Activate(_) = run.step() else {
        panic!("the asker is offered")
    };
    let query = note(&mut source, "query");
    run.call(Call::new("call_1", "lookup").input("query", query))
        .expect("declared");
    let pending = run.record(&source);
    let (mut resumed, _) = Run::<()>::resume(&calling, &pending).expect("resumes");
    let Step::Activate(called) = resumed.step() else {
        panic!("the call is offered")
    };
    let Step::Activate(original) = run.step() else {
        panic!("the call is offered")
    };
    assert_eq!(
        (called.call(), called.number()),
        (original.call(), original.number())
    );
    assert_eq!(called.number(), 2);
    run.spent_elsewhere(4, "for the call").expect("outstanding");
    run.produced(note(&mut source, "found"))
        .expect("lookup's output");
    let answered = run.record(&source);
    assert!(answered.contains("performing = \"call_1\""), "{answered}");
    let (mut resumed, again_source) = Run::<()>::resume(&calling, &answered).expect("resumes");
    assert_eq!(resumed.record(&again_source), answered);
    assert_eq!(resumed.recorded().spent, 6);
    let Step::Activate(caller) = resumed.step() else {
        panic!("the asker is outstanding again")
    };
    assert_eq!((caller.call(), caller.number()), (None, 1));
}

#[cfg(test)]
#[test]
fn elsewhere_out_of_place_refused() {
    let workflow = chain(3);
    let (_, after, _) = spent_elsewhere(&workflow);

    // Spending recorded for an instance the run does not have outstanding then.
    let moved = "instance = \"n0\"\nelsewhere";
    assert!(after.contains(moved), "{after}");
    let misplaced = after.replacen(moved, "instance = \"n1\"\nelsewhere", 1);
    match Run::<()>::resume(&workflow, &misplaced) {
        Err(ResumeRefusal::Diverged {
            report,
            instance,
            divergence,
        }) => {
            assert_eq!((report, instance.as_str()), (0, "n1"));
            assert_eq!(
                divergence,
                Divergence::OtherOffered {
                    offered: "n0".to_owned()
                }
            );
        }
        other => panic!("expected a divergence, got {other:?}"),
    }

    // A spent count leaving out what was spent elsewhere.
    assert!(after.contains("spent = \"3\""), "{after}");
    let short = after.replacen("spent = \"3\"", "spent = \"1\"", 1);
    match Run::<()>::resume(&workflow, &short) {
        Err(ResumeRefusal::SpentDisagrees { spent, reports }) => {
            assert_eq!((spent, reports), (1, 1));
        }
        other => panic!("expected the count to disagree, got {other:?}"),
    }

    // An earlier version is refused.
    let older = after.replacen(&version_line(VERSION), &version_line(&version_from(-1)), 1);
    assert_eq!(
        fault(Run::<()>::resume(&workflow, &older)).kind(),
        &RecordFaultKind::Version {
            found: version_from(-1)
        }
    );
}

/// A run of `asking(1)` whose asker made one exchange, reasoning `reasoning`
/// and taking `milliseconds`, written down, with the workflow it is a run of.
#[cfg(test)]
fn reasoned(reasoning: &str, milliseconds: u64) -> (WorkflowDefinition, String) {
    let workflow = asking(1);
    let mut source = IdSource::new();
    let mut run = Run::<()>::start(&workflow, Arguments::new(), 10, &mut source).expect("sound");
    let Step::Activate(_) = run.step() else {
        panic!("the asker is offered")
    };
    let exchange = Exchange::new(note(&mut source, "prompt"), note(&mut source, "YES"))
        .lasting(milliseconds)
        .thinking(reasoning);
    run.exchange(exchange).expect("held");
    let text = run.record(&source);
    (workflow, text)
}

#[cfg(test)]
#[test]
fn reasoning_and_time_kept() {
    let workflow = asking(1);
    let mut source = IdSource::new();
    let mut run = Run::<()>::start(&workflow, Arguments::new(), 10, &mut source).expect("sound");
    let Step::Activate(_) = run.step() else {
        panic!("the asker is offered")
    };
    let thought = "First, what is asked.\n\nThen \"why\", argued both ways.\n";
    let timed = Exchange::new(note(&mut source, "prompt"), note(&mut source, "YES"))
        .by("worker")
        .answered_by("steps")
        .taking(Tokens {
            input: 403,
            output: 308,
        })
        .lasting(5_495)
        .thinking(thought);
    run.exchange(timed).expect("an exchange reasoned and timed");
    let quick = Exchange::new(note(&mut source, "again"), note(&mut source, "NO")).lasting(0);
    run.exchange(quick).expect("an exchange timed at nothing");
    let bare = Exchange::new(note(&mut source, "bare"), note(&mut source, "maybe"));
    run.exchange(bare).expect("an exchange with neither");

    let text = run.record(&source);
    let events = events_of(&text);
    let first = &events[0]["exchange"];
    assert_eq!(first["reasoning"].as_str(), Some(thought));
    assert_eq!(first["milliseconds"].as_str(), Some("5495"));
    assert_eq!(first["tokens"][0].as_str(), Some("403"), "tokens stay");
    assert!(
        text.contains("First, what is asked.\n\nThen"),
        "the reasoning written as its lines: {text}"
    );
    assert_eq!(events[1]["exchange"]["milliseconds"].as_str(), Some("0"));
    assert!(events[1]["exchange"].get("reasoning").is_none());
    assert!(events[2]["exchange"].get("milliseconds").is_none());
    assert!(events[2]["exchange"].get("reasoning").is_none());

    let (resumed, again) = Run::<()>::resume(&workflow, &text).expect("the record resumes");
    let kept: Vec<(Option<&str>, Option<u64>)> = resumed
        .exchanges()
        .iter()
        .map(|exchange| (exchange.reasoning(), exchange.milliseconds()))
        .collect();
    assert_eq!(
        kept,
        [(Some(thought), Some(5_495)), (None, Some(0)), (None, None)]
    );
    assert_eq!(resumed.record(&again), text, "written again byte for byte");
}

#[cfg(test)]
#[test]
fn malformed_reasoning_and_time_refused() {
    let (workflow, text) = reasoned("Because.", 1_500);
    assert!(
        Run::<()>::resume(&workflow, &text).is_ok(),
        "the control resumes"
    );
    let damaged = |from: &str, to: &str| {
        assert!(text.contains(from), "{from:?} is in the record");
        let changed = text.replacen(from, to, 1);
        let refused = fault(Run::<()>::resume(&workflow, &changed));
        (refused, changed)
    };
    let key = |last: &str| owned(&["event", "0", "exchange", last]);
    let place = |text: &str, needle: &str| {
        let (line, written) = text
            .lines()
            .enumerate()
            .find(|(_, line)| line.contains(needle))
            .expect("present");
        let before = &written[..written.find(needle).expect("present")];
        (
            line + 1,
            before.chars().count() + needle.chars().count() + 1,
        )
    };

    for found in ["1.5", "01", "-3", "18446744073709551616", ""] {
        let (refused, changed) = damaged(
            "milliseconds = \"1500\"",
            &format!("milliseconds = \"{found}\""),
        );
        assert_eq!(
            refused.kind(),
            &RecordFaultKind::NotANumber {
                key: key("milliseconds"),
                found: found.to_owned()
            }
        );
        assert_eq!(
            (refused.line(), refused.column()),
            place(&changed, "milliseconds = "),
            "{refused}"
        );
    }
    let (refused, _) = damaged("milliseconds = \"1500\"", "milliseconds = 1500");
    assert_eq!(
        refused.kind(),
        &RecordFaultKind::WrongType {
            key: key("milliseconds"),
            expected: "string",
            found: "integer"
        }
    );
    for (written, found) in [("5", "integer"), ("[\"a\"]", "array")] {
        let (refused, _) = damaged(
            "reasoning = \"Because.\"",
            &format!("reasoning = {written}"),
        );
        assert_eq!(
            refused.kind(),
            &RecordFaultKind::WrongType {
                key: key("reasoning"),
                expected: "string",
                found
            }
        );
    }
    let (refused, _) = damaged(
        "reasoning = \"Because.\"",
        "reasoning = \"Because.\", thinking = \"Because.\"",
    );
    assert_eq!(
        refused.kind(),
        &RecordFaultKind::UnexpectedKey {
            key: key("thinking")
        }
    );
    let (refused, _) = damaged(&version_line(VERSION), &version_line(&version_from(-1)));
    assert_eq!(
        refused.kind(),
        &RecordFaultKind::Version {
            found: version_from(-1)
        }
    );
}

#[cfg(test)]
proptest! {
    /// Any reasoning and any time come back from a record exactly as they
    /// were written.
    #[test]
    fn reasoning_kept_exactly(
        reasoning in awkward_text(),
        around in awkward_text(),
        milliseconds in any::<u64>(),
    ) {
        let reasoning = format!("{around}{reasoning}{around}");
        let (workflow, text) = reasoned(&reasoning, milliseconds);
        let (resumed, again) = Run::<()>::resume(&workflow, &text).expect("resumes");
        let exchange = &resumed.exchanges()[0];
        prop_assert_eq!(exchange.reasoning(), Some(reasoning.as_str()));
        prop_assert_eq!(exchange.milliseconds(), Some(milliseconds));
        prop_assert_eq!(resumed.record(&again), text, "written again byte for byte");
    }
}

// --- an instance run once for each part ----------------------------------------

/// `split` making a list of `item`s and `work`, designated, taking it part by
/// part.
#[cfg(test)]
fn each_flow() -> WorkflowDefinition {
    let types = vec![
        node_type("Src", &[], "item"),
        node_type("Work", &[("item", "item")], "done"),
    ];
    let instances = vec![
        instance("split", "Src", &[]),
        instance("work", "Work", &[("item", "split")]).each("item"),
    ];
    definition(types, instances, &["work"])
}

/// Drive a run of [`each_flow`] to its ending, `split` making three items, and
/// hand `each` a record before every step: how many activations of `work` it
/// performed and its result.
#[cfg(test)]
fn drive_each_flow(
    run: &mut Run<'_, ()>,
    source: &mut IdSource,
    each: &mut dyn FnMut(String),
) -> (usize, Context) {
    let mut performed = 0;
    loop {
        each(run.record(source));
        match run.step() {
            Step::Ended(crate::RunEnding::Completed(result)) => return (performed, result),
            Step::Ended(other) => panic!("the run completes: {other:?}"),
            Step::Gather(_) => run.gather(source).expect("a gathering is due"),
            Step::Activate(activation) => {
                let output = match activation.instance() {
                    "split" => {
                        let parts: Vec<Context> = (0..3)
                            .map(|k| {
                                Context::text(source, context_type("item"), format!("i{k}"))
                                    .expect("issues")
                            })
                            .collect();
                        Context::compose(source, context_type("item"), &parts, "; ")
                            .expect("issues")
                    }
                    _ => {
                        performed += 1;
                        Context::text(source, context_type("done"), "d").expect("issues")
                    }
                };
                run.produced(output).expect("declared");
            }
        }
    }
}

/// The record of [`each_flow`] run to completion, and its result.
#[cfg(test)]
fn each_flow_completed() -> (String, Context) {
    let workflow = each_flow();
    let mut source = IdSource::new();
    let mut run = Run::<()>::start(&workflow, Arguments::new(), None, &mut source).expect("sound");
    let (_, result) = drive_each_flow(&mut run, &mut source, &mut |_| {});
    (run.record(&source), result)
}

#[cfg(test)]
#[test]
fn gathering_recorded_and_resumed() {
    let workflow = each_flow();
    let mut source = IdSource::new();
    let mut run = Run::<()>::start(&workflow, Arguments::new(), None, &mut source).expect("sound");
    let mut records = Vec::new();
    let (performed, result) =
        drive_each_flow(&mut run, &mut source, &mut |record| records.push(record));
    assert_eq!(performed, 3);

    // The gathering is written as an event of its own naming the composition.
    let finished = run.record(&source);
    let document: toml_edit::DocumentMut = finished.parse().expect("TOML");
    let events = document["event"].as_array_of_tables().expect("events");
    let gathered: Vec<(&str, &str)> = events
        .iter()
        .filter_map(|event| {
            Some((
                event.get("instance")?.as_str()?,
                event.get("gathered")?.as_str()?,
            ))
        })
        .collect();
    let id = result.id().value().to_string();
    assert_eq!(gathered, [("work", id.as_str())]);

    // Resumed from every record: what is left is performed, never more, and a
    // record holding the gathering gives back the very composition.
    for record in &records {
        let done = record.matches("\noutput = ").count().saturating_sub(1);
        let (mut resumed, mut again) = Run::<()>::resume(&workflow, record)
            .unwrap_or_else(|refusal| panic!("{refusal}\n{record}"));
        let (rest, resumed_result) = drive_each_flow(&mut resumed, &mut again, &mut |_| {});
        assert_eq!(rest, 3 - done, "after {done} parts\n{record}");
        assert_eq!(resumed_result.parts().len(), 3);
        if record.contains("gathered = ") {
            assert_eq!(resumed_result.id(), result.id());
        }
    }
    let (mut resumed, _) = Run::<()>::resume(&workflow, &finished).expect("it resumes");
    assert!(
        matches!(resumed.step(), Step::Ended(crate::RunEnding::Completed(made)) if made.id() == result.id())
    );
}

#[cfg(test)]
#[test]
fn gathering_otherwise_refused() {
    let workflow = each_flow();
    let (record, result) = each_flow_completed();
    let id = result.id().value().to_string();
    let refused = |changed: &str| match Run::<()>::resume(&workflow, changed) {
        Err(ResumeRefusal::Diverged {
            report,
            instance,
            divergence,
        }) => (report, instance, divergence),
        other => panic!(
            "expected the record refused as diverged, got {:?}",
            other.map(|_| ())
        ),
    };

    // The composition's parts in another order, joined otherwise, or of
    // another type: not what the run gathers there, which is report 4.
    let document: toml_edit::DocumentMut = record.parse().expect("TOML");
    let parts = document["context"][id.as_str()]["parts"]
        .as_array()
        .expect("a composition's parts")
        .iter()
        .map(|part| part.as_str().expect("a number").to_owned())
        .collect::<Vec<_>>();
    let mut reordered = document.clone();
    let swapped: toml_edit::Array = [&parts[1], &parts[0], &parts[2]]
        .into_iter()
        .map(String::as_str)
        .collect();
    reordered["context"][id.as_str()]["parts"] = toml_edit::value(swapped);
    let mut joined = document.clone();
    joined["context"][id.as_str()]["separator"] = toml_edit::value(", ");
    let mut retyped = document.clone();
    retyped["context"][id.as_str()]["type"] = toml_edit::value("item");
    for changed in [reordered, joined, retyped] {
        assert_eq!(
            refused(&changed.to_string()),
            (4, "work".to_owned(), Divergence::GatheredOtherwise)
        );
    }

    // A gathering recorded where the run offers an activation: with the last
    // part's output taken out, the gathering stands where that part is offered.
    let mut events: Vec<&str> = record.split("[[event]]").collect();
    assert_eq!(events.len(), 6, "split, three parts and the gathering");
    events.remove(4);
    let early = events.join("[[event]]");
    assert_eq!(
        refused(&early),
        (
            3,
            "work".to_owned(),
            Divergence::OtherOffered {
                offered: "work".to_owned()
            }
        )
    );
    assert!(
        Divergence::GatheredOtherwise
            .to_string()
            .contains("gathers the outputs of its parts otherwise"),
    );
}

// --- an item's failure taken as its result -------------------------------------

/// [`each_flow`] with `work`'s binding taking a failed part as a `lost`, and `work` declaring a
/// call to `probe`.
#[cfg(test)]
fn failing_flow() -> WorkflowDefinition {
    let mut workflow = each_flow();
    workflow
        .node_types
        .push(node_type("probe", &[("query", "note")], "note"));
    let work = workflow.instances.remove(1);
    workflow
        .instances
        .push(work.failing("item", "lost").with_calls(&["probe"]));
    workflow
}

/// Drive a run of [`failing_flow`] to its ending, `split` making three items and the second
/// failing - beneath a call of `probe` when `called` - and hand `each` a record before every step
/// and after the failure: the items `work` was offered for, in order, and the result.
#[cfg(test)]
fn drive_failing_flow(
    run: &mut Run<'_, ()>,
    source: &mut IdSource,
    called: bool,
    each: &mut dyn FnMut(String),
) -> (Vec<String>, Context) {
    let mut offered = Vec::new();
    loop {
        each(run.record(source));
        match run.step() {
            Step::Ended(crate::RunEnding::Completed(result)) => return (offered, result),
            Step::Ended(other) => panic!("the run completes: {other:?}"),
            Step::Gather(_) => run.gather(source).expect("a gathering is due"),
            Step::Activate(activation) => match (activation.instance(), activation.call()) {
                ("split", _) => {
                    let parts: Vec<Context> = (0..3)
                        .map(|k| {
                            Context::text(source, context_type("item"), format!("i{k}"))
                                .expect("issues")
                        })
                        .collect();
                    let list = Context::compose(source, context_type("item"), &parts, "; ")
                        .expect("issues");
                    run.produced(list).expect("declared");
                }
                ("work", Some(_)) => {
                    // The call's own activation asks its model once before it fails.
                    let window = Context::text(source, context_type("note"), "w").expect("issues");
                    let answer = Context::text(source, context_type("note"), "a").expect("issues");
                    run.exchange(Exchange::new(window, answer))
                        .expect("held with the call's activation");
                    each(run.record(source));
                    run.fail_item("the probe broke", source)
                        .expect("the call's failure is the item's");
                    each(run.record(source));
                }
                ("work", None) => {
                    let item = activation.inputs()[0].1.render().into_owned();
                    offered.push(item.clone());
                    if item != "i1" {
                        let done =
                            Context::text(source, context_type("done"), "d").expect("issues");
                        run.produced(done).expect("declared");
                    } else if called {
                        let query =
                            Context::text(source, context_type("note"), "q").expect("issues");
                        run.call(Call::new("call_1", "probe").input("query", query))
                            .expect("declared");
                    } else {
                        run.fail_item("it broke", source)
                            .expect("work's binding takes its failures");
                        each(run.record(source));
                    }
                }
                (other, _) => panic!("{other} is not in the flow"),
            },
        }
    }
}

#[cfg(test)]
#[test]
fn item_failure_recorded_and_resumed() {
    let workflow = failing_flow();
    for called in [false, true] {
        let mut source = IdSource::new();
        let mut run =
            Run::<()>::start(&workflow, Arguments::new(), None, &mut source).expect("sound");
        let mut records = Vec::new();
        let (offered, result) = drive_failing_flow(&mut run, &mut source, called, &mut |record| {
            records.push(record)
        });
        assert_eq!(offered, ["i0", "i1", "i2"]);
        let failure = if called {
            "the probe broke"
        } else {
            "it broke"
        };
        let parts = result.parts();
        assert_eq!(
            (
                parts[1].declared_type().as_str(),
                parts[1].render().as_ref()
            ),
            ("lost", failure)
        );

        // The failure is an event of its own: the item's instance and inputs, the failure, and the
        // call it was performing, if any.
        let finished = run.record(&source);
        let document: toml_edit::DocumentMut = finished.parse().expect("TOML");
        let events = document["event"].as_array_of_tables().expect("events");
        let failed: Vec<(&str, Option<&str>, &str)> = events
            .iter()
            .filter_map(|event| {
                Some((
                    event.get("instance")?.as_str()?,
                    event.get("performing").and_then(|call| call.as_str()),
                    event.get("failed")?.as_str()?,
                ))
            })
            .collect();
        let id = parts[1].id().value().to_string();
        let performing = called.then_some("call_1");
        assert_eq!(failed, [("work", performing, id.as_str())], "{finished}");

        // Resumed from every record: an item whose failure is recorded is never offered again,
        // one whose failure is not yet recorded is worked again, and the result is the same.
        for record in &records {
            let (mut resumed, mut again) = Run::<()>::resume(&workflow, record)
                .unwrap_or_else(|refusal| panic!("{refusal}\n{record}"));
            let (rest, resumed_result) =
                drive_failing_flow(&mut resumed, &mut again, called, &mut |_| {});
            let failures = resumed
                .recorded()
                .log
                .iter()
                .filter(|event| matches!(event, crate::run::Event::Failed { .. }))
                .count();
            assert_eq!(failures, 1, "{record}");
            let recorded = record.contains("\nfailed = ");
            let pending = record.contains("\ncall = ");
            assert_eq!(
                rest.contains(&"i1".to_owned()),
                !recorded && !pending,
                "{rest:?}\n{record}"
            );
            let kinds: Vec<&str> = resumed_result
                .parts()
                .iter()
                .map(|part| part.declared_type().as_str())
                .collect();
            assert_eq!(kinds, ["done", "lost", "done"]);
            if recorded {
                let resumed_part = &resumed_result.parts()[1];
                assert_eq!(
                    (resumed_part.id().value().to_string(), resumed_part.render()),
                    (id.clone(), failure.into()),
                    "the recorded failure itself"
                );
            }
        }
    }
}

#[cfg(test)]
#[test]
fn item_failure_otherwise_refused() {
    let workflow = failing_flow();
    let mut source = IdSource::new();
    let mut run = Run::<()>::start(&workflow, Arguments::new(), None, &mut source).expect("sound");
    let (_, result) = drive_failing_flow(&mut run, &mut source, false, &mut |_| {});
    let record = run.record(&source);
    let id = result.parts()[1].id().value().to_string();
    let refused = |definition: &WorkflowDefinition, changed: &str| match Run::<()>::resume(
        definition, changed,
    ) {
        Err(ResumeRefusal::Diverged {
            report,
            instance,
            divergence,
        }) => (report, instance, divergence),
        other => panic!(
            "expected the record refused as diverged, got {:?}",
            other.map(|_| ())
        ),
    };

    // The failure of another type or composed, or resumed by a workflow whose binding takes no
    // failed part: not a failure the run takes there, which is report 2.
    let document: toml_edit::DocumentMut = record.parse().expect("TOML");
    let mut retyped = document.clone();
    retyped["context"][id.as_str()]["type"] = toml_edit::value("done");
    assert_eq!(
        refused(&workflow, &retyped.to_string()),
        (2, "work".to_owned(), Divergence::FailedOtherwise)
    );
    let first = result.parts()[0].id().value().to_string();
    let mut composed = document.clone();
    let text = composed["context"][id.as_str()]
        .as_table_like_mut()
        .expect("a context's table");
    text.remove("text");
    let parts: toml_edit::Array = [first.as_str()].into_iter().collect();
    text.insert("parts", toml_edit::value(parts));
    text.insert("separator", toml_edit::value(""));
    let (report, instance, divergence) = refused(&workflow, &composed.to_string());
    assert_eq!((report, instance), (2, "work".to_owned()));
    assert!(
        matches!(divergence, Divergence::FailedOtherwise),
        "{divergence:?}"
    );
    assert_eq!(
        refused(&each_flow(), &record),
        (2, "work".to_owned(), Divergence::FailedOtherwise)
    );

    // The failure recorded for other inputs: the run offers that part with its own.
    let mut moved = document.clone();
    let events = moved["event"].as_array_of_tables_mut().expect("events");
    let failed = events
        .iter_mut()
        .find(|event| event.contains_key("failed"))
        .expect("the failure");
    let inputs = failed["inputs"].as_inline_table_mut().expect("inputs");
    inputs.insert("item", first.as_str().into());
    let (report, instance, divergence) = refused(&workflow, &moved.to_string());
    assert_eq!((report, instance), (2, "work".to_owned()));
    assert!(
        matches!(divergence, Divergence::InputsDiffer { .. }),
        "{divergence:?}"
    );
    assert_eq!(
        Divergence::FailedOtherwise.to_string(),
        "the run takes no such failure there"
    );

    // A record saying it spent fewer activations than its reports, the failure counted among
    // them: the list, two outputs and the failure are four.
    assert_eq!(document["spent"].as_str(), Some("4"));
    let mut lowered = document.clone();
    lowered["spent"] = toml_edit::value("3");
    match Run::<()>::resume(&workflow, &lowered.to_string()) {
        Err(ResumeRefusal::SpentDisagrees { spent, reports }) => {
            assert_eq!((spent, reports), (3, 4));
        }
        other => panic!(
            "a record spending less than its reports is refused: {:?}",
            other.map(|_| ())
        ),
    }
}

#[cfg(test)]
#[test]
fn pass_failure_recorded_and_resumed() {
    let workflow = crate::run::failing_loop();
    let mut source = IdSource::new();
    let mut run = Run::<()>::start(&workflow, Arguments::new(), 20, &mut source).expect("sound");
    let mut records = Vec::new();
    let (ending, offered) =
        crate::run::drive_failing_loop(&mut run, &mut source, &mut |record| records.push(record));
    assert!(
        matches!(ending, crate::run::RunEnding::Completed(_)),
        "{ending:?}"
    );

    // The failure is an event of its own, verdict's, with the inputs of the pass that failed.
    let finished = run.record(&source);
    let document: DocumentMut = finished.parse().expect("TOML");
    let events = document["event"].as_array_of_tables().expect("events");
    let failed: Vec<(&str, Option<&str>, &str, &str)> = events
        .iter()
        .filter_map(|event| {
            Some((
                event.get("instance")?.as_str()?,
                event.get("performing").and_then(|call| call.as_str()),
                event.get("failed")?.as_str()?,
                event.get("inputs")?.get("previous")?.as_str()?,
            ))
        })
        .collect();
    let (_, given) = offered
        .iter()
        .filter(|(instance, _)| instance == "verdict")
        .nth(1)
        .expect("verdict's second pass");
    let judged = offered
        .iter()
        .filter(|(instance, _)| instance == "judge")
        .nth(1)
        .map(|(_, given)| given[1].clone())
        .expect("the judge's second pass");
    let id = judged.id().value().to_string();
    let previous = given[1].id().value().to_string();
    assert_eq!(
        failed,
        [("verdict", None, id.as_str(), previous.as_str())],
        "{finished}"
    );

    // Resumed from every record: a pass whose failure is recorded is never performed again, one
    // whose failure is not yet recorded is, and the run completes the same.
    for record in &records {
        let (mut resumed, mut again) = Run::<()>::resume(&workflow, record)
            .unwrap_or_else(|refusal| panic!("{refusal}\n{record}"));
        let (ending, rest) = crate::run::drive_failing_loop(&mut resumed, &mut again, &mut |_| {});
        match ending {
            crate::run::RunEnding::Completed(result) => assert_eq!(result.render(), "pass 3"),
            other => panic!("{other:?}\n{record}"),
        }
        let failures: Vec<&Context> = resumed
            .recorded()
            .log
            .iter()
            .filter_map(|event| match event {
                crate::run::Event::Failed { failure, .. } => Some(failure),
                _ => None,
            })
            .collect();
        assert_eq!(failures.len(), 1, "{record}");
        let recorded = record.contains("\nfailed = ");
        let failing_again = rest
            .iter()
            .any(|(instance, given)| instance == "verdict" && given[1].render() == "pass 1");
        assert_eq!(failing_again, !recorded, "{rest:?}\n{record}");
        if recorded {
            assert_eq!(
                (failures[0].id(), failures[0].render()),
                (judged.id(), judged.render()),
                "the recorded failure itself"
            );
        }
    }

    // A record of the version before is refused as another version, not as a divergence.
    let older = finished.replacen(&version_line(VERSION), &version_line(&version_from(-1)), 1);
    match Run::<()>::resume(&workflow, &older) {
        Err(ResumeRefusal::Unreadable(fault)) => assert_eq!(
            fault.kind(),
            &RecordFaultKind::Version {
                found: version_from(-1)
            }
        ),
        other => panic!("{:?}", other.map(|_| ())),
    }
}

#[cfg(test)]
#[test]
fn pass_failure_otherwise_refused() {
    let workflow = crate::run::failing_loop();
    let mut source = IdSource::new();
    let mut run = Run::<()>::start(&workflow, Arguments::new(), 20, &mut source).expect("sound");
    crate::run::drive_failing_loop(&mut run, &mut source, &mut |_| {});
    let record = run.record(&source);
    let document: DocumentMut = record.parse().expect("TOML");
    let id = document["event"]
        .as_array_of_tables()
        .expect("events")
        .iter()
        .find_map(|event| event.get("failed")?.as_str())
        .expect("the failure")
        .to_owned();
    let refused = |definition: &WorkflowDefinition, changed: &str| match Run::<()>::resume(
        definition, changed,
    ) {
        Err(ResumeRefusal::Diverged {
            report,
            instance,
            divergence,
        }) => (report, instance, divergence),
        other => panic!(
            "expected the record refused as diverged, got {:?}",
            other.map(|_| ())
        ),
    };

    // The failure of another type: not one the run takes there, which is report 4, after the
    // goal, verdict's first pass, seen and the judge's first route.
    let mut retyped = document.clone();
    retyped["context"][id.as_str()]["type"] = toml_edit::value("note");
    assert_eq!(
        refused(&workflow, &retyped.to_string()),
        (4, "verdict".to_owned(), Divergence::FailedOtherwise)
    );

    // Resumed by the same loop declaring no failure of verdict's, whose judge reads its output
    // alone: the failure sits where nothing would take it.
    let mut undeclared = workflow.clone();
    undeclared.instances.retain(|node| node.name != "mend");
    for node in &mut undeclared.instances {
        if node.name == "verdict" {
            node.failed = None;
        }
    }
    let judge = undeclared
        .instances
        .iter_mut()
        .find(|node| node.name == "judge")
        .expect("the judge");
    *judge = instance("judge", "Judge", &[("goal", "g"), ("state", "verdict")])
        .branching(&[("again", &["verdict"]), ("done", &["out"])]);
    assert_eq!(crate::validate_wiring(&undeclared), Vec::new());
    assert_eq!(
        refused(&undeclared, &record),
        (4, "verdict".to_owned(), Divergence::FailedOtherwise)
    );
}

/// `asker` reading `issue`, which `read` supplies and `too` makes as well, and `policy`, which no
/// instance supplies; it may call `lookup`, which reads `policy`.
#[cfg(test)]
fn globals_flow() -> WorkflowDefinition {
    let types = vec![
        node_type("Read", &[], "issue"),
        node_type("ask", &[], "note").with_globals(&["issue", "policy"]),
        node_type("lookup", &[("query", "note")], "note").with_globals(&["policy"]),
    ];
    let instances = vec![
        instance("read", "Read", &[]),
        instance("too", "Read", &[]),
        instance("asker", "ask", &[]).with_calls(&["lookup"]),
    ];
    supplying(
        definition(types, instances, &["asker"]),
        &[("issue", "read")],
    )
}

/// A run of [`globals_flow`] given `policy`, whose asker calls `lookup` once: the record while the
/// call is outstanding, what the called step was given, and the record of the ended run.
#[cfg(test)]
fn globals_recorded(workflow: &WorkflowDefinition) -> (String, Vec<(String, ContextId)>, String) {
    let mut source = IdSource::new();
    let policy = Context::text(&mut source, context_type("policy"), "be brief").expect("issues");
    let arguments = Arguments::new().supply_global(policy);
    let mut run = Run::<()>::start(workflow, arguments, 10, &mut source).expect("sound");
    let mut calling = None;
    loop {
        match run.step() {
            Step::Ended(_) => {
                let (record, called) = calling.expect("the asker called");
                return (record, called, run.record(&source));
            }
            Step::Gather(instance) => unreachable!("{instance} takes no list"),
            Step::Activate(activation) => {
                if activation.instance() == "asker" && calling.is_none() {
                    let query = note(&mut source, "what?");
                    run.call(Call::new("call_1", "lookup").input("query", query))
                        .expect("declared");
                    let Step::Activate(called) = run.step() else {
                        panic!("the call is offered")
                    };
                    calling = Some((run.record(&source), identifiers(&called)));
                }
                let output = answer(&mut source, &activation);
                run.produced(output).expect("declared");
            }
        }
    }
}

/// What an activation is given, by identifier.
#[cfg(test)]
fn identifiers(activation: &crate::Activation) -> Vec<(String, ContextId)> {
    let inputs = activation.inputs().iter();
    inputs
        .map(|(input, context)| (input.clone(), context.id()))
        .collect()
}

#[cfg(test)]
#[test]
fn globals_recorded_and_resumed() {
    let workflow = globals_flow();
    let (calling, called, ended) = globals_recorded(&workflow);

    // The argument is in an entry of its own naming its context, whose type says which global it
    // is, and each activation's inputs name what it was given.
    let record: DocumentMut = ended.parse().expect("TOML");
    let globals = record["global"].as_array_of_tables().expect("written");
    let written: Vec<Vec<(&str, Option<&str>)>> = globals
        .iter()
        .map(|entry| entry.iter().map(|(key, id)| (key, id.as_str())).collect())
        .collect();
    assert_eq!(written, [[("context", Some("0"))]]);
    assert_eq!(record["context"]["0"]["type"].as_str(), Some("policy"));
    assert!(record.get("argument").is_none(), "{ended}");
    let given: Vec<String> = events_of(&ended)
        .iter()
        .filter_map(|event| event.get("inputs"))
        .map(|inputs| inputs.to_string().trim().to_owned())
        .collect();
    assert_eq!(
        given,
        [
            "{}",
            "{}",
            "{ query = \"3\", policy = \"0\" }",
            "{ issue = \"1\", policy = \"0\" }"
        ]
    );

    // Resumed while the call was outstanding, the called step is offered with what it had.
    let (mut run, _) = Run::<()>::resume(&workflow, &calling).expect("it resumes");
    let Step::Activate(again) = run.step() else {
        panic!("the called step is offered again")
    };
    assert_eq!(again.call(), Some("call_1"));
    assert_eq!(identifiers(&again), called);
    let (mut run, source) = Run::<()>::resume(&workflow, &ended).expect("it resumes");
    assert!(matches!(run.step(), Step::Ended(_)));
    assert_eq!(run.record(&source), ended);

    // A run given none writes nothing of globals.
    let (none, _) = two_of_three(&chain(3));
    assert!(!none.contains("global"), "{none}");
}

#[cfg(test)]
#[test]
fn globals_otherwise_refused() {
    let workflow = globals_flow();
    let (_, _, record) = globals_recorded(&workflow);
    let entry = "[[global]]\ncontext = \"0\"\n";
    let refused = |workflow: &WorkflowDefinition, given: &str| -> Vec<String> {
        assert!(record.contains(entry), "{record}");
        match Run::<()>::resume(workflow, &record.replacen(entry, given, 1)) {
            Err(ResumeRefusal::Start(StartRefusal::Signature(faults))) => {
                faults.iter().map(|fault| fault.to_string()).collect()
            }
            other => panic!("expected a signature refusal, got {other:?}"),
        }
    };
    let unfilled =
        "the global policy, read by asker, is supplied by no instance and no argument gives it";
    let by_an_instance = "the global issue was given as an argument, and read supplies it";

    // The record saying otherwise than the workflow: no global, another's context, one twice.
    assert_eq!(refused(&workflow, ""), [unfilled]);
    assert_eq!(
        refused(&workflow, "[[global]]\ncontext = \"1\"\n"),
        [unfilled, by_an_instance]
    );
    assert_eq!(
        refused(&workflow, &format!("{entry}\n{entry}")),
        ["the global policy was given more than one argument"]
    );

    // The workflow changed since: nothing reads it, or an instance supplies it.
    let mut unread = workflow.clone();
    for declared in &mut unread.node_types {
        declared
            .globals
            .retain(|global| global.as_str() != "policy");
    }
    assert_eq!(
        refused(&unread, entry),
        ["the global policy was given as an argument, and nothing in this workflow reads it"]
    );
    let mut supplied = workflow.clone();
    supplied.node_types.push(node_type("Rule", &[], "policy"));
    supplied.instances.push(instance("rule", "Rule", &[]));
    let supplied = supplying(supplied, &[("issue", "read"), ("policy", "rule")]);
    assert_eq!(
        refused(&supplied, entry),
        ["the global policy was given as an argument, and rule supplies it"]
    );

    // Another instance supplying the one an instance supplied: the reader would be given another.
    let too = supplying(workflow.clone(), &[("issue", "too")]);
    match Run::<()>::resume(&too, &record) {
        Err(ResumeRefusal::Diverged {
            instance,
            divergence: Divergence::InputsDiffer { recorded, offered },
            ..
        }) => {
            assert_eq!(instance, "asker");
            assert_eq!(recorded[0].0, "issue");
            assert_ne!(recorded[0].1, offered[0].1);
            assert_eq!(recorded[1], offered[1]);
        }
        other => panic!("expected the asker's inputs to differ, got {other:?}"),
    }

    // An entry that is none.
    let malformed = |given: &str| {
        let changed = record.replacen(entry, given, 1);
        let fault = fault(Run::<()>::resume(&workflow, &changed));
        fault.kind().clone()
    };
    let key = owned(&["global", "0", "context"]);
    assert_eq!(
        malformed("[[global]]\n"),
        RecordFaultKind::MissingKey { key: key.clone() }
    );
    assert_eq!(
        malformed("[[global]]\ncontext = \"99\"\n"),
        RecordFaultKind::UnknownContext { key, id: 99 }
    );
    assert_eq!(
        malformed("[[global]]\ncontext = \"0\"\ntype = \"policy\"\n"),
        RecordFaultKind::UnexpectedKey {
            key: owned(&["global", "0", "type"])
        }
    );
}

// --- a branch naming no instance ---------------------------------------------------------------

#[cfg(test)]
#[test]
fn branch_recorded_and_resumed() {
    // `ask` skipped: its entry holds a route of none and the branch taken, and nothing else.
    let workflow = crate::run::asking_shape();
    let mut source = IdSource::new();
    let mut run = Run::<()>::start(&workflow, Arguments::new(), 10, &mut source).expect("starts");
    while let Step::Activate(activation) = run.step() {
        if activation.output().is_none() {
            run.routed_to_branch("skip").expect("a branch");
        } else {
            let output = answer(&mut source, &activation);
            run.produced(output).expect("accepted");
        }
    }
    let record = run.record(&source);
    let routed = |record: &str| -> Table {
        let events = events_of(record).into_iter();
        let mut routed = events.filter(|event| event.contains_key("route"));
        routed.next().expect("the router's entry")
    };
    let entry = routed(&record);
    let keys: Vec<&str> = entry.iter().map(|(key, _)| key).collect();
    assert_eq!(keys, ["instance", "route", "branch", "inputs"], "{record}");
    assert_eq!(entry["branch"].as_str(), Some("skip"));
    let (resumed, source) = Run::<()>::resume(&workflow, &record).expect("it resumes");
    assert_eq!(resumed.record(&source), record);

    // Another branch than the workflow has, or one naming instances now, or none said where the
    // run could not tell which: refused at the router's report.
    let refused =
        |workflow: &WorkflowDefinition, record: &str| match Run::<()>::resume(workflow, record)
            .map(|_| ())
        {
            Err(ResumeRefusal::Diverged {
                report,
                instance,
                divergence,
            }) => (report, instance, divergence.to_string()),
            other => panic!("expected a divergence, got {other:?}"),
        };
    let declared = "stop, naming no instance; skip, naming no instance; on = go";
    let at = |divergence: String| (2, "ask".to_owned(), divergence);
    assert_eq!(
        refused(
            &workflow,
            &record.replace("branch = \"skip\"", "branch = \"halt\"")
        ),
        at(format!(
            "the run refuses it: ask named the branch halt, which is not one of its branches: {declared}"
        ))
    );
    assert_eq!(
        refused(
            &workflow,
            &record.replace("branch = \"skip\"", "branch = \"on\"")
        ),
        at("the run takes another branch there than the one recorded".to_owned())
    );
    assert_eq!(
        refused(&workflow, &record.replace("branch = \"skip\"\n", "")),
        at(format!(
            "the run refuses it: ask named no instance, and more than one of its branches names none; name the branch it takes: {declared}"
        ))
    );

    // A route to nowhere recorded where the workflow has a branch naming none now.
    let mut without = workflow.clone();
    without.endings.pop();
    without.instances[2].branches.drain(..2);
    let nowhere = record.replace("branch = \"skip\"\n", "");
    Run::<()>::resume(&without, &nowhere).expect("it went nowhere, and does again");
    let mut with = workflow.clone();
    with.instances[2].branches.remove(1);
    assert_eq!(
        refused(&with, &nowhere),
        at("the run takes another branch there than the one recorded".to_owned())
    );

    // A branch beside a route of instances, or of another kind, is no record's.
    let beside = record.replace("route = []", "route = [\"go\"]");
    assert_eq!(
        fault(Run::resume(&workflow, &beside)).kind(),
        &RecordFaultKind::UnexpectedKey {
            key: vec!["event".to_owned(), "2".to_owned(), "branch".to_owned()]
        }
    );
    let number = record.replace("branch = \"skip\"", "branch = 3");
    assert!(
        matches!(
            fault(Run::resume(&workflow, &number)).kind(),
            RecordFaultKind::WrongType { .. }
        ),
        "{number}"
    );
}

// --- a list gone on past an ending ---------------------------------------------------------------

#[cfg(test)]
#[test]
fn endings_gone_on_recorded_and_resumed() {
    // `judge` takes two items, one ending at `none` and one at `kept`, where the list goes on: its
    // gathering holds what each ending was given, and nothing beside it where none is named.
    let workflow = {
        let types = vec![
            node_type("List", &[], "item"),
            node_type("Judge", &[("item", "item")], "note").ending_in(&["none", "kept", "asked"]),
        ];
        let judge =
            instance("judge", "Judge", &[("item", "list")]).going_on("item", &["asked", "kept"]);
        let workflow = definition(types, vec![instance("list", "List", &[]), judge], &[]);
        let mut workflow = crate::workflow::ending_at(workflow, &[("kept", "judge")]);
        workflow.endings[0].ending = Some("kept".to_owned());
        workflow
    };
    let mut source = IdSource::new();
    let mut run = Run::<()>::start(&workflow, Arguments::new(), 10, &mut source).expect("starts");
    let item = |source: &mut IdSource, text: &str| {
        Context::text(source, context_type("item"), text).expect("issues")
    };
    let items = [item(&mut source, "a"), item(&mut source, "b")];
    let list = Context::compose(&mut source, context_type("item"), &items, " ").expect("issues");
    let mut before = String::new();
    loop {
        match run.step() {
            Step::Activate(activation) if activation.instance() == "list" => {
                run.produced(list.clone()).expect("a list");
            }
            Step::Activate(activation) => {
                let at = if activation.inputs()[0].1.render() == "a" {
                    "none"
                } else {
                    "kept"
                };
                let output = note(&mut source, at);
                run.produced_ending(output, at).expect("declared");
            }
            Step::Gather(_) => {
                before = run.record(&source);
                run.gather(&mut source).expect("due");
            }
            Step::Ended(_) => break,
        }
    }
    let record = run.record(&source);
    let events = events_of(&record);
    let gathered = events.last().expect("the gathering");
    let keys: Vec<&str> = gathered.iter().map(|(key, _)| key).collect();
    assert_eq!(keys, ["instance", "gathered", "going_on"], "{record}");
    // Three parts' worth of contexts before it: the items, their list and the two outputs.
    assert_eq!(gathered["gathered"].as_str(), Some("5"));
    assert_eq!(
        gathered["going_on"].to_string().trim(),
        "{ kept = \"6\", asked = \"7\" }"
    );
    let (resumed, source) = Run::<()>::resume(&workflow, &record).expect("it resumes");
    assert_eq!(resumed.record(&source), record);

    // Cut before the gathering, it is due again and gives the very record.
    let (mut cut, mut source) = Run::<()>::resume(&workflow, &before).expect("it resumes");
    assert!(matches!(cut.step(), Step::Gather(_)));
    cut.gather(&mut source).expect("due");
    assert_eq!(cut.record(&source), record);

    // An ending left out, one the list does not go on at, the two swapped, the first ending's
    // given for one, and one context for both: none is what the run gathers there.
    let going_on = "going_on = { kept = \"6\", asked = \"7\" }";
    for otherwise in [
        "going_on = { kept = \"6\" }",
        "going_on = { kept = \"6\", none = \"7\" }",
        "going_on = { kept = \"7\", asked = \"6\" }",
        "going_on = { kept = \"5\", asked = \"7\" }",
        "going_on = { kept = \"6\", asked = \"7\", none = \"5\" }",
        "",
    ] {
        let changed = record.replace(going_on, otherwise);
        assert_ne!(changed, record, "the edit landed");
        assert!(
            matches!(
                Run::<()>::resume(&workflow, &changed).map(|_| ()),
                Err(ResumeRefusal::Diverged {
                    report: 3,
                    divergence: Divergence::GatheredOtherwise,
                    ..
                })
            ),
            "{otherwise}"
        );
    }

    // Of a list with no part each composition is alike, and still a context of its own: one for
    // both, the other gone from the record, is refused.
    let mut source = IdSource::new();
    let mut run = Run::<()>::start(&workflow, Arguments::new(), 10, &mut source).expect("starts");
    assert!(matches!(run.step(), Step::Activate(_)));
    let nothing = Context::compose(&mut source, context_type("item"), [], " ").expect("issues");
    run.produced(nothing).expect("a list of none");
    run.gather(&mut source).expect("due");
    let mut one: toml_edit::DocumentMut = run.record(&source).parse().expect("TOML");
    let gathered = one["event"].as_array_of_tables_mut().expect("events");
    let going_on = gathered.get_mut(1).expect("the gathering");
    assert_eq!(going_on["going_on"]["asked"].as_str(), Some("3"));
    going_on["going_on"]["asked"] = value("2");
    one["context"].as_table_mut().expect("contexts").remove("3");
    assert!(
        matches!(
            Run::<()>::resume(&workflow, &one.to_string()).map(|_| ()),
            Err(ResumeRefusal::Diverged {
                divergence: Divergence::GatheredOtherwise,
                ..
            })
        ),
        "{one}"
    );
}

#[cfg(test)]
#[test]
fn a_list_taken_short_recorded_and_held_to() {
    // `work` takes two of three items: its gathering says so, and reading the record alone gives
    // it. A record saying otherwise is not what the run gathers, and one malformed is none.
    let mut workflow = each_flow();
    let work = instance("work", "Work", &[("item", "split")]);
    workflow.instances[1] = work.at_most("item", 2);
    let mut source = IdSource::new();
    let mut run = Run::<()>::start(&workflow, Arguments::new(), None, &mut source).expect("sound");
    let mut worked = 0;
    loop {
        match run.step() {
            Step::Activate(activation) if activation.instance() == "split" => {
                let items = ["a", "b", "c"].map(|item| {
                    Context::text(&mut source, context_type("item"), item).expect("issues")
                });
                let list = Context::compose(&mut source, context_type("item"), &items, " ");
                run.produced(list.expect("issues")).expect("a list");
            }
            Step::Activate(activation) => {
                worked += 1;
                let output = answer(&mut source, &activation);
                run.produced(output).expect("accepted");
            }
            Step::Gather(_) => run.gather(&mut source).expect("due"),
            Step::Ended(_) => break,
        }
    }
    assert_eq!(worked, 2);
    let record = run.record(&source);
    let short = "short = { taken = \"2\", of = \"3\" }";
    assert!(record.contains(short), "{record}");
    let told = [ShortList {
        instance: "work".to_owned(),
        taken: 2,
        of: 3,
    }];
    assert_eq!(short_lists_in(&record), Ok(told.to_vec()));
    let (whole, _) = each_flow_completed();
    assert_eq!(short_lists_in(&whole), Ok(Vec::new()));
    let (resumed, source) = Run::<()>::resume(&workflow, &record).expect("it resumes");
    assert_eq!(resumed.record(&source), record);

    for otherwise in [
        "short = { taken = \"2\", of = \"4\" }",
        "short = { taken = \"1\", of = \"3\" }",
        "",
    ] {
        let changed = record.replace(short, otherwise);
        assert!(
            matches!(
                Run::<()>::resume(&workflow, &changed).map(|_| ()),
                Err(ResumeRefusal::Diverged {
                    divergence: Divergence::GatheredOtherwise,
                    ..
                })
            ),
            "{otherwise}"
        );
    }
    let key = |last: &str| ["event", "3", "short", last].map(str::to_owned).to_vec();
    for (malformed, kind) in [
        (
            "short = { taken = \"2\" }",
            RecordFaultKind::MissingKey { key: key("of") },
        ),
        (
            "short = { taken = \"two\", of = \"3\" }",
            RecordFaultKind::NotANumber {
                key: key("taken"),
                found: "two".to_owned(),
            },
        ),
        (
            "short = { taken = \"2\", of = \"3\", left = \"1\" }",
            RecordFaultKind::UnexpectedKey { key: key("left") },
        ),
    ] {
        let changed = record.replace(short, malformed);
        assert_eq!(fault(Run::resume(&workflow, &changed)).kind(), &kind);
        assert!(short_lists_in(&changed).is_err());
    }
}

/// A step's activations, each a list of its exchanges, `true` for one that made a call which was
/// performed, and whether a call was in progress when it was let go; the last one is not let go.
#[cfg(test)]
type Attempts = Vec<(Vec<bool>, bool)>;

/// `asker` of [`crate::run::using`] performed as `attempts` says, every record handed over on the
/// way, with the number of each activation let go.
#[cfg(test)]
fn let_go_as(
    run: &mut Run<'_, ()>,
    source: &mut IdSource,
    attempts: &Attempts,
) -> (Vec<String>, Vec<usize>) {
    let step = |run: &mut Run<'_, ()>| match run.step() {
        Step::Activate(activation) => activation,
        other => panic!("an activation is offered: {other:?}"),
    };
    let ask = |run: &mut Run<'_, ()>, source: &mut IdSource, call: Option<Call>| {
        let mut made = Exchange::new(note(source, "window"), note(source, "answer"));
        made = made.by("asking").answered_by("m").taking(Tokens {
            input: 1,
            output: 2,
        });
        if let Some(call) = call {
            made = made.calling(call);
        }
        run.exchange(made).expect("held");
    };
    let mut records = vec![run.record(source)];
    let mut gone = Vec::new();
    for (at, (exchanges, beneath)) in attempts.iter().enumerate() {
        let own = step(run);
        for called in exchanges {
            // The same identifier in every activation, as providers repeat theirs.
            let call = called.then(|| Call::new("call_1", "other"));
            ask(run, source, call.clone());
            records.push(run.record(source));
            if let Some(call) = call {
                run.call(call).expect("declared");
                step(run);
                records.push(run.record(source));
                let output = note(source, "performed");
                run.produced(output).expect("performed");
                records.push(run.record(source));
            }
        }
        if at + 1 == attempts.len() {
            break;
        }
        ask(run, source, None);
        if *beneath {
            run.call(crate::run::gate_call(source, "script-1"))
                .expect("used");
            step(run);
            records.push(run.record(source));
        }
        assert!(run.let_go());
        gone.push(own.number());
        records.push(run.record(source));
    }
    (records, gone)
}

#[cfg(test)]
proptest! {
    /// However often a step is let go, after any exchanges and calls and in the midst of one, a
    /// record names each activation let go by its number and holds every exchange, and resumes to
    /// the same text, with the exchanges and calls of the activation in progress alone.
    #[test]
    fn let_go_recorded_and_resumed(
        attempts in proptest::collection::vec(
            (proptest::collection::vec(any::<bool>(), 0..3), any::<bool>()),
            1..5,
        ),
    ) {
        let workflow = crate::run::using(false);
        let mut source = IdSource::new();
        let mut run =
            Run::<()>::start(&workflow, Arguments::new(), None, &mut source).expect("sound");
        let (records, gone) = let_go_as(&mut run, &mut source, &attempts);
        let last = records.last().expect("records");
        let written: Vec<usize> = last
            .lines()
            .filter_map(|line| line.strip_prefix("let_go = \"")?.strip_suffix('"')?.parse().ok())
            .collect();
        prop_assert_eq!(&written, &gone);

        // Every exchange counts what it took, those of an activation let go included.
        let asked: usize = attempts.iter().map(|(exchanges, _)| exchanges.len()).sum();
        prop_assert_eq!(tokens_in(last).expect("a record").len(), asked + gone.len());

        for record in &records {
            let (resumed, from) = Run::<()>::resume(&workflow, record).expect("it resumes");
            prop_assert_eq!(&resumed.record(&from), record);
        }
        let (mut resumed, _) = Run::<()>::resume(&workflow, last).expect("it resumes");
        let Step::Activate(offered) = resumed.step() else {
            panic!("the step is offered");
        };
        let (own, _) = attempts.last().expect("one attempt at least");
        prop_assert_eq!(offered.instance(), "asker");
        prop_assert!(gone.last().is_none_or(|&gone| gone < offered.number()));
        prop_assert_eq!(resumed.exchanges().len(), own.len());
        prop_assert_eq!(resumed.called("call_1").is_some(), own.contains(&true));
    }
}

#[cfg(test)]
#[test]
fn let_go_otherwise_refused() {
    let workflow = crate::run::using(false);
    let mut source = IdSource::new();
    let mut run = Run::<()>::start(&workflow, Arguments::new(), None, &mut source).expect("sound");
    let (records, gone) = let_go_as(
        &mut run,
        &mut source,
        &vec![(vec![], true), (vec![], false)],
    );
    assert_eq!(gone, [1]);
    let record = records.last().expect("records");
    let refused = |record: &str| match Run::<()>::resume(&workflow, record) {
        Err(refusal) => refusal,
        Ok(_) => panic!("expected it refused:\n{record}"),
    };
    let changed = |change: &dyn Fn(&mut toml_edit::ArrayOfTables)| {
        let mut document: toml_edit::DocumentMut = record.parse().expect("TOML");
        change(document["event"].as_array_of_tables_mut().expect("events"));
        document.to_string()
    };
    let otherwise = |report, instance: &str| ResumeRefusal::Diverged {
        report,
        instance: instance.to_owned(),
        divergence: Divergence::LetGoOtherwise,
    };

    // Another activation than the one in progress, one that was answered nothing, one of another
    // instance, and one performing no call where a call is in progress.
    let named = record.replacen("let_go = \"1\"", "let_go = \"2\"", 1);
    assert_eq!(refused(&named), otherwise(0, "asker"));
    let unanswered = Run::<()>::start(&workflow, Arguments::new(), None, &mut IdSource::new())
        .expect("sound")
        .record(&IdSource::new())
        .replacen("spent = \"0\"", "spent = \"1\"", 1)
        + "\n[[event]]\ninstance = \"asker\"\nlet_go = \"1\"\n";
    assert_eq!(refused(&unanswered), otherwise(0, "asker"));
    let elsewhere = changed(&|events| {
        let last = events.len() - 1;
        events.get_mut(last).expect("the last")["instance"] = value("after");
    });
    assert!(matches!(
        refused(&elsewhere),
        ResumeRefusal::Diverged { divergence: Divergence::OtherOffered { offered }, .. }
            if offered == "asker"
    ));
    let uncalled = changed(&|events| {
        let last = events.len() - 1;
        events.get_mut(last).expect("the last").remove("performing");
    });
    assert!(matches!(
        refused(&uncalled),
        ResumeRefusal::Diverged {
            divergence: Divergence::OtherOffered { .. },
            ..
        }
    ));

    // Its number counts as spent, is a number, and stands with nothing else.
    let fault = |record: &str| match refused(record) {
        ResumeRefusal::Unreadable(fault) => fault.kind().clone(),
        other => panic!("expected it unreadable, got {other:?}"),
    };
    let key = |last: &str| owned(&["event", "2", last]);
    let found = "first".to_owned();
    let no_number = record.replacen("let_go = \"1\"", "let_go = \"first\"", 1);
    let not_a_number = RecordFaultKind::NotANumber {
        key: key("let_go"),
        found,
    };
    assert_eq!(fault(&no_number), not_a_number);
    let more = record.replacen("let_go = \"1\"", "let_go = \"1\"\ninputs = {}", 1);
    let unexpected = RecordFaultKind::UnexpectedKey { key: key("inputs") };
    assert_eq!(fault(&more), unexpected);
    let spent = record.replacen("spent = \"2\"", "spent = \"0\"", 1);
    assert_eq!(
        refused(&spent),
        ResumeRefusal::SpentDisagrees {
            spent: 0,
            reports: 1
        }
    );
    // An engine of the version before, which knows of no such event, refuses it by its version.
    let older = record.replacen(&version_line(VERSION), &version_line(&version_from(-1)), 1);
    let version = RecordFaultKind::Version {
        found: version_from(-1),
    };
    assert_eq!(fault(&older), version);
    assert_eq!(
        Divergence::LetGoOtherwise.to_string(),
        "the run lets no such activation go there"
    );
}

#[cfg(test)]
#[test]
fn script_calls_kept() {
    use crate::run::{gate_call, using};
    let workflow = using(false);
    let mut source = IdSource::new();
    let mut run = Run::<()>::start(&workflow, Arguments::new(), 10, &mut source).expect("sound");
    let mut records = vec![run.record(&source)];
    let step = |run: &mut Run<'_, ()>| match run.step() {
        Step::Activate(activation) => activation,
        other => panic!("an activation is offered: {other:?}"),
    };

    // Two calls of the script around an exchange of its model's, each performed.
    step(&mut run);
    let mut last = None;
    for (id, ending) in [("script-1", "passed"), ("script-2", "failed")] {
        run.call(gate_call(&mut source, id)).expect("used");
        records.push(run.record(&source));
        step(&mut run);
        records.push(run.record(&source));
        let output = note(&mut source, id);
        run.produced_ending(output.clone(), ending)
            .expect("an ending of its own");
        records.push(run.record(&source));
        run.exchange(Exchange::new(
            note(&mut source, "window"),
            note(&mut source, "answer"),
        ))
        .expect("held");
        records.push(run.record(&source));
        last = Some(output);
    }
    run.produced(last.clone().expect("two calls made"))
        .expect("what a call gave as the asker's own");
    records.push(run.record(&source));

    // Resumed from each, the run is written again as the same text, its calls with what they were
    // given back; a call not performed yet is offered again, counted once.
    for record in &records {
        let (mut resumed, from) = Run::<()>::resume(&workflow, record).expect("it resumes");
        assert_eq!(resumed.record(&from), *record);
        let made = record.matches("script_call = ").count();
        let done = record.matches("performing = \"script-").count();
        let own = record.matches("\noutput = ").count() > done;
        let offered = step(&mut resumed);
        assert_eq!(
            (offered.instance(), offered.called_by_script()),
            if own {
                ("after", false)
            } else {
                ("asker", made > done)
            },
            "{record}"
        );
        if !own && made == done {
            let endings: Vec<Option<&str>> = resumed
                .used()
                .iter()
                .map(|used| used.given_back().and_then(|(_, ending)| ending))
                .collect();
            assert_eq!(
                endings,
                [Some("passed"), Some("failed")][..made],
                "{record}"
            );
        }
    }
    let finished = records.last().expect("records");
    assert!(
        finished.contains(
            "script_call = { id = \"script-1\", node_type = \"gate\", inputs = { query = "
        ),
        "{finished}"
    );

    // A workflow whose script may no longer make the call does not resume it.
    let mut unnamed = workflow.clone();
    unnamed.instances[0].uses.clear();
    match Run::<()>::resume(&unnamed, finished) {
        Err(ResumeRefusal::CallRefused { call, refusal, .. }) => {
            assert_eq!(call, "script-1");
            assert!(
                matches!(refusal, CallRefusal::NotUsed { .. }),
                "{refusal:?}"
            );
        }
        other => panic!("expected the call refused, got {:?}", other.map(|_| ())),
    }
    // Nor does a record whose call reached an ending its node type lacks, or that says more of one.
    let other = finished.replacen("ending = \"passed\"", "ending = \"broken\"", 1);
    assert!(matches!(
        Run::<()>::resume(&workflow, &other),
        Err(ResumeRefusal::Diverged {
            divergence: Divergence::Refused(OutputRefusal::EndingUnfit { .. }),
            ..
        })
    ));
    let more = finished.replacen("script_call = ", "performing = \"x\"\nscript_call = ", 1);
    match Run::<()>::resume(&workflow, &more) {
        Err(ResumeRefusal::Unreadable(fault)) => assert_eq!(
            fault.kind(),
            &RecordFaultKind::UnexpectedKey {
                key: owned(&["event", "0", "performing"])
            }
        ),
        other => panic!("expected the record refused, got {:?}", other.map(|_| ())),
    }
}
