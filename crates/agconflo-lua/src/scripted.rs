//! A run driven from its start to its ending by scripts: each activation the run
//! offers is performed by the script host, and what came of it is reported back
//! - or, for a step a person performs, handed to the caller to answer later.

use std::cell::RefCell;
use std::fmt;
use std::rc::Rc;

use agconflo_core::{
    Activation, Arguments, Context, ContextType, GatherRefusal, IdSource, NodeType,
    NothingOutstanding, OutputRefusal, ResumeRefusal, Run, RunEnding, SourceExhausted,
    StartRefusal, Step, WorkflowDefinition,
};

use crate::behaviours::{BehaviourFault, Behaviours};
use crate::host::{self, Limits, ScriptFailure};
use crate::models::Roster;

/// Why a scripted run was not started, not resumed, or not given an answer.
///
/// Asked in order: whatever the run itself refuses a workflow or its arguments
/// for - or, resuming, whatever it refuses a record for - then the scripts, and
/// last, when a person's answer was supplied, whether the run awaits it.
// @Refusals asked in order,TRACE_SCRIPTED_REFUSAL,trace,[],[NOTE_SCRIPTED_REFUSAL_ORDER, DEC_FAILURES_NON_EXHAUSTIVE]
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ScriptedRefusal {
    /// The run refused to start: the workflow's wiring or its arguments.
    Start(StartRefusal),
    /// The scripts cannot run, every fault of them.
    Behaviours(Vec<BehaviourFault>),
    /// The run refused to resume from the record it was given.
    Resume(ResumeRefusal),
    /// A person's text was supplied for an instance whose step the record's
    /// run does not await. Nothing was run and no record handed over.
    NotAwaited {
        /// The instance the text was supplied for.
        answered: String,
        /// The instance whose activation the run offers next, or `None` when
        /// it has ended.
        offered: Option<String>,
    },
    /// A person's answer to a router's step named no instances to go on to.
    /// Nothing was run and no record handed over.
    RouteMissing {
        /// The router.
        instance: String,
    },
    /// A person's answer named instances to go on to for a step that is not a
    /// router's own. Nothing was run and no record handed over.
    RouteNotTaken {
        /// The instance answered.
        instance: String,
    },
    /// A person's answer to a router's step gave text, which a router does not
    /// make. Nothing was run and no record handed over.
    TextForRouter {
        /// The router.
        instance: String,
    },
    /// A person's answer to a step that is not a router's own gave no text.
    /// Nothing was run and no record handed over.
    TextMissing {
        /// The instance answered.
        instance: String,
    },
    /// A person's answer to a router's step named an instance the run refuses
    /// as a route, and this is the run's refusal. Nothing was run and no record
    /// handed over.
    RouteRefused(OutputRefusal),
}

impl fmt::Display for ScriptedRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Start(refusal) => refusal.fmt(f),
            Self::Behaviours(faults) => {
                write!(f, "the scripts carry {} fault", faults.len())?;
                if faults.len() != 1 {
                    f.write_str("s")?;
                }
                if !faults.is_empty() {
                    let named: Vec<String> = faults.iter().map(ToString::to_string).collect();
                    write!(f, ": {}", named.join("; "))?;
                }
                Ok(())
            }
            Self::Resume(refusal) => refusal.fmt(f),
            Self::NotAwaited { answered, offered } => {
                write!(f, "the run does not await {answered}")?;
                match offered {
                    Some(offered) => write!(f, "; it offers {offered} next"),
                    None => f.write_str("; it has ended"),
                }
            }
            Self::RouteMissing { instance } => write!(
                f,
                "{instance} is a router: name the instances its run goes on to with the answer"
            ),
            Self::RouteNotTaken { instance } => write!(
                f,
                "{instance} is not a router's step, and takes no instances to go on to"
            ),
            Self::TextForRouter { instance } => write!(
                f,
                "{instance} is a router, which makes no context: answer with the instances its run goes on to and no text"
            ),
            Self::TextMissing { instance } => {
                write!(f, "{instance} is not a router's step: answer it with text")
            }
            Self::RouteRefused(refusal) => refusal.fmt(f),
        }
    }
}

impl std::error::Error for ScriptedRefusal {}

/// What a run does once its caller was handed a record: what `keep` gives back, `()` being
/// [`Onward::On`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Onward {
    /// The run goes on.
    #[default]
    On,
    /// The run begins no other step and stops there, [`Outcome::Paused`].
    Pause,
}

impl From<()> for Onward {
    fn from((): ()) -> Self {
        Self::On
    }
}

/// Where a scripted run stopped: at its ending, at a step a person performs, or before a step
/// its caller asked it not to begin.
#[derive(Clone, Debug)]
pub enum Outcome {
    /// The run ended, and this is how.
    Ended(RunEnding<ScriptFailure>),
    /// The run awaits a person's answer for this activation: which instance,
    /// what it was given, and the type of context it produces. The run has not
    /// ended and is not stuck; the answer goes to [`answer_scripted`] with the
    /// last record the run handed over.
    Awaiting(Activation),
    /// The run stopped before it began this activation, as its caller asked for with
    /// [`Onward::Pause`]. Nothing of it was performed; the last record the run handed over
    /// goes on with it.
    Paused(Activation),
}

/// Run `definition` to its ending, performing each activation with the script
/// `behaviours` gives its node type - or refuse to start it.
///
/// Stops early, returning [`Outcome::Awaiting`], at the first activation of a
/// node type `behaviours` names as performed by a person: nothing is run for it,
/// and the run is as the last record it handed over describes.
///
/// Nothing is performed before every refusal has been asked: the run's own,
/// then the scripts'. After that the run decides what activates and how it
/// ends, exactly as for any caller, and a script's failure is carried in the
/// run's ending as a [`ScriptFailure`].
///
/// Model calls go through `roster`, which maps the roles scripts name to the
/// caller's models; a run whose scripts call no model can be given a roster
/// mapping nothing.
///
/// `keep` is handed the run's record once it starts, again each time it accepts
/// an output, and again each time a model call is answered. A caller keeping the
/// latest can give it to [`resume_scripted`] after an interruption and lose at
/// most the script's own work since the last answer, which is run again, and no
/// answer it paid for; one that needs no record ignores it.
///
/// The future is not `Send`, so it runs on the thread that polls it: a
/// current-thread runtime, or a local set. Dropping it interrupts the run, and
/// nothing after the drop runs.
///
/// `source` issues the identifiers of every context the scripts make, and must
/// be the one `arguments` were made from; the run refuses an output carrying an
/// identifier it already holds. It is lent to the scripts for the length of the
/// run and handed back when it ends, however it ends.
// @Refused before anything runs,IMPL_SCRIPTED_REFUSAL,impl,[CREQ_BEHAVIOURS_REFUSE_MISSING, CREQ_BEHAVIOURS_REFUSE_UNCOMPILABLE, CREQ_BEHAVIOURS_REFUSE_TWICE],[DEC_MODELS_BY_ROLE, DEC_BEHAVIOUR_ASYNC, DEC_RECORD_AFTER_EACH_ANSWER]
#[allow(clippy::too_many_arguments)]
pub async fn run_scripted<N: Into<Onward>>(
    definition: &WorkflowDefinition,
    behaviours: &Behaviours,
    roster: &Roster,
    arguments: Arguments,
    source: &mut IdSource,
    budget: impl Into<Option<usize>>,
    limits: Limits,
    keep: impl FnMut(String) -> N,
) -> Result<Outcome, ScriptedRefusal> {
    let run = Run::start(definition, arguments, budget, source).map_err(ScriptedRefusal::Start)?;
    drive(
        run, definition, behaviours, roster, source, limits, None, keep,
    )
    .await
}

/// Resume the run `record` is a record of, against `definition`, and run it to
/// its ending as [`run_scripted`] would have - or refuse to.
///
/// No activation whose output the record holds is performed again: the run is
/// rebuilt from the record, and the first activation performed is the one the
/// recorded run had not finished. The record is refused before any script runs
/// if it does not describe a run of `definition`, and the scripts are asked
/// about as for a start.
///
/// Hands back where the run stopped with the identifier source that came back
/// with the run, advanced past everything the resumed run issued, for whatever
/// the caller makes next. A record whose run awaits a person stops at once,
/// handing that step back again.
// @A run rebuilt from its record and driven on,TRACE_SCRIPTED_RESUME,trace,[],[DEC_RESUME_REPLAYS_CALLS, DEC_SCRIPT_REPLAYED_FROM_ITS_RECORD]
pub async fn resume_scripted<N: Into<Onward>>(
    definition: &WorkflowDefinition,
    behaviours: &Behaviours,
    roster: &Roster,
    record: &str,
    limits: Limits,
    keep: impl FnMut(String) -> N,
) -> Result<(Outcome, IdSource), ScriptedRefusal> {
    let (run, mut source) = Run::resume(definition, record).map_err(ScriptedRefusal::Resume)?;
    let outcome = drive(
        run,
        definition,
        behaviours,
        roster,
        &mut source,
        limits,
        None,
        keep,
    )
    .await?;
    Ok((outcome, source))
}

/// [`resume_scripted`], the step the run was stopped in let go and begun anew, so that its script
/// is answered nothing its record holds. `None`, nothing run or handed over, where that step holds
/// no answer and no call. Over its budget with it, the run ends so and hands over no record.
// @A step let go and begun anew from its run's record,IMPL_SCRIPTED_ANEW,impl,[CREQ_HOST_BEGINS_A_STEP_ANEW],[DEC_ANEW_IS_ANOTHER_ACTIVATION]
pub async fn anew_scripted<N: Into<Onward>>(
    definition: &WorkflowDefinition,
    behaviours: &Behaviours,
    roster: &Roster,
    record: &str,
    limits: Limits,
    keep: impl FnMut(String) -> N,
) -> Result<Option<(Outcome, IdSource)>, ScriptedRefusal> {
    let (mut run, mut source) = Run::resume(definition, record).map_err(ScriptedRefusal::Resume)?;
    if !run.let_go() {
        return Ok(None);
    }
    if let Step::Ended(ending) = run.step() {
        return Ok(Some((Outcome::Ended(ending), source)));
    }
    let outcome = drive(
        run,
        definition,
        behaviours,
        roster,
        &mut source,
        limits,
        None,
        keep,
    )
    .await?;
    Ok(Some((outcome, source)))
}

/// Resume the run `record` is a record of with `text` as the output of the step
/// a person performs for `instance`, and run it on as [`resume_scripted`]
/// would - or refuse to.
///
/// The text becomes a context of the type that step declares, issued by the
/// source resumed with the record, and is kept exactly as given. The run then
/// hands its caller a record, as after any output, and runs on to its ending or
/// to the next step a person performs.
///
/// A router's step is answered with `route` and no text: the instances the
/// person names for its run to go on to, none meaning nowhere, reported as a
/// router's script's would be. Any other step is answered with `text` and no
/// route.
///
/// Refused, with nothing run and no record handed over, unless the record's
/// run next offers an activation of `instance` by a node type a person
/// performs - asked after everything a resume refuses, and after the scripts -
/// and when `route` is missing for a router's step or given for any other,
/// when `text` is given for a router's step or missing for any other, or when
/// `route` names an instance no edge out of the router enters or no branch.
///
/// Answering one record twice gives two runs sharing identifiers, each sound
/// on its own; keeping to one answer per record is the caller's.
// @A person's answer resumed from the record,TRACE_SCRIPTED_ANSWER,trace,[],[DEC_PERSON_SUPPLIES_TEXT, DEC_ANSWER_ONCE_BY_THE_KEEPER]
#[allow(clippy::too_many_arguments)]
pub async fn answer_scripted<N: Into<Onward>>(
    definition: &WorkflowDefinition,
    behaviours: &Behaviours,
    roster: &Roster,
    record: &str,
    instance: &str,
    text: Option<&str>,
    route: Option<&[String]>,
    limits: Limits,
    keep: impl FnMut(String) -> N,
) -> Result<(Outcome, IdSource), ScriptedRefusal> {
    let (run, mut source) = Run::resume(definition, record).map_err(ScriptedRefusal::Resume)?;
    let outcome = drive(
        run,
        definition,
        behaviours,
        roster,
        &mut source,
        limits,
        Some(Answer {
            instance,
            given: Given::Person { text, route },
        }),
        keep,
    )
    .await?;
    Ok((outcome, source))
}

/// What a step handed to the caller is answered with: a text, or texts
/// composed, every context of it of the step's declared output type.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Supplied {
    /// One text, kept exactly.
    Text(String),
    /// Its parts in order, joined by `separator`.
    Composed {
        /// Each part, a text or texts composed.
        parts: Vec<Supplied>,
        /// What joins the parts.
        separator: String,
    },
}

/// How a step the caller performed itself came out.
#[derive(Clone, Copy, Debug)]
pub enum Supply<'a> {
    /// It produced this, the step's output.
    Output(&'a Supplied),
    /// It produced this, the step's output, reaching this ending.
    OutputAt {
        /// The output.
        supplied: &'a Supplied,
        /// The ending reached.
        ending: &'a str,
    },
    /// It failed, for this reason.
    Failed(&'a str),
}

/// [`answer_scripted`] with `supply` settling the step for `instance`: its output made from the
/// texts supplied, or the step failed. Refused as a person's text is.
// @A step answered with texts composed or as failed,TRACE_SCRIPTED_SUPPLY,trace,[],[DEC_TOOL_ANSWER_MADE_BY_THE_HOST, DEC_TOOL_ENDS_BY_EXIT_STATUS, DEC_TOOL_MUST_SUCCEED]
#[allow(clippy::too_many_arguments)]
pub async fn supply_scripted<N: Into<Onward>>(
    definition: &WorkflowDefinition,
    behaviours: &Behaviours,
    roster: &Roster,
    record: &str,
    instance: &str,
    supply: Supply<'_>,
    limits: Limits,
    keep: impl FnMut(String) -> N,
) -> Result<(Outcome, IdSource), ScriptedRefusal> {
    let (run, mut source) = Run::resume(definition, record).map_err(ScriptedRefusal::Resume)?;
    let outcome = drive(
        run,
        definition,
        behaviours,
        roster,
        &mut source,
        limits,
        Some(Answer {
            instance,
            given: Given::Supplied(supply),
        }),
        keep,
    )
    .await?;
    Ok((outcome, source))
}

/// What a caller brings back for a step it was handed and performed
/// elsewhere: the activations it spent there, the place it names for them,
/// and how the step came out.
#[derive(Clone, Copy, Debug)]
pub struct Elsewhere<'a> {
    /// The activations spent performing the step.
    pub activations: usize,
    /// Where they were spent: kept in the run's record, and not read.
    pub place: &'a str,
    /// How the step came out.
    pub came_out: CameOut<'a>,
}

/// How a step performed elsewhere came out.
#[derive(Clone, Copy, Debug)]
pub enum CameOut<'a> {
    /// It made this context, made anew as the step's output.
    // @An invoked run's result and ending carried as its step's,TRACE_SCRIPTED_CAME_OUT_AT_AN_ENDING,trace,[],[DEC_ENDING_A_BRANCH_OF_ITS_INSTANCE, DEC_PARTS_ACROSS_AN_INVOCATION]
    Made {
        /// The context, from any source of identifiers.
        output: &'a Context,
        /// The ending reached, or `None` for a step of a node type declaring none.
        ending: Option<&'a str>,
    },
    /// It failed, for this reason.
    Failed(&'a str),
    /// It failed for a reason that is the whole run's, such as its spending limit.
    FailedForTheRun(&'a str),
    /// The budget handed on for it ran out.
    OverBudget,
}

/// Resume the run `record` is a record of with `elsewhere` settling the step handed to its
/// caller for `instance`, and run it on as [`resume_scripted`] would. Refused, with nothing
/// reported, where the run awaits another step and where a context settles a router's.
// @A step settled with what was spent elsewhere,IMPL_SCRIPTED_SETTLE,impl,[CREQ_HOST_REPORTS_SPENT_WITH_ANSWER, CREQ_HOST_FAILS_ANSWERED_STEP, CREQ_HOST_ENDS_ANSWERED_OVER_BUDGET],[DEC_INVOKED_ENDING_SETTLES_THE_STEP, DEC_ONE_BUDGET_OR_NONE_FOR_AN_INVOCATION]
#[allow(clippy::too_many_arguments)]
pub async fn settle_scripted<N: Into<Onward>>(
    definition: &WorkflowDefinition,
    behaviours: &Behaviours,
    roster: &Roster,
    record: &str,
    instance: &str,
    elsewhere: Elsewhere<'_>,
    limits: Limits,
    keep: impl FnMut(String) -> N,
) -> Result<(Outcome, IdSource), ScriptedRefusal> {
    let (run, mut source) = Run::resume(definition, record).map_err(ScriptedRefusal::Resume)?;
    let outcome = drive(
        run,
        definition,
        behaviours,
        roster,
        &mut source,
        limits,
        Some(Answer {
            instance,
            given: Given::Elsewhere(elsewhere),
        }),
        keep,
    )
    .await?;
    Ok((outcome, source))
}

/// An answer to a step handed to the caller: the instance whose step it
/// answers, and what it is answered with.
#[derive(Clone, Copy)]
struct Answer<'a> {
    instance: &'a str,
    given: Given<'a>,
}

/// What a step is answered with: a person's text or, for a router's step, the
/// instances named - what came of performing it elsewhere - or texts composed.
#[derive(Clone, Copy)]
enum Given<'a> {
    Person {
        text: Option<&'a str>,
        route: Option<&'a [String]>,
    },
    Elsewhere(Elsewhere<'a>),
    Supplied(Supply<'a>),
}

/// What answering a step came to, once accepted.
enum Answered {
    /// The run has its output or its route.
    Reported,
    /// The activation fails with this.
    Failed(ScriptFailure),
    /// The budget handed on for it ran out.
    OverBudget,
    /// A gathering made before the step was looked for could not be, and the
    /// run ended so.
    Ended(RunEnding<ScriptFailure>),
}

/// Perform `run`'s activations until it ends or reaches a step a person
/// performs, handing `keep` a record when it starts and after each accepted
/// output - and, through [`serve`], after each answer - or refuse it for its
/// scripts, or for an answer it does not await.
///
/// `answer`, when given, is the instance a person's text was supplied for, the
/// text, and for a router's step the instances named, taken as the output of
/// the first activation the run offers.
// @A record handed over at the start and after each output,IMPL_SCRIPTED_RECORDS,impl,[CREQ_HOST_HANDS_RECORDS],[DEC_RECORD_AFTER_EACH_ANSWER]
#[allow(clippy::too_many_arguments)]
async fn drive<N: Into<Onward>>(
    mut run: Run<'_, ScriptFailure>,
    definition: &WorkflowDefinition,
    behaviours: &Behaviours,
    roster: &Roster,
    source: &mut IdSource,
    limits: Limits,
    answer: Option<Answer<'_>>,
    mut keep: impl FnMut(String) -> N,
) -> Result<Outcome, ScriptedRefusal> {
    let lent = Lent::new(source);

    let faults = behaviours.faults(definition);
    if !faults.is_empty() {
        return Err(ScriptedRefusal::Behaviours(faults));
    }

    if let Some(answer) = answer {
        match answered(&mut run, definition, behaviours, &lent, answer)? {
            Answered::Reported => {}
            Answered::Failed(failure) => {
                if !taken_as_declared(&mut run, &failure, &lent.source) {
                    return Ok(Outcome::Ended(fail(run, failure)));
                }
            }
            Answered::OverBudget => match run.over_budget() {
                Ok(ending) => return Ok(Outcome::Ended(ending)),
                Err(NothingOutstanding) => {
                    unreachable!("the step just answered is outstanding until it is reported")
                }
            },
            Answered::Ended(ending) => return Ok(Outcome::Ended(ending)),
        }
    }

    let mut keep = |record: String| keep(record).into();
    // The position is read from the loan, which is the source the scripts
    // draw from: what stands in the caller's place meanwhile is a fresh one.
    let mut env = Env {
        definition,
        behaviours,
        roster,
        limits,
        source: lent.source.clone(),
        keep: &mut keep,
    };
    let mut onward = (env.keep)(run.record(&env.source.borrow()));
    loop {
        let activation = match run.step() {
            Step::Ended(ending) => return Ok(Outcome::Ended(ending)),
            Step::Activate(activation) => activation,
            Step::Gather(instance) => {
                if let Err(ending) = gathered(&mut run, instance, &env.source) {
                    return Ok(Outcome::Ended(ending));
                }
                onward = (env.keep)(run.record(&env.source.borrow()));
                continue;
            }
        };

        // @A person's step handed to the caller with nothing run for it,IMPL_SCRIPTED_PERSON_STEP,impl,[CREQ_HOST_HANDS_OVER_PERSON_STEP]
        if behaviours.performed_by_person(activation.node_type()) {
            return Ok(Outcome::Awaiting(activation));
        }
        // @A step not begun once a pause was asked for and one begun gone on with,IMPL_SCRIPTED_PAUSED,impl,[CREQ_HOST_STOPS_BEFORE_A_STEP],[DEC_PAUSE_BETWEEN_TWO_STEPS]
        let begun = !run.exchanges().is_empty() || !run.used().is_empty();
        if onward == Onward::Pause && !begun {
            return Ok(Outcome::Paused(activation));
        }

        match perform_activation(&mut run, &activation, &mut env).await {
            performed @ (Performed::Output(..) | Performed::Routed(_)) => {
                let reported = match performed {
                    Performed::Routed(route) => report_route(&mut run, route),
                    // @A step's output reported with the ending its script returned,IMPL_SCRIPTED_ENDING_REPORTED,impl,[CREQ_HOST_TAKES_THE_ENDING_RETURNED],[DEC_SCRIPT_RETURNS_ITS_ENDING]
                    Performed::Output(output, Some(ending)) => run.produced_ending(output, &ending),
                    Performed::Output(output, None) => run.produced(output),
                    Performed::Stopped(_) => unreachable!("matched as an output or a route"),
                };
                if let Err(refusal) = reported {
                    let failure = ScriptFailure::OutputRefused(refusal);
                    if !taken_as_declared(&mut run, &failure, &env.source) {
                        return Ok(Outcome::Ended(fail(run, failure)));
                    }
                }
                onward = (env.keep)(run.record(&env.source.borrow()));
            }
            Performed::Stopped(Stop::Failed(failure)) => {
                if !taken_as_declared(&mut run, &failure, &env.source) {
                    return Ok(Outcome::Ended(fail(run, failure)));
                }
                onward = (env.keep)(run.record(&env.source.borrow()));
            }
            Performed::Stopped(Stop::Awaiting(step)) => return Ok(Outcome::Awaiting(step)),
            Performed::Stopped(Stop::Ended(ending)) => return Ok(Outcome::Ended(ending)),
        }
    }
}

/// What a scripted run is driven with, besides the run itself.
struct Env<'e> {
    definition: &'e WorkflowDefinition,
    behaviours: &'e Behaviours,
    roster: &'e Roster,
    limits: Limits,
    source: Rc<RefCell<IdSource>>,
    keep: &'e mut dyn FnMut(String) -> Onward,
}

/// How performing an activation came out.
enum Performed {
    /// Its output and the ending it reached, where its node type declares endings, not yet
    /// reported to the run.
    Output(Context, Option<String>),
    /// A router's route, not yet reported to the run.
    Routed(host::Route),
    /// The run cannot go on from it as it would from an output.
    Stopped(Stop),
}

/// Why performing an activation stopped the run, or where.
enum Stop {
    /// The activation failed, with the run's outstanding activation - the
    /// called one, when a call failed - still to be failed with it.
    Failed(ScriptFailure),
    /// A call reached a node type a person performs: the run awaits them.
    Awaiting(Activation),
    /// A call found the budget spent, and the run ended.
    Ended(RunEnding<ScriptFailure>),
}

/// Perform `activation` by running its node type's script, answering from `run`
/// whatever the script asks of it while it runs.
///
/// The script is polled here, and whenever it waits on the mailbox the question
/// is answered with the run this holds: an exchange held and a record handed
/// over, or a call performed as the run's next activation - the called node
/// type's own script performed by this same function, or its step handed to a
/// person. A script waiting on anything else - a provider - is waited on.
///
/// What the activation's record holds is handed to the script to be answered
/// from, and what its model may call is what its instance declares - nothing,
/// for a call's own activation.
///
/// Boxed, because performing a call's activation is this function again.
// @A script's questions answered from the run it is performed for,IMPL_SCRIPTED_YIELD,impl,[CREQ_HOST_PERFORMS_CALLS, CREQ_HOST_RECORD_AFTER_ANSWER, CREQ_HOST_CALL_REFUSAL_CARRIED, CREQ_HOST_HANDS_OVER_PERSON_STEP],[DEC_CALL_IS_AN_ACTIVATION, DEC_SCRIPT_REPLAYED_FROM_ITS_RECORD, DEC_REFUSED_CALL_ANSWERED]
fn perform_activation<'f>(
    run: &'f mut Run<'_, ScriptFailure>,
    activation: &'f Activation,
    env: &'f mut Env<'_>,
) -> std::pin::Pin<Box<dyn std::future::Future<Output = Performed> + 'f>> {
    Box::pin(async move {
        // The behaviour set has refused the run unless each type it names has
        // a person or exactly one script, and not both; a person's step never
        // reaches here.
        let script = env
            .behaviours
            .script_for(activation.node_type())
            .expect("every named type a person does not perform has exactly one script");
        let callees = named_of(env.definition, activation, |instance| &instance.calls);
        let uses = named_of(env.definition, activation, |instance| &instance.uses);
        let mut replay = host::Replay {
            exchanges: run.exchanges().to_vec(),
            used: run.used().to_vec(),
            ..host::Replay::default()
        };
        for exchange in &replay.exchanges {
            for call in exchange.calls() {
                if let Some(output) = run.called(call.id()) {
                    replay.outputs.insert(call.id().to_owned(), output.clone());
                }
            }
        }
        let mailbox = Rc::new(host::Mailbox::default());
        let performing =
            host::Performing {
                modules: env.behaviours.modules().to_vec(),
                callees,
                uses,
                replay,
                mailbox: mailbox.clone(),
                routes: activation.call().is_none()
                    && env.definition.node_types.iter().any(|declared| {
                        declared.name == activation.node_type() && declared.routes()
                    }),
                // @A script of a type with endings returning one whoever asked for it,IMPL_SCRIPTED_CALLED_ENDING,impl,[CREQ_HOST_TAKES_THE_ENDING_RETURNED, CREQ_HOST_PERFORMS_SCRIPT_CALLS],[DEC_SCRIPT_RETURNS_ITS_ENDING]
                endings: env.definition.node_types.iter().any(|declared| {
                    declared.name == activation.node_type() && !declared.endings.is_empty()
                }),
            };

        let source = env.source.clone();
        let roster = env.roster.clone();
        let mut script = std::pin::pin!(host::perform(
            script, activation, &source, &roster, env.limits, performing
        ));
        let mut stop = None;
        let performed = loop {
            let polled = std::future::poll_fn(|cx| match script.as_mut().poll(cx) {
                std::task::Poll::Ready(done) => std::task::Poll::Ready(Some(done)),
                std::task::Poll::Pending if mailbox.asking.borrow().is_some() => {
                    std::task::Poll::Ready(None)
                }
                std::task::Poll::Pending => std::task::Poll::Pending,
            })
            .await;
            match polled {
                Some(done) => break done,
                None => {
                    let asking = mailbox.asking.borrow_mut().take();
                    let given = match asking {
                        Some(asking) => serve(run, asking, env, &mut stop).await,
                        None => host::Given::Stop,
                    };
                    *mailbox.given.borrow_mut() = Some(given);
                }
            }
        };

        match (stop, performed) {
            (Some(stop), _) => Performed::Stopped(stop),
            (None, Ok(host::Produced::Output(output, ending))) => Performed::Output(output, ending),
            (None, Ok(host::Produced::Routed(route))) => Performed::Routed(route),
            (None, Err(failure)) => Performed::Stopped(Stop::Failed(failure)),
        }
    })
}

/// `route` reported to `run` as its script named it: by its instances or its branch.
fn report_route(run: &mut Run<'_, ScriptFailure>, route: host::Route) -> Result<(), OutputRefusal> {
    match route {
        host::Route::Instances(named) => run.routed(named),
        host::Route::Branch(named) => run.routed_to_branch(&named),
    }
}

/// `route`, the names a person answered a router's step with, reported to `run`: as instances, or
/// where they are no route and one name alone, as the branch of that name; refused as instances.
// @A person's one name taken as a branch where it is no route of instances,IMPL_SCRIPTED_PERSON_BRANCH,impl,[CREQ_HOST_TAKES_PERSON_BRANCH],[DEC_BRANCH_TAKEN_BY_ITS_NAME]
fn report_answer(run: &mut Run<'_, ScriptFailure>, route: &[String]) -> Result<(), OutputRefusal> {
    let refusal = match (run.routed(route.to_vec()), route) {
        (Err(refusal), [_]) => refusal,
        (reported, _) => return reported,
    };
    run.routed_to_branch(&route[0]).map_err(|_| refusal)
}

/// Answer one thing a script asked of `run`, noting in `stop` why the run cannot
/// go on when that is the answer.
async fn serve(
    run: &mut Run<'_, ScriptFailure>,
    asking: host::Asking,
    env: &mut Env<'_>,
    stop: &mut Option<Stop>,
) -> host::Given {
    let mut stopping = |why: Stop| {
        *stop = Some(why);
        host::Given::Stop
    };
    match asking {
        host::Asking::Exchange(exchange) => match run.exchange(exchange) {
            Ok(()) => {
                (env.keep)(run.record(&env.source.borrow()));
                host::Given::Held
            }
            Err(refusal) => stopping(Stop::Failed(ScriptFailure::ExchangeRefused(refusal))),
        },
        host::Asking::Call(call) => {
            if let Err(refusal) = run.call(call) {
                return host::Given::Refused(refusal);
            }
            let called = match run.step() {
                Step::Ended(ending) => return stopping(Stop::Ended(ending)),
                Step::Activate(called) => called,
                Step::Gather(_) => unreachable!("a call accepted is offered before any gathering"),
            };
            if env.behaviours.performed_by_person(called.node_type()) {
                // Handed over with a record holding the call, which is what the
                // person's answer resumes from.
                (env.keep)(run.record(&env.source.borrow()));
                return stopping(Stop::Awaiting(called));
            }
            match perform_activation(run, &called, env).await {
                Performed::Output(output, ending) => {
                    // A model's call reaches no ending: what it is told is the output.
                    let ending = ending.filter(|_| called.called_by_script());
                    let reported = match &ending {
                        Some(ending) => run.produced_ending(output.clone(), ending),
                        None => run.produced(output.clone()),
                    };
                    match reported {
                        Ok(()) => {
                            (env.keep)(run.record(&env.source.borrow()));
                            host::Given::Output(output, ending)
                        }
                        Err(refusal) => {
                            stopping(Stop::Failed(ScriptFailure::OutputRefused(refusal)))
                        }
                    }
                }
                // A call's activation is never a router's own, so its script
                // is held to one context; a route here is the run's to refuse.
                Performed::Routed(route) => match report_route(run, route) {
                    Ok(()) => unreachable!("a call's activation is not a router's own"),
                    Err(refusal) => stopping(Stop::Failed(ScriptFailure::OutputRefused(refusal))),
                },
                Performed::Stopped(why) => stopping(why),
            }
        }
    }
}

/// The node types the instance of `activation` names in the list `names` gives, each once, in the
/// order named - and none for a call's own activation, which has no instance of its own.
fn named_of(
    definition: &WorkflowDefinition,
    activation: &Activation,
    names: impl Fn(&agconflo_core::NodeInstance) -> &Vec<String>,
) -> Vec<NodeType> {
    if activation.call().is_some() {
        return Vec::new();
    }
    let declared = definition
        .instances
        .iter()
        .find(|instance| instance.name == activation.instance())
        .map(|instance| names(instance).clone())
        .unwrap_or_default();
    let mut callees: Vec<NodeType> = Vec::new();
    for name in declared {
        if callees.iter().any(|callee| callee.name == name) {
            continue;
        }
        if let Some(callee) = definition.node_types.iter().find(|t| t.name == name) {
            callees.push(callee.clone());
        }
    }
    callees
}

/// Report `text` as the output of the step a person performs for `instance`,
/// when that is the activation `run` offers - or refuse it, having reported
/// nothing.
///
/// The outer error is the refusal. The inner one is the step's failure, when
/// its output cannot be made or the run refuses it, and ends the run as a
/// script's failure would.
// @A person's text taken as the awaited step's output,IMPL_SCRIPTED_ANSWER,impl,[CREQ_HOST_TAKES_PERSON_TEXT, CREQ_HOST_REFUSES_ANSWER_WITHOUT_TEXT, CREQ_HOST_REFUSES_ANSWER_ELSEWHERE, CREQ_HOST_TAKES_PERSON_ROUTE, CREQ_HOST_REFUSES_BAD_PERSON_ROUTE, CREQ_HOST_REFUSES_PERSON_ROUTE_NOT_A_BRANCH, CREQ_HOST_TAKES_TEXTS_COMPOSED],[DEC_PERSON_ROUTE_IS_THE_ANSWER, DEC_ROUTER_BRANCHES_DECLARED, DEC_TOOL_ANSWER_MADE_BY_THE_HOST]
fn answered(
    run: &mut Run<'_, ScriptFailure>,
    definition: &WorkflowDefinition,
    behaviours: &Behaviours,
    lent: &Lent<'_>,
    answer: Answer<'_>,
) -> Result<Answered, ScriptedRefusal> {
    let Answer { instance, given } = answer;
    let refused = |offered: Option<&str>| ScriptedRefusal::NotAwaited {
        answered: instance.to_owned(),
        offered: offered.map(str::to_owned),
    };
    let activation = loop {
        match run.step() {
            Step::Ended(_) => return Err(refused(None)),
            Step::Activate(activation) => break activation,
            Step::Gather(gathering) => {
                if let Err(ending) = gathered(run, gathering, &lent.source) {
                    return Ok(Answered::Ended(ending));
                }
            }
        }
    };
    if activation.instance() != instance || !behaviours.performed_by_person(activation.node_type())
    {
        return Err(refused(Some(activation.instance())));
    }
    let routes = activation.call().is_none()
        && definition
            .node_types
            .iter()
            .any(|declared| declared.name == activation.node_type() && declared.routes());
    let refusing = |refusal: fn(String) -> ScriptedRefusal| Err(refusal(instance.to_owned()));
    // `supplied` made into a context of the type the activation declares.
    let described = |supplied: &Supplied| {
        let Some(declared) = activation.output() else {
            unreachable!("a node type that does not route declares an output");
        };
        made(&mut lent.source.borrow_mut(), declared, supplied)
    };
    // The step's output reported, once it could be made.
    let of_a_model = activation.call().is_some() && !activation.called_by_script();
    let produce = |run: &mut Run<'_, ScriptFailure>,
                   output: Result<Context, SourceExhausted>,
                   ending: Option<&str>| {
        // A model's call reaches no ending: what it is told is the output.
        match (output, ending.filter(|_| !of_a_model)) {
            (Err(exhausted), _) => Err(ScriptFailure::SourceExhausted(exhausted)),
            (Ok(output), Some(ending)) => Ok(run.produced_ending(output, ending)),
            (Ok(output), None) => Ok(run.produced(output)),
        }
    };
    let reported = match given {
        Given::Person { text, route } => match (routes, route, text) {
            (true, None, _) => {
                return refusing(|instance| ScriptedRefusal::RouteMissing { instance });
            }
            (true, Some(_), Some(_)) => {
                return refusing(|instance| ScriptedRefusal::TextForRouter { instance });
            }
            (true, Some(route), None) => report_answer(run, route),
            (false, Some(_), _) => {
                return refusing(|instance| ScriptedRefusal::RouteNotTaken { instance });
            }
            (false, None, None) => {
                return refusing(|instance| ScriptedRefusal::TextMissing { instance });
            }
            (false, None, Some(text)) => {
                match produce(run, described(&Supplied::Text(text.to_owned())), None) {
                    Err(failure) => return Ok(Answered::Failed(failure)),
                    Ok(reported) => reported,
                }
            }
        },
        // @A step the caller performed taken at its ending or as failed,IMPL_SCRIPTED_SUPPLIED,impl,[CREQ_HOST_TAKES_TEXTS_COMPOSED, CREQ_HOST_TAKES_THE_ENDING_SUPPLIED, CREQ_HOST_FAILS_ANSWERED_STEP],[DEC_TOOL_ENDS_BY_EXIT_STATUS, DEC_TOOL_MUST_SUCCEED]
        Given::Supplied(supply) => {
            let (supplied, ending) = match supply {
                Supply::Output(supplied) => (supplied, None),
                Supply::OutputAt { supplied, ending } => (supplied, Some(ending)),
                Supply::Failed(reason) => {
                    return Ok(Answered::Failed(ScriptFailure::Reported {
                        reason: reason.to_owned(),
                    }));
                }
            };
            if routes {
                return refusing(|instance| ScriptedRefusal::TextForRouter { instance });
            }
            match produce(run, described(supplied), ending) {
                Err(failure) => return Ok(Answered::Failed(failure)),
                Ok(reported) => reported,
            }
        }
        Given::Elsewhere(elsewhere) => {
            if routes && matches!(elsewhere.came_out, CameOut::Made { .. }) {
                return refusing(|instance| ScriptedRefusal::TextForRouter { instance });
            }
            if let Err(NothingOutstanding) =
                run.spent_elsewhere(elsewhere.activations, elsewhere.place)
            {
                unreachable!("the step just offered is outstanding");
            }
            match elsewhere.came_out {
                CameOut::Failed(reason) => {
                    return Ok(Answered::Failed(ScriptFailure::Reported {
                        reason: reason.to_owned(),
                    }));
                }
                CameOut::FailedForTheRun(reason) => {
                    return Ok(Answered::Failed(ScriptFailure::ReportedForTheRun {
                        reason: reason.to_owned(),
                    }));
                }
                CameOut::OverBudget => return Ok(Answered::OverBudget),
                // @An invoked run's result made anew as its step's output at its ending,IMPL_SCRIPTED_ENDING_ELSEWHERE,impl,[CREQ_HOST_MAKES_ELSEWHERE_ANEW, CREQ_RUNNER_PASSES_THE_INVOKED_ENDING],[DEC_ENDING_A_BRANCH_OF_ITS_INSTANCE, DEC_PARTS_ACROSS_AN_INVOCATION]
                CameOut::Made { output, ending } => {
                    let anew = output.made_anew(&mut lent.source.borrow_mut());
                    match produce(run, anew, ending) {
                        Err(failure) => return Ok(Answered::Failed(failure)),
                        Ok(reported) => reported,
                    }
                }
            }
        }
    };
    Ok(match reported {
        Ok(()) => Answered::Reported,
        Err(refusal @ (OutputRefusal::NoEdgeTo { .. } | OutputRefusal::NotABranch { .. })) => {
            return Err(ScriptedRefusal::RouteRefused(refusal));
        }
        Err(refusal) => Answered::Failed(ScriptFailure::OutputRefused(refusal)),
    })
}

/// The context `supplied` describes, each of its contexts declared `declared`
/// and issued by `source`, parts before what composes them.
// @Texts composed made into one context from the run's source,IMPL_SCRIPTED_COMPOSED_ANSWER,impl,[CREQ_HOST_TAKES_TEXTS_COMPOSED],[DEC_TOOL_ANSWER_MADE_BY_THE_HOST]
fn made(
    source: &mut IdSource,
    declared: &ContextType,
    supplied: &Supplied,
) -> Result<Context, SourceExhausted> {
    match supplied {
        Supplied::Text(text) => Context::text(source, declared.clone(), text.as_str()),
        Supplied::Composed { parts, separator } => {
            let parts = parts
                .iter()
                .map(|part| made(source, declared, part))
                .collect::<Result<Vec<_>, _>>()?;
            Context::compose(source, declared.clone(), &parts, separator)
        }
    }
}

/// The caller's identifier source, lent to the scripts for the length of a run.
/// Dropping the loan puts the source back where it came from, advanced past
/// every identifier the run issued.
// @The caller's source lent and put back,TRACE_SCRIPTED_LENT,trace,[],[NOTE_HOST_OWNED_HANDLES]
struct Lent<'a> {
    home: &'a mut IdSource,
    source: Rc<RefCell<IdSource>>,
}

impl<'a> Lent<'a> {
    fn new(home: &'a mut IdSource) -> Self {
        let source = Rc::new(RefCell::new(std::mem::take(home)));
        Self { home, source }
    }
}

impl Drop for Lent<'_> {
    fn drop(&mut self) {
        *self.home = std::mem::take(&mut *self.source.borrow_mut());
    }
}

/// The gathering of `instance` the run handed over, composed from `source` and taken - or the
/// run's ending with that instance failed, when the source has nothing left to issue.
// @A gathering composed from the run's source when the run hands it over,IMPL_SCRIPTED_GATHERED,impl,[CREQ_HOST_GATHERS],[DEC_GATHERING_COMPOSED_BY_THE_CALLER]
fn gathered(
    run: &mut Run<'_, ScriptFailure>,
    instance: String,
    source: &RefCell<IdSource>,
) -> Result<(), RunEnding<ScriptFailure>> {
    match run.gather(&mut source.borrow_mut()) {
        Ok(()) => Ok(()),
        Err(GatherRefusal::SourceExhausted) => Err(RunEnding::NodeFailed {
            instance,
            failure: ScriptFailure::SourceExhausted(SourceExhausted),
        }),
        Err(refusal) => unreachable!("the run just handed over this gathering: {refusal}"),
    }
}

/// Whether `failure`, the outstanding activation's, was taken where the workflow declares it: one
/// of its own and not the run's, as the failure of its item or of its instance's pass, made from
/// `source`. `false`, the run as it was.
// @An activation's own failure reported to the run where it is declared,IMPL_SCRIPTED_ITEM_FAILURE,impl,[CREQ_HOST_TAKES_ITEM_FAILURE, CREQ_HOST_TAKES_PASS_FAILURE],[DEC_ITEM_FAILURE_IS_ITS_OWN, DEC_PASS_FAILURE_IS_ITS_OWN]
fn taken_as_declared(
    run: &mut Run<'_, ScriptFailure>,
    failure: &ScriptFailure,
    source: &RefCell<IdSource>,
) -> bool {
    !failure.is_the_runs()
        && run
            .fail_item(&failure.to_string(), &mut source.borrow_mut())
            .is_ok()
}

/// End `run` with `failure` for the activation it has outstanding. A refused
/// output is not answered again.
// @A refused output fails its activation,IMPL_SCRIPTED_FAIL,impl,[CREQ_HOST_OUTPUT_REFUSAL_CARRIED]
fn fail(run: Run<'_, ScriptFailure>, failure: ScriptFailure) -> RunEnding<ScriptFailure> {
    match run.fail(failure) {
        Ok(ending) => ending,
        Err(NothingOutstanding) => {
            unreachable!("the activation just performed is outstanding until it is reported")
        }
    }
}

// --- test builders -----------------------------------------------------------
// For every module's tests.

#[cfg(test)]
use agconflo_core::{TypeCatalogue, read_node_types, read_workflow};

/// The definition `flow` describes, over the node types `types` declares - both
/// TOML documents, read the way a caller would read them.
#[cfg(test)]
pub(crate) fn workflow(types: &str, flow: &str) -> WorkflowDefinition {
    let types = read_node_types("types.toml", types).expect("the node types read");
    let catalogue = TypeCatalogue::gather([types]).expect("each type declared once");
    read_workflow("flow.toml", flow, &catalogue)
        .expect("the workflow reads")
        .0
}

/// Limits small enough that a case meeting one does so in milliseconds.
#[cfg(test)]
pub(crate) const SMALL: Limits = Limits {
    instructions: 200_000,
    memory: 2 << 20,
    model_calls: 2,
};

/// Drive `future` to its end on a current-thread runtime of its own, its drivers
/// enabled for the stub a model call reaches.
// @A scripted run driven on this thread,TRACE_SCRIPTED_BLOCK,trace,[],[DEC_BEHAVIOUR_ASYNC]
#[cfg(test)]
pub(crate) fn block<F: std::future::Future>(future: F) -> F::Output {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("a runtime")
        .block_on(future)
}

/// A roster mapping no role, for runs whose scripts call no model, built once
/// per thread and cloned.
// @One test client per thread,TRACE_SCRIPTED_ONE_TEST_CLIENT,trace,[],[NOTE_SCRIPTED_ONE_TEST_CLIENT]
#[cfg(test)]
pub(crate) fn offline() -> Roster {
    thread_local! {
        static OFFLINE: Roster = Roster::new(genai::Client::builder().build().expect("a client"));
    }
    OFFLINE.with(Roster::clone)
}

/// A context of type `declared` holding `text`, from `source`.
#[cfg(test)]
pub(crate) fn note(source: &mut IdSource, declared: &str, text: &str) -> Context {
    let declared = ContextType::new(declared).expect("a non-empty type name");
    Context::text(source, declared, text).expect("a fresh source issues")
}

/// Run `definition` with `behaviours` under the small limits, the instance
/// `given` names given its text for its parameter `input`, and no model.
#[cfg(test)]
pub(crate) fn run_with(
    definition: &WorkflowDefinition,
    behaviours: &Behaviours,
    given: Option<(&str, &str)>,
) -> Result<Outcome, ScriptedRefusal> {
    run_with_roster(definition, behaviours, &offline(), given)
}

/// As [`run_with`], with the scripts' model calls going through `roster`.
#[cfg(test)]
pub(crate) fn run_with_roster(
    definition: &WorkflowDefinition,
    behaviours: &Behaviours,
    roster: &Roster,
    given: Option<(&str, &str)>,
) -> Result<Outcome, ScriptedRefusal> {
    let mut source = IdSource::new();
    let mut arguments = Arguments::new();
    if let Some((instance, text)) = given {
        let argument = note(&mut source, "note", text);
        arguments = arguments.supply(instance, "input", argument);
    }
    block(run_scripted(
        definition,
        behaviours,
        roster,
        arguments,
        &mut source,
        20,
        SMALL,
        |_| {},
    ))
}

/// What a completed run rendered, or a panic naming how it ended instead.
#[cfg(test)]
pub(crate) fn rendered(ending: Result<Outcome, ScriptedRefusal>) -> String {
    match ending {
        Ok(Outcome::Ended(RunEnding::Completed(result))) => result.render().into_owned(),
        other => panic!("expected the run to complete, got {other:?}"),
    }
}

/// The failure a run ended on and the instance it was reported for, or a panic
/// naming how it ended instead.
#[cfg(test)]
pub(crate) fn failed(ending: Result<Outcome, ScriptedRefusal>) -> (String, ScriptFailure) {
    match ending {
        Ok(Outcome::Ended(RunEnding::NodeFailed { instance, failure })) => (instance, failure),
        other => panic!("expected an activation to fail, got {other:?}"),
    }
}

/// A script that passes its input on, composed with a word of its own.
#[cfg(test)]
pub(crate) fn appending(word: &str) -> String {
    format!(
        "local given, host = ...\nreturn host.compose(host.output, {{given.input, host.text(host.output, '{word}')}}, ' ')"
    )
}

/// Node types for a chain: `seed` takes the run's argument, `step` passes its
/// input on. Both are `note` in and `note` out.
#[cfg(test)]
pub(crate) const CHAIN_TYPES: &str = "\
[types.seed]
required = { input = \"note\" }
output = \"note\"

[types.step]
required = { input = \"note\" }
output = \"note\"
";

/// `first`, a `seed` given its input by the run, followed by `second` and `third`, each a `step`
/// bound to the one before; `third` is designated.
#[cfg(test)]
pub(crate) const CHAIN: &str = "\
name = \"chain\"
output = \"third\"

[instances.first]
node_type = \"seed\"

[instances.second]
node_type = \"step\"
bindings = { input = \"first\" }

[instances.third]
node_type = \"step\"
bindings = { input = \"second\" }
";

#[cfg(test)]
#[test]
fn arguments_from_another_source_fail() {
    let definition = workflow(CHAIN_TYPES, CHAIN);

    // Two scripts, two shapes. The first makes its output directly, so the
    // output itself repeats the argument's identifier. The second composes its
    // input with a word, so the word - a part - repeats it and the output does
    // not.
    let direct = "local given, host = ...\nreturn host.text(host.output, 'made')";
    for (script, shared_in_a_part) in [(direct, false), (appending("seeded").as_str(), true)] {
        let behaviours = Behaviours::new().define("seed", "seed.lua", script).define(
            "step",
            "step.lua",
            &appending("stepped"),
        );

        // The argument is made from one source and the run given a fresh other,
        // so the first context a script makes repeats the argument's identifier.
        let argument = note(&mut IdSource::new(), "note", "hello");
        let held = argument.id();
        let arguments = Arguments::new().supply("first", "input", argument);
        let ending = block(run_scripted(
            &definition,
            &behaviours,
            &offline(),
            arguments,
            &mut IdSource::new(),
            20,
            SMALL,
            |_| {},
        ));

        let (instance, failure) = failed(ending);
        assert_eq!(instance, "first");
        let refusal = if shared_in_a_part {
            agconflo_core::OutputRefusal::IdentifierShared {
                instance: "first".to_owned(),
                id: held,
            }
        } else {
            agconflo_core::OutputRefusal::IdentifierHeld {
                instance: "first".to_owned(),
                id: held,
            }
        };
        assert_eq!(failure, ScriptFailure::OutputRefused(refusal), "{script}");
    }
}

#[cfg(test)]
#[test]
fn changed_script_changes_the_result() {
    let definition = workflow(CHAIN_TYPES, CHAIN);
    let with = |word: &str| {
        Behaviours::new()
            .define("seed", "seed.lua", &appending("seeded"))
            .define("step", "step.lua", &appending(word))
    };

    // One build, one workflow, two scripts for `step`: two results, differing
    // exactly as the scripts do.
    let one = rendered(run_with(
        &definition,
        &with("one"),
        Some(("first", "hello")),
    ));
    let two = rendered(run_with(
        &definition,
        &with("two"),
        Some(("first", "hello")),
    ));
    assert_eq!(one, "hello seeded one one");
    assert_eq!(two, "hello seeded two two");
}

#[cfg(test)]
proptest::proptest! {
    /// For any chain whose scripts each append a word of their own, the run
    /// completes and its result is the argument followed by every word in the
    /// order the chain ran.
    #[test]
    fn workflows_run_to_completion(
        argument in "[a-z]{1,8}",
        words in proptest::collection::vec("[a-z0-9]{1,8}", 1..6),
    ) {
        let mut types = String::new();
        let mut flow = format!("name = \"chain\"\noutput = \"n{}\"\n", words.len() - 1);
        let mut behaviours = Behaviours::new();
        for (index, word) in words.iter().enumerate() {
            types += &format!(
                "[types.t{index}]\nrequired = {{ input = \"note\" }}\noutput = \"note\"\n"
            );
            flow += &format!("\n[instances.n{index}]\nnode_type = \"t{index}\"\n");
            if index > 0 {
                flow += &format!("bindings = {{ input = \"n{}\" }}\n", index - 1);
            }
            behaviours = behaviours.define(&format!("t{index}"), &format!("t{index}.lua"), &appending(word));
        }

        let definition = workflow(&types, &flow);
        let result = rendered(run_with(&definition, &behaviours, Some(("n0", &argument))));
        proptest::prop_assert_eq!(result, format!("{argument} {}", words.join(" ")));
    }
}

#[cfg(test)]
#[test]
fn same_workflow_two_providers() {
    let stub = crate::models::Stub::answering(200, "an answer");
    let calling = "local given, host = ...\nlocal answer = host.complete('drafting', given.input)\nreturn host.compose(host.output, {given.input, answer}, ' / ')";
    let behaviours = Behaviours::new()
        .define("seed", "seed.lua", calling)
        .define("step", "step.lua", &appending("stepped"));
    let definition = workflow(CHAIN_TYPES, CHAIN);

    // Nothing in the workflow or its scripts changes between the two runs;
    // only the caller's roster does.
    let mut paths = Vec::new();
    for model in ["openai::gpt-draft", "anthropic::claude-draft"] {
        let roster = Roster::new(crate::models::client_for(&stub.base)).map("drafting", model);
        let result = rendered(run_with_roster(
            &definition,
            &behaviours,
            &roster,
            Some(("first", "hello")),
        ));
        assert_eq!(result, "hello / an answer stepped stepped");
        paths.push(stub.requests().last().expect("a request").0.clone());
    }
    assert_eq!(paths, ["/v1/chat/completions", "/v1/messages"]);
}

#[cfg(test)]
#[test]
fn source_handed_back_advanced() {
    let definition = workflow(CHAIN_TYPES, CHAIN);
    let behaviours = Behaviours::new()
        .define("seed", "seed.lua", &appending("seeded"))
        .define("step", "step.lua", &appending("stepped"));
    let mut source = IdSource::new();
    let argument = note(&mut source, "note", "hello");
    let arguments = Arguments::new().supply("first", "input", argument);

    let ending = block(run_scripted(
        &definition,
        &behaviours,
        &offline(),
        arguments,
        &mut source,
        20,
        SMALL,
        |_| {},
    ));
    let Outcome::Ended(RunEnding::Completed(result)) = ending.expect("starts") else {
        panic!("expected completion")
    };

    // What the caller's source issues next is new to everything the run made.
    let after = note(&mut source, "note", "later");
    let mut issued: Vec<_> = result.lineage().iter().map(|c| c.id()).collect();
    issued.push(result.id());
    assert!(
        !issued.contains(&after.id()),
        "{:?} was issued in the run",
        after.id()
    );
}

#[cfg(test)]
#[test]
fn records_handed_over() {
    let definition = workflow(CHAIN_TYPES, CHAIN);
    let broken = "local given, host = ...\nerror('broken')";
    for (step, expected) in [(appending("stepped"), 4), (broken.to_owned(), 2)] {
        let behaviours = Behaviours::new()
            .define("seed", "seed.lua", &appending("seeded"))
            .define("step", "step.lua", &step);
        let mut source = IdSource::new();
        let argument = note(&mut source, "note", "hello");
        let mut records = Vec::new();
        let ending = block(run_scripted(
            &definition,
            &behaviours,
            &offline(),
            Arguments::new().supply("first", "input", argument),
            &mut source,
            20,
            SMALL,
            |record| records.push(record),
        ));
        assert!(ending.is_ok(), "{ending:?}");

        // One at the start and one after each accepted output, the one after
        // the i-th holding i outputs and no later one; and each a record of a
        // run of this workflow.
        assert_eq!(records.len(), expected, "{step}");
        for (outputs, record) in records.iter().enumerate() {
            assert_eq!(outputs_in(record), outputs, "{record}");
            let resumed = Run::<ScriptFailure>::resume(&definition, record);
            assert!(resumed.is_ok(), "{:?}\n{record}", resumed.err());
        }
    }
}

#[cfg(test)]
#[test]
fn interrupted_run_resumes() {
    // Three nodes each calling a model, the provider answering two calls and
    // holding the third.
    let calling = "local given, host = ...\nlocal answer = host.complete('drafting', given.input)\nreturn host.compose(host.output, {given.input, answer}, ' ')";
    let behaviours = Behaviours::new()
        .define("seed", "seed.lua", calling)
        .define("step", "step.lua", calling);
    let definition = workflow(CHAIN_TYPES, CHAIN);
    let roster = |stub: &crate::models::Stub| {
        Roster::new(crate::models::client_for(&stub.base)).map("drafting", "openai::m")
    };

    let holding = crate::models::Stub::holding_after(2, "an answer");
    let first = roster(&holding);
    let mut source = IdSource::new();
    let argument = note(&mut source, "note", "hello");
    let mut records = Vec::new();
    let interrupted = block(async {
        tokio::select! {
            ending = run_scripted(
                &definition,
                &behaviours,
                &first,
                Arguments::new().supply("first", "input", argument),
                &mut source,
                20,
                SMALL,
                |record| records.push(record),
            ) => Some(ending),
            () = async {
                while holding.requests().len() < 3 {
                    tokio::task::yield_now().await;
                }
            } => None,
        }
    });
    assert!(
        interrupted.is_none(),
        "the run was dropped during its third call"
    );
    let last = records.last().expect("records were handed over");
    assert_eq!(outputs_in(last), 2, "two outputs recorded:\n{last}");

    // Resumed from the last record against a provider that answers: one call,
    // for the activation that was interrupted.
    let answering = crate::models::Stub::answering(200, "an answer");
    let (ending, _) = block(resume_scripted(
        &definition,
        &behaviours,
        &roster(&answering),
        last,
        SMALL,
        |_| {},
    ))
    .expect("resumes");
    assert_eq!(answering.requests().len(), 1);
    let Outcome::Ended(RunEnding::Completed(resumed)) = ending else {
        panic!("expected completion, got {ending:?}")
    };

    // The result an uninterrupted run gives, identifiers included: the first
    // half's contexts are the ones it recorded.
    let whole = crate::models::Stub::answering(200, "an answer");
    let mut source = IdSource::new();
    let argument = note(&mut source, "note", "hello");
    let ending = block(run_scripted(
        &definition,
        &behaviours,
        &roster(&whole),
        Arguments::new().supply("first", "input", argument),
        &mut source,
        20,
        SMALL,
        |_| {},
    ));
    let Ok(Outcome::Ended(RunEnding::Completed(uninterrupted))) = ending else {
        panic!("expected completion, got {ending:?}")
    };
    assert_eq!(whole.requests().len(), 3);
    assert_eq!(resumed.render(), uninterrupted.render());
    assert_eq!(resumed.id(), uninterrupted.id());
    let ids = |context: &agconflo_core::Context| {
        let mut ids: Vec<String> = context
            .lineage()
            .iter()
            .map(|c| format!("{:?}", c.id()))
            .collect();
        ids.sort();
        ids
    };
    assert_eq!(ids(&resumed), ids(&uninterrupted));
}

/// A run of [`CHAIN`], whose three steps each ask a model once, told by `onward` after each record
/// of one start or resume, counted from one, and resumed each time it pauses: what it came to, and
/// the instance it paused before each time.
#[cfg(test)]
fn paused_and_resumed(
    stub: &crate::models::Stub,
    onward: impl Fn(usize) -> Onward,
) -> (String, Vec<String>) {
    let calling = "local given, host = ...\nlocal answer = host.complete('drafting', given.input)\nreturn host.compose(host.output, {given.input, answer}, ' ')";
    let behaviours = Behaviours::new()
        .define("seed", "seed.lua", calling)
        .define("step", "step.lua", calling);
    let definition = workflow(CHAIN_TYPES, CHAIN);
    let roster = Roster::new(crate::models::client_for(&stub.base)).map("drafting", "openai::m");
    let mut source = IdSource::new();
    let argument = note(&mut source, "note", "hello");
    let mut latest = String::new();
    let mut handed = 0;
    let mut outcome = block(run_scripted(
        &definition,
        &behaviours,
        &roster,
        Arguments::new().supply("first", "input", argument),
        &mut source,
        20,
        SMALL,
        |record| {
            latest = record;
            handed += 1;
            onward(handed)
        },
    ))
    .expect("it starts");
    let mut before = Vec::new();
    while let Outcome::Paused(step) = &outcome {
        before.push(step.instance().to_owned());
        assert!(before.len() < 10, "it goes on once resumed: {before:?}");
        let record = latest.clone();
        handed = 0;
        outcome = block(resume_scripted(
            &definition,
            &behaviours,
            &roster,
            &record,
            SMALL,
            |record| {
                latest = record;
                handed += 1;
                onward(handed)
            },
        ))
        .expect("it resumes")
        .0;
    }
    (rendered(Ok(outcome)), before)
}

#[cfg(test)]
#[test]
fn pauses_between_two_steps() {
    let whole = crate::models::Stub::answering(200, "an answer");
    let (uninterrupted, never) = paused_and_resumed(&whole, |_| Onward::On);
    assert!(never.is_empty(), "{never:?}");

    // Asked from the first answer on, which is handed over in the midst of a step: that step is
    // finished and the next one not begun, each time.
    let stub = crate::models::Stub::answering(200, "an answer");
    let (result, before) = paused_and_resumed(&stub, |handed| match handed {
        1 => Onward::On,
        _ => Onward::Pause,
    });
    assert_eq!(before, ["second", "third"]);
    assert_eq!(result, uninterrupted);
    assert_eq!(stub.requests().len(), 3, "no step is performed twice");
}

#[cfg(test)]
#[test]
fn asked_at_the_start_begins_nothing() {
    let definition = workflow(CHAIN_TYPES, CHAIN);
    let behaviours = Behaviours::new()
        .define("seed", "seed.lua", RAN)
        .define("step", "step.lua", RAN);
    let mut source = IdSource::new();
    let argument = note(&mut source, "note", "hello");
    let outcome = block(run_scripted(
        &definition,
        &behaviours,
        &offline(),
        Arguments::new().supply("first", "input", argument),
        &mut source,
        20,
        SMALL,
        |_| Onward::Pause,
    ));
    match outcome {
        Ok(Outcome::Paused(step)) => assert_eq!(step.instance(), "first"),
        other => panic!("expected it paused before its first step, got {other:?}"),
    }
}

#[cfg(test)]
#[test]
fn begun_step_finished_before_a_pause() {
    let definition = workflow(YIELD_TYPES, YIELDING);
    let behaviours = yielding_behaviours("What is amber-7?", LOOKUP);
    let stub = Stub::replying(vec![
        looking_up("call_7", "amber-7"),
        Reply::text("amber-7: the harbour is closed"),
    ]);
    let (_, records) = run_keeping(
        &definition,
        &behaviours,
        &roster_at(&stub, "openai::m"),
        CALLING,
    );
    // Resumed from the record of the first answer, and of the call it made, and asked to pause at
    // once: the step is begun, and so finished.
    let begun: Vec<&String> = records
        .iter()
        .filter(|record| ["exchange", "call"].contains(&kinds(record).last().map_or("", |k| k)))
        .collect();
    assert!(!begun.is_empty(), "a record in the midst of the step");
    for record in begun {
        let stub = Stub::replying(vec![Reply::text("amber-7: the harbour is closed")]);
        let (outcome, _) = block(resume_scripted(
            &definition,
            &behaviours,
            &roster_at(&stub, "openai::m"),
            record,
            CALLING,
            |_| Onward::Pause,
        ))
        .expect("it resumes");
        assert_eq!(
            rendered(Ok(outcome)),
            "amber-7: the harbour is closed",
            "{record}"
        );
    }
}

#[cfg(test)]
#[test]
fn person_step_awaited_though_asked_to_pause() {
    let definition = workflow(REVIEWED_TYPES, REVIEWED);
    let mut source = IdSource::new();
    let argument = note(&mut source, "note", "hello");
    let mut handed = 0;
    let outcome = block(run_scripted(
        &definition,
        &reviewed(CLOSING),
        &offline(),
        Arguments::new().supply("first", "input", argument),
        &mut source,
        20,
        SMALL,
        |_| {
            handed += 1;
            if handed == 1 {
                Onward::On
            } else {
                Onward::Pause
            }
        },
    ));
    match outcome {
        Ok(Outcome::Awaiting(step)) => assert_eq!(step.instance(), "second"),
        other => panic!("expected the person's step awaited, got {other:?}"),
    }
}

/// Node types for a reviewed draft: `seed` drafts from the run's argument,
/// `review` gives a verdict on the draft, and `close` takes both.
#[cfg(test)]
const REVIEWED_TYPES: &str = "\
[types.seed]
required = { input = \"note\" }
output = \"note\"

[types.review]
required = { input = \"note\" }
output = \"verdict\"

[types.close]
required = { draft = \"note\", verdict = \"verdict\" }
output = \"note\"
";

/// `first`, a `seed` given its input by the run; `second`, a `review` of it; `third`, a `close`
/// bound to both, and designated.
#[cfg(test)]
const REVIEWED: &str = "\
name = \"reviewed\"
output = \"third\"

[instances.first]
node_type = \"seed\"

[instances.second]
node_type = \"review\"
bindings = { input = \"first\" }

[instances.third]
node_type = \"close\"
bindings = { draft = \"first\", verdict = \"second\" }
";

/// A script composing a draft and its verdict.
#[cfg(test)]
const CLOSING: &str = "local given, host = ...\nreturn host.compose(host.output, {given.draft, given.verdict}, ' / ')";

/// A script that fails if it runs at all.
#[cfg(test)]
const RAN: &str = "error('ran')";

/// Behaviours for [`REVIEWED`]: `review` performed by a person, `close` by
/// `closing`.
#[cfg(test)]
fn reviewed(closing: &str) -> Behaviours {
    Behaviours::new()
        .define("seed", "seed.lua", &appending("seeded"))
        .person("review")
        .define("close", "close.lua", closing)
}

/// [`REVIEWED`] run from `hello` with `behaviours` and `budget` until it stops,
/// with every record it handed over.
#[cfg(test)]
fn reviewed_until_it_stops(
    behaviours: &Behaviours,
    budget: usize,
) -> (Result<Outcome, ScriptedRefusal>, Vec<String>) {
    let definition = workflow(REVIEWED_TYPES, REVIEWED);
    let mut source = IdSource::new();
    let argument = note(&mut source, "note", "hello");
    let mut records = Vec::new();
    let outcome = block(run_scripted(
        &definition,
        behaviours,
        &offline(),
        Arguments::new().supply("first", "input", argument),
        &mut source,
        budget,
        SMALL,
        |record| records.push(record),
    ));
    (outcome, records)
}

/// How many outputs a record's text holds: its events that are outputs, read
/// from the text rather than from a resumed run.
#[cfg(test)]
fn outputs_in(record: &str) -> usize {
    record
        .lines()
        .filter(|line| line.starts_with("output = "))
        .count()
}

/// The identifiers of an activation's inputs, by parameter.
#[cfg(test)]
fn input_ids(activation: &Activation) -> Vec<(String, agconflo_core::ContextId)> {
    activation
        .inputs()
        .iter()
        .map(|(parameter, context)| (parameter.clone(), context.id()))
        .collect()
}

#[cfg(test)]
#[test]
fn person_step_handed_over() {
    // `close` fails if it runs, so a host running past the person's step ends
    // the run on its failure.
    let (outcome, records) = reviewed_until_it_stops(&reviewed(RAN), 3);
    let Ok(Outcome::Awaiting(activation)) = outcome else {
        panic!("expected the person's step handed over, got {outcome:?}")
    };
    assert_eq!(activation.instance(), "second");
    assert_eq!(activation.output().map(|t| t.as_str()), Some("verdict"));
    let [(parameter, input)] = activation.inputs() else {
        panic!("one input, got {:?}", activation.inputs())
    };
    assert_eq!(
        (parameter.as_str(), &*input.render()),
        ("input", "hello seeded")
    );

    // At the start and after `first`'s output, and none as the step was handed
    // over. The input is the context the last record holds, by identifier:
    // the step a run resumed from it offers carries the same one.
    assert_eq!(records.len(), 2);
    let definition = workflow(REVIEWED_TYPES, REVIEWED);
    let (mut resumed, _) =
        Run::<ScriptFailure>::resume(&definition, &records[1]).expect("the record resumes");
    let Step::Activate(offered) = resumed.step() else {
        panic!("the resumed run offers the person's step")
    };
    assert_eq!(input_ids(&offered), input_ids(&activation));
}

#[cfg(test)]
proptest::proptest! {
    /// For any text, the person's answer is kept exactly, as a context of the
    /// type the step declares, and the run completes on a budget exactly its
    /// length.
    #[test]
    fn person_text_becomes_output(
        text in proptest::prop_oneof![
            proptest::strategy::Just(String::new()),
            proptest::strategy::Just(" \r\n looks right \r \n\t".to_owned()),
            proptest::arbitrary::any::<String>(),
        ],
    ) {
        let (outcome, records) = reviewed_until_it_stops(&reviewed(CLOSING), 3);
        proptest::prop_assert!(matches!(outcome, Ok(Outcome::Awaiting(_))), "{:?}", outcome);
        let definition = workflow(REVIEWED_TYPES, REVIEWED);

        let mut after = Vec::new();
        let answered = block(answer_scripted(
            &definition,
            &reviewed(CLOSING),
            &offline(),
            records.last().expect("records were handed over"),
            "second",
            Some(&text),
            None,
            SMALL,
            |record| after.push(record),
        ));
        let Ok((Outcome::Ended(RunEnding::Completed(result)), _)) = answered else {
            let message = format!("expected completion, got {answered:?}");
            return Err(proptest::test_runner::TestCaseError::fail(message));
        };

        // The result is the draft and the verdict; the verdict is the text.
        let [draft, verdict] = result.parts() else {
            return Err(proptest::test_runner::TestCaseError::fail("two parts"));
        };
        proptest::prop_assert_eq!(&*draft.render(), "hello seeded");
        proptest::prop_assert_eq!(verdict.declared_type().as_str(), "verdict");
        proptest::prop_assert_eq!(&*verdict.render(), text.as_str());

        // After the answer and after `third`'s output; the first holds the
        // answer and resumes.
        proptest::prop_assert_eq!(after.len(), 2);
        proptest::prop_assert_eq!(outputs_in(&after[0]), 2);
        let resumed = Run::<ScriptFailure>::resume(&definition, &after[0]);
        proptest::prop_assert!(resumed.is_ok(), "{:?}", resumed.err());
    }
}

#[cfg(test)]
#[test]
fn exhausted_source_fails_the_step() {
    let (_, records) = reviewed_until_it_stops(&reviewed(CLOSING), 3);
    let parked = records.last().expect("records were handed over");
    let position = parked
        .lines()
        .find(|line| line.starts_with("source = "))
        .expect("a record carries its source");
    let exhausted = parked.replace(position, "source = \"exhausted\"");

    // The record is sound - an exhausted source has issued every identifier it
    // holds - and the person's answer cannot be issued under anything.
    let definition = workflow(REVIEWED_TYPES, REVIEWED);
    let answered = block(answer_scripted(
        &definition,
        &reviewed(CLOSING),
        &offline(),
        &exhausted,
        "second",
        Some("looks right"),
        None,
        SMALL,
        |_| {},
    ));
    let Ok((Outcome::Ended(RunEnding::NodeFailed { instance, failure }), _)) = answered else {
        panic!("expected the step to fail, got {answered:?}")
    };
    assert_eq!(instance, "second");
    assert_eq!(
        failure,
        ScriptFailure::SourceExhausted(agconflo_core::SourceExhausted)
    );
}

/// Texts composed, nested up to three deep, each composition with a separator
/// of its own, empty included; texts of any characters, CR, LF and NUL among them.
#[cfg(test)]
fn any_supplied() -> impl proptest::strategy::Strategy<Value = Supplied> {
    use proptest::prelude::*;
    let text = proptest::collection::vec(any::<char>(), 0..12).prop_map(String::from_iter);
    let separator = proptest::collection::vec(any::<char>(), 0..3).prop_map(String::from_iter);
    text.prop_map(Supplied::Text)
        .prop_recursive(3, 24, 4, move |inner| {
            (proptest::collection::vec(inner, 0..4), separator.clone())
                .prop_map(|(parts, separator)| Supplied::Composed { parts, separator })
        })
}

/// What `supplied` renders as, worked out from its texts alone.
#[cfg(test)]
fn joined(supplied: &Supplied) -> String {
    match supplied {
        Supplied::Text(text) => text.clone(),
        Supplied::Composed { parts, separator } => {
            let parts: Vec<String> = parts.iter().map(joined).collect();
            parts.join(separator)
        }
    }
}

/// Whether `context` has the shape and the texts `supplied` describes, every
/// context of it declared `declared`.
#[cfg(test)]
fn mirrors(context: &Context, supplied: &Supplied, declared: &str) -> bool {
    let typed = context.declared_type().as_str() == declared;
    match supplied {
        Supplied::Text(text) => typed && context.parts().is_empty() && context.render() == *text,
        Supplied::Composed { parts, .. } => {
            typed
                && context.parts().len() == parts.len()
                && context
                    .parts()
                    .iter()
                    .zip(parts)
                    .all(|(part, supplied)| mirrors(part, supplied, declared))
        }
    }
}

/// The output a run step whose command ran is answered with: five contexts.
#[cfg(test)]
fn ran_as_a_tool_answers() -> Supplied {
    let text = |text: &str| Supplied::Text(text.to_owned());
    Supplied::Composed {
        parts: vec![
            Supplied::Composed {
                parts: vec![text("exit status"), text("3")],
                separator: " ".to_owned(),
            },
            text("out\n"),
        ],
        separator: "\n".to_owned(),
    }
}

#[cfg(test)]
proptest::proptest! {
    /// For any texts composed, the awaited step's output has their shape and
    /// texts, of the type the step declares, and a resume from the record
    /// after the answer reads it back the same.
    #[test]
    fn composed_answer_becomes_output(supplied in any_supplied()) {
        let (outcome, records) = reviewed_until_it_stops(&reviewed(CLOSING), 3);
        proptest::prop_assert!(matches!(outcome, Ok(Outcome::Awaiting(_))), "{:?}", outcome);
        let definition = workflow(REVIEWED_TYPES, REVIEWED);

        let mut after = Vec::new();
        let answered = block(supply_scripted(
            &definition,
            &reviewed(CLOSING),
            &offline(),
            records.last().expect("records were handed over"),
            "second",
            Supply::Output(&supplied),
            SMALL,
            |record| after.push(record),
        ));
        let Ok((Outcome::Ended(RunEnding::Completed(result)), _)) = answered else {
            let message = format!("expected completion, got {answered:?}");
            return Err(proptest::test_runner::TestCaseError::fail(message));
        };
        let [draft, verdict] = result.parts() else {
            return Err(proptest::test_runner::TestCaseError::fail("two parts"));
        };
        proptest::prop_assert_eq!(&*draft.render(), "hello seeded");
        let expected = joined(&supplied);
        proptest::prop_assert_eq!(&*verdict.render(), expected.as_str());
        proptest::prop_assert!(mirrors(verdict, &supplied, "verdict"), "{:?}", verdict);

        // After the answer and after `third`'s output; the first, resumed,
        // finishes the run with the output it holds.
        proptest::prop_assert_eq!(after.len(), 2);
        let resumed = block(resume_scripted(
            &definition,
            &reviewed(CLOSING),
            &offline(),
            &after[0],
            SMALL,
            |_| {},
        ));
        let Ok((Outcome::Ended(RunEnding::Completed(again)), _)) = resumed else {
            let message = format!("expected the resumed run to complete, got {resumed:?}");
            return Err(proptest::test_runner::TestCaseError::fail(message));
        };
        let [_, verdict] = again.parts() else {
            return Err(proptest::test_runner::TestCaseError::fail("two parts"));
        };
        proptest::prop_assert!(mirrors(verdict, &supplied, "verdict"), "{:?}", verdict);
    }
}

#[cfg(test)]
#[test]
fn composed_answer_refused() {
    let composed = ran_as_a_tool_answers();

    // A router's step makes no context: refused, with nothing run and no
    // record handed over.
    let (ended, records) = loop_run(&loop_behaviours(true));
    assert!(matches!(ended, Ok(Outcome::Awaiting(_))), "{ended:?}");
    let mut handed = 0;
    let answered = block(supply_scripted(
        &workflow(LOOP_TYPES, LOOP),
        &loop_behaviours(true),
        &offline(),
        records.last().expect("a record"),
        "router",
        Supply::Output(&composed),
        SMALL,
        |_| handed += 1,
    ));
    assert!(
        matches!(answered, Err(ScriptedRefusal::TextForRouter { ref instance }) if instance == "router"),
        "{answered:?}"
    );
    assert_eq!(handed, 0, "no record is handed over");

    // A step the run does not await, and a run that has ended. `close` fails
    // if it runs, so a host running anything would end the run instead.
    let definition = workflow(REVIEWED_TYPES, REVIEWED);
    let (_, records) = reviewed_until_it_stops(&reviewed(CLOSING), 3);
    let parked = records.last().expect("a record");
    let refused = |record: &str, instance: &str, offered: Option<&str>| {
        let mut handed = 0;
        let answered = block(supply_scripted(
            &definition,
            &reviewed(RAN),
            &offline(),
            record,
            instance,
            Supply::Output(&composed),
            SMALL,
            |_| handed += 1,
        ));
        let expected = ScriptedRefusal::NotAwaited {
            answered: instance.to_owned(),
            offered: offered.map(str::to_owned),
        };
        assert_eq!(answered.map(|_| ()), Err(expected), "{instance}");
        assert_eq!(handed, 0, "no record is handed over");
    };
    refused(parked, "third", Some("second"));
    let mut completed = Vec::new();
    block(supply_scripted(
        &definition,
        &reviewed(CLOSING),
        &offline(),
        parked,
        "second",
        Supply::Output(&composed),
        SMALL,
        |record| completed.push(record),
    ))
    .expect("the answer is taken");
    refused(completed.last().expect("a record"), "second", None);
}

#[cfg(test)]
#[test]
fn composed_answer_exhausted_source() {
    let (_, records) = reviewed_until_it_stops(&reviewed(CLOSING), 3);
    let parked = records.last().expect("records were handed over");
    let position = parked
        .lines()
        .find(|line| line.starts_with("source = "))
        .expect("a record carries its source");
    // Two identifiers left of the five the answer needs.
    let two_left = parked.replace(position, &format!("source = \"{}\"", u64::MAX - 1));
    let definition = workflow(REVIEWED_TYPES, REVIEWED);
    let answer = |record: &str| {
        let mut handed = 0;
        let answered = block(supply_scripted(
            &definition,
            &reviewed(CLOSING),
            &offline(),
            record,
            "second",
            Supply::Output(&ran_as_a_tool_answers()),
            SMALL,
            |_| handed += 1,
        ));
        (answered, handed)
    };

    let (answered, handed) = answer(&two_left);
    let Ok((Outcome::Ended(RunEnding::NodeFailed { instance, failure }), _)) = answered else {
        panic!("expected the step to fail, got {answered:?}")
    };
    assert_eq!(instance, "second");
    assert_eq!(
        failure,
        ScriptFailure::SourceExhausted(agconflo_core::SourceExhausted)
    );
    assert_eq!(handed, 0, "no record is handed over");

    // The control: the same answer to the record as it was completes.
    let (answered, handed) = answer(parked);
    assert!(
        matches!(answered, Ok((Outcome::Ended(RunEnding::Completed(_)), _))),
        "{answered:?}"
    );
    assert_eq!(handed, 2);
}

#[cfg(test)]
#[test]
fn answer_elsewhere_refused() {
    let definition = workflow(REVIEWED_TYPES, REVIEWED);
    let (_, records) = reviewed_until_it_stops(&reviewed(CLOSING), 3);
    let (started, parked) = (&records[0], &records[1]);
    let mut completed = Vec::new();
    block(answer_scripted(
        &definition,
        &reviewed(CLOSING),
        &offline(),
        parked,
        "second",
        Some("looks right"),
        None,
        SMALL,
        |record| completed.push(record),
    ))
    .expect("the answer is taken");
    let completed = completed.last().expect("records were handed over");

    // Every script fails if it runs, so a host that ran one would end the run
    // on that failure rather than refuse.
    let failing = Behaviours::new()
        .define("seed", "seed.lua", RAN)
        .person("review")
        .define("close", "close.lua", RAN);
    let refused = |record: &str, instance: &str, offered: Option<&str>| {
        let mut handed = 0;
        let answered = block(answer_scripted(
            &definition,
            &failing,
            &offline(),
            record,
            instance,
            Some("looks right"),
            None,
            SMALL,
            |_| handed += 1,
        ));
        let expected = ScriptedRefusal::NotAwaited {
            answered: instance.to_owned(),
            offered: offered.map(str::to_owned),
        };
        assert_eq!(answered.map(|_| ()), Err(expected), "{instance}");
        assert_eq!(handed, 0, "no record is handed over");
    };

    // The run offers a script's step first: answered for the person's
    // instance, and for the script's own.
    refused(started, "second", Some("first"));
    refused(started, "first", Some("first"));
    // It awaits the person, answered for another instance and for none it has.
    refused(parked, "third", Some("second"));
    refused(parked, "nobody", Some("second"));
    // It has ended.
    refused(completed, "second", None);

    // What a resume refuses, and what the scripts are refused for, come first.
    let answered = block(answer_scripted(
        &definition,
        &failing,
        &offline(),
        "not a record",
        "second",
        Some("looks right"),
        None,
        SMALL,
        |_| {},
    ));
    assert!(
        matches!(answered, Err(ScriptedRefusal::Resume(_))),
        "{answered:?}"
    );
    // The scripts' faults, whether or not the answer is one the run awaits.
    let faulty = failing.clone().define("review", "review.lua", RAN);
    for instance in ["second", "third"] {
        let answered = block(answer_scripted(
            &definition,
            &faulty,
            &offline(),
            parked,
            instance,
            Some("looks right"),
            None,
            SMALL,
            |_| {},
        ));
        assert!(
            matches!(answered, Err(ScriptedRefusal::Behaviours(_))),
            "{instance}: {answered:?}"
        );
    }
}

#[cfg(test)]
#[test]
fn awaiting_is_not_quiescent() {
    // The person's step is the designated one, and nothing else is left.
    let flow = REVIEWED.replace("output = \"third\"", "output = \"second\"");
    let definition = workflow(REVIEWED_TYPES, &flow);
    let mut source = IdSource::new();
    let argument = note(&mut source, "note", "hello");
    let mut records = Vec::new();
    let outcome = block(run_scripted(
        &definition,
        &reviewed(RAN),
        &offline(),
        Arguments::new().supply("first", "input", argument),
        &mut source,
        3,
        SMALL,
        |record| records.push(record),
    ));
    let Ok(Outcome::Awaiting(activation)) = outcome else {
        panic!("expected the person's step handed over, got {outcome:?}")
    };
    assert_eq!(activation.instance(), "second");

    // Resumed from its record, as after a restart: the same step again.
    let (again, _) = block(resume_scripted(
        &definition,
        &reviewed(RAN),
        &offline(),
        records.last().expect("records were handed over"),
        SMALL,
        |_| {},
    ))
    .expect("resumes");
    let Outcome::Awaiting(again) = again else {
        panic!("expected the person's step handed over again, got {again:?}")
    };
    assert_eq!(again.instance(), "second");
    assert_eq!(input_ids(&again), input_ids(&activation));

    // The control: a person's step no run reaches, on a branch its router's
    // script does not take. That run is stuck, and says so.
    let types = "\
[types.start]
output = \"note\"

[types.route]
required = { draft = \"note\" }
routes = true

[types.ask]
required = { input = \"note\" }
output = \"note\"
";
    let untaken = "\
name = \"untaken\"
output = \"y\"

[instances.s]
node_type = \"start\"

[instances.r]
node_type = \"route\"
bindings = { draft = \"s\" }
branches = { on = [\"y\"] }

[instances.y]
node_type = \"ask\"
bindings = { input = { from = \"r\", input = \"draft\" } }
";
    let behaviours = Behaviours::new()
        .define(
            "start",
            "start.lua",
            "local given, host = ...\nreturn host.text(host.output, 's')",
        )
        .define(
            "route",
            "route.lua",
            "local given, host = ...\nhost.route({})",
        )
        .person("ask");
    match run_with(&workflow(types, untaken), &behaviours, None) {
        Ok(Outcome::Ended(RunEnding::Quiescent { waiting })) => assert_eq!(waiting, ["y"]),
        other => {
            panic!("a step no route reaches is not awaited, so the run is quiescent, not {other:?}")
        }
    }
}

#[cfg(test)]
#[test]
fn person_between_model_calls() {
    let types = "\
[types.ask]
required = { input = \"note\" }
output = \"note\"

[types.review]
required = { input = \"note\" }
output = \"note\"

[types.close]
required = { draft = \"note\", verdict = \"note\" }
output = \"note\"
";
    let asking = "local given, host = ...\nlocal answer = host.complete('drafting', given.input)\nreturn host.compose(host.output, {given.input, answer}, ' ')";
    let closing = "local given, host = ...\nlocal answer = host.complete('drafting', given.verdict)\nreturn host.compose(host.output, {given.draft, given.verdict, answer}, ' / ')";
    let behaviours = Behaviours::new()
        .define("ask", "ask.lua", asking)
        .person("review")
        .define("close", "close.lua", closing);
    let flow = REVIEWED.replace("\"seed\"", "\"ask\"");
    let definition = workflow(types, &flow);
    let roster = |stub: &crate::models::Stub| {
        Roster::new(crate::models::client_for(&stub.base)).map("drafting", "openai::m")
    };

    let first = crate::models::Stub::answering(200, "an answer");
    let before = roster(&first);
    let mut source = IdSource::new();
    let argument = note(&mut source, "note", "hello");
    let mut records = Vec::new();
    let outcome = block(run_scripted(
        &definition,
        &behaviours,
        &before,
        Arguments::new().supply("first", "input", argument),
        &mut source,
        3,
        SMALL,
        |record| records.push(record),
    ));
    assert!(matches!(outcome, Ok(Outcome::Awaiting(_))), "{outcome:?}");
    assert_eq!(first.requests().len(), 1);
    let parked = records.last().expect("records were handed over");

    // The first half's output, by identifier, as the parked record holds it.
    let (mut resumed, _) =
        Run::<ScriptFailure>::resume(&definition, parked).expect("the record resumes");
    let Step::Activate(offered) = resumed.step() else {
        panic!("the resumed run offers the person's step")
    };
    let drafted = offered.inputs()[0].1.id();

    // Answered from the record, in a run built from its text alone.
    let second = crate::models::Stub::answering(200, "a second answer");
    let after = roster(&second);
    let (outcome, _) = block(answer_scripted(
        &definition,
        &behaviours,
        &after,
        parked,
        "second",
        Some("looks right"),
        None,
        SMALL,
        |_| {},
    ))
    .expect("the answer is taken");
    assert_eq!(second.requests().len(), 1, "one call, for the third step");
    let Outcome::Ended(RunEnding::Completed(result)) = outcome else {
        panic!("expected completion, got {outcome:?}")
    };
    assert_eq!(
        result.render(),
        "hello an answer / looks right / a second answer"
    );
    assert!(
        result
            .lineage()
            .iter()
            .any(|context| context.id() == drafted),
        "the result holds the first half's output under its recorded identifier"
    );
}

// --- a model yielding ------------------------------------------------------------

#[cfg(test)]
use crate::models::{Reply, Stub, cache_marks, client_for, sent_messages, sent_tools};

/// Node types for a model yielding: `ask`, which asks; `lookup`, described,
/// taking one parameter; and `search`, which nothing declares a call to.
#[cfg(test)]
pub(crate) const YIELD_TYPES: &str = "\
[types.ask]
output = \"note\"

[types.lookup]
description = \"Looks a codeword up.\"
required = { query = \"note\" }
output = \"note\"

[types.search]
output = \"note\"
";

/// One instance, `asker`, designated, declaring its calls to `lookup` twice.
#[cfg(test)]
pub(crate) const YIELDING: &str = "\
name = \"yielding\"
output = \"asker\"

[instances.asker]
node_type = \"ask\"
calls = [\"lookup\", \"lookup\"]
";

/// The asker's script: sets a global of its own, asks the model `question`, and
/// outputs a composition of the answer.
#[cfg(test)]
fn asking(question: &str) -> String {
    format!(
        "local given, host = ...\nleaked = 'the caller'\nlocal answer = host.complete('asking', host.text('note', '{question}'))\nreturn host.compose(host.output, {{answer}}, '')"
    )
}

/// lookup's script: what it was asked, and what its state holds under the
/// caller's global name.
#[cfg(test)]
const LOOKUP: &str = "local given, host = ...\nreturn host.text(host.output, 'means ' .. given.query:render() .. ' / ' .. tostring(leaked))";

/// The asker and lookup, performed by their scripts.
#[cfg(test)]
fn yielding_behaviours(question: &str, lookup: &str) -> Behaviours {
    Behaviours::new()
        .define("ask", "ask.lua", &asking(question))
        .define("lookup", "lookup.lua", lookup)
}

/// One instance, `router`, designated, declaring no calls.
#[cfg(test)]
pub(crate) const ROUTE_TYPES: &str = "\
[types.route]
output = \"note\"
";

/// The router alone.
#[cfg(test)]
pub(crate) const ROUTING: &str = "\
name = \"routing\"
output = \"router\"

[instances.router]
node_type = \"route\"
";

/// A script asking the role `routing` whether to revise, with `instructions`,
/// and how risky, answering as a `decision` and outputting each choice and
/// confidence before the answer.
#[cfg(test)]
pub(crate) fn deciding(instructions: &str) -> String {
    format!(
        "local given, host = ...\nlocal answer, chosen = host.decide('routing', host.text('note', 'a review'), {{ verdict = {{ instructions = '{instructions}', options = {{ accept = 'no finding', revise = 'a finding' }} }}, risk = {{ instructions = 'Risky?', options = {{ high = 'h', low = 'l' }} }} }}, 'decision')\nreturn host.compose(host.output, {{ host.text(host.output, chosen.verdict.choice .. ' ' .. chosen.verdict.confidence .. ' ' .. chosen.risk.choice .. ' ' .. chosen.risk.confidence .. ' ' .. answer:type() .. ' '), answer }}, '')"
    )
}

/// The answers a decisions model gives the deciding script: revise and low,
/// in the reverse of the order they were asked in.
#[cfg(test)]
pub(crate) const DECIDED: &str = r#"{"verdict":{"type":"choice","choice":"revise","confidence":0.75},"risk":{"type":"choice","choice":"low","confidence":0.5}}"#;

/// A roster mapping `drafting` to a chat model and `routing` to a decisions
/// model, both at `stub`.
#[cfg(test)]
pub(crate) fn decider_at(stub: &Stub) -> Roster {
    Roster::new(client_for(&stub.base))
        .map("drafting", "openai::m")
        .map_decisions("routing", "~stub/decider", &stub.base, "k")
}

/// Room for a few calls.
#[cfg(test)]
const CALLING: Limits = Limits {
    model_calls: 8,
    ..SMALL
};

/// A roster sending the role `asking` to `stub`, in `model`'s format.
#[cfg(test)]
fn roster_at(stub: &Stub, model: &str) -> Roster {
    Roster::new(client_for(&stub.base)).map("asking", model)
}

/// Run `definition` against `stub` with nothing supplied, keeping every record.
#[cfg(test)]
fn run_keeping(
    definition: &WorkflowDefinition,
    behaviours: &Behaviours,
    roster: &Roster,
    limits: Limits,
) -> (Result<Outcome, ScriptedRefusal>, Vec<String>) {
    let mut records = Vec::new();
    let mut source = IdSource::new();
    let outcome = block(run_scripted(
        definition,
        behaviours,
        roster,
        Arguments::new(),
        &mut source,
        20,
        limits,
        |record| records.push(record),
    ));
    (outcome, records)
}

/// A reply calling `lookup` about `query`, under `id`.
#[cfg(test)]
fn looking_up(id: &str, query: &str) -> Reply {
    Reply::text("").call(id, "lookup", &format!("{{\"query\": \"{query}\"}}"))
}

/// A record's text as TOML.
#[cfg(test)]
fn record_toml(record: &str) -> toml_edit::DocumentMut {
    record.parse().expect("a record is TOML")
}

/// A record's events, and the kind of each: `exchange`, `call` or `output`.
#[cfg(test)]
fn record_events(record: &str) -> Vec<(String, toml_edit::Table)> {
    let parsed = record_toml(record);
    let Some(events) = parsed
        .get("event")
        .and_then(toml_edit::Item::as_array_of_tables)
    else {
        return Vec::new();
    };
    events
        .iter()
        .map(|event| {
            let kind = ["exchange", "call", "output"]
                .into_iter()
                .find(|kind| event.contains_key(kind))
                .expect("one kind each");
            (kind.to_owned(), event.clone())
        })
        .collect()
}

/// The kinds of a record's events, in order.
#[cfg(test)]
fn kinds(record: &str) -> Vec<String> {
    record_events(record)
        .into_iter()
        .map(|(kind, _)| kind)
        .collect()
}

/// The text a record's text context `id` holds.
#[cfg(test)]
fn text_of(record: &str, id: &str) -> String {
    record_toml(record)["context"][id]["text"]
        .as_str()
        .unwrap_or_else(|| panic!("context {id} holds text"))
        .to_owned()
}

#[cfg(test)]
#[test]
fn model_yields() {
    let definition = workflow(YIELD_TYPES, YIELDING);
    for model in ["openai::m", "anthropic::m"] {
        let stub = Stub::replying(vec![
            looking_up("call_7", "amber-7"),
            Reply::text("amber-7: the harbour is closed"),
        ]);
        let (outcome, records) = run_keeping(
            &definition,
            &yielding_behaviours("What is amber-7?", LOOKUP),
            &roster_at(&stub, model),
            CALLING,
        );
        assert_eq!(
            rendered(outcome),
            "amber-7: the harbour is closed",
            "{model}"
        );

        let requests = stub.requests();
        assert_eq!(requests.len(), 2, "{model}");
        let continued = sent_messages(&requests[1].1);
        assert_eq!(
            continued.last().expect("messages").results,
            [("call_7".to_owned(), "means amber-7 / nil".to_owned())],
            "{model}: the model is asked again with the call's output as its result"
        );
        assert_eq!(
            kinds(records.last().expect("records")),
            ["exchange", "call", "output", "exchange", "output"],
            "{model}"
        );
    }
}

#[cfg(test)]
#[test]
fn offer_is_the_declared_calls() {
    // lookup asks a model itself, so its own request can be looked at.
    let asking_lookup = "local given, host = ...\nlocal found = host.complete('asking', given.query)\nreturn host.text(host.output, 'means ' .. found:render())";
    let stub = Stub::replying(vec![
        looking_up("call_7", "amber-7"),
        Reply::text("the harbour"),
        Reply::text("done"),
    ]);
    let (outcome, records) = run_keeping(
        &workflow(YIELD_TYPES, YIELDING),
        &yielding_behaviours("What is amber-7?", asking_lookup),
        &roster_at(&stub, "openai::m"),
        CALLING,
    );
    assert_eq!(rendered(outcome), "done");

    let requests = stub.requests();
    assert_eq!(requests.len(), 3);
    let lookup_offered = Some(vec![(
        "lookup".to_owned(),
        Some("Looks a codeword up.".to_owned()),
        vec![("query".to_owned(), "string".to_owned())],
        vec!["query".to_owned()],
    )]);
    // Declared twice, offered once; `search` is in the catalogue and not
    // declared, so not offered.
    assert_eq!(sent_tools(&requests[0].1), lookup_offered);
    assert_eq!(
        sent_tools(&requests[1].1),
        None,
        "lookup's own call offers nothing"
    );
    assert_eq!(sent_tools(&requests[2].1), lookup_offered);

    // Held by the run as contexts: the exchange's one offered node type is a
    // composition of its name, description and parameters' names.
    let last = records.last().expect("records");
    let (_, first) = &record_events(last)[0];
    let offer = first["exchange"]["offer"].as_array().expect("an offer");
    assert_eq!(offer.len(), 1);
    let offered = offer
        .get(0)
        .and_then(|id| id.as_str())
        .expect("an identifier");
    let parts: Vec<String> = record_toml(last)["context"][offered]["parts"]
        .as_array()
        .expect("a composition")
        .iter()
        .map(|part| text_of(last, part.as_str().expect("an identifier")))
        .collect();
    assert_eq!(parts, ["lookup", "Looks a codeword up.", "query"]);

    // A node declaring no calls offers nothing.
    let plain = Stub::replying(vec![Reply::text("plain")]);
    let (outcome, _) = run_keeping(
        &workflow(
            YIELD_TYPES,
            "name = \"plain\"\noutput = \"asker\"\n\n[instances.asker]\nnode_type = \"ask\"\n",
        ),
        &yielding_behaviours("q", LOOKUP),
        &roster_at(&plain, "openai::m"),
        CALLING,
    );
    assert_eq!(rendered(outcome), "plain");
    assert_eq!(sent_tools(&plain.requests()[0].1), None);
}

#[cfg(test)]
#[test]
fn calls_performed_in_order() {
    let stub = Stub::replying(vec![
        Reply::text("")
            .call("c1", "lookup", "{\"query\": \"first\"}")
            .call("c2", "lookup", "{\"query\": \"second\"}"),
        Reply::text("done"),
    ]);
    let (outcome, _) = run_keeping(
        &workflow(YIELD_TYPES, YIELDING),
        &yielding_behaviours("q", LOOKUP),
        &roster_at(&stub, "anthropic::m"),
        CALLING,
    );
    assert_eq!(rendered(outcome), "done");
    // Asked again once, after both, with both results in the answer's order;
    // and each lookup's state held nothing of the asker's global.
    let requests = stub.requests();
    assert_eq!(requests.len(), 2);
    let results: Vec<(String, String)> = sent_messages(&requests[1].1)
        .into_iter()
        .flat_map(|message| message.results)
        .collect();
    assert_eq!(
        results,
        [
            ("c1".to_owned(), "means first / nil".to_owned()),
            ("c2".to_owned(), "means second / nil".to_owned()),
        ]
    );
}

#[cfg(test)]
#[test]
fn next_window_composes_the_last() {
    let stub = Stub::replying(vec![looking_up("call_7", "amber-7"), Reply::text("done")]);
    let (outcome, records) = run_keeping(
        &workflow(YIELD_TYPES, YIELDING),
        &yielding_behaviours("What is amber-7?", LOOKUP),
        &roster_at(&stub, "openai::m"),
        CALLING,
    );
    assert_eq!(rendered(outcome), "done");
    let last = records.last().expect("records");
    let events = record_events(last);
    let id = |item: &toml_edit::Item| item.as_str().expect("an identifier").to_owned();
    let first = &events[0].1["exchange"];
    let call = &events[1].1["call"];
    let output = &events[2].1;
    let second = &events[3].1["exchange"];

    let window = id(&second["window"]);
    let written = &record_toml(last)["context"][window.as_str()];
    let parts: Vec<String> = written["parts"]
        .as_array()
        .expect("a composition")
        .iter()
        .map(|part| part.as_str().expect("an identifier").to_owned())
        .collect();
    assert_eq!(
        parts,
        [
            id(&first["window"]),
            id(&first["answer"]),
            id(&call["inputs"]["query"]),
            id(&output["output"]),
        ],
        "the last window, the answer, the call's contexts and its output, by reference"
    );
    assert_eq!(written["separator"].as_str(), Some(""));
    assert_eq!(written["type"].as_str(), Some("note"), "the prompt's type");

    // Its rendering is the text the request carried, in order.
    let rendering: String = parts.iter().map(|part| text_of(last, part)).collect();
    let mut carried = String::new();
    for message in sent_messages(&stub.requests()[1].1) {
        carried.extend(message.texts);
        for (_, _, arguments) in message.calls {
            carried.push_str(arguments["query"].as_str().unwrap_or(""));
        }
        carried.extend(message.results.into_iter().map(|(_, text)| text));
    }
    assert_eq!(carried, rendering);
}

#[cfg(test)]
#[test]
fn continuation_begins_with_the_turn_before() {
    let stub = Stub::replying(vec![
        looking_up("call_1", "first"),
        looking_up("call_2", "second"),
        Reply::text("done"),
    ]);
    let (outcome, _) = run_keeping(
        &workflow(YIELD_TYPES, YIELDING),
        &yielding_behaviours("What is amber-7?", LOOKUP),
        &roster_at(&stub, "anthropic::m"),
        CALLING,
    );
    assert_eq!(rendered(outcome), "done");

    let requests = stub.requests();
    assert_eq!(requests.len(), 3);
    assert_eq!(cache_marks(&requests[0].1), [0], "a first turn at its end");
    for pair in requests.windows(2) {
        let before = sent_messages(&pair[0].1);
        let after = sent_messages(&pair[1].1);
        assert_eq!(
            after[..before.len()],
            before[..],
            "each turn begins with the one before, text for text"
        );
        assert_eq!(
            cache_marks(&pair[1].1),
            [before.len() - 1, after.len() - 1],
            "marked where the turn before ended and at its own end: {}",
            pair[1].1
        );
    }
}

/// The refused calls a record's exchange event holds, each as its identifier,
/// the node type it named and the identifiers of its arguments and its answer.
#[cfg(test)]
fn refused_in(event: &toml_edit::Table) -> Vec<[String; 4]> {
    event["exchange"]
        .get("refused")
        .and_then(toml_edit::Item::as_array)
        .map(|refused| {
            refused
                .iter()
                .filter_map(toml_edit::Value::as_inline_table)
                .map(|entry| {
                    ["id", "node_type", "arguments", "answer"]
                        .map(|key| entry[key].as_str().expect("a string").to_owned())
                })
                .collect()
        })
        .unwrap_or_default()
}

/// The identifiers of the parts of a record's composed context `id`.
#[cfg(test)]
fn parts_of(record: &str, id: &str) -> Vec<String> {
    record_toml(record)["context"][id]["parts"]
        .as_array()
        .unwrap_or_else(|| panic!("context {id} is composed"))
        .iter()
        .filter_map(|part| part.as_str().map(str::to_owned))
        .collect()
}

#[cfg(test)]
#[test]
fn refused_call_answered() {
    let definition = workflow(YIELD_TYPES, YIELDING);
    let refusal =
        "Agconflo refused this call to bash: it was not offered. This step may call lookup.";
    for model in ["openai::m", "anthropic::m"] {
        let stub = Stub::replying(vec![
            Reply::text("").call("call_1", "bash", "{\"command\": \"ls\"}"),
            looking_up("call_2", "amber-7"),
            Reply::text("done"),
        ]);
        let (outcome, records) = run_keeping(
            &definition,
            &yielding_behaviours("q", LOOKUP),
            &roster_at(&stub, model),
            CALLING,
        );
        assert_eq!(rendered(outcome), "done", "{model}");
        let last = records.last().expect("records");
        let events = record_events(last);
        let exchanges: Vec<&toml_edit::Table> = events
            .iter()
            .filter(|(kind, _)| kind == "exchange")
            .map(|(_, event)| event)
            .collect();
        assert_eq!(exchanges.len(), 3, "{model}: {last}");
        assert_eq!(
            events.iter().filter(|(kind, _)| kind == "call").count(),
            1,
            "{model}: lookup performed once, bash never"
        );

        // The refused call is held with its exchange, answered with a text of
        // the prompt's type naming the node type, the fault and what may be
        // called.
        let refused = refused_in(exchanges[0]);
        assert_eq!(refused.len(), 1, "{model}");
        assert_eq!(
            (refused[0][0].as_str(), refused[0][1].as_str()),
            ("call_1", "bash")
        );
        assert_eq!(text_of(last, &refused[0][2]), "{\"command\":\"ls\"}");
        assert_eq!(text_of(last, &refused[0][3]), refusal, "{model}");
        assert_eq!(
            record_toml(last)["context"][refused[0][3].as_str()]["type"].as_str(),
            Some("note")
        );

        // The window sent next composes the one before, the answer, the
        // refused call's arguments and its answer, in that order.
        let window = exchanges[1]["exchange"]["window"]
            .as_str()
            .expect("a window");
        let first_window = exchanges[0]["exchange"]["window"]
            .as_str()
            .expect("a window");
        let first_answer = exchanges[0]["exchange"]["answer"]
            .as_str()
            .expect("an answer");
        assert_eq!(
            parts_of(last, window),
            [first_window, first_answer, &refused[0][2], &refused[0][3]],
            "{model}"
        );

        // The second request carried the refused call and its answer as its
        // result, so the model saw why.
        let requests = stub.requests();
        assert_eq!(requests.len(), 3, "{model}");
        let sent = crate::models::sent_messages(&requests[1].1);
        assert!(
            sent.iter().any(|message| message
                .calls
                .iter()
                .any(|(id, name, _)| id == "call_1" && name == "bash")),
            "{model}: {}",
            requests[1].1
        );
        assert!(
            sent.iter().any(|message| message
                .results
                .contains(&("call_1".to_owned(), refusal.to_owned()))),
            "{model}: {}",
            requests[1].1
        );
    }
}

#[cfg(test)]
#[test]
fn each_fault_answered() {
    let cases = [
        ("search", "{\"query\": \"x\"}", "it was not offered"),
        ("lookup", "\"amber-7\"", "its arguments are not an object"),
        (
            "lookup",
            "{\"query\": \"x\", \"extra\": \"y\"}",
            "it declares no parameter extra",
        ),
        ("lookup", "{}", "query is required"),
        ("lookup", "{\"query\": 7}", "query is not a string"),
    ];
    for (name, arguments, fault) in cases {
        let mut answers = Vec::new();
        // Twice, so that one refusal of a call is seen to read as the other.
        for _ in 0..2 {
            let stub = Stub::replying(vec![
                looking_up("call_1", "fine").call("call_2", name, arguments),
                Reply::text("done"),
            ]);
            let (outcome, records) = run_keeping(
                &workflow(YIELD_TYPES, YIELDING),
                &yielding_behaviours("q", LOOKUP),
                &roster_at(&stub, "openai::m"),
                CALLING,
            );
            assert_eq!(rendered(outcome), "done", "{arguments}");
            assert_eq!(stub.requests().len(), 2, "{arguments}");
            let last = records.last().expect("records");
            let events = record_events(last);
            // The well-formed call beside it performed, the refused one not.
            let performed: Vec<&str> = events
                .iter()
                .filter(|(kind, _)| kind == "call")
                .map(|(_, event)| event["call"]["id"].as_str().expect("an identifier"))
                .collect();
            assert_eq!(performed, ["call_1"], "{arguments}");
            let refused = refused_in(&events[0].1);
            assert_eq!(refused.len(), 1, "{arguments}");
            assert_eq!(
                (refused[0][0].as_str(), refused[0][1].as_str()),
                ("call_2", name)
            );
            answers.push(text_of(last, &refused[0][3]));
        }
        assert_eq!(
            answers[0],
            format!("Agconflo refused this call to {name}: {fault}. This step may call lookup."),
            "{arguments}"
        );
        assert_eq!(answers[0], answers[1], "{arguments}: the same each time");
    }
}

#[cfg(test)]
#[test]
fn unrefused_calls_performed() {
    let stub = Stub::replying(vec![
        looking_up("c1", "one").call("c2", "search", "{}").call(
            "c3",
            "lookup",
            "{\"query\": \"three\"}",
        ),
        Reply::text("done"),
    ]);
    let (outcome, records) = run_keeping(
        &workflow(YIELD_TYPES, YIELDING),
        &yielding_behaviours("q", LOOKUP),
        &roster_at(&stub, "openai::m"),
        CALLING,
    );
    assert_eq!(rendered(outcome), "done");
    let last = records.last().expect("records");
    let events = record_events(last);
    let performed: Vec<&str> = events
        .iter()
        .filter(|(kind, _)| kind == "call")
        .map(|(_, event)| event["call"]["id"].as_str().expect("an identifier"))
        .collect();
    assert_eq!(
        performed,
        ["c1", "c3"],
        "in the answer's order, the refused one not"
    );

    // The next window: the one before and the answer, each performed call's
    // contexts, the refused call's arguments, each output, then its answer.
    let exchanges: Vec<&toml_edit::Table> = events
        .iter()
        .filter(|(kind, _)| kind == "exchange")
        .map(|(_, event)| event)
        .collect();
    let refused = refused_in(exchanges[0]);
    let calls = exchanges[0]["exchange"]["calls"].as_array().expect("calls");
    let query = |at: usize| {
        calls
            .get(at)
            .and_then(toml_edit::Value::as_inline_table)
            .and_then(|call| call.get("inputs"))
            .and_then(toml_edit::Value::as_inline_table)
            .and_then(|inputs| inputs.get("query"))
            .and_then(toml_edit::Value::as_str)
            .expect("a call's query")
            .to_owned()
    };
    let outputs: Vec<String> = events
        .iter()
        .filter(|(kind, event)| kind == "output" && event.contains_key("performing"))
        .map(|(_, event)| event["output"].as_str().expect("an output").to_owned())
        .collect();
    let window = exchanges[1]["exchange"]["window"]
        .as_str()
        .expect("a window");
    let parts = parts_of(last, window);
    assert_eq!(
        parts[2..],
        [
            query(0),
            query(1),
            refused[0][2].clone(),
            outputs[0].clone(),
            outputs[1].clone(),
            refused[0][3].clone()
        ]
    );
}

#[cfg(test)]
#[test]
fn refusals_end_at_the_limit() {
    let bash = || Reply::text("").call("call_1", "bash", "{}");
    let stub = Stub::replying(vec![bash(), bash(), bash(), bash()]);
    let limits = Limits {
        model_calls: 3,
        ..CALLING
    };
    let (outcome, records) = run_keeping(
        &workflow(YIELD_TYPES, YIELDING),
        &yielding_behaviours("q", LOOKUP),
        &roster_at(&stub, "openai::m"),
        limits,
    );
    assert_eq!(
        failed(outcome),
        ("asker".to_owned(), ScriptFailure::ModelCallLimit)
    );
    assert_eq!(stub.requests().len(), 3);
    let last = records.last().expect("records");
    let refused: Vec<usize> = record_events(last)
        .iter()
        .filter(|(kind, _)| kind == "exchange")
        .map(|(_, event)| refused_in(event).len())
        .collect();
    assert_eq!(refused, [1, 1, 1], "each exchange holding its refused call");
}

#[cfg(test)]
#[test]
fn run_refusal_answered() {
    // The host's offer comes from a workflow that declares the call, and the
    // run's from one that does not.
    let declaring = workflow(YIELD_TYPES, YIELDING);
    let undeclaring = workflow(
        YIELD_TYPES,
        "name = \"yielding\"\noutput = \"asker\"\n\n[instances.asker]\nnode_type = \"ask\"\n",
    );
    let mut run =
        Run::<ScriptFailure>::start(&undeclaring, Arguments::new(), 20, &mut IdSource::new())
            .expect("starts");
    let Step::Activate(activation) = run.step() else {
        panic!("the asker is offered")
    };
    let stub = Stub::replying(vec![looking_up("call_1", "amber-7"), Reply::text("done")]);
    let behaviours = yielding_behaviours("q", LOOKUP);
    let roster = roster_at(&stub, "openai::m");
    let mut keep = |_: String| Onward::On;
    let mut env = Env {
        definition: &declaring,
        behaviours: &behaviours,
        roster: &roster,
        limits: CALLING,
        source: Rc::new(RefCell::new(IdSource::new())),
        keep: &mut keep,
    };
    match block(perform_activation(&mut run, &activation, &mut env)) {
        Performed::Output(output, None) => assert_eq!(output.render(), "done"),
        Performed::Output(_, Some(ending)) => panic!("expected no ending, got {ending}"),
        Performed::Routed(route) => panic!("expected the run to go on, got {route:?}"),
        Performed::Stopped(_) => panic!("expected the run to go on, and it stopped"),
    }
    let requests = stub.requests();
    assert_eq!(requests.len(), 2, "the model asked again, once");
    let sent = crate::models::sent_messages(&requests[1].1);
    let refusal = "Agconflo refused this call to lookup: asker does not declare a call to lookup. This step may call lookup.";
    assert!(
        sent.iter().any(|message| message
            .results
            .contains(&("call_1".to_owned(), refusal.to_owned()))),
        "{}",
        requests[1].1
    );
}

#[cfg(test)]
#[test]
fn refusal_replayed() {
    let definition = workflow(YIELD_TYPES, YIELDING);
    let behaviours = yielding_behaviours("q", LOOKUP);
    let replies = vec![
        Reply::text("").call("call_1", "bash", "[\"ls\"]"),
        looking_up("call_2", "amber-7"),
        Reply::text("done"),
    ];
    let stub = Stub::replying(replies.clone());
    let (outcome, records) = run_keeping(
        &definition,
        &behaviours,
        &roster_at(&stub, "openai::m"),
        CALLING,
    );
    assert_eq!(rendered(outcome), "done");
    let finished = records.last().expect("records").clone();
    let refused = refused_in(&record_events(&finished)[0].1);

    for record in &records {
        let answered = kinds(record)
            .iter()
            .filter(|kind| *kind == "exchange")
            .count();
        let remaining = Stub::replying(replies[answered..].to_vec());
        let mut again = vec![record.clone()];
        let resumed = block(resume_scripted(
            &definition,
            &behaviours,
            &roster_at(&remaining, "openai::m"),
            record,
            CALLING,
            |record| again.push(record),
        ))
        .map(|(outcome, _)| outcome);
        assert_eq!(rendered(resumed), "done", "{record}");
        assert_eq!(
            remaining.requests().len(),
            replies.len() - answered,
            "no recorded exchange asked again: {record}"
        );
        // The refusal given is the one recorded, identifier included.
        let last = again.last().expect("records");
        assert_eq!(refused_in(&record_events(last)[0].1), refused, "{record}");
        assert_eq!(kinds(last), kinds(&finished), "{record}");
    }
}

#[cfg(test)]
#[test]
fn exchanges_reported_before_calls() {
    let asking_lookup = "local given, host = ...\nlocal found = host.complete('asking', given.query)\nreturn host.text(host.output, 'means ' .. found:render())";
    let stub = Stub::replying(vec![
        looking_up("call_7", "amber-7"),
        Reply::text("the harbour"),
        Reply::text("done"),
    ]);
    let (outcome, records) = run_keeping(
        &workflow(YIELD_TYPES, YIELDING),
        &yielding_behaviours("q", asking_lookup),
        &roster_at(&stub, "openai::m"),
        CALLING,
    );
    assert_eq!(rendered(outcome), "done");
    // The record handed over when lookup starts - the one after the answer that
    // called it - already holds that exchange, with its call.
    let before = &records[1];
    assert_eq!(kinds(before), ["exchange"]);
    let (_, exchange) = &record_events(before)[0];
    let calls = exchange["exchange"]["calls"].as_array().expect("calls");
    assert_eq!(calls.len(), 1);
    assert_eq!(
        calls
            .get(0)
            .and_then(|call| call.as_inline_table())
            .and_then(|call| call.get("id"))
            .and_then(|id| id.as_str()),
        Some("call_7")
    );
    // lookup's own answer, which called nothing, and the continuation are held
    // too - lookup's under the call it performs.
    let last = records.last().expect("records");
    assert_eq!(
        kinds(last),
        [
            "exchange", "call", "exchange", "output", "exchange", "output"
        ]
    );
    let (_, own) = &record_events(last)[2];
    assert_eq!(own["performing"].as_str(), Some("call_7"));
}

#[cfg(test)]
#[test]
fn record_after_each_answer() {
    let stub = Stub::replying(vec![looking_up("call_7", "amber-7"), Reply::text("done")]);
    let (outcome, records) = run_keeping(
        &workflow(YIELD_TYPES, YIELDING),
        &yielding_behaviours("q", LOOKUP),
        &roster_at(&stub, "openai::m"),
        CALLING,
    );
    assert_eq!(rendered(outcome), "done");
    let counts: Vec<Vec<String>> = records.iter().map(|record| kinds(record)).collect();
    assert_eq!(
        counts,
        [
            vec![],
            vec!["exchange".to_owned()],
            vec![
                "exchange".to_owned(),
                "call".to_owned(),
                "output".to_owned()
            ],
            vec![
                "exchange".to_owned(),
                "call".to_owned(),
                "output".to_owned(),
                "exchange".to_owned()
            ],
            vec![
                "exchange".to_owned(),
                "call".to_owned(),
                "output".to_owned(),
                "exchange".to_owned(),
                "output".to_owned()
            ],
        ],
        "at the start, after each answer and after each output"
    );
    // Each record handed over after an answer holds that answer.
    let answer = |record: &str| {
        let (_, exchange) = record_events(record)
            .into_iter()
            .rev()
            .find(|(kind, _)| kind == "exchange")
            .expect("an exchange");
        let id = exchange["exchange"]["answer"]
            .as_str()
            .expect("an identifier")
            .to_owned();
        text_of(record, &id)
    };
    assert_eq!(answer(&records[1]), "");
    assert_eq!(answer(&records[3]), "done");
}

#[cfg(test)]
proptest::proptest! {
    #![proptest_config(proptest::prelude::ProptestConfig::with_cases(12))]

    /// For a run whose model yields in `rounds` answers of `calls` calls each,
    /// resumed from every record it hands over against a provider holding only
    /// the replies the record had not had, the resumed run ends with the same
    /// output having asked the provider for exactly those: no window the record
    /// answered is sent again. When the called node type asks a model of its
    /// own, some of those records are taken while it is being performed, its
    /// answer held and the caller's continuation not yet sent. And resumed with
    /// a model call limit equal to the requests the record answered, the next
    /// new request fails at the limit - asked of the caller alone.
    #[test]
    fn resumed_mid_call_asks_nothing_twice(
        rounds in 1..=2usize,
        calls in 1..=2usize,
        anthropic in proptest::prelude::any::<bool>(),
        callee_asks in proptest::prelude::any::<bool>(),
    ) {
        let model = if anthropic { "anthropic::m" } else { "openai::m" };
        let definition = workflow(YIELD_TYPES, YIELDING);
        let asking_lookup = "local given, host = ...\nlocal found = host.complete('asking', given.query)\nreturn host.text(host.output, 'means ' .. found:render())";
        let behaviours = yielding_behaviours("q", if callee_asks { asking_lookup } else { LOOKUP });
        let mut replies = Vec::new();
        for round in 0..rounds {
            let mut reply = Reply::text("");
            for call in 0..calls {
                let id = format!("c{round}{call}");
                reply = reply.call(&id, "lookup", &format!("{{\"query\": \"q{round}{call}\"}}"));
            }
            replies.push(reply);
            if callee_asks {
                for call in 0..calls {
                    replies.push(Reply::text(&format!("found {round}{call}")));
                }
            }
        }
        replies.push(Reply::text("done"));

        let stub = Stub::replying(replies.clone());
        let (outcome, records) = run_keeping(&definition, &behaviours, &roster_at(&stub, model), CALLING);
        let result = rendered(outcome);

        let finished = kinds(records.last().expect("records"));
        for record in &records {
            let answered = kinds(record).iter().filter(|kind| *kind == "exchange").count();
            let remaining = Stub::replying(replies[answered..].to_vec());
            let mut again = vec![record.clone()];
            let resumed = block(resume_scripted(
                &definition, &behaviours, &roster_at(&remaining, model), record, CALLING,
                |record| again.push(record),
            ))
            .map(|(outcome, _)| outcome);
            proptest::prop_assert_eq!(rendered(resumed), result.clone());
            proptest::prop_assert_eq!(remaining.requests().len(), replies.len() - answered, "{}", record);
            // No recorded call performed again: the resumed run ends having
            // held what the uninterrupted one held, and no more.
            proptest::prop_assert_eq!(&kinds(again.last().expect("records")), &finished);

            if !callee_asks && answered < replies.len() {
                let limit = Limits { model_calls: u32::try_from(answered).expect("small"), ..CALLING };
                let unasked = Stub::replying(Vec::new());
                let limited = block(resume_scripted(
                    &definition, &behaviours, &roster_at(&unasked, model), record, limit, |_| {},
                ))
                .map(|(outcome, _)| outcome);
                proptest::prop_assert_eq!(failed(limited).1, ScriptFailure::ModelCallLimit);
                proptest::prop_assert_eq!(unasked.requests().len(), 0);
            }
        }
    }
}

#[cfg(test)]
#[test]
fn replay_that_diverges_fails() {
    let definition = workflow(YIELD_TYPES, YIELDING);
    let stub = Stub::replying(vec![looking_up("call_7", "amber-7"), Reply::text("done")]);
    let (outcome, records) = run_keeping(
        &definition,
        &yielding_behaviours("What is amber-7?", LOOKUP),
        &roster_at(&stub, "openai::m"),
        CALLING,
    );
    assert_eq!(rendered(outcome), "done");
    // Taken after the first answer.
    let record = &records[1];
    assert_eq!(kinds(record), ["exchange"]);
    let resumed = |definition: &WorkflowDefinition, question: &str| {
        let unasked = Stub::replying(vec![Reply::text("done")]);
        let outcome = block(resume_scripted(
            definition,
            &yielding_behaviours(question, LOOKUP),
            &roster_at(&unasked, "openai::m"),
            record,
            CALLING,
            |_| {},
        ))
        .map(|(outcome, _)| outcome);
        (outcome, unasked.requests().len())
    };

    // The script edited to ask something else.
    let (outcome, sent) = resumed(&definition, "What is amber-8?");
    assert_eq!(
        failed(outcome).1,
        ScriptFailure::Diverged {
            exchange: 0,
            offer: false
        }
    );
    assert_eq!(sent, 0, "nothing sent");

    // lookup's description edited, which changes the offer.
    let edited = workflow(
        &YIELD_TYPES.replace("Looks a codeword up.", "Looks it up."),
        YIELDING,
    );
    let (outcome, sent) = resumed(&edited, "What is amber-7?");
    assert_eq!(
        failed(outcome).1,
        ScriptFailure::Diverged {
            exchange: 0,
            offer: true
        }
    );
    assert_eq!(sent, 0);

    // Unchanged, the replayed prompt has new identifiers and the same type and
    // content, and the run goes on to its one remaining request.
    let (outcome, sent) = resumed(&definition, "What is amber-7?");
    assert_eq!(rendered(outcome), "done");
    assert_eq!(sent, 1);
}

#[cfg(test)]
#[test]
fn continuation_counts_against_the_limit() {
    let stub = Stub::replying(vec![looking_up("call_7", "amber-7"), Reply::text("done")]);
    let (outcome, records) = run_keeping(
        &workflow(YIELD_TYPES, YIELDING),
        &yielding_behaviours("q", LOOKUP),
        &roster_at(&stub, "openai::m"),
        Limits {
            model_calls: 1,
            ..SMALL
        },
    );
    assert_eq!(
        failed(outcome),
        ("asker".to_owned(), ScriptFailure::ModelCallLimit)
    );
    assert_eq!(stub.requests().len(), 1, "the continuation is not sent");
    // lookup ran and its output is held.
    assert_eq!(outputs_in(records.last().expect("records")), 1);
}

#[cfg(test)]
#[test]
fn person_as_callee() {
    let definition = workflow(YIELD_TYPES, YIELDING);
    let behaviours = Behaviours::new()
        .define("ask", "ask.lua", &asking("What is amber-7?"))
        .person("lookup");
    let before = Stub::replying(vec![looking_up("call_7", "amber-7")]);
    let (outcome, records) = run_keeping(
        &definition,
        &behaviours,
        &roster_at(&before, "openai::m"),
        CALLING,
    );
    let Ok(Outcome::Awaiting(step)) = outcome else {
        panic!("the call is handed to a person: {outcome:?}")
    };
    assert_eq!(
        (step.instance(), step.node_type(), step.call()),
        ("asker", "lookup", Some("call_7"))
    );
    let [(parameter, given)] = step.inputs() else {
        panic!("one input: {:?}", step.inputs())
    };
    assert_eq!((parameter.as_str(), &*given.render()), ("query", "amber-7"));
    assert_eq!(before.requests().len(), 1);

    // Answered from the last record, in a run of its own: the asker's script
    // runs again, its first request answered from the record, and one more is
    // sent, carrying the person's text as the call's result.
    let after = Stub::replying(vec![Reply::text("done")]);
    let (outcome, _) = block(answer_scripted(
        &definition,
        &behaviours,
        &roster_at(&after, "openai::m"),
        records.last().expect("a record to answer from"),
        "asker",
        Some("the harbour is closed"),
        None,
        CALLING,
        |_| {},
    ))
    .expect("answered");
    assert_eq!(rendered(Ok(outcome)), "done");
    let requests = after.requests();
    assert_eq!(requests.len(), 1);
    assert_eq!(
        sent_messages(&requests[0].1)
            .last()
            .expect("messages")
            .results,
        [("call_7".to_owned(), "the harbour is closed".to_owned())]
    );
}

#[cfg(test)]
#[test]
fn interrupted_call_resumes() {
    // Two model calls in one script, the run dropped while the second waits.
    let definition = workflow(
        YIELD_TYPES,
        "name = \"plain\"\noutput = \"asker\"\n\n[instances.asker]\nnode_type = \"ask\"\n",
    );
    let script = "local given, host = ...\nlocal a = host.complete('asking', host.text('note', 'one'))\nlocal b = host.complete('asking', host.text('note', 'two'))\nreturn host.compose(host.output, {a, b}, ' ')";
    let behaviours = Behaviours::new().define("ask", "ask.lua", script);

    let holding = Stub::holding_after(1, "first");
    let roster = roster_at(&holding, "openai::m");
    let mut source = IdSource::new();
    let mut records = Vec::new();
    let interrupted = block(async {
        tokio::select! {
            ending = run_scripted(
                &definition, &behaviours, &roster, Arguments::new(), &mut source, 20, CALLING,
                |record| records.push(record),
            ) => Some(ending),
            () = async {
                while holding.requests().len() < 2 {
                    tokio::task::yield_now().await;
                }
            } => None,
        }
    });
    assert!(interrupted.is_none(), "dropped during the second call");
    let last = records.last().expect("records");
    assert_eq!(kinds(last), ["exchange"], "the first answer is recorded");

    let answering = Stub::answering(200, "second");
    let (outcome, _) = block(resume_scripted(
        &definition,
        &behaviours,
        &roster_at(&answering, "openai::m"),
        last,
        CALLING,
        |_| {},
    ))
    .expect("resumes");
    assert_eq!(rendered(Ok(outcome)), "first second");
    // Only the second question is asked; the first answer is bought once.
    let requests = answering.requests();
    assert_eq!(requests.len(), 1);
    assert_eq!(sent_messages(&requests[0].1)[0].texts, ["two"]);
}

#[cfg(test)]
#[test]
fn decision_replayed() {
    let definition = workflow(ROUTE_TYPES, ROUTING);
    let stub = Stub::replying(vec![Reply::decision(DECIDED)]);
    let behaviours = |instructions: &str| {
        Behaviours::new().define("route", "route.lua", &deciding(instructions))
    };
    let (outcome, records) = run_keeping(
        &definition,
        &behaviours("Revise?"),
        &decider_at(&stub),
        CALLING,
    );
    let result = rendered(outcome);
    let record = records
        .iter()
        .find(|record| kinds(record) == ["exchange"])
        .expect("a record holding the decision");
    assert!(
        record.contains("role = \"routing\", model = \"~stub/decider\""),
        "the decision names the model that made it: {record}"
    );
    let resumed = |instructions: &str| {
        let unasked = Stub::replying(Vec::new());
        let outcome = block(resume_scripted(
            &definition,
            &behaviours(instructions),
            &decider_at(&unasked),
            record,
            CALLING,
            |_| {},
        ))
        .map(|(outcome, _)| outcome);
        (outcome, unasked.requests().len())
    };

    // Answered from the record, and nothing sent.
    let (outcome, sent) = resumed("Revise?");
    assert_eq!(rendered(outcome), result);
    assert_eq!(sent, 0);

    // One word of a question's instructions changed: diverged, nothing sent.
    let (outcome, sent) = resumed("Revise it?");
    assert_eq!(
        failed(outcome).1,
        ScriptFailure::Diverged {
            exchange: 0,
            offer: false
        }
    );
    assert_eq!(sent, 0);
}

/// The node types of a review loop: a brief given as it is, a drafter, a
/// reviewer, a router and a finisher.
#[cfg(test)]
const LOOP_TYPES: &str = r#"
[types.give]
required = { input = "note" }
output = "note"

[types.draft]
required = { brief = "note", previous = "note" }
output = "note"

[types.review]
required = { draft = "note" }
output = "note"

[types.route]
required = { draft = "note", review = "note" }
routes = true

[types.finish]
required = { draft = "note" }
output = "note"
"#;

/// A review loop: the drafter reads the brief and the draft the router sends
/// back, and the run gives it an empty draft for its first pass.
#[cfg(test)]
const LOOP: &str = r#"
name = "review"
output = "finisher"

[instances.brief]
node_type = "give"

[instances.drafter]
node_type = "draft"
bindings = { brief = "brief", previous = { from = "router", input = "draft", first = { text = "" } } }

[instances.reviewer]
node_type = "review"
bindings = { draft = "drafter" }

[instances.router]
node_type = "route"
bindings = { draft = "drafter", review = "reviewer" }
branches = { again = ["drafter"], done = ["finisher"] }

[instances.finisher]
node_type = "finish"
bindings = { draft = { from = "router", input = "draft" } }
"#;

/// The review loop's scripts, the router's among them - sending the draft
/// back until it has had three passes, then on - unless a person routes it.
#[cfg(test)]
fn loop_behaviours(person_routes: bool) -> Behaviours {
    if person_routes {
        loop_scripts().person("route")
    } else {
        loop_scripts().define(
            "route",
            "route.lua",
            "local given, host = ...\nlocal _, passes = given.draft:render():gsub('%[', '')\nif passes < 3 then host.route({'drafter'}) else host.route({'finisher'}) end",
        )
    }
}

/// The review loop's scripts but the router's.
#[cfg(test)]
fn loop_scripts() -> Behaviours {
    Behaviours::new()
        .define(
            "give",
            "give.lua",
            "local given, host = ...\nreturn host.text(host.output, given.input:render())",
        )
        .define(
            "draft",
            "draft.lua",
            "local given, host = ...\nreturn host.text(host.output, given.previous:render() .. '[' .. given.brief:render() .. ']')",
        )
        .define(
            "review",
            "review.lua",
            "local given, host = ...\nreturn host.text(host.output, 'reviewed ' .. given.draft:render())",
        )
        .define(
            "finish",
            "finish.lua",
            "local given, host = ...\nreturn host.text(host.output, 'final ' .. given.draft:render())",
        )
}

/// The review loop started with the brief `B`, its drafter declaring an empty
/// first draft, and every record it handed over.
#[cfg(test)]
fn loop_run(behaviours: &Behaviours) -> (Result<Outcome, ScriptedRefusal>, Vec<String>) {
    let definition = workflow(LOOP_TYPES, LOOP);
    let mut source = IdSource::new();
    let arguments = Arguments::new().supply("brief", "input", note(&mut source, "note", "B"));
    let mut records = Vec::new();
    let ended = block(run_scripted(
        &definition,
        behaviours,
        &offline(),
        arguments,
        &mut source,
        40,
        SMALL,
        |record| records.push(record),
    ));
    (ended, records)
}

#[cfg(test)]
#[test]
fn review_loop() {
    let (ended, records) = loop_run(&loop_behaviours(false));

    // The third draft, each pass given the brief and the draft before it.
    assert_eq!(rendered(ended), "final [B][B][B]");
    let last = records.last().expect("records were handed over");
    // The drafter's argument and three outputs, and the draft sent back twice.
    assert_eq!(last.matches("instance = \"drafter\"").count(), 4, "{last}");
    assert_eq!(last.matches("route = [\"drafter\"]").count(), 2, "{last}");
    assert_eq!(last.matches("route = [\"finisher\"]").count(), 1, "{last}");
}

/// The review loop's record answered for the router with `route` and no text,
/// and every record handed over.
#[cfg(test)]
fn route_as_person(
    record: &str,
    route: Option<&[String]>,
) -> (Result<(Outcome, IdSource), ScriptedRefusal>, Vec<String>) {
    answer_router(record, None, route)
}

/// The review loop's record answered for the router with `text` and `route`,
/// and every record handed over.
#[cfg(test)]
fn answer_router(
    record: &str,
    text: Option<&str>,
    route: Option<&[String]>,
) -> (Result<(Outcome, IdSource), ScriptedRefusal>, Vec<String>) {
    let definition = workflow(LOOP_TYPES, LOOP);
    let mut records = Vec::new();
    let answered = block(answer_scripted(
        &definition,
        &loop_behaviours(true),
        &offline(),
        record,
        "router",
        text,
        route,
        SMALL,
        |record| records.push(record),
    ));
    (answered, records)
}

#[cfg(test)]
#[test]
fn person_routes() {
    let (ended, mut records) = loop_run(&loop_behaviours(true));
    let Ok(Outcome::Awaiting(step)) = ended else {
        panic!("the router's step is handed to a person: {ended:?}")
    };
    assert_eq!(step.instance(), "router");

    // Sent back twice, then on: each answer continues the run to the router's
    // next step, and the last to its ending.
    let back = ["drafter".to_owned()];
    let on = ["finisher".to_owned()];
    for route in [&back[..], &back[..]] {
        let (answered, handed) = route_as_person(records.last().expect("a record"), Some(route));
        let Ok((Outcome::Awaiting(step), _)) = answered else {
            panic!("the router's next step is handed over: {answered:?}")
        };
        assert_eq!(step.instance(), "router");
        records = handed;
    }
    let (answered, handed) = route_as_person(records.last().expect("a record"), Some(&on));
    let (outcome, _) = answered.expect("the last answer is taken");
    assert_eq!(rendered(Ok(outcome)), "final [B][B][B]");
    let last = handed.last().expect("records were handed over");
    assert_eq!(last.matches("route = [\"drafter\"]").count(), 2, "{last}");
    assert_eq!(last.matches("route = [\"finisher\"]").count(), 1, "{last}");
}

#[cfg(test)]
#[test]
fn route_not_a_branch_refused() {
    // A router's script naming both instances an edge enters, which together
    // are no branch: the node fails with the run's refusal.
    let behaviours = loop_scripts().define(
        "route",
        "route.lua",
        "local given, host = ...\nhost.route({'drafter', 'finisher'})",
    );
    let (ended, _) = loop_run(&behaviours);
    assert!(
        matches!(
            ended,
            Ok(Outcome::Ended(RunEnding::NodeFailed {
                ref instance,
                failure: ScriptFailure::OutputRefused(OutputRefusal::NotABranch { .. }),
            })) if instance == "router"
        ),
        "{ended:?}"
    );

    // A person naming the same is refused with nothing run, and may answer
    // again with a branch.
    let (ended, records) = loop_run(&loop_behaviours(true));
    assert!(matches!(ended, Ok(Outcome::Awaiting(_))), "{ended:?}");
    let parked = records.last().expect("a record");
    let both = ["drafter".to_owned(), "finisher".to_owned()];
    let (answered, handed) = route_as_person(parked, Some(&both));
    assert!(
        matches!(
            answered,
            Err(ScriptedRefusal::RouteRefused(OutputRefusal::NotABranch { ref named, .. })) if named[..] == both[..]
        ),
        "{answered:?}"
    );
    assert!(handed.is_empty());
    let (answered, _) = route_as_person(parked, Some(&["finisher".to_owned()]));
    assert!(answered.is_ok(), "{answered:?}");
}

#[cfg(test)]
#[test]
fn person_bad_route_refused() {
    let (ended, records) = loop_run(&loop_behaviours(true));
    assert!(matches!(ended, Ok(Outcome::Awaiting(_))), "{ended:?}");
    let parked = records.last().expect("a record");

    // No route for a router's step, and a name no edge enters: each refused,
    // with nothing run and no record handed over.
    let (answered, handed) = route_as_person(parked, None);
    assert!(
        matches!(answered, Err(ScriptedRefusal::RouteMissing { ref instance }) if instance == "router"),
        "{answered:?}"
    );
    assert!(handed.is_empty());
    let (answered, handed) = route_as_person(parked, Some(&["brief".to_owned()]));
    assert!(
        matches!(
            answered,
            Err(ScriptedRefusal::RouteRefused(OutputRefusal::NoEdgeTo { ref named, .. })) if named == "brief"
        ),
        "{answered:?}"
    );
    assert!(handed.is_empty());

    // Text for a router's step, beside a route that would be taken: refused,
    // the router making no context.
    let (answered, handed) = answer_router(
        parked,
        Some("the person's verdict"),
        Some(&["finisher".to_owned()]),
    );
    assert!(
        matches!(answered, Err(ScriptedRefusal::TextForRouter { ref instance }) if instance == "router"),
        "{answered:?}"
    );
    assert!(handed.is_empty());
    assert!(
        ScriptedRefusal::TextForRouter {
            instance: "router".to_owned()
        }
        .to_string()
        .contains("no text"),
    );

    // For a person's step that is not a router's own - a call's activation
    // of a node type a person performs - a route is refused, and so is an
    // answer with no text; with text and no route, the answer is taken.
    let definition = workflow(YIELD_TYPES, YIELDING);
    let behaviours = Behaviours::new()
        .define("ask", "ask.lua", &asking("What is amber-7?"))
        .person("lookup");
    let before = Stub::replying(vec![looking_up("call_7", "amber-7")]);
    let (outcome, records) = run_keeping(
        &definition,
        &behaviours,
        &roster_at(&before, "openai::m"),
        CALLING,
    );
    assert!(matches!(outcome, Ok(Outcome::Awaiting(_))), "{outcome:?}");
    let parked = records.last().expect("a record");
    let answer = |text: Option<&str>, route: Option<&[String]>| {
        let after = Stub::replying(vec![Reply::text("done")]);
        block(answer_scripted(
            &definition,
            &behaviours,
            &roster_at(&after, "openai::m"),
            parked,
            "asker",
            text,
            route,
            CALLING,
            |_| {},
        ))
    };
    let refused = answer(Some("the harbour is closed"), Some(&["asker".to_owned()]));
    assert!(
        matches!(refused, Err(ScriptedRefusal::RouteNotTaken { ref instance }) if instance == "asker"),
        "{refused:?}"
    );
    let refused = answer(None, None);
    assert!(
        matches!(refused, Err(ScriptedRefusal::TextMissing { ref instance }) if instance == "asker"),
        "{refused:?}"
    );
    let (outcome, _) = answer(Some("the harbour is closed"), None).expect("text for a call's step");
    assert_eq!(rendered(Ok(outcome)), "done");
}

// --- steps settled with what was spent elsewhere --------------------------------

/// [`REVIEWED`]'s person's step settled with `elsewhere`, from the record of a
/// run of `budget` stopped there, and every record handed over after it.
#[cfg(test)]
fn settled(
    budget: usize,
    instance: &str,
    elsewhere: Elsewhere<'_>,
) -> (Result<(Outcome, IdSource), ScriptedRefusal>, Vec<String>) {
    let (outcome, records) = reviewed_until_it_stops(&reviewed(CLOSING), budget);
    assert!(matches!(outcome, Ok(Outcome::Awaiting(_))), "{outcome:?}");
    let definition = workflow(REVIEWED_TYPES, REVIEWED);
    let mut after = Vec::new();
    let settled = block(settle_scripted(
        &definition,
        &reviewed(CLOSING),
        &offline(),
        records.last().expect("records were handed over"),
        instance,
        elsewhere,
        SMALL,
        |record| after.push(record),
    ));
    (settled, after)
}

/// A text of the type `declared` from a source of its own, as a run elsewhere makes one.
#[cfg(test)]
fn made_elsewhere(declared: &str, text: &str) -> Context {
    note(&mut IdSource::new(), declared, text)
}

/// `output` made at no ending.
#[cfg(test)]
fn came(output: &Context) -> CameOut<'_> {
    CameOut::Made {
        output,
        ending: None,
    }
}

#[cfg(test)]
#[test]
fn answer_with_spent_counted() {
    let output = made_elsewhere("verdict", "looks right");
    let elsewhere = Elsewhere {
        activations: 3,
        place: "run.toml.invoked/2-second.toml",
        came_out: came(&output),
    };

    // Budget 6: the seed, the step, three spent for it, and the closing step.
    let (answered, after) = settled(6, "second", elsewhere);
    let (outcome, _) = answered.expect("the settled step is taken");
    assert_eq!(rendered(Ok(outcome)), "hello seeded / looks right");
    let first = after.first().expect("a record after the answer");
    assert!(first.contains("spent = \"5\""), "{first}");
    assert!(
        first.contains("place = \"run.toml.invoked/2-second.toml\""),
        "{first}"
    );
    assert_eq!(outputs_in(first), 2, "the step's output is in it too");

    // One less: the spending counted with the step leaves nothing for the
    // closing step.
    let (answered, _) = settled(5, "second", elsewhere);
    let Ok((Outcome::Ended(RunEnding::BudgetExceeded { budget }), _)) = answered else {
        panic!("expected the budget to stop the run, got {answered:?}")
    };
    assert_eq!(budget, 5);
}

#[cfg(test)]
#[test]
fn refused_answer_spends_nothing() {
    let output = made_elsewhere("verdict", "looks right");
    let elsewhere = Elsewhere {
        activations: 3,
        place: "somewhere",
        came_out: came(&output),
    };
    let (answered, after) = settled(6, "third", elsewhere);
    assert!(
        matches!(answered, Err(ScriptedRefusal::NotAwaited { ref answered, .. }) if answered == "third"),
        "{answered:?}"
    );
    assert!(after.is_empty(), "nothing handed over: {after:?}");

    // A router's step settled with a context.
    let (ended, records) = loop_run(&loop_behaviours(true));
    assert!(matches!(ended, Ok(Outcome::Awaiting(_))), "{ended:?}");
    let definition = workflow(LOOP_TYPES, LOOP);
    let mut after = Vec::new();
    let refused = block(settle_scripted(
        &definition,
        &loop_behaviours(true),
        &offline(),
        records.last().expect("a record"),
        "router",
        elsewhere,
        SMALL,
        |record| after.push(record),
    ));
    assert!(
        matches!(refused, Err(ScriptedRefusal::TextForRouter { ref instance }) if instance == "router"),
        "{refused:?}"
    );
    assert!(after.is_empty(), "nothing handed over: {after:?}");
}

/// The context `described` describes, of the type `declared`, the contexts a level below it of
/// the type `declared.`, and so on: a type for each level.
#[cfg(test)]
fn typed_by_level(source: &mut IdSource, declared: &str, described: &Supplied) -> Context {
    match described {
        Supplied::Text(text) => note(source, declared, text),
        Supplied::Composed { parts, separator } => {
            let below = format!("{declared}.");
            let parts: Vec<Context> = parts
                .iter()
                .map(|part| typed_by_level(source, &below, part))
                .collect();
            let declared = ContextType::new(declared).expect("a name");
            Context::compose(source, declared, &parts, separator).expect("issues")
        }
    }
}

/// Whether `one` and `other` have the same types, texts and parts at every place.
#[cfg(test)]
fn alike(one: &Context, other: &Context) -> bool {
    one.declared_type() == other.declared_type()
        && one.render() == other.render()
        && one.parts().len() == other.parts().len()
        && one
            .parts()
            .iter()
            .zip(other.parts())
            .all(|(one, other)| alike(one, other))
}

#[cfg(test)]
proptest::proptest! {
    /// For any composition made elsewhere, a type for each of its levels, the step's output has
    /// its types, texts and parts, in the run and in its record, the same however often settled.
    #[test]
    fn made_elsewhere_keeps_parts(described in any_supplied()) {
        let output = typed_by_level(&mut IdSource::new(), "verdict", &described);
        let elsewhere = Elsewhere {
            activations: 1,
            place: "elsewhere",
            came_out: came(&output),
        };
        let (answered, after) = settled(6, "second", elsewhere);
        let Ok((Outcome::Ended(RunEnding::Completed(result)), _)) = answered else {
            let message = format!("expected completion, got {answered:?}");
            return Err(proptest::test_runner::TestCaseError::fail(message));
        };
        let [_, verdict] = result.parts() else {
            return Err(proptest::test_runner::TestCaseError::fail("two parts"));
        };
        proptest::prop_assert!(alike(verdict, &output), "{:?}", verdict);

        let (_, again) = settled(6, "second", elsewhere);
        proptest::prop_assert_eq!(&again, &after);
        let resumed = block(resume_scripted(
            &workflow(REVIEWED_TYPES, REVIEWED),
            &reviewed(CLOSING),
            &offline(),
            &after[0],
            SMALL,
            |_| {},
        ));
        let Ok((Outcome::Ended(RunEnding::Completed(again)), _)) = resumed else {
            let message = format!("expected the resumed run to complete, got {resumed:?}");
            return Err(proptest::test_runner::TestCaseError::fail(message));
        };
        proptest::prop_assert!(alike(&again, &result), "{:?}", again);
    }
}

#[cfg(test)]
#[test]
fn made_elsewhere_exhausted_source() {
    let (_, records) = reviewed_until_it_stops(&reviewed(CLOSING), 6);
    let parked = records.last().expect("records were handed over");
    let position = parked
        .lines()
        .find(|line| line.starts_with("source = "))
        .expect("a record carries its source");
    let output = typed_by_level(&mut IdSource::new(), "verdict", &ran_as_a_tool_answers());
    let settle = |left: u64| {
        let mut handed = 0;
        let settled = block(settle_scripted(
            &workflow(REVIEWED_TYPES, REVIEWED),
            &reviewed(CLOSING),
            &offline(),
            &parked.replace(position, &format!("source = \"{}\"", u64::MAX - left + 1)),
            "second",
            Elsewhere {
                activations: 1,
                place: "elsewhere",
                came_out: came(&output),
            },
            SMALL,
            |_| handed += 1,
        ));
        (settled.map(|(outcome, _)| outcome), handed)
    };

    // Four identifiers left of the five the output needs, then those and one for `third`.
    let (outcome, handed) = settle(4);
    assert_eq!(
        failed(outcome),
        (
            "second".to_owned(),
            ScriptFailure::SourceExhausted(agconflo_core::SourceExhausted)
        )
    );
    assert_eq!(handed, 0, "no record is handed over");
    let (outcome, handed) = settle(6);
    assert!(
        matches!(outcome, Ok(Outcome::Ended(RunEnding::Completed(_)))),
        "{outcome:?}"
    );
    assert_eq!(handed, 2);
}

#[cfg(test)]
#[test]
fn answered_failure_ends_run() {
    let reason = "the workflow check.toml ended:\r\nthe node experiment failed";
    let (answered, after) = settled(
        10,
        "second",
        Elsewhere {
            activations: 4,
            place: "run.toml.invoked/2-second.toml",
            came_out: CameOut::Failed(reason),
        },
    );
    let Ok((Outcome::Ended(RunEnding::NodeFailed { instance, failure }), _)) = answered else {
        panic!("expected the step to fail, got {answered:?}")
    };
    assert_eq!(instance, "second");
    assert_eq!(
        failure,
        ScriptFailure::Reported {
            reason: reason.to_owned()
        }
    );
    assert_eq!(failure.to_string(), reason, "told as the caller gave it");
    // `close` would have composed an output and handed a record over.
    assert!(
        after.is_empty(),
        "nothing ran after it, and no record: {after:?}"
    );
}

#[cfg(test)]
#[test]
fn answered_over_budget_ends_run() {
    let (answered, after) = settled(
        6,
        "second",
        Elsewhere {
            activations: 5,
            place: "run.toml.invoked/2-second.toml",
            came_out: CameOut::OverBudget,
        },
    );
    let Ok((Outcome::Ended(RunEnding::BudgetExceeded { budget }), _)) = answered else {
        panic!("expected the run over its budget, got {answered:?}")
    };
    assert_eq!(budget, 6);
    assert!(
        after.is_empty(),
        "no record, so a resume settles the step again rather than counting it twice: {after:?}"
    );
}

// --- a role's models in order -------------------------------------------------

/// A roster sending the role `asking` to `small`, then `large`, both at `stub`.
#[cfg(test)]
fn small_then_large(stub: &Stub) -> Roster {
    Roster::new(client_for(&stub.base))
        .chat("small", "openai::small")
        .chat("large", "openai::large")
        .role("asking", &["small", "large"])
}

/// The model each request `stub` received was sent to, in order.
#[cfg(test)]
fn models_asked(stub: &Stub) -> Vec<String> {
    stub.requests()
        .iter()
        .map(|(_, body)| body["model"].as_str().unwrap_or("").to_owned())
        .collect()
}

/// The model each exchange of `record` names, in order.
#[cfg(test)]
fn models_recorded(record: &str) -> Vec<String> {
    record_events(record)
        .into_iter()
        .filter(|(kind, _)| kind == "exchange")
        .map(|(_, event)| {
            let exchange = event["exchange"].as_inline_table().expect("an exchange");
            exchange
                .get("model")
                .and_then(|model| model.as_str())
                .unwrap_or("")
                .to_owned()
        })
        .collect()
}

#[cfg(test)]
#[test]
fn too_long_moves_on() {
    let definition = workflow(YIELD_TYPES, YIELDING);
    let stub = Stub::replying(vec![
        Reply::too_long(70_024, 65_536),
        looking_up("call_1", "word"),
        Reply::text("done"),
    ]);
    let (outcome, records) = run_keeping(
        &definition,
        &yielding_behaviours("What does it mean?", LOOKUP),
        &small_then_large(&stub),
        CALLING,
    );
    assert_eq!(rendered(outcome), "done");
    assert_eq!(models_asked(&stub), ["small", "large", "large"]);
    let bodies = stub.raw_bodies();
    assert_eq!(
        bodies[0].replace("\"model\":\"small\"", "\"model\":\"large\""),
        bodies[1],
        "the same request, byte for byte, to the next model"
    );
    let last = records.last().expect("a record");
    assert_eq!(models_recorded(last), ["large", "large"]);
}

#[cfg(test)]
#[test]
fn known_size_passes_a_small_model() {
    let definition = workflow(YIELD_TYPES, YIELDING);
    // The stub reports one token each way, so the next request holds two and more.
    let stub = Stub::replying(vec![looking_up("call_1", "word"), Reply::text("done")]);
    let roster = small_then_large(&stub).holding("small", 2);
    let (outcome, _) = run_keeping(
        &definition,
        &yielding_behaviours("What does it mean?", LOOKUP),
        &roster,
        CALLING,
    );
    assert_eq!(rendered(outcome), "done");
    assert_eq!(
        models_asked(&stub),
        ["small", "large"],
        "the second request goes past the small model unasked"
    );
}

#[cfg(test)]
#[test]
fn resumed_long_call_holds_its_model() {
    let definition = workflow(YIELD_TYPES, YIELDING);
    let asking_lookup = "local given, host = ...\nlocal inner = host.complete('asking', host.text('note', 'inner ' .. given.query:render()))\nreturn host.text(host.output, inner:render())";
    let behaviours = yielding_behaviours("What does it mean?", asking_lookup);
    let on_gpu = |roster: Roster| roster.on("small", "gpu").on("large", "gpu");
    let stub = Stub::replying(vec![
        Reply::too_long(70_024, 65_536),
        looking_up("call_1", "word"),
        Reply::text("inner answer"),
        Reply::text("done"),
    ]);
    let (outcome, records) = run_keeping(
        &definition,
        &behaviours,
        &on_gpu(small_then_large(&stub)),
        CALLING,
    );
    assert_eq!(rendered(outcome), "done");
    let at_call = records
        .iter()
        .find(|record| kinds(record) == ["exchange"])
        .expect("a record holding the asker's first exchange alone");

    let again = Stub::replying(vec![Reply::text("inner answer"), Reply::text("done")]);
    let outcome = block(resume_scripted(
        &definition,
        &behaviours,
        &on_gpu(small_then_large(&again)),
        at_call,
        CALLING,
        |_| {},
    ))
    .map(|(outcome, _)| outcome);
    assert_eq!(rendered(outcome), "done");
    assert_eq!(
        models_asked(&again),
        ["large", "large"],
        "resumed, the long call holds large for its callee as it did fresh"
    );
}

#[cfg(test)]
#[test]
fn resumed_without_tokens_passes_what_its_record_passed() {
    let definition = workflow(YIELD_TYPES, YIELDING);
    let behaviours = yielding_behaviours("What does it mean?", LOOKUP);
    // small holds 2 tokens and the stub reports two: the second request goes past it.
    let stub = Stub::replying(vec![
        looking_up("call_1", "first"),
        looking_up("call_2", "second"),
        Reply::text("done"),
    ]);
    let (outcome, records) = run_keeping(
        &definition,
        &behaviours,
        &small_then_large(&stub).holding("small", 2),
        CALLING,
    );
    assert_eq!(rendered(outcome), "done");
    assert_eq!(models_asked(&stub), ["small", "large", "large"]);
    let second = records
        .iter()
        .find(|record| kinds(record).len() == 6)
        .expect("a record holding both lookups' outputs");
    let tokenless = second.replace(", tokens = [\"1\", \"1\"]", "");
    assert!(!tokenless.contains("tokens ="), "{tokenless}");

    let again = Stub::replying(vec![Reply::text("done again")]);
    let outcome = block(resume_scripted(
        &definition,
        &behaviours,
        &small_then_large(&again).holding("small", 2),
        &tokenless,
        CALLING,
        |_| {},
    ))
    .map(|(outcome, _)| outcome);
    assert_eq!(rendered(outcome), "done again");
    assert_eq!(
        models_asked(&again),
        ["large"],
        "the record says large answered, so small is passed over without the tokens"
    );
}

#[cfg(test)]
#[test]
fn resumed_refusals_counted() {
    let definition = workflow(YIELD_TYPES, YIELDING);
    let behaviours = yielding_behaviours("What does it mean?", LOOKUP);
    let two = Limits {
        model_calls: 2,
        ..SMALL
    };
    let stub = Stub::replying(vec![
        Reply::too_long(70_024, 65_536),
        looking_up("call_1", "word"),
        Reply::text("done"),
    ]);
    let (outcome, records) = run_keeping(&definition, &behaviours, &small_then_large(&stub), two);
    assert_eq!(failed(outcome).1, ScriptFailure::ModelCallLimit);
    let after_first = records
        .iter()
        .find(|record| kinds(record) == ["exchange"])
        .expect("a record holding the first exchange");
    assert!(
        record_toml(after_first)
            .to_string()
            .contains("outgrown = [\"small\"]"),
        "the exchange records the model that refused its request: {after_first}"
    );

    let again = Stub::replying(vec![Reply::text("done")]);
    let resumed = block(resume_scripted(
        &definition,
        &behaviours,
        &small_then_large(&again),
        after_first,
        two,
        |_| {},
    ))
    .map(|(outcome, _)| outcome);
    assert_eq!(failed(resumed).1, ScriptFailure::ModelCallLimit);
    assert!(
        models_asked(&again).is_empty(),
        "resumed, the refused request counts as it did fresh"
    );
}

#[cfg(test)]
#[test]
fn free_refusal_spares_the_unpriced_limit() {
    let definition = workflow(YIELD_TYPES, YIELDING);
    let one = Limits {
        model_calls: 1,
        ..SMALL
    };
    let free = crate::Price {
        input: 0.0,
        output: 0.0,
    };
    let stub = Stub::replying(vec![Reply::too_long(70_024, 65_536), Reply::text("done")]);
    let roster = small_then_large(&stub).priced("small", free);
    let (outcome, _) = run_keeping(&definition, &yielding_behaviours("q", LOOKUP), &roster, one);
    assert_eq!(rendered(outcome), "done");
    assert_eq!(models_asked(&stub), ["small", "large"]);
}

#[cfg(test)]
#[test]
fn callee_of_a_long_call_uses_its_model() {
    let definition = workflow(YIELD_TYPES, YIELDING);
    // The lookup asks the model itself, while the asker's call is long.
    let asking_lookup = "local given, host = ...\nlocal inner = host.complete('asking', host.text('note', 'inner ' .. given.query:render()))\nreturn host.text(host.output, inner:render())";
    let stub = Stub::replying(vec![
        Reply::too_long(70_024, 65_536),
        looking_up("call_1", "word"),
        Reply::text("inner answer"),
        Reply::text("done"),
    ]);
    let roster = small_then_large(&stub)
        .on("small", "gpu")
        .on("large", "gpu");
    let (outcome, _) = run_keeping(
        &definition,
        &yielding_behaviours("What does it mean?", asking_lookup),
        &roster,
        CALLING,
    );
    assert_eq!(rendered(outcome), "done");
    assert_eq!(
        models_asked(&stub),
        ["small", "large", "large", "large"],
        "the callee's request goes to the model the long call holds"
    );
}

#[cfg(test)]
#[test]
fn next_call_starts_on_the_first_model() {
    let definition = workflow(YIELD_TYPES, YIELDING);
    let script = "local given, host = ...\nlocal one = host.complete('asking', host.text('note', 'first'))\nlocal two = host.complete('asking', host.text('note', 'second'))\nreturn host.compose(host.output, {one, two}, ' ')";
    let stub = Stub::replying(vec![
        Reply::too_long(70_024, 65_536),
        Reply::text("one"),
        Reply::text("two"),
    ]);
    let (outcome, _) = run_keeping(
        &definition,
        &Behaviours::new()
            .define("ask", "ask.lua", script)
            .define("lookup", "lookup.lua", LOOKUP),
        &small_then_large(&stub),
        CALLING,
    );
    assert_eq!(rendered(outcome), "one two");
    assert_eq!(models_asked(&stub), ["small", "large", "small"]);
}

#[cfg(test)]
#[test]
fn other_refusal_not_sent_on() {
    let definition = workflow(YIELD_TYPES, YIELDING);
    let stub = Stub::replying(vec![Reply::refusal(
        400,
        r#"{"error":{"code":400,"message":"bad request","type":"invalid_request_error"}}"#,
    )]);
    let (outcome, _) = run_keeping(
        &definition,
        &yielding_behaviours("q", LOOKUP),
        &small_then_large(&stub),
        CALLING,
    );
    let (_, failure) = failed(outcome);
    let ScriptFailure::ModelFailed(crate::ModelFailure::Provider { role, status, .. }) = failure
    else {
        panic!("expected the provider's failure, got {failure:?}")
    };
    assert_eq!((role.as_str(), status), ("asking", Some(400)));
    assert_eq!(models_asked(&stub), ["small"]);
}

#[cfg(test)]
#[test]
fn too_long_for_every_model_fails() {
    let definition = workflow(YIELD_TYPES, YIELDING);
    let stub = Stub::replying(vec![
        Reply::too_long(70_024, 65_536),
        Reply::too_long(420_000, 409_600),
    ]);
    let (outcome, _) = run_keeping(
        &definition,
        &yielding_behaviours("q", LOOKUP),
        &small_then_large(&stub),
        CALLING,
    );
    let (_, failure) = failed(outcome);
    let ScriptFailure::ModelFailed(crate::ModelFailure::TooLong { model, tokens, .. }) = &failure
    else {
        panic!("expected the last model's refusal, got {failure:?}")
    };
    assert_eq!((model.as_str(), *tokens), ("large", Some(420_000)));
    assert_eq!(models_asked(&stub), ["small", "large"]);
    assert!(
        failure
            .to_string()
            .contains("holds no request of 420000 tokens"),
        "{failure}"
    );

    let alone = Stub::replying(vec![Reply::too_long(70_024, 65_536)]);
    let (outcome, _) = run_keeping(
        &definition,
        &yielding_behaviours("q", LOOKUP),
        &roster_at(&alone, "openai::m"),
        CALLING,
    );
    let (_, failure) = failed(outcome);
    let ScriptFailure::ModelFailed(crate::ModelFailure::TooLong { model, .. }) = &failure else {
        panic!("expected the one model's refusal, got {failure:?}")
    };
    assert_eq!(model, "openai::m");
    assert_eq!(alone.requests().len(), 1);

    // Both too small for what the first answer said: the next request is not sent.
    let small = Stub::replying(vec![looking_up("call_1", "word"), Reply::text("never")]);
    let roster = small_then_large(&small)
        .holding("small", 2)
        .holding("large", 2);
    let (outcome, _) = run_keeping(
        &definition,
        &yielding_behaviours("q", LOOKUP),
        &roster,
        CALLING,
    );
    let (_, failure) = failed(outcome);
    assert_eq!(
        failure,
        ScriptFailure::ModelFailed(crate::ModelFailure::Outgrown {
            role: "asking".to_owned(),
            tokens: 2
        })
    );
    assert_eq!(models_asked(&small), ["small"]);
    assert!(
        failure.to_string().contains(
            "no model the role asking is mapped to holds a request of more than 2 tokens"
        ),
        "{failure}"
    );
}

#[cfg(test)]
#[test]
fn paid_model_behind_a_free_one_bounded() {
    let definition = workflow(YIELD_TYPES, YIELDING);
    let free = crate::Price {
        input: 0.0,
        output: 0.0,
    };
    // One token each way at a million for a million: two for each call.
    let paid = crate::Price {
        input: 1_000_000.0,
        output: 1_000_000.0,
    };
    let stub = Stub::replying(vec![
        Reply::too_long(70_024, 65_536),
        looking_up("call_1", "word"),
        Reply::text("never asked"),
    ]);
    let roster = small_then_large(&stub)
        .priced("small", free)
        .priced("large", paid)
        .spending_at_most(2.0);
    let (outcome, _) = run_keeping(
        &definition,
        &yielding_behaviours("q", LOOKUP),
        &roster,
        CALLING,
    );
    assert_eq!(failed(outcome).1, ScriptFailure::SpendLimit);
    assert_eq!(models_asked(&stub), ["small", "large"]);
    assert_eq!(roster.spent(), 2.0, "the free refusal cost nothing");
}

#[cfg(test)]
#[test]
fn resumed_step_goes_on_with_its_model() {
    let definition = workflow(YIELD_TYPES, YIELDING);
    let behaviours = yielding_behaviours("What does it mean?", LOOKUP);
    let stub = Stub::replying(vec![
        Reply::too_long(70_024, 65_536),
        looking_up("call_1", "word"),
        Reply::text("done"),
    ]);
    let (outcome, records) =
        run_keeping(&definition, &behaviours, &small_then_large(&stub), CALLING);
    assert_eq!(rendered(outcome), "done");
    let looked_up = records
        .iter()
        .find(|record| kinds(record) == ["exchange", "call", "output"])
        .expect("a record holding the lookup's output");

    let again = Stub::replying(vec![Reply::text("done again")]);
    let outcome = block(resume_scripted(
        &definition,
        &behaviours,
        &small_then_large(&again),
        looked_up,
        CALLING,
        |_| {},
    ))
    .map(|(outcome, _)| outcome);
    assert_eq!(rendered(outcome), "done again");
    assert_eq!(models_asked(&again), ["large"]);
}

/// Each exchange of a record: the reasoning and the time written with it, and
/// the identifier of its answer.
#[cfg(test)]
fn reasoning_and_time(record: &str) -> Vec<(Option<String>, Option<u64>, String)> {
    record_events(record)
        .into_iter()
        .filter(|(kind, _)| kind == "exchange")
        .map(|(_, event)| {
            let exchange = &event["exchange"];
            let reasoning = exchange.get("reasoning").and_then(|item| item.as_str());
            let time = exchange.get("milliseconds").and_then(|item| item.as_str());
            (
                reasoning.map(str::to_owned),
                time.map(|written| written.parse().expect("a number")),
                exchange["answer"].as_str().expect("an answer").to_owned(),
            )
        })
        .collect()
}

/// A reasoning with whitespace at both ends and empty lines inside.
#[cfg(test)]
const THOUGHT: &str = "\n  I should look amber-7 up.\n\nThen answer.  \n";

#[cfg(test)]
#[test]
fn reasoning_and_time_recorded() {
    let definition = workflow(YIELD_TYPES, YIELDING);
    let behaviours = yielding_behaviours("What is amber-7?", LOOKUP);
    for model in ["openai::m", "anthropic::m"] {
        let stub = Stub::replying(vec![
            looking_up("call_7", "amber-7").thinking(THOUGHT).after(50),
            Reply::text("amber-7: closed").thinking("second thought"),
        ]);
        let (outcome, records) =
            run_keeping(&definition, &behaviours, &roster_at(&stub, model), CALLING);
        assert_eq!(rendered(outcome), "amber-7: closed", "{model}");
        let last = records.last().expect("records");
        let exchanges = reasoning_and_time(last);
        assert_eq!(exchanges.len(), 2, "{model}");
        assert_eq!(exchanges[0].0.as_deref(), Some(THOUGHT), "{model}");
        assert_eq!(exchanges[1].0.as_deref(), Some("second thought"), "{model}");
        let first = exchanges[0].1.expect("the first exchange timed");
        assert!((50..60_000).contains(&first), "{model}: {first} ms");
        assert!(exchanges[1].1.is_some(), "{model}: the second timed");
        assert_eq!(
            text_of(last, &exchanges[1].2),
            "amber-7: closed",
            "{model}: the answer alone"
        );
    }

    // A decision is timed, and has no reasoning.
    let routing = workflow(ROUTE_TYPES, ROUTING);
    let stub = Stub::replying(vec![Reply::decision(DECIDED).after(50)]);
    let deciding = Behaviours::new().define("route", "route.lua", &deciding("Revise?"));
    let (_, records) = run_keeping(&routing, &deciding, &decider_at(&stub), CALLING);
    let record = records
        .iter()
        .find(|record| kinds(record) == ["exchange"])
        .expect("a record holding the decision");
    let decision = &reasoning_and_time(record)[0];
    assert_eq!(decision.0, None, "{record}");
    let time = decision.1.expect("the decision timed");
    assert!((50..60_000).contains(&time), "{time} ms");
}

#[cfg(test)]
#[test]
fn reasoning_never_sent() {
    let definition = workflow(YIELD_TYPES, YIELDING);
    let behaviours = yielding_behaviours("What is amber-7?", LOOKUP);
    for model in ["openai::m", "anthropic::m"] {
        let thinking = Stub::replying(vec![
            looking_up("call_7", "amber-7").thinking("a secret reasoning"),
            Reply::text("amber-7: closed").thinking("another secret"),
        ]);
        let plain = Stub::replying(vec![
            looking_up("call_7", "amber-7"),
            Reply::text("amber-7: closed"),
        ]);
        let (outcome, records) = run_keeping(
            &definition,
            &behaviours,
            &roster_at(&thinking, model),
            CALLING,
        );
        assert_eq!(rendered(outcome), "amber-7: closed", "{model}");
        let (outcome, _) =
            run_keeping(&definition, &behaviours, &roster_at(&plain, model), CALLING);
        assert_eq!(rendered(outcome), "amber-7: closed", "{model}");
        let sent = thinking.raw_bodies();
        assert_eq!(sent.len(), 2, "{model}");
        assert_eq!(sent, plain.raw_bodies(), "{model}: the same requests");
        assert!(
            !sent.iter().any(|body| body.contains("secret")),
            "{model}: {sent:?}"
        );

        // Resumed after the first exchange, the request is the one sent fresh.
        let at_call = records
            .iter()
            .find(|record| kinds(record) == ["exchange"])
            .expect("a record holding the first exchange alone");
        let again = Stub::replying(vec![Reply::text("amber-7: closed")]);
        let outcome = block(resume_scripted(
            &definition,
            &behaviours,
            &roster_at(&again, model),
            at_call,
            CALLING,
            |_| {},
        ))
        .map(|(outcome, _)| outcome);
        assert_eq!(rendered(outcome), "amber-7: closed", "{model}");
        assert_eq!(again.raw_bodies(), [sent[1].clone()], "{model}");
    }
}

#[cfg(test)]
#[test]
fn resumed_run_keeps_reasoning_and_time() {
    let definition = workflow(YIELD_TYPES, YIELDING);
    let behaviours = yielding_behaviours("What is amber-7?", LOOKUP);
    let stub = Stub::replying(vec![
        looking_up("call_7", "amber-7").thinking(THOUGHT).after(20),
        Reply::text("amber-7: closed"),
    ]);
    let (_, records) = run_keeping(
        &definition,
        &behaviours,
        &roster_at(&stub, "openai::m"),
        CALLING,
    );
    let at_call = records
        .iter()
        .find(|record| kinds(record) == ["exchange"])
        .expect("a record holding the first exchange alone");
    let recorded = reasoning_and_time(at_call);
    assert_eq!(recorded[0].0.as_deref(), Some(THOUGHT));
    assert!(recorded[0].1.is_some_and(|time| time >= 20), "{at_call}");

    let again = Stub::replying(vec![
        Reply::text("amber-7: closed").thinking("after the resume"),
    ]);
    let mut kept = Vec::new();
    let outcome = block(resume_scripted(
        &definition,
        &behaviours,
        &roster_at(&again, "openai::m"),
        at_call,
        CALLING,
        |record| kept.push(record),
    ))
    .map(|(outcome, _)| outcome);
    assert_eq!(rendered(outcome), "amber-7: closed");
    let after = reasoning_and_time(kept.last().expect("records after the resume"));
    assert_eq!(after.len(), 2);
    assert_eq!(after[0], recorded[0], "the recorded exchange as it was");
    assert_eq!(after[1].0.as_deref(), Some("after the resume"));
    assert!(after[1].1.is_some(), "the new exchange timed");
}

#[cfg(test)]
#[test]
fn refused_request_not_timed() {
    let definition = workflow(YIELD_TYPES, YIELDING);
    let behaviours = yielding_behaviours("What is amber-7?", LOOKUP);
    let stub = Stub::replying(vec![
        Reply::too_long(70_024, 65_536).after(1_000),
        Reply::text("amber-7: closed"),
    ]);
    let (outcome, records) =
        run_keeping(&definition, &behaviours, &small_then_large(&stub), CALLING);
    assert_eq!(rendered(outcome), "amber-7: closed");
    assert_eq!(models_asked(&stub), ["small", "large"]);
    let last = records.last().expect("records");
    let (_, exchange) = record_events(last)
        .into_iter()
        .find(|(kind, _)| kind == "exchange")
        .expect("the exchange");
    assert_eq!(
        exchange["exchange"]["model"].as_str(),
        Some("large"),
        "{last}"
    );
    let time = reasoning_and_time(last)[0].1.expect("timed");
    assert!(
        time < 1_000,
        "{time} ms: the refused request's 1000 ms counted in"
    );
}

// --- an instance run once for each part ----------------------------------------

/// `split` making a list of the lines it is given, `work` taking it part by
/// part, and `review`, designated, reading what `work` gives back.
#[cfg(test)]
const EACH_TYPES: &str = "\
[types.split]
required = { input = \"note\" }
output = \"item\"

[types.work]
required = { item = \"item\" }
output = \"note\"

[types.review]
required = { all = \"note\" }
output = \"note\"
";

#[cfg(test)]
const EACH: &str = "\
name = \"each\"
output = \"review\"

[instances.split]
node_type = \"split\"

[instances.work]
node_type = \"work\"
bindings = { item = { from = \"split\", each = true } }

[instances.review]
node_type = \"review\"
bindings = { all = \"work\" }
";

/// `split` and `work` by script, `review` by `review`'s behaviour: a script
/// passing on what it is given, or a person.
#[cfg(test)]
fn each_behaviours(person: bool) -> Behaviours {
    let behaviours = Behaviours::new()
        .define(
            "split",
            "split.lua",
            "local given, host = ...\nlocal parts = {}\nfor line in given.input:render():gmatch('[^\\n]+') do parts[#parts + 1] = host.text(host.output, line) end\nreturn host.compose(host.output, parts, '\\n')",
        )
        .define(
            "work",
            "work.lua",
            "local given, host = ...\nreturn host.text(host.output, 'done: ' .. given.item:render())",
        );
    if person {
        behaviours.person("review")
    } else {
        behaviours.define(
            "review",
            "review.lua",
            "local given, host = ...\nreturn host.compose(host.output, {given.all}, '')",
        )
    }
}

/// [`EACH`] run from `lines` until it stops, with every record it handed over.
#[cfg(test)]
fn each_until_it_stops(
    lines: &str,
    person: bool,
) -> (Result<Outcome, ScriptedRefusal>, Vec<String>) {
    let definition = workflow(EACH_TYPES, EACH);
    let mut source = IdSource::new();
    let argument = note(&mut source, "note", lines);
    let mut records = Vec::new();
    let outcome = block(run_scripted(
        &definition,
        &each_behaviours(person),
        &offline(),
        Arguments::new().supply("split", "input", argument),
        &mut source,
        None,
        SMALL,
        |record| records.push(record),
    ));
    (outcome, records)
}

#[cfg(test)]
#[test]
fn each_part_scripted() {
    let (outcome, records) = each_until_it_stops("a\nb\nc", false);
    assert_eq!(rendered(outcome), "done: a\ndone: b\ndone: c");
    let last = records.last().expect("records were handed over");
    assert!(last.contains("gathered = "), "{last}");
    assert!(
        last.contains("spent = \"5\""),
        "split, three parts, review: {last}"
    );

    // No line, no part: work never runs, and review is given an empty list.
    let (outcome, records) = each_until_it_stops("", false);
    assert_eq!(rendered(outcome), "");
    let last = records.last().expect("records were handed over");
    assert!(last.contains("spent = \"2\""), "split and review: {last}");
    assert!(!last.contains("instance = \"work\"\noutput"), "{last}");
}

/// The last record `records` holds before the gathering of `work`.
#[cfg(test)]
fn before_the_gathering(records: &[String]) -> &str {
    records
        .iter()
        .rev()
        .find(|record| !record.contains("gathered = "))
        .expect("a record before the gathering")
}

#[cfg(test)]
#[test]
fn gathering_made_before_the_answer() {
    let (outcome, records) = each_until_it_stops("a\nb", true);
    let Ok(Outcome::Awaiting(awaited)) = outcome else {
        panic!("the run awaits the person: {outcome:?}")
    };
    assert_eq!(awaited.instance(), "review");

    // A record taken after the last part and before its gathering: the
    // person's answer for review is taken once the gathering is made.
    let before = before_the_gathering(&records);
    assert!(before.contains("output = "), "{before}");
    let definition = workflow(EACH_TYPES, EACH);
    let mut after = Vec::new();
    let answered = block(answer_scripted(
        &definition,
        &each_behaviours(true),
        &offline(),
        before,
        "review",
        Some("looks right"),
        None,
        SMALL,
        |record| after.push(record),
    ))
    .map(|(outcome, _)| outcome);
    assert_eq!(rendered(answered), "looks right");
    assert!(after[0].contains("gathered = "), "{}", after[0]);
}

#[cfg(test)]
#[test]
fn gathering_with_an_exhausted_source_fails() {
    let (_, records) = each_until_it_stops("a\nb", false);
    let before = before_the_gathering(&records);
    let position = before
        .lines()
        .find(|line| line.starts_with("source = "))
        .expect("a record carries its source");
    let exhausted = before.replace(position, "source = \"exhausted\"");

    let definition = workflow(EACH_TYPES, EACH);
    let mut after = Vec::new();
    let resumed = block(resume_scripted(
        &definition,
        &each_behaviours(false),
        &offline(),
        &exhausted,
        SMALL,
        |record| after.push(record),
    ))
    .map(|(outcome, _)| outcome);
    let (instance, failure) = failed(resumed);
    assert_eq!(instance, "work");
    assert_eq!(
        failure,
        ScriptFailure::SourceExhausted(agconflo_core::SourceExhausted)
    );
    assert!(
        after.iter().all(|record| !record.contains("gathered = ")),
        "no gathering is recorded"
    );
}

// --- an item's failure taken as its result -------------------------------------

/// [`EACH`] with `work`'s binding keeping a failed part as a `lost`.
#[cfg(test)]
const EACH_FAILING: &str = "\
name = \"each\"
output = \"review\"

[instances.split]
node_type = \"split\"

[instances.work]
node_type = \"work\"
bindings = { item = { from = \"split\", each = true, failed = \"lost\" } }

[instances.review]
node_type = \"review\"
bindings = { all = \"work\" }
";

/// `split` and `review` by script, and `work` by a script raising an error for the item `b`, or
/// by a person.
#[cfg(test)]
fn failing_behaviours(person: bool) -> Behaviours {
    let behaviours = Behaviours::new()
        .define(
            "split",
            "split.lua",
            "local given, host = ...\nlocal parts = {}\nfor line in given.input:render():gmatch('[^\\n]+') do parts[#parts + 1] = host.text(host.output, line) end\nreturn host.compose(host.output, parts, '\\n')",
        )
        .define(
            "review",
            "review.lua",
            "local given, host = ...\nreturn host.compose(host.output, {given.all}, '')",
        );
    if person {
        behaviours.person("work")
    } else {
        behaviours.define(
            "work",
            "work.lua",
            "local given, host = ...\nif given.item:render() == 'b' then error('no usable answer') end\nreturn host.text(host.output, 'done: ' .. given.item:render())",
        )
    }
}

/// `flow` run from the lines `a`, `b` and `c` with [`failing_behaviours`] until it stops, with
/// every record it handed over.
#[cfg(test)]
fn failing_until_it_stops(
    flow: &str,
    person: bool,
) -> (Result<Outcome, ScriptedRefusal>, Vec<String>) {
    let definition = workflow(EACH_TYPES, flow);
    let mut source = IdSource::new();
    let argument = note(&mut source, "note", "a\nb\nc");
    let mut records = Vec::new();
    let outcome = block(run_scripted(
        &definition,
        &failing_behaviours(person),
        &offline(),
        Arguments::new().supply("split", "input", argument),
        &mut source,
        None,
        SMALL,
        |record| records.push(record),
    ));
    (outcome, records)
}

#[cfg(test)]
#[test]
fn item_failure_scripted() {
    // The script's error for b is that item's: c is worked, and review is given the failure in
    // b's place, recorded as a failure.
    let (outcome, records) = failing_until_it_stops(EACH_FAILING, false);
    let result = rendered(outcome);
    let lines: Vec<&str> = result.split('\n').collect();
    assert_eq!(lines[0], "done: a");
    assert!(
        lines[1].starts_with("the script raised an error: ")
            && lines[1].contains("no usable answer"),
        "{result}"
    );
    assert_eq!(lines.last(), Some(&"done: c"), "{result}");
    let last = records.last().expect("records were handed over");
    assert_eq!(last.matches("\nfailed = ").count(), 1, "{last}");
    assert!(
        last.contains("spent = \"5\""),
        "split, three parts, review: {last}"
    );

    // A record is handed over as soon as the failure is taken, before c gives its output.
    let at = records
        .iter()
        .position(|record| record.contains("\nfailed = "))
        .expect("a record holds the failure");
    let outputs = |record: &str| record.matches("\noutput = ").count();
    assert_eq!(
        outputs(&records[at]),
        outputs(&records[at - 1]),
        "{}",
        records[at]
    );

    // A script's output the run refuses, of another type, is that item's failure as well.
    let definition = workflow(EACH_TYPES, EACH_FAILING);
    let behaviours = Behaviours::new()
        .define(
            "split",
            "split.lua",
            "local given, host = ...\nlocal parts = {}\nfor line in given.input:render():gmatch('[^\\n]+') do parts[#parts + 1] = host.text(host.output, line) end\nreturn host.compose(host.output, parts, '\\n')",
        )
        .define(
            "review",
            "review.lua",
            "local given, host = ...\nreturn host.compose(host.output, {given.all}, '')",
        )
        .define(
            "work",
            "work.lua",
            "local given, host = ...\nif given.item:render() == 'b' then return host.text('other', 'x') end\nreturn host.text(host.output, 'done: ' .. given.item:render())",
        );
    let mut source = IdSource::new();
    let argument = note(&mut source, "note", "a\nb\nc");
    let result = rendered(block(run_scripted(
        &definition,
        &behaviours,
        &offline(),
        Arguments::new().supply("split", "input", argument),
        &mut source,
        None,
        SMALL,
        |_| {},
    )));
    let lines: Vec<&str> = result.split('\n').collect();
    assert!(
        lines[1].starts_with("the run refused the output: "),
        "{result}"
    );
    assert_eq!(lines[2], "done: c", "{result}");

    // Where the binding keeps no failed part, the same error ends the run at b, as it did.
    let (outcome, _) = failing_until_it_stops(EACH, false);
    let (instance, failure) = failed(outcome);
    assert_eq!(instance, "work");
    assert!(
        matches!(&failure, ScriptFailure::Raised { message } if message.contains("no usable answer")),
        "{failure:?}"
    );
}

#[cfg(test)]
#[test]
fn item_failure_settled_elsewhere() {
    let definition = workflow(EACH_TYPES, EACH_FAILING);
    let behaviours = failing_behaviours(true);
    let (outcome, records) = failing_until_it_stops(EACH_FAILING, true);
    let Ok(Outcome::Awaiting(first)) = outcome else {
        panic!("the run awaits work: {outcome:?}")
    };
    assert_eq!(first.instance(), "work");
    let settle = |record: &str, came_out: CameOut<'_>| {
        let mut kept = Vec::new();
        let outcome = block(settle_scripted(
            &definition,
            &behaviours,
            &offline(),
            record,
            "work",
            Elsewhere {
                activations: 3,
                place: "elsewhere",
                came_out,
            },
            SMALL,
            |record| kept.push(record),
        ))
        .map(|(outcome, _)| outcome);
        (outcome, kept)
    };
    let latest = records.last().expect("a record").clone();
    let (outcome, kept) = settle(&latest, came(&made_elsewhere("note", "done: a")));
    assert!(matches!(outcome, Ok(Outcome::Awaiting(_))), "{outcome:?}");
    let after_a = kept.last().expect("a record").clone();

    // Failed for a reason of the item's own: the run goes on to c, the failure and what was spent
    // for it recorded, and is not offered b again.
    let (outcome, kept) = settle(&after_a, CameOut::Failed("it broke"));
    let Ok(Outcome::Awaiting(third)) = outcome else {
        panic!("the run goes on to c: {outcome:?}")
    };
    assert_eq!(third.inputs()[0].1.render(), "c");
    let after_b = kept.last().expect("a record");
    assert_eq!(after_b.matches("\nfailed = ").count(), 1, "{after_b}");
    assert_eq!(
        after_b.matches("activations = \"3\"").count(),
        2,
        "{after_b}"
    );
    let (outcome, _) = settle(after_b, came(&made_elsewhere("note", "done: c")));
    assert_eq!(rendered(outcome), "done: a\nit broke\ndone: c");

    // Failed for a reason that is the run's: the run ends with it, and no record is handed over.
    let (outcome, kept) = settle(
        &after_a,
        CameOut::FailedForTheRun("the run spent its limit"),
    );
    let (instance, failure) = failed(outcome);
    assert_eq!(instance, "work");
    assert_eq!(
        failure,
        ScriptFailure::ReportedForTheRun {
            reason: "the run spent its limit".to_owned()
        }
    );
    assert!(kept.is_empty(), "{kept:?}");
}

#[cfg(test)]
#[test]
fn runs_failures_told_apart() {
    let runs = [
        ScriptFailure::SpendLimit,
        ScriptFailure::Unpriceable {
            role: "r".to_owned(),
        },
        ScriptFailure::SourceExhausted(SourceExhausted),
        ScriptFailure::ExchangeRefused(agconflo_core::ExchangeRefusal::NothingOutstanding),
        ScriptFailure::Diverged {
            exchange: 0,
            offer: false,
        },
        ScriptFailure::ReportedForTheRun {
            reason: "x".to_owned(),
        },
    ];
    let own = [
        ScriptFailure::Raised {
            message: "x".to_owned(),
        },
        ScriptFailure::NoRoute,
        ScriptFailure::NotOneContext {
            found: "nothing".to_owned(),
        },
        ScriptFailure::RouterReturned {
            found: "a context".to_owned(),
        },
        ScriptFailure::InstructionLimit,
        ScriptFailure::MemoryLimit,
        ScriptFailure::ModelCallLimit,
        ScriptFailure::OutputRefused(OutputRefusal::NothingOutstanding),
        ScriptFailure::Reported {
            reason: "x".to_owned(),
        },
    ];
    for failure in &runs {
        assert!(failure.is_the_runs(), "{failure:?} is the run's");
    }
    for failure in &own {
        assert!(
            !failure.is_the_runs(),
            "{failure:?} is the activation's own"
        );
    }
    assert_eq!(
        ScriptFailure::ReportedForTheRun {
            reason: "the reason".to_owned()
        }
        .to_string(),
        "the reason"
    );
}

#[cfg(test)]
#[test]
fn failures_other_answers_help_told_apart() {
    use crate::ModelFailure;
    let role = || "r".to_owned();
    let (model, message) = (|| "m".to_owned(), || "x".to_owned());
    let helped = [
        ScriptFailure::Raised { message: message() },
        ScriptFailure::NoRoute,
        ScriptFailure::NotOneContext { found: message() },
        ScriptFailure::NotContextAndEnding { found: message() },
        ScriptFailure::RouterReturned { found: message() },
        ScriptFailure::InstructionLimit,
        ScriptFailure::MemoryLimit,
        ScriptFailure::ModelCallLimit,
        ScriptFailure::OutputRefused(OutputRefusal::NothingOutstanding),
        ScriptFailure::Reported { reason: message() },
        // What it asked grew with what it was answered, or is another than was answered.
        ScriptFailure::ModelFailed(ModelFailure::Outgrown {
            role: role(),
            tokens: 9,
        }),
        ScriptFailure::ModelFailed(ModelFailure::TooLong {
            role: role(),
            model: model(),
            tokens: None,
            message: message(),
        }),
        ScriptFailure::Diverged {
            exchange: 0,
            offer: false,
        },
        ScriptFailure::CallDiverged { call: 1 },
    ];
    let not_helped = [
        ScriptFailure::ModelFailed(ModelFailure::Provider {
            role: role(),
            status: None,
            message: message(),
        }),
        ScriptFailure::ModelFailed(ModelFailure::Unmapped { role: role() }),
        ScriptFailure::ModelFailed(ModelFailure::KindMismatch {
            role: role(),
            decisions: true,
        }),
        ScriptFailure::ModelFailed(ModelFailure::BadAnswer {
            role: role(),
            question: message(),
        }),
        ScriptFailure::ModelFailed(ModelFailure::Ceiling {
            role: role(),
            model: model(),
            ceiling: 1,
            tokens: None,
        }),
        ScriptFailure::SpendLimit,
        ScriptFailure::Unpriceable { role: role() },
        ScriptFailure::SourceExhausted(SourceExhausted),
        ScriptFailure::ExchangeRefused(agconflo_core::ExchangeRefusal::NothingOutstanding),
        ScriptFailure::ReportedForTheRun { reason: message() },
    ];
    for failure in &helped {
        assert!(failure.other_answers_may_help(), "{failure:?}");
    }
    for failure in &not_helped {
        assert!(!failure.other_answers_may_help(), "{failure:?}");
    }
}

// --- a step begun anew -----------------------------------------------------------

/// The asker's script asking until it is answered `YES`, and failing over the second other answer.
#[cfg(test)]
const PICKY: &str = "\
local given, host = ...
local prompt = host.text('note', 'well?')
for _ = 1, 2 do
  local answer = host.complete('asking', prompt)
  if answer:render() == 'YES' then return answer end
  prompt = host.compose('note', { prompt, answer }, ' ')
end
error('no usable answer')
";

#[cfg(test)]
#[test]
fn step_begun_anew_asks_again() {
    let replies = ["no", "nay", "never", "YES"].map(Reply::text);
    let stub = Stub::replying(replies.to_vec());
    let definition = workflow(ROUTE_TYPES, ROUTING);
    let behaviours = Behaviours::new().define("route", "picky.lua", PICKY);
    let roster = roster_at(&stub, "openai::m");
    // Two requests are all one activation may make.
    let limits = Limits {
        model_calls: 2,
        ..SMALL
    };
    let (outcome, records) = run_keeping(&definition, &behaviours, &roster, limits);
    let why = failed(outcome);
    assert!(why.1.to_string().contains("no usable answer"), "{why:?}");
    let stopped = records.last().expect("records").clone();

    // Resumed as recorded it fails so again, asking nothing.
    let resumed = resume_scripted(&definition, &behaviours, &roster, &stopped, limits, |_| {});
    assert_eq!(failed(block(resumed).map(|(outcome, _)| outcome)), why);
    assert_eq!(stub.requests().len(), 2);

    // Begun anew it is asked as it first was and has its two requests again.
    let mut anew = Vec::new();
    let keep = |record: String| anew.push(record);
    let begun = anew_scripted(&definition, &behaviours, &roster, &stopped, limits, keep);
    let (outcome, _) = block(begun).expect("resumed").expect("begun anew");
    assert_eq!(rendered(Ok(outcome)), "YES");
    let bodies = stub.raw_bodies();
    assert_eq!(bodies.len(), 4);
    assert_eq!(bodies[2], bodies[0], "nothing of the first answers is sent");

    // The first record handed over holds the activation let go with all it was answered, the last
    // what the next was answered as well.
    let held = |record: &str| {
        let kinds = record.lines().filter_map(|line| line.split_once(" = "));
        let kinds = kinds.filter(|(key, _)| ["exchange", "let_go", "output"].contains(key));
        kinds.map(|(key, _)| key.to_owned()).collect::<Vec<_>>()
    };
    assert_eq!(held(&anew[0]), ["exchange", "exchange", "let_go"]);
    assert!(anew[0].contains("\nlet_go = \"1\""), "{}", anew[0]);
    assert_eq!(
        held(anew.last().expect("records")),
        [
            "exchange", "exchange", "let_go", "exchange", "exchange", "output"
        ]
    );

    // Resumed from any of these, it asks for no answer they hold.
    for (at, record) in anew.iter().enumerate() {
        let again = Stub::replying(
            ["never", "YES"][at.min(2)..]
                .iter()
                .copied()
                .map(Reply::text)
                .collect(),
        );
        let roster = roster_at(&again, "openai::m");
        let resumed = resume_scripted(&definition, &behaviours, &roster, record, limits, |_| {});
        assert_eq!(rendered(block(resumed).map(|(outcome, _)| outcome)), "YES");
        assert_eq!(again.requests().len(), 2 - at.min(2), "{record}");
    }
}

#[cfg(test)]
#[test]
fn nothing_begun_anew() {
    let stub = Stub::replying(vec![Reply::text("no"), Reply::text("nay")]);
    let definition = workflow(ROUTE_TYPES, ROUTING);
    let behaviours = Behaviours::new().define("route", "picky.lua", PICKY);
    let roster = roster_at(&stub, "openai::m");
    let mut records = Vec::new();
    let mut source = IdSource::new();
    let limits = Limits {
        model_calls: 2,
        ..SMALL
    };
    let outcome = block(run_scripted(
        &definition,
        &behaviours,
        &roster,
        Arguments::new(),
        &mut source,
        1,
        limits,
        |record| records.push(record),
    ));
    failed(outcome);
    let anew = |record: &str| {
        let mut kept = Vec::new();
        let keep = |record: String| kept.push(record);
        let begun = anew_scripted(&definition, &behaviours, &roster, record, limits, keep);
        let begun = block(begun).expect("resumed").map(|(outcome, _)| outcome);
        assert!(kept.is_empty(), "{kept:?}");
        assert_eq!(stub.requests().len(), 2);
        begun
    };

    // A step answered nothing yet is not begun anew.
    assert!(anew(&records[0]).is_none());
    // Nor is one more than the run's budget allows, told as the budget and with no record let go.
    let stopped = records.last().expect("records");
    assert!(matches!(
        anew(stopped),
        Some(Outcome::Ended(RunEnding::BudgetExceeded { budget: 1 }))
    ));
    // What is no record of the workflow is refused as a resume refuses it.
    let refused = anew_scripted(&definition, &behaviours, &roster, "x", limits, |_| {});
    assert!(matches!(
        block(refused),
        Err(ScriptedRefusal::Resume(ResumeRefusal::Unreadable(_)))
    ));
}

// --- a pass's failure taken as its result --------------------------------------

/// The node types of [`LOOP_FAILING`].
#[cfg(test)]
const FAILING_LOOP_TYPES: &str = "\
[types.begin]
required = { brief = \"note\" }
output = \"note\"

[types.work]
required = { goal = \"note\", previous = \"note\" }
output = \"note\"

[types.judge]
required = { goal = \"note\", state = \"note\" }
routes = true

[types.take]
required = { input = \"note\" }
output = \"note\"
";

/// A loop: `work` reads the state `judge` passes back, the first an empty text, and `judge` goes
/// round on it until the third pass. `work` declares its failure, and `judge` takes either.
#[cfg(test)]
const LOOP_FAILING: &str = "\
name = \"loop\"
output = \"out\"

[instances.g]
node_type = \"begin\"

[instances.work]
node_type = \"work\"
failed = \"lost\"
bindings = { goal = \"g\", previous = { from = \"judge\", input = \"state\", first = { text = \"\" } } }

[instances.judge]
node_type = \"judge\"
bindings = { goal = \"g\", state = { either = [\"work\", { failure = \"work\" }] } }
branches = { again = [\"work\"], done = [\"out\"] }

[instances.out]
node_type = \"take\"
bindings = { input = { from = \"judge\", input = \"state\" } }
";

/// The scripts of [`LOOP_FAILING`], `work`'s raising an error on its second pass, or `work` by a
/// person.
#[cfg(test)]
fn failing_loop_behaviours(person: bool) -> Behaviours {
    let behaviours = Behaviours::new()
        .define(
            "begin",
            "begin.lua",
            "local given, host = ...\nreturn host.text(host.output, given.brief:render())",
        )
        .define(
            "judge",
            "judge.lua",
            "local given, host = ...\nlocal n = tonumber(given.state:render():match('pass (%d+)')) or 0\nif n < 3 then host.route({ 'work' }) else host.route({ 'out' }) end",
        )
        .define(
            "take",
            "take.lua",
            "local given, host = ...\nreturn host.text(host.output, given.input:render())",
        );
    if person {
        behaviours.person("work")
    } else {
        behaviours.define(
            "work",
            "work.lua",
            "local given, host = ...\nlocal n = (tonumber(given.previous:render():match('pass (%d+)')) or 0) + 1\nif n == 2 then error('pass 2 breaks') end\nreturn host.text(host.output, 'pass ' .. n)",
        )
    }
}

/// `flow` run with [`failing_loop_behaviours`] until it stops, with every record it handed over.
#[cfg(test)]
fn looping_until_it_stops(
    flow: &str,
    person: bool,
) -> (Result<Outcome, ScriptedRefusal>, Vec<String>) {
    let definition = workflow(FAILING_LOOP_TYPES, flow);
    let mut source = IdSource::new();
    let brief = note(&mut source, "note", "the brief");
    let mut records = Vec::new();
    let outcome = block(run_scripted(
        &definition,
        &failing_loop_behaviours(person),
        &offline(),
        Arguments::new().supply("g", "brief", brief),
        &mut source,
        40,
        SMALL,
        |record| records.push(record),
    ));
    (outcome, records)
}

#[cfg(test)]
#[test]
fn pass_failure_scripted() {
    // The script's error on the second pass is that pass's result: the judge is given it, goes
    // round, and the third pass makes the result. The failure is recorded once, as it is taken.
    let (outcome, records) = looping_until_it_stops(LOOP_FAILING, false);
    assert_eq!(rendered(outcome), "pass 3");
    let last = records.last().expect("records were handed over");
    assert_eq!(last.matches("\nfailed = ").count(), 1, "{last}");
    let at = records
        .iter()
        .position(|record| record.contains("\nfailed = "))
        .expect("a record holds the failure");
    let outputs = |record: &str| record.matches("\noutput = ").count();
    assert_eq!(
        outputs(&records[at]),
        outputs(&records[at - 1]),
        "{}",
        records[at]
    );

    // Where `work` declares no failure, the same error ends the run on the second pass, as it did.
    let undeclared = LOOP_FAILING.replace("failed = \"lost\"\n", "").replace(
        "state = { either = [\"work\", { failure = \"work\" }] }",
        "state = \"work\"",
    );
    let (outcome, _) = looping_until_it_stops(&undeclared, false);
    let (instance, failure) = failed(outcome);
    assert_eq!(instance, "work");
    assert!(
        matches!(&failure, ScriptFailure::Raised { message } if message.contains("pass 2 breaks")),
        "{failure:?}"
    );
}

#[cfg(test)]
#[test]
fn pass_failure_settled_elsewhere() {
    let definition = workflow(FAILING_LOOP_TYPES, LOOP_FAILING);
    let behaviours = failing_loop_behaviours(true);
    let (outcome, records) = looping_until_it_stops(LOOP_FAILING, true);
    let Ok(Outcome::Awaiting(first)) = outcome else {
        panic!("the run awaits work: {outcome:?}")
    };
    assert_eq!(first.instance(), "work");
    let settle = |record: &str, came_out: CameOut<'_>| {
        let mut kept = Vec::new();
        let outcome = block(settle_scripted(
            &definition,
            &behaviours,
            &offline(),
            record,
            "work",
            Elsewhere {
                activations: 3,
                place: "elsewhere",
                came_out,
            },
            SMALL,
            |record| kept.push(record),
        ))
        .map(|(outcome, _)| outcome);
        (outcome, kept)
    };
    let latest = records.last().expect("a record").clone();
    let (outcome, kept) = settle(&latest, came(&made_elsewhere("note", "pass 1")));
    assert!(matches!(outcome, Ok(Outcome::Awaiting(_))), "{outcome:?}");
    let after_one = kept.last().expect("a record").clone();

    // Failed for a reason of the pass's own: the judge goes round on it, the failure and what was
    // spent for it recorded, and work's next pass is given the failure the judge passes on.
    let (outcome, kept) = settle(&after_one, CameOut::Failed("it broke"));
    let Ok(Outcome::Awaiting(third)) = outcome else {
        panic!("the run goes on to the third pass: {outcome:?}")
    };
    let previous = &third.inputs()[1].1;
    assert_eq!(
        (
            previous.declared_type().as_str(),
            previous.render().as_ref()
        ),
        ("lost", "it broke")
    );
    let after_two = kept.last().expect("a record");
    assert_eq!(after_two.matches("\nfailed = ").count(), 1, "{after_two}");
    assert_eq!(
        after_two.matches("activations = \"3\"").count(),
        2,
        "{after_two}"
    );
    let (outcome, _) = settle(after_two, came(&made_elsewhere("note", "pass 3")));
    assert_eq!(rendered(outcome), "pass 3");

    // Failed for a reason that is the run's: the run ends with it, and no record is handed over.
    let (outcome, kept) = settle(
        &after_one,
        CameOut::FailedForTheRun("the run spent its limit"),
    );
    let (instance, failure) = failed(outcome);
    assert_eq!(instance, "work");
    assert_eq!(
        failure,
        ScriptFailure::ReportedForTheRun {
            reason: "the run spent its limit".to_owned()
        }
    );
    assert!(kept.is_empty(), "{kept:?}");
}

/// `judge` ends at `pass` or `fail`; `ok` takes `pass`, and the workflow ends at `fine` with
/// `ok`'s output or at `broken` where `judge` failed, passed on.
#[cfg(test)]
const ENDINGS_TYPES: &str = "\
[types.begin]
required = { brief = \"note\" }
output = \"note\"

[types.judge]
required = { x = \"note\" }
output = \"note\"
endings = [\"pass\", \"fail\"]

[types.take]
required = { input = \"note\" }
output = \"note\"
";

#[cfg(test)]
const ENDINGS_FLOW: &str = "\
name = \"judged\"
endings = { fine = \"ok\", broken = { from = \"judge\", ending = \"fail\" } }

[instances.g]
node_type = \"begin\"

[instances.judge]
node_type = \"judge\"
bindings = { x = \"g\" }

[instances.ok]
node_type = \"take\"
bindings = { input = { from = \"judge\", ending = \"pass\" } }
";

/// The scripts of [`ENDINGS_FLOW`], `judge`'s returning what the brief names, or `judge` by a
/// person.
#[cfg(test)]
fn endings_behaviours(person: bool) -> Behaviours {
    let behaviours = Behaviours::new()
        .define(
            "begin",
            "begin.lua",
            "local given, host = ...\nreturn host.text(host.output, given.brief:render())",
        )
        .define(
            "take",
            "take.lua",
            "local given, host = ...\nreturn host.text(host.output, 'took ' .. given.input:render())",
        );
    if person {
        return behaviours.person("judge");
    }
    behaviours.define(
        "judge",
        "judge.lua",
        "local given, host = ...\nlocal brief = given.x:render()\nlocal made = host.text(host.output, 'judged ' .. brief)\nif brief == 'good' then return made, 'pass' end\nif brief == 'bad' then return made, 'fail' end\nif brief == 'none' then return made end\nif brief == 'number' then return made, 7 end\nreturn made, brief",
    )
}

/// The ending a run completed at and its result, or a panic naming how it ended instead.
#[cfg(test)]
fn completed_at(ending: Result<Outcome, ScriptedRefusal>) -> (String, String) {
    match ending {
        Ok(Outcome::Ended(RunEnding::CompletedAt { ending, result })) => {
            (ending, result.render().into_owned())
        }
        other => panic!("expected the run to complete at an ending, got {other:?}"),
    }
}

/// `flow` over [`ENDINGS_TYPES`] run with [`endings_behaviours`] on `brief` until it stops,
/// with every record it handed over.
#[cfg(test)]
fn judged_until_it_stops(
    types: &str,
    flow: &str,
    brief: &str,
    person: bool,
) -> (Result<Outcome, ScriptedRefusal>, Vec<String>) {
    let definition = workflow(types, flow);
    let mut source = IdSource::new();
    let brief = note(&mut source, "note", brief);
    let mut records = Vec::new();
    let outcome = block(run_scripted(
        &definition,
        &endings_behaviours(person),
        &offline(),
        Arguments::new().supply("g", "brief", brief),
        &mut source,
        20,
        SMALL,
        |record| records.push(record),
    ));
    (outcome, records)
}

#[cfg(test)]
#[test]
fn endings_returned_by_scripts() {
    // The ending a script returns after its output routes the step: `pass` to `ok` and the
    // ending `fine`, `fail` passed on as `broken`; the record holds the ending reached.
    let (outcome, records) = judged_until_it_stops(ENDINGS_TYPES, ENDINGS_FLOW, "good", false);
    assert_eq!(
        completed_at(outcome),
        ("fine".to_owned(), "took judged good".to_owned())
    );
    assert!(
        records
            .last()
            .expect("records were handed over")
            .contains("ending = \"pass\""),
        "{records:?}"
    );
    let (outcome, _) = judged_until_it_stops(ENDINGS_TYPES, ENDINGS_FLOW, "bad", false);
    assert_eq!(
        completed_at(outcome),
        ("broken".to_owned(), "judged bad".to_owned())
    );

    // No ending, one the node type lacks, or a number in its place: the step fails, saying so.
    for (brief, said) in [
        (
            "none",
            "the script returned one context rather than one context and the name of the ending it reached",
        ),
        (
            "number",
            "the script returned a context and a value of the Lua type integer rather than one context and the name of the ending it reached",
        ),
        (
            "maybe",
            "the run refused the output: judge was reported ending at 'maybe', and its node type declares the endings 'pass', 'fail'",
        ),
    ] {
        let (outcome, _) = judged_until_it_stops(ENDINGS_TYPES, ENDINGS_FLOW, brief, false);
        let (instance, failure) = failed(outcome);
        assert_eq!(
            (instance.as_str(), failure.to_string()),
            ("judge", said.to_owned())
        );
    }

    // An ending returned by the script of a node type declaring none: two values, as before.
    let plain_types = ENDINGS_TYPES.replace("endings = [\"pass\", \"fail\"]\n", "");
    let plain = "name = \"plain\"\noutput = \"judge\"\n\n[instances.g]\nnode_type = \"begin\"\n\n[instances.judge]\nnode_type = \"judge\"\nbindings = { x = \"g\" }\n";
    let (outcome, _) = judged_until_it_stops(&plain_types, plain, "good", false);
    let (_, failure) = failed(outcome);
    assert_eq!(
        failure,
        ScriptFailure::NotOneContext {
            found: "2 values".to_owned()
        }
    );
}

#[cfg(test)]
#[test]
fn endings_settled_elsewhere() {
    // A step performed elsewhere that came out at an ending takes it, as an invoked run does;
    // one that came out at none, or at one its node type lacks, fails.
    let definition = workflow(ENDINGS_TYPES, ENDINGS_FLOW);
    let behaviours = endings_behaviours(true);
    let (outcome, records) = judged_until_it_stops(ENDINGS_TYPES, ENDINGS_FLOW, "good", true);
    let Ok(Outcome::Awaiting(awaited)) = outcome else {
        panic!("the run awaits judge: {outcome:?}")
    };
    assert_eq!(awaited.instance(), "judge");
    let latest = records.last().expect("a record").clone();
    let settle = |text: &str, ending: Option<&str>| {
        block(settle_scripted(
            &definition,
            &behaviours,
            &offline(),
            &latest,
            "judge",
            Elsewhere {
                activations: 2,
                place: "elsewhere",
                came_out: CameOut::Made {
                    output: &made_elsewhere("note", text),
                    ending,
                },
            },
            SMALL,
            |_| {},
        ))
        .map(|(outcome, _)| outcome)
    };
    assert_eq!(
        completed_at(settle("it passed", Some("pass"))),
        ("fine".to_owned(), "took it passed".to_owned())
    );
    assert_eq!(
        completed_at(settle("it failed", Some("fail"))),
        ("broken".to_owned(), "it failed".to_owned())
    );
    for (ending, said) in [
        (
            None,
            "the run refused the output: judge was reported ending at none of its endings, and its node type declares the endings 'pass', 'fail'",
        ),
        (
            Some("maybe"),
            "the run refused the output: judge was reported ending at 'maybe', and its node type declares the endings 'pass', 'fail'",
        ),
    ] {
        let (instance, failure) = failed(settle("odd", ending));
        assert_eq!(
            (instance.as_str(), failure.to_string()),
            ("judge", said.to_owned())
        );
    }
}

#[cfg(test)]
#[test]
fn person_names_a_branch() {
    // The review loop's router is answered with a branch's name: `again` goes on to the drafter as
    // naming it does, and `done` to the finisher.
    let (_, records) = loop_run(&loop_behaviours(true));
    let parked = records.last().expect("a record");
    let named = |name: &str| route_as_person(parked, Some(&[name.to_owned()]));
    let (again, by_branch) = named("again");
    assert!(
        matches!(&again, Ok((Outcome::Awaiting(step), _)) if step.instance() == "router"),
        "{again:?}"
    );
    let (_, by_instance) = named("drafter");
    assert_eq!(by_branch, by_instance);
    let (done, _) = named("done");
    assert_eq!(rendered(done.map(|(outcome, _)| outcome)), "final [B]");

    // Two names are instances alone, and a name that is neither is refused as an instance's.
    for names in [&["again", "done"][..], &["ghost"][..]] {
        let names: Vec<String> = names.iter().map(|&name| name.to_owned()).collect();
        let (refused, handed) = route_as_person(parked, Some(&names));
        assert!(
            matches!(
                &refused,
                Err(ScriptedRefusal::RouteRefused(OutputRefusal::NoEdgeTo { named, .. })) if *named == names[0]
            ),
            "{refused:?}"
        );
        assert!(handed.is_empty());
    }
}

/// A gate the caller performs, its failure read as a `trouble` where `kept`, and what reads each of
/// its two endings, or the failure.
#[cfg(test)]
fn gated(endings: &str, kept: bool) -> (WorkflowDefinition, Behaviours) {
    let types = format!(
        "[types.gate]\nrequired = {{ input = \"note\" }}\noutput = \"note\"\n{endings}\n[types.step]\nrequired = {{ input = \"note\" }}\noutput = \"note\"\n\n[types.mend]\nrequired = {{ input = \"trouble\" }}\noutput = \"note\"\n"
    );
    let flow = match (endings.is_empty(), kept) {
        (false, _) => {
            "name = \"gated\"\nendings = { good = \"next\", bad = \"sorry\" }\n\n[instances.gate]\nnode_type = \"gate\"\n\n[instances.next]\nnode_type = \"step\"\nbindings = { input = { from = \"gate\", ending = \"passed\" } }\n\n[instances.sorry]\nnode_type = \"step\"\nbindings = { input = { from = \"gate\", ending = \"failed\" } }\n"
        }
        (true, true) => {
            "name = \"gated\"\nendings = { good = \"next\", bad = \"sorry\" }\n\n[instances.gate]\nnode_type = \"gate\"\nfailed = \"trouble\"\n\n[instances.next]\nnode_type = \"step\"\nbindings = { input = \"gate\" }\n\n[instances.sorry]\nnode_type = \"mend\"\nbindings = { input = { failure = \"gate\" } }\n"
        }
        (true, false) => {
            "name = \"gated\"\noutput = \"next\"\n\n[instances.gate]\nnode_type = \"gate\"\n\n[instances.next]\nnode_type = \"step\"\nbindings = { input = \"gate\" }\n"
        }
    };
    let behaviours = Behaviours::new()
        .person("gate")
        .define("step", "step.lua", &appending("stepped"))
        .define("mend", "mend.lua", &appending("mended"));
    (workflow(&types, flow), behaviours)
}

/// `supply` settling the gate of a run of `definition` given `x`, and every record handed over
/// after it.
#[cfg(test)]
fn settled_gate(
    (definition, behaviours): &(WorkflowDefinition, Behaviours),
    supply: Supply<'_>,
) -> (RunEnding<ScriptFailure>, Vec<String>) {
    let mut source = IdSource::new();
    let argument = note(&mut source, "note", "x");
    let mut records = Vec::new();
    let started = block(run_scripted(
        definition,
        behaviours,
        &offline(),
        Arguments::new().supply("gate", "input", argument),
        &mut source,
        20,
        SMALL,
        |record| records.push(record),
    ));
    assert!(matches!(started, Ok(Outcome::Awaiting(_))), "{started:?}");
    let awaiting = records.last().expect("a record").clone();
    let mut after = Vec::new();
    let answered = block(supply_scripted(
        definition,
        behaviours,
        &offline(),
        &awaiting,
        "gate",
        supply,
        SMALL,
        |record| after.push(record),
    ));
    match answered {
        Ok((Outcome::Ended(ending), _)) => (ending, after),
        other => panic!("expected the run to end, got {other:?}"),
    }
}

#[cfg(test)]
#[test]
fn supplied_step_ends_or_fails() {
    let two = gated("endings = [\"passed\", \"failed\"]\n", false);
    let supplied = ran_as_a_tool_answers();
    let text = joined(&supplied);
    for (ending, reached) in [("passed", "good"), ("failed", "bad")] {
        let at = Supply::OutputAt {
            supplied: &supplied,
            ending,
        };
        let (ended, records) = settled_gate(&two, at);
        match ended {
            RunEnding::CompletedAt { ending, result } => {
                assert_eq!(ending, reached);
                assert_eq!(result.render(), format!("{text} stepped"));
            }
            other => panic!("expected an ending reached, got {other:?}"),
        }
        // Recorded with the output it came with, and resumed to the same end.
        let resumed = block(resume_scripted(
            &two.0,
            &two.1,
            &offline(),
            &records[0],
            SMALL,
            |_| {},
        ));
        assert!(
            matches!(&resumed, Ok((Outcome::Ended(RunEnding::CompletedAt { ending, .. }), _)) if ending == reached),
            "{resumed:?}"
        );
    }

    // An ending its node type lacks, and none where it declares some, are the run's to refuse.
    for supply in [
        Supply::OutputAt {
            supplied: &supplied,
            ending: "broken",
        },
        Supply::Output(&supplied),
    ] {
        let (ended, records) = settled_gate(&two, supply);
        assert!(
            matches!(
                &ended,
                RunEnding::NodeFailed {
                    failure: ScriptFailure::OutputRefused(OutputRefusal::EndingUnfit { .. }),
                    ..
                }
            ),
            "{ended:?}"
        );
        assert_eq!(records, Vec::<String>::new());
    }

    // Failed, it ends the run with the reason as given, or is its pass's result where kept.
    let (ended, records) = settled_gate(&gated("", false), Supply::Failed("it did not push"));
    match ended {
        RunEnding::NodeFailed { instance, failure } => {
            assert_eq!(
                (instance.as_str(), failure.to_string().as_str()),
                ("gate", "it did not push")
            );
        }
        other => panic!("expected the gate to fail, got {other:?}"),
    }
    assert_eq!(records, Vec::<String>::new());
    let (ended, _) = settled_gate(&gated("", true), Supply::Failed("it did not push"));
    match ended {
        RunEnding::CompletedAt { ending, result } => {
            assert_eq!(
                (ending.as_str(), result.render().as_ref()),
                ("bad", "it did not push mended")
            );
        }
        other => panic!("expected the failure kept, got {other:?}"),
    }
}

// --- a script calling a node type ------------------------------------------------

/// Node types a script calls: `gate`, ending in two ways, `lookup`, and `strange`, taking a type of
/// its own - beside `ask`, whose script calls them, and `route`, a router's.
#[cfg(test)]
const USE_TYPES: &str = "\
[types.ask]
output = \"note\"

[types.gate]
description = \"Asks the gate.\"
required = { what = \"note\" }
output = \"note\"
endings = [\"passed\", \"failed\"]

[types.lookup]
required = { query = \"note\", scope = \"note\" }
output = \"note\"

[types.strange]
required = { it = \"issue\" }
output = \"issue\"

[types.route]
routes = true

[types.last]
required = { it = \"note\" }
output = \"note\"

[types.mend]
required = { why = \"trouble\" }
output = \"note\"
";

/// One instance, `asker`, designated, its script using what `uses` lists.
#[cfg(test)]
fn using_flow(uses: &str) -> String {
    format!(
        "name = \"using\"\noutput = \"asker\"\n\n[instances.asker]\nnode_type = \"ask\"\nuses = [{uses}]\n"
    )
}

/// The scripts of the node types called: `gate` fails what holds `no`, and `lookup` says what it
/// was given.
#[cfg(test)]
fn used_behaviours(asker: &str) -> Behaviours {
    Behaviours::new()
        .define("ask", "ask.lua", asker)
        .define(
            "gate",
            "gate.lua",
            "local given, host = ...\nlocal what = given.what:render()\nreturn host.text(host.output, 'gate ' .. what), what:find('no') and 'failed' or 'passed'",
        )
        .define(
            "lookup",
            "lookup.lua",
            "local given, host = ...\nif given.query:render() == 'broken' then error('broke here') end\nreturn host.text(host.output, given.query:render() .. ' in ' .. given.scope:render())",
        )
        .define(
            "strange",
            "strange.lua",
            "local given, host = ...\nreturn host.text(host.output, 'strange ' .. given.it:render())",
        )
}

/// A script calling `lookup` and `gate` around a question to its model, and giving back everything
/// it was given with the ending of each gate.
#[cfg(test)]
const USING: &str = "\
local given, host = ...
local first = host.call('lookup', { scope = 'all', query = host.text('note', 'one') })
local bad, how = host.call('gate', { what = 'no ' .. first:render() })
local answer = host.complete('asking', bad)
local good, again = host.call('gate', { what = answer })
local last, none = host.call('lookup', { query = good, scope = first })
return host.compose(host.output, { last, host.text(host.output, how .. ' ' .. again .. ' ' .. tostring(none) .. ' ' .. table.concat(host.uses, '+') .. ' ' .. #host.calls) }, ' | ')";

/// What [`USING`] comes to with a model answering `yes`.
#[cfg(test)]
const USED: &str = "gate yes in one in all | failed passed nil gate+lookup 0";

#[cfg(test)]
#[test]
fn script_calls_performed() {
    let definition = workflow(USE_TYPES, &using_flow("\"gate\", \"lookup\", \"gate\""));
    let stub = Stub::replying(vec![Reply::text("yes")]);
    let (outcome, records) = run_keeping(
        &definition,
        &used_behaviours(USING),
        &roster_at(&stub, "openai::m"),
        CALLING,
    );
    assert_eq!(rendered(outcome), USED);
    // Its model is offered nothing of what its script calls.
    let requests = stub.requests();
    assert_eq!(requests.len(), 1);
    assert!(sent_tools(&requests[0].1).is_none_or(|sent| sent.is_empty()));

    // Resumed from every record, it comes to the same with the model asked at most once more.
    assert_eq!(
        records.len(),
        7,
        "the start, four calls, an answer and the output"
    );
    for record in &records {
        let asked_again = Stub::replying(vec![Reply::text("yes"), Reply::text("asked again")]);
        let resumed = block(resume_scripted(
            &definition,
            &used_behaviours(USING),
            &roster_at(&asked_again, "openai::m"),
            record,
            CALLING,
            |_| {},
        ));
        assert_eq!(rendered(resumed.map(|(outcome, _)| outcome)), USED);
        let answered = record.contains("exchange = ");
        assert_eq!(asked_again.requests().len(), usize::from(!answered));
    }
}

#[cfg(test)]
#[test]
fn script_gives_back_what_a_call_gave() {
    let definition = workflow(USE_TYPES, &using_flow("\"lookup\""));
    let straight =
        "local given, host = ...\nreturn host.call('lookup', { query = 'q', scope = 's' })";
    let (outcome, _) = run_keeping(&definition, &used_behaviours(straight), &offline(), SMALL);
    assert_eq!(rendered(outcome), "q in s");

    // A step whose own node type declares the endings passes on both.
    let passing = "name = \"passing\"\nendings = { good = { from = \"asker\", ending = \"passed\" }, bad = { from = \"asker\", ending = \"failed\" } }\n\n[instances.asker]\nnode_type = \"ask\"\nuses = [\"gate\"]\n";
    let types = USE_TYPES.replacen(
        "output = \"note\"\n",
        "output = \"note\"\nendings = [\"passed\", \"failed\"]\n",
        1,
    );
    let definition = workflow(&types, passing);
    let gated = "local given, host = ...\nreturn host.call('gate', { what = 'no' })";
    let (outcome, _) = run_keeping(&definition, &used_behaviours(gated), &offline(), SMALL);
    match outcome {
        Ok(Outcome::Ended(RunEnding::CompletedAt { ending, result })) => {
            assert_eq!((ending.as_str(), &*result.render()), ("bad", "gate no"));
        }
        other => panic!("expected the gate's ending passed on, got {other:?}"),
    }

    // A router's script goes where a call says.
    let routed = "name = \"routed\"\nendings = { left = \"l\", right = \"r\" }\n\n[instances.fork]\nnode_type = \"route\"\nuses = [\"gate\"]\nbranches = { left = [\"l\"], right = [\"r\"] }\n\n[instances.l]\nnode_type = \"ask\"\nafter = [\"fork\"]\n\n[instances.r]\nnode_type = \"ask\"\nafter = [\"fork\"]\n";
    let definition = workflow(USE_TYPES, routed);
    let behaviours =
        used_behaviours("local given, host = ...\nreturn host.text(host.output, 'x')").define(
            "route",
            "route.lua",
            "local given, host = ...\nlocal _, how = host.call('gate', { what = 'no' })\nhost.route({ how == 'failed' and 'r' or 'l' })",
        );
    let (outcome, _) = run_keeping(&definition, &behaviours, &offline(), SMALL);
    assert!(
        matches!(&outcome, Ok(Outcome::Ended(RunEnding::CompletedAt { ending, .. })) if ending == "right"),
        "{outcome:?}"
    );
}

#[cfg(test)]
#[test]
fn script_call_refused() {
    let definition = workflow(
        USE_TYPES,
        &format!(
            "{}calls = [\"gate\"]\n",
            using_flow("\"lookup\", \"strange\"")
        ),
    );
    for (call, said) in [
        (
            "'gate', { what = 'x' }",
            "host.call('gate'): the step may call what its instance names under uses, which is lookup, strange",
        ),
        (
            "'ghost', {}",
            "host.call('ghost'): the step may call what its instance names under uses, which is lookup, strange",
        ),
        (
            "'lookup', { query = 'q', scope = 's', where = 'x', also = 'y' }",
            "host.call('lookup'): it declares no parameter also",
        ),
        (
            "'lookup', { 'q', 's' }",
            "host.call('lookup'): it declares no parameter [1]",
        ),
        (
            "'lookup', { query = 'q' }",
            "host.call('lookup'): its parameter scope is given nothing",
        ),
        (
            "'lookup'",
            "host.call('lookup'): its parameter query is given nothing",
        ),
        (
            "'lookup', { query = 'q', scope = 7 }",
            "host.call('lookup'): its parameter scope is given neither a context nor a text, but a value of the Lua type integer",
        ),
        (
            "'lookup', { query = { 'q' }, scope = 's' }",
            "host.call('lookup'): its parameter query is given neither a context nor a text, but a value of the Lua type table",
        ),
        (
            "'strange', { it = host.text('note', 'x') }",
            "host.call('strange'): its parameter it takes a context of the type issue, and is given one of note",
        ),
    ] {
        let asker = format!("local given, host = ...\nlocal it = host.call({call})\nreturn it");
        let (outcome, records) =
            run_keeping(&definition, &used_behaviours(&asker), &offline(), SMALL);
        let (instance, failure) = failed(outcome);
        assert_eq!(instance, "asker");
        let told = failure.to_string();
        assert!(told.contains(said), "{call}: {told}");
        assert!(told.contains("ask.lua:2"), "where it was made: {told}");
        assert_eq!(records.len(), 1, "nothing was performed: {call}");
    }

    // A text is made a context of whatever type the parameter takes; and a called node type's
    // script calls nothing in turn.
    let texted = "local given, host = ...\nlocal it = host.call('strange', { it = 'x' })\nreturn host.text(host.output, it:type() .. ' ' .. it:render())";
    let (outcome, _) = run_keeping(&definition, &used_behaviours(texted), &offline(), SMALL);
    assert_eq!(rendered(outcome), "issue strange x");
    let deeper = used_behaviours(
        "local given, host = ...\nreturn host.call('lookup', { query = 'q', scope = 's' })",
    );
    let deeper = Behaviours::new()
        .define(
            "ask",
            "ask.lua",
            &deeper.script_for("ask").expect("one").source,
        )
        .define(
            "lookup",
            "lookup.lua",
            "local given, host = ...\nreturn host.call('strange', { it = #host.uses .. 'x' })",
        )
        .define("strange", "strange.lua", "error('never run')")
        .define("gate", "gate.lua", "error('never run')");
    let (outcome, _) = run_keeping(&definition, &deeper, &offline(), SMALL);
    let (_, failure) = failed(outcome);
    assert!(
        failure.to_string().contains(
            "host.call('strange'): this script performs a call itself, and calls go one deep"
        ),
        "{failure}"
    );
}

#[cfg(test)]
#[test]
fn used_type_without_a_script_refused() {
    let definition = workflow(USE_TYPES, &using_flow("\"lookup\", \"gate\""));
    let behaviours = Behaviours::new()
        .define("ask", "ask.lua", USING)
        .person("lookup");
    match run_with(&definition, &behaviours, None) {
        Err(ScriptedRefusal::Behaviours(faults)) => assert_eq!(
            faults,
            [BehaviourFault::Missing {
                node_type: "gate".to_owned()
            }]
        ),
        other => panic!("expected the scripts refused, got {other:?}"),
    }
}

#[cfg(test)]
#[test]
fn another_call_on_resume_fails_the_run() {
    // The last call is its caller's to perform, so a run stops in the middle of the script.
    let definition = workflow(
        USE_TYPES,
        "name = \"kept\"\nendings = { good = \"next\", bad = \"sorry\" }\n\n[instances.asker]\nnode_type = \"ask\"\nuses = [\"lookup\", \"gate\"]\nfailed = \"trouble\"\n\n[instances.next]\nnode_type = \"last\"\nbindings = { it = \"asker\" }\n\n[instances.sorry]\nnode_type = \"mend\"\nbindings = { why = { failure = \"asker\" } }\n",
    );
    let asker = |query: &str, scope: &str| {
        format!(
            "local given, host = ...\nlocal a = host.call('lookup', {{ query = '{query}', scope = host.text('note', '{scope}') }})\nlocal b = host.call('gate', {{ what = a }})\nreturn host.compose(host.output, {{ a, b }}, '/')"
        )
    };
    let behaviours = |asker: &str| {
        Behaviours::new()
            .define("ask", "ask.lua", asker)
            .define(
                "last",
                "last.lua",
                "local given, host = ...\nreturn host.text(host.output, given.it:render())",
            )
            .define(
                "mend",
                "mend.lua",
                "local given, host = ...\nreturn host.text(host.output, given.why:render())",
            )
            .person("lookup")
            .person("gate")
    };
    let supplied = |record: &str, asker: &str, supply: Supply<'_>| {
        let mut records = Vec::new();
        let outcome = block(supply_scripted(
            &definition,
            &behaviours(asker),
            &offline(),
            record,
            "asker",
            supply,
            SMALL,
            |record| records.push(record),
        ))
        .map(|(outcome, _)| outcome);
        (outcome, records)
    };
    let first = asker("q", "s");
    let (outcome, records) = run_keeping(&definition, &behaviours(&first), &offline(), SMALL);
    let Ok(Outcome::Awaiting(step)) = outcome else {
        panic!("the first call is handed to the caller: {outcome:?}")
    };
    assert_eq!(
        (step.node_type(), step.called_by_script()),
        ("lookup", true)
    );
    let awaiting = records.last().expect("a record").clone();
    let found = Supplied::Text("found".to_owned());

    // The script as it was goes on to its second call; any other fails the run, kept by nothing.
    let (outcome, _) = supplied(&awaiting, &first, Supply::Output(&found));
    assert!(
        matches!(&outcome, Ok(Outcome::Awaiting(step)) if step.node_type() == "gate"),
        "{outcome:?}"
    );
    for changed in [
        asker("other", "s"),
        asker("q", "other"),
        "local given, host = ...\nreturn host.call('gate', { what = 'q' })".to_owned(),
    ] {
        let (outcome, _) = supplied(&awaiting, &changed, Supply::Output(&found));
        let (instance, failure) = failed(outcome);
        assert_eq!(instance, "asker");
        assert_eq!(failure, ScriptFailure::CallDiverged { call: 1 });
        assert_eq!(
            failure.to_string(),
            "resumed, the script's call 1 is another than the one its record holds"
        );
    }

    // A call that fails is its step's failure, which this instance keeps, its first call recorded.
    let (outcome, records) = supplied(&awaiting, &first, Supply::Output(&found));
    assert!(matches!(outcome, Ok(Outcome::Awaiting(_))), "{outcome:?}");
    let (outcome, records) = supplied(
        records.last().expect("a record"),
        &first,
        Supply::Failed("the gate broke"),
    );
    match outcome {
        Ok(Outcome::Ended(RunEnding::CompletedAt { ending, result })) => {
            assert_eq!(
                (ending.as_str(), &*result.render()),
                ("bad", "the gate broke")
            );
        }
        other => panic!("expected the failure kept, got {other:?}"),
    }
    let last = records.last().expect("a record");
    assert_eq!(last.matches("script_call = ").count(), 2);
    let resumed = block(resume_scripted(
        &definition,
        &behaviours(&first),
        &offline(),
        last,
        SMALL,
        |_| {},
    ));
    assert!(
        matches!(&resumed, Ok((Outcome::Ended(RunEnding::CompletedAt { ending, .. }), _)) if ending == "bad"),
        "{resumed:?}"
    );
}

#[cfg(test)]
#[test]
fn failing_call_fails_the_step_that_made_it() {
    let definition = workflow(USE_TYPES, &using_flow("\"lookup\""));
    let asker = "local given, host = ...\nlocal a = host.call('lookup', { query = 'one', scope = 's' })\nhost.call('lookup', { query = 'broken', scope = a })\nreturn a";
    let (outcome, records) = run_keeping(&definition, &used_behaviours(asker), &offline(), SMALL);
    let (instance, failure) = failed(outcome);
    assert_eq!(instance, "asker");
    assert!(failure.to_string().contains("broke here"), "{failure}");
    // The first call's output is recorded, and a resume makes the second alone again.
    let last = records.last().expect("a record");
    assert_eq!(last.matches("performing = \"script-").count(), 1);
    let mended = used_behaviours(asker);
    let once = Behaviours::new()
        .define("ask", "ask.lua", &mended.script_for("ask").expect("one").source)
        .define(
            "lookup",
            "lookup.lua",
            "local given, host = ...\nif given.query:render() == 'one' then error('run again') end\nreturn host.text(host.output, 'mended')",
        );
    let resumed = block(resume_scripted(
        &definition,
        &once,
        &offline(),
        last,
        SMALL,
        |_| {},
    ));
    assert_eq!(rendered(resumed.map(|(outcome, _)| outcome)), "one in s");
}

#[cfg(test)]
#[test]
fn models_call_reaches_no_ending() {
    let flow = "name = \"asking\"\noutput = \"asker\"\n\n[instances.asker]\nnode_type = \"ask\"\ncalls = [\"gate\"]\n";
    let definition = workflow(USE_TYPES, flow);
    let asker = "local given, host = ...\nlocal answer = host.complete('asking', host.text('note', 'ask'))\nreturn host.compose(host.output, { answer }, '')";
    let replies = || {
        Stub::replying(vec![
            Reply::text("").call("c1", "gate", "{\"what\": \"no\"}"),
            Reply::text("told"),
        ])
    };

    // Performed by its script, which returns an ending as for any step of its type.
    let stub = replies();
    let (outcome, _) = run_keeping(
        &definition,
        &used_behaviours(asker),
        &roster_at(&stub, "openai::m"),
        CALLING,
    );
    assert_eq!(rendered(outcome), "told");
    let sent = &stub.requests()[1].1;
    assert_eq!(
        sent_messages(sent).last().expect("messages").results,
        [("c1".to_owned(), "gate no".to_owned())]
    );

    // Performed elsewhere, as by a workflow it invokes, that reached one of its endings.
    let stub = replies();
    let behaviours = Behaviours::new()
        .define("ask", "ask.lua", asker)
        .person("gate");
    let (outcome, records) = run_keeping(
        &definition,
        &behaviours,
        &roster_at(&stub, "openai::m"),
        CALLING,
    );
    assert!(matches!(outcome, Ok(Outcome::Awaiting(_))), "{outcome:?}");
    let settled = block(settle_scripted(
        &definition,
        &behaviours,
        &roster_at(&stub, "openai::m"),
        records.last().expect("a record"),
        "asker",
        Elsewhere {
            activations: 1,
            place: "inner.toml",
            came_out: CameOut::Made {
                output: &made_elsewhere("note", "gate no"),
                ending: Some("failed"),
            },
        },
        CALLING,
        |_| {},
    ));
    assert_eq!(rendered(settled.map(|(outcome, _)| outcome)), "told");
}

#[cfg(test)]
#[test]
fn script_calls_bounded() {
    let definition = workflow(USE_TYPES, &using_flow("\"gate\""));
    let endless = used_behaviours(
        "local given, host = ...\nwhile true do host.call('gate', { what = 'x' }) end",
    );
    let bounded = |budget: Option<usize>, limits: Limits| {
        let mut source = IdSource::new();
        let mut last = String::new();
        let outcome = block(run_scripted(
            &definition,
            &endless,
            &offline(),
            Arguments::new(),
            &mut source,
            budget,
            limits,
            |record| last = record,
        ));
        (outcome, last.matches("script_call = ").count())
    };
    // Counted as steps where the run is held to a budget: the step and nine calls of it.
    let (outcome, made) = bounded(Some(10), SMALL);
    assert!(
        matches!(
            outcome,
            Ok(Outcome::Ended(RunEnding::BudgetExceeded { budget: 10 }))
        ),
        "{outcome:?}"
    );
    assert_eq!(made, 9);
    // And by the script's own instructions where it is held to none.
    let few = Limits {
        instructions: 5_000,
        ..SMALL
    };
    let (outcome, made) = bounded(None, few);
    assert_eq!(failed(outcome).1, ScriptFailure::InstructionLimit);
    assert!(made > 10, "{made} calls made before it was stopped");
}

#[cfg(test)]
#[test]
fn interrupted_inside_a_script_call() {
    // The node type called asks a model itself, twice, and the run is interrupted between.
    let definition = workflow(USE_TYPES, &using_flow("\"lookup\""));
    let asker = "local given, host = ...\nlocal a = host.call('lookup', { query = 'q', scope = 's' })\nlocal b = host.complete('asking', a)\nreturn host.compose(host.output, { a, b }, '/')";
    let behaviours = used_behaviours(asker);
    let behaviours = Behaviours::new()
        .define("ask", "ask.lua", &behaviours.script_for("ask").expect("one").source)
        .define(
            "lookup",
            "lookup.lua",
            "local given, host = ...\nlocal one = host.complete('asking', given.query)\nlocal two = host.complete('asking', one)\nreturn host.compose(host.output, { one, two }, '+')",
        );
    let replies =
        |texts: &[&str]| Stub::replying(texts.iter().map(|text| Reply::text(text)).collect());
    let (outcome, records) = run_keeping(
        &definition,
        &behaviours,
        &roster_at(&replies(&["one", "two", "three"]), "openai::m"),
        CALLING,
    );
    assert_eq!(rendered(outcome), "one+two/three");

    // From every record each answer it holds is taken from it, whichever activation asked.
    let every = ["one", "two", "three"];
    for record in &records {
        let held = record.matches("exchange = ").count();
        let mut left = every[held..].to_vec();
        left.extend(["asked again"; 4]);
        let left = replies(&left);
        let resumed = block(resume_scripted(
            &definition,
            &behaviours,
            &roster_at(&left, "openai::m"),
            record,
            CALLING,
            |_| {},
        ));
        assert_eq!(
            rendered(resumed.map(|(outcome, _)| outcome)),
            "one+two/three",
            "{record}"
        );
        assert_eq!(left.requests().len(), 3 - held);
    }
}
