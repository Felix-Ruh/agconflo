//! The runner: a run started, resumed, answered or checked from a project, a
//! model mapping and grants, with its records kept in a file and its tool
//! steps performed in a container. A step another workflow performs is
//! performed by running that workflow, its record kept beside the run's.

use std::cell::Cell;
use std::fmt;
use std::path::{Component, Path, PathBuf};
use std::rc::Rc;

use agconflo_core::{
    Activation, Arguments, Context, ContextType, IdSource, RunEnding, SectionDefect, ShortList,
    SignatureFault, StartRefusal, Step, WiringDefect, WorkflowDefinition, budget_in,
    section_defects, short_lists_in, spent_in, tokens_in, validate_wiring,
};
use agconflo_lua::{
    BehaviourFault, CameOut, Elsewhere, Onward, Outcome, ScriptFailure, ScriptedRefusal,
    anew_scripted, answer_scripted, resume_scripted, run_scripted, settle_scripted,
    supply_scripted,
};

use crate::answers::{Answer, by_its_command, settled};
use crate::grants::{Action, Grants, GrantsFault, Setting, View, read_grants};
use crate::keeper::{KeeperRefusal, PauseRequest, RecordKeeper, Unkept};
use crate::model_map::{ModelMap, ModelsFault, read_models};
use crate::performer::{Container, parameters, perform, run_fixed};
use crate::project::{Invoked, Project, ProjectFault, Projects, read_projects};
use crate::sandbox::{EngineFailure, Environment, NotReady, Sandbox};

/// The files a run is read from: its manifest, the model mapping when it has
/// one, and the grants when it has them.
#[derive(Clone, Copy, Debug)]
pub struct Sources<'a> {
    /// The manifest.
    pub manifest: &'a Path,
    /// The model mapping, or `None` for a run whose scripts call no model.
    pub models: Option<&'a Path>,
    /// The grants file, or `None` for a run whose manifest names no tool.
    pub grants: Option<&'a Path>,
}

/// One argument of a run: the text for one instance's parameter, or for one global.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Argument {
    /// The text for one instance's parameter.
    Parameter {
        /// The instance.
        instance: String,
        /// The parameter it fills.
        parameter: String,
        /// The text, kept exactly.
        text: String,
    },
    /// The text for one global the run's workflow needs.
    Global {
        /// The global context type.
        global: String,
        /// The text, kept exactly.
        text: String,
    },
}

/// Where a run stopped, which record its file holds when that is not the
/// latest the run handed over, and why a tool's step it awaits was not
/// performed.
#[derive(Clone, Debug)]
pub struct Stopped {
    /// The run's ending, the step it awaits a person for, or the step it paused before.
    pub outcome: Outcome,
    /// The record file behind the run, or `None` when it holds the latest.
    pub unkept: Option<Unkept>,
    /// The container engine's failure the awaited tool step was left for, or
    /// `None`.
    pub engine: Option<EngineFailure>,
    /// For a router's step awaited, every instance an edge out of it enters,
    /// in the workflow's order, then each of its branches naming no instance,
    /// which a person's answer may name; `None` otherwise.
    pub routes: Option<Vec<String>>,
    /// For a step awaited, or paused before, inside a workflow the run invoked,
    /// the instance of each invoking step above it, outermost first; empty for
    /// a step of the run's own.
    pub path: Vec<String>,
    /// For a person's router awaited whose instance declares a default, that branch and the
    /// names answering with it; `None` otherwise.
    pub default: Option<(String, Vec<String>)>,
    /// Each step the run answered with its default on the way here, by its path, with the
    /// branch taken, first first; empty for a run answering from standard input.
    pub defaults_taken: Vec<(String, String)>,
    /// Each list the run and the runs it invoked have taken short since it started, as their
    /// records say, its instance by its path.
    pub short: Vec<ShortList>,
}

/// Why a run was not started, resumed or answered. Nothing ran for any of them.
#[derive(Clone, Debug)]
#[non_exhaustive]
pub enum Refusal {
    /// The manifest or a file it names cannot be read.
    Project(ProjectFault),
    /// The model mapping cannot be read.
    Models(ModelsFault),
    /// Text was given for a parameter no instance of the workflow declares.
    Argument {
        /// The instance, as given.
        instance: String,
        /// The parameter, as given.
        parameter: String,
    },
    /// Text was given for a global without its type's name.
    UnnamedGlobal,
    /// The record file was not held for the run.
    Record(KeeperRefusal),
    /// The scripted run refused, as it refused.
    Run(ScriptedRefusal),
    /// The manifest names a tool, and no grants were given.
    NoGrants,
    /// The grants cannot be read.
    Grants(GrantsFault),
    /// The grants do not provide for the run's tools: every reason.
    Ungranted(Vec<ToolFault>),
    /// A workflow the run may invoke would refuse a run of its own, as it
    /// would refuse.
    Invoked {
        /// Its manifest, as it was named.
        manifest: String,
        /// Its refusal.
        refusal: Box<ScriptedRefusal>,
    },
    /// A workflow of the run gives no budget, and the model mapping maps a
    /// role to a model without a price.
    NoBudget(NoBudget),
    /// The record to go on from names a model the mapping does not define.
    UnknownModel {
        /// The model, as the record names it.
        model: String,
    },
    /// Text was given for a step that goes on from what its tool's command came to.
    ByItsCommand {
        /// The step, by its path.
        step: String,
        /// The tool's node type.
        node_type: String,
    },
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Project(fault) => fault.fmt(f),
            Self::Models(fault) => fault.fmt(f),
            Self::Argument {
                instance,
                parameter,
            } => write!(
                f,
                "no instance {instance} of the workflow declares a parameter {parameter}"
            ),
            Self::UnnamedGlobal => f.write_str(
                "a global was given with an empty name, where its context type is named",
            ),
            Self::Record(refusal) => refusal.fmt(f),
            Self::Run(refusal) => refusal.fmt(f),
            Self::NoGrants => f.write_str(NO_GRANTS),
            Self::Grants(fault) => fault.fmt(f),
            Self::Ungranted(faults) => {
                let faults: Vec<String> = faults.iter().map(ToString::to_string).collect();
                f.write_str(&faults.join("; "))
            }
            Self::Invoked { manifest, refusal } => {
                write!(f, "in the workflow {manifest}: {refusal}")
            }
            Self::NoBudget(missing) => missing.fmt(f),
            Self::UnknownModel { model } => write!(
                f,
                "the record names the model {model}, which the model mapping does not define; define it to go on with the run"
            ),
            Self::ByItsCommand { step, node_type } => write!(
                f,
                "{step} goes on from what the command of the tool {node_type} comes to, which no text says; resume the run to have it performed"
            ),
        }
    }
}

impl std::error::Error for Refusal {}

/// What a person is told when a manifest naming a tool comes without grants.
const NO_GRANTS: &str = "the manifest names a tool, and no grants file says what its tools may do";

/// One reason the grants do not provide for a run's tools.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ToolFault {
    /// The grants do not allow the tool's action.
    NotGranted {
        /// The tool's node type.
        node_type: String,
        /// Its action.
        action: Action,
    },
    /// The tool's node type declares no parameter its action takes.
    MissingParameter {
        /// The tool's node type.
        node_type: String,
        /// Its action.
        action: Action,
        /// The parameter it lacks.
        parameter: String,
    },
    /// The tool fixes its command and hands it no input of a parameter its
    /// node type declares.
    Unpassed {
        /// The tool's node type.
        node_type: String,
        /// The parameter it leaves out.
        parameter: String,
    },
    /// The tool is not handed a global its node type reads.
    GlobalUnpassed {
        /// The tool's node type.
        node_type: String,
        /// The global.
        global: String,
    },
    /// The tool names an image the grants do not list.
    ImageNotGranted {
        /// The tool's node type.
        node_type: String,
        /// The image it names.
        image: String,
    },
    /// The tool names a folder the grants do not grant.
    FolderNotGranted {
        /// The tool's node type.
        node_type: String,
        /// The folder it names.
        folder: String,
    },
    /// The tool works on a copy of a folder the grants do not make writable.
    CopyNotGranted {
        /// The tool's node type.
        node_type: String,
        /// The folder it names.
        folder: String,
    },
    /// The tool names a secret the grants do not give.
    SecretNotGranted {
        /// The tool's node type.
        node_type: String,
        /// The secret it names.
        secret: String,
    },
    /// An instance offers its model a tool of a container holding a secret.
    SecretCalled {
        /// The instance.
        instance: String,
        /// The tool's node type.
        node_type: String,
        /// The container the tool runs in.
        container: String,
    },
    /// The tool names a setting the grants do not give.
    SettingNotGiven {
        /// The tool's node type.
        node_type: String,
        /// The setting it names.
        setting: String,
    },
    /// An instance is performed by a tool offered only where a setting is set.
    WhenPerformed {
        /// The instance.
        instance: String,
        /// The tool's node type.
        node_type: String,
        /// The setting the tool is offered with.
        when: String,
    },
    /// An instance takes part by part what a tool that prints no list gives back.
    PartsOfNoList {
        /// The instance.
        instance: String,
        /// The parameter taking the parts.
        parameter: String,
        /// The tool's node type.
        node_type: String,
    },
    /// An image the run's tools run in cannot be used.
    NotReady(NotReady),
    /// A tool of a workflow the run may invoke, and why.
    Invoked {
        /// That workflow's manifest, as it was named.
        manifest: String,
        /// Why.
        fault: Box<ToolFault>,
    },
}

impl fmt::Display for ToolFault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotGranted { node_type, action } => write!(
                f,
                "the tool {node_type} would {action}, which the grants do not allow"
            ),
            Self::MissingParameter {
                node_type,
                action,
                parameter,
            } => write!(
                f,
                "the tool {node_type} would {action}, and its node type declares no parameter {parameter}"
            ),
            Self::Unpassed {
                node_type,
                parameter,
            } => write!(
                f,
                "the tool {node_type} fixes its command and names no argument {parameter}, which its node type declares, so what is given for it would be dropped"
            ),
            Self::GlobalUnpassed { node_type, global } => write!(
                f,
                "the tool {node_type} is not handed the global {global}, which its node type reads, so it would be dropped; name it under the arguments of a command the tool fixes"
            ),
            Self::ImageNotGranted { node_type, image } => write!(
                f,
                "the tool {node_type} names the image {image}, which the grants do not list"
            ),
            Self::FolderNotGranted { node_type, folder } => write!(
                f,
                "the tool {node_type} names the folder {folder}, which the grants do not grant"
            ),
            Self::CopyNotGranted { node_type, folder } => write!(
                f,
                "the tool {node_type} works on a copy of the folder {folder}, which the grants do not make writable"
            ),
            Self::SecretNotGranted { node_type, secret } => write!(
                f,
                "the tool {node_type} names the secret {secret}, which the grants do not give"
            ),
            Self::SecretCalled {
                instance,
                node_type,
                container,
            } => write!(
                f,
                "the instance {instance} offers its model the tool {node_type}, which runs in the container {container} holding a secret; no model may be offered a tool of that container"
            ),
            Self::SettingNotGiven { node_type, setting } => write!(
                f,
                "the tool {node_type} names the setting {setting}, which the grants do not give; give it under [settings], as \"\" where the project has none"
            ),
            Self::WhenPerformed {
                instance,
                node_type,
                when,
            } => write!(
                f,
                "the instance {instance} is performed by the tool {node_type}, which is offered only where the setting {when} is set and so may only be called"
            ),
            Self::PartsOfNoList {
                instance,
                parameter,
                node_type,
            } => write!(
                f,
                "the instance {instance} takes for {parameter}, part by part, what the tool {node_type} gives back, which is no list; say in the tool's entry what separates the items its command prints, as list = \"\\n\""
            ),
            Self::NotReady(why) => why.fmt(f),
            Self::Invoked { manifest, fault } => {
                write!(f, "in the workflow {manifest}: {fault}")
            }
        }
    }
}

/// One reason a run of a project would be refused, found without running it.
#[derive(Clone, Debug)]
#[non_exhaustive]
pub enum Finding {
    /// The manifest or a file it names cannot be read.
    Project(ProjectFault),
    /// The model mapping cannot be read.
    Models(ModelsFault),
    /// The workflow's wiring is defective.
    Wiring(WiringDefect),
    /// The workflow document's sections are faulty.
    Sections(SectionDefect),
    /// An instance's default can never be taken.
    Default(DefaultFault),
    /// A script cannot run.
    Script(BehaviourFault),
    /// The manifest names a tool, and no grants were given.
    NoGrants,
    /// The grants cannot be read.
    Grants(GrantsFault),
    /// The grants do not provide for a tool.
    Tool(ToolFault),
    /// A finding of a workflow the run may invoke.
    Invoked {
        /// Its manifest, as it was named.
        manifest: String,
        /// The finding.
        finding: Box<Finding>,
    },
    /// A workflow gives no budget, and the mapping maps a role to an unpriced model.
    NoBudget(NoBudget),
}

impl fmt::Display for Finding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Project(fault) => fault.fmt(f),
            Self::Models(fault) => fault.fmt(f),
            Self::Wiring(defect) => defect.fmt(f),
            Self::Sections(defect) => defect.fmt(f),
            Self::Default(fault) => fault.fmt(f),
            Self::Script(fault) => fault.fmt(f),
            Self::NoGrants => f.write_str(NO_GRANTS),
            Self::Grants(fault) => fault.fmt(f),
            Self::Tool(fault) => fault.fmt(f),
            Self::Invoked { manifest, finding } => {
                write!(f, "in the workflow {manifest}: {finding}")
            }
            Self::NoBudget(missing) => missing.fmt(f),
        }
    }
}

/// A workflow of a run that gives no budget, where the model mapping gives a
/// role no price.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NoBudget {
    /// The workflow's manifest, as it was named.
    pub manifest: String,
    /// The first role the mapping maps to a model given no price.
    pub role: String,
    /// That model, as the mapping names it.
    pub model: String,
}

impl fmt::Display for NoBudget {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self {
            manifest,
            role,
            model,
        } = self;
        write!(
            f,
            "the workflow {manifest} gives no budget, and the model mapping maps the role {role} to the model {model}, which has no price; give the workflow a budget = <activations>, or the model a price"
        )
    }
}

/// A new run of the project `sources` names, started with `arguments`, its
/// records kept in `record` and its tool steps performed in a sandbox - or why
/// it was not started.
///
/// Nothing is written and the record file is not taken until the project, the
/// model mapping, the grants, the run's tools and the arguments are read.
pub async fn start(
    sources: Sources<'_>,
    record: &Path,
    arguments: &[Argument],
) -> Result<Stopped, Refusal> {
    start_in(sources, record, arguments, Sandbox::new).await
}

/// [`start`], the run handed back held in this process beside where it
/// stopped.
pub async fn start_live(
    sources: Sources<'_>,
    record: &Path,
    arguments: &[Argument],
) -> Result<(Stopped, Live), Refusal> {
    start_live_in(sources, record, arguments, Sandbox::new).await
}

/// [`start`], performing tool steps in the container `make` makes.
async fn start_in<C: Container>(
    sources: Sources<'_>,
    record: &Path,
    arguments: &[Argument],
    make: impl FnOnce(&Grants, &Path) -> C,
) -> Result<Stopped, Refusal> {
    let (stopped, mut live) = start_live_in(sources, record, arguments, make).await?;
    defaulted(stopped, &mut live).await
}

/// [`start_live`], performing tool steps in the container `make` makes.
// @A run started from what was read for it,IMPL_RUNNER_START,impl,[CREQ_RUNNER_STARTS, CREQ_RUNNER_REFUSED_START_TAKES_NOTHING, CREQ_RUNNER_HANDS_BACK_HOW, CREQ_RUNNER_BUDGET_ONLY_UNPRICED, CREQ_RUNNER_HANDS_BACK_THE_HELD_RUN],[DEC_RUNNER_ON_ONE_THREAD, DEC_STEPS_BOUNDED_BY_PRICE_OR_COUNT, DEC_PERSON_ANSWERED_FROM_STANDARD_INPUT]
async fn start_live_in<C: Container>(
    sources: Sources<'_>,
    record: &Path,
    arguments: &[Argument],
    make: impl FnOnce(&Grants, &Path) -> C,
) -> Result<(Stopped, Live<C>), Refusal> {
    let (projects, models) = read(sources)?;
    let prepared = prepared(sources, &projects, record, make, Unreachable::GoesOn)?;
    let projects = provided(projects, prepared.as_ref());
    let mut source = IdSource::new();
    let supplied = supplied(projects.root().definition(), arguments, &mut source)?;
    let kept = Kept::of_the_run(
        RecordKeeper::new_run(record).map_err(Refusal::Record)?,
        record,
    );
    let mut live = Live {
        record: record.to_owned(),
        projects,
        models,
        prepared,
        kept,
    };
    let Live {
        projects,
        models,
        prepared,
        kept,
        ..
    } = &mut live;
    let project = projects.root();
    let behaviours = project.behaviours();
    let budget = held_to(project, models);
    let outcome = run_scripted(
        project.definition(),
        &behaviours,
        models.roster(),
        supplied,
        &mut source,
        budget,
        project.limits(),
        |record| kept.keep(record),
    )
    .await;
    let tree = Tree { projects, models };
    let level = Level {
        project,
        record,
        budget,
    };
    let reached = tree
        .settle(level, prepared.as_mut(), kept, outcome, None)
        .await;
    let stopped = stopped(&tree, record, kept, reached)?;
    Ok((stopped, live))
}

/// The run whose record `record` holds, resumed against the project `sources`
/// names, its later records kept in the same file and its tool steps
/// performed in a sandbox - or why it was not resumed.
pub async fn resume(sources: Sources<'_>, record: &Path) -> Result<Stopped, Refusal> {
    resume_in(sources, record, Sandbox::new).await
}

/// [`resume`], the run handed back held in this process beside where it
/// stopped.
pub async fn resume_live(sources: Sources<'_>, record: &Path) -> Result<(Stopped, Live), Refusal> {
    resume_live_in(sources, record, Anew::default(), Sandbox::new).await
}

/// [`resume`], the step the run was stopped in begun anew where it fails again on nothing but
/// what its record holds: its model is asked anew, and what it was answered stays counted.
pub async fn resume_anew(sources: Sources<'_>, record: &Path) -> Result<Stopped, Refusal> {
    resume_anew_in(sources, record, Sandbox::new).await
}

/// [`resume_anew`], the run handed back held in this process beside where it stopped.
pub async fn resume_anew_live(
    sources: Sources<'_>,
    record: &Path,
) -> Result<(Stopped, Live), Refusal> {
    resume_live_in(sources, record, Anew::asked(), Sandbox::new).await
}

/// [`resume`], performing tool steps in the container `make` makes.
async fn resume_in<C: Container>(
    sources: Sources<'_>,
    record: &Path,
    make: impl FnOnce(&Grants, &Path) -> C,
) -> Result<Stopped, Refusal> {
    let (stopped, mut live) = resume_live_in(sources, record, Anew::default(), make).await?;
    defaulted(stopped, &mut live).await
}

/// [`resume_anew`], performing tool steps in the container `make` makes.
async fn resume_anew_in<C: Container>(
    sources: Sources<'_>,
    record: &Path,
    make: impl FnOnce(&Grants, &Path) -> C,
) -> Result<Stopped, Refusal> {
    let (stopped, mut live) = resume_live_in(sources, record, Anew::asked(), make).await?;
    defaulted(stopped, &mut live).await
}

/// [`resume_live`], or as `anew` says [`resume_anew_live`], performing tool steps in the container
/// `make` makes.
// @A run resumed from the record its file holds,IMPL_RUNNER_RESUME,impl,[CREQ_RUNNER_RESUMES, CREQ_RUNNER_HANDS_BACK_HOW, CREQ_RUNNER_HANDS_BACK_THE_HELD_RUN],[DEC_RUNNER_ON_ONE_THREAD, DEC_NO_BUDGET_RECORDED, DEC_PERSON_ANSWERED_FROM_STANDARD_INPUT]
async fn resume_live_in<C: Container>(
    sources: Sources<'_>,
    record: &Path,
    anew: Anew,
    make: impl FnOnce(&Grants, &Path) -> C,
) -> Result<(Stopped, Live<C>), Refusal> {
    let (projects, models) = read(sources)?;
    let prepared = prepared(sources, &projects, record, make, Unreachable::GoesOn)?;
    let projects = provided(projects, prepared.as_ref());
    let (keeper, text) = RecordKeeper::resume(record).map_err(Refusal::Record)?;
    counted(&models, &text)?;
    let mut kept = Kept::of_the_run(keeper, record);
    kept.latest = text.clone();
    kept.told.anew = anew;
    let mut live = Live {
        record: record.to_owned(),
        projects,
        models,
        prepared,
        kept,
    };
    let Live {
        projects,
        models,
        prepared,
        kept,
        ..
    } = &mut live;
    let project = projects.root();
    let behaviours = project.behaviours();
    let outcome = resume_scripted(
        project.definition(),
        &behaviours,
        models.roster(),
        &text,
        project.limits(),
        |record| kept.keep(record),
    )
    .await
    .map(|(outcome, _)| outcome);
    let tree = Tree { projects, models };
    let level = Level {
        project,
        record,
        budget: budget_in(&text).unwrap_or(None),
    };
    let reached = tree
        .settle(level, prepared.as_mut(), kept, outcome, None)
        .await;
    let stopped = stopped(&tree, record, kept, reached)?;
    Ok((stopped, live))
}

/// The run whose record `record` holds, continued with `text` as the output of
/// the step it awaits for `instance` - or, for a router's step, with `route` as
/// the instances its run goes on to and no text - its later records kept in the
/// same file and its tool steps performed in a sandbox; or why it was not. A
/// refused answer leaves the file as it was.
///
/// A step awaited inside a workflow the run invoked is named by its path: the
/// instance of each invoking step, outermost first, then its own, joined by
/// `/`. An answer naming another path than the one awaited is refused, naming
/// the one awaited, with nothing run.
pub async fn answer(
    sources: Sources<'_>,
    record: &Path,
    instance: &str,
    text: Option<&str>,
    route: Option<&[String]>,
) -> Result<Stopped, Refusal> {
    answer_in(sources, record, instance, text, route, Sandbox::new).await
}

/// [`answer`], the run handed back held in this process beside where it
/// stopped.
pub async fn answer_live(
    sources: Sources<'_>,
    record: &Path,
    instance: &str,
    text: Option<&str>,
    route: Option<&[String]>,
) -> Result<(Stopped, Live), Refusal> {
    answer_live_in(sources, record, instance, text, route, Sandbox::new).await
}

/// [`answer`], performing tool steps in the container `make` makes.
async fn answer_in<C: Container>(
    sources: Sources<'_>,
    record: &Path,
    instance: &str,
    text: Option<&str>,
    route: Option<&[String]>,
    make: impl FnOnce(&Grants, &Path) -> C,
) -> Result<Stopped, Refusal> {
    let (stopped, mut live) = answer_live_in(sources, record, instance, text, route, make).await?;
    defaulted(stopped, &mut live).await
}

/// [`answer_live`], performing tool steps in the container `make` makes.
// @A person's text answering the record its file holds,IMPL_RUNNER_ANSWER,impl,[CREQ_RUNNER_ANSWERS, CREQ_RUNNER_HANDS_BACK_HOW, CREQ_RUNNER_HANDS_BACK_THE_HELD_RUN],[DEC_ANSWER_ONCE_BY_THE_KEEPER, DEC_RUNNER_ON_ONE_THREAD, DEC_NO_BUDGET_RECORDED, DEC_PERSON_ANSWERED_FROM_STANDARD_INPUT]
async fn answer_live_in<C: Container>(
    sources: Sources<'_>,
    record: &Path,
    instance: &str,
    text: Option<&str>,
    route: Option<&[String]>,
    make: impl FnOnce(&Grants, &Path) -> C,
) -> Result<(Stopped, Live<C>), Refusal> {
    let (projects, models) = read(sources)?;
    let prepared = prepared(sources, &projects, record, make, Unreachable::GoesOn)?;
    let projects = provided(projects, prepared.as_ref());
    let (keeper, held) = RecordKeeper::resume(record).map_err(Refusal::Record)?;
    counted(&models, &held)?;
    let mut kept = Kept::of_the_run(keeper, record);
    kept.latest = held;
    let mut live = Live {
        record: record.to_owned(),
        projects,
        models,
        prepared,
        kept,
    };
    let stopped = live.answer(instance, text, route).await?;
    Ok((stopped, live))
}

/// A run held in this process: its record file held and its containers kept
/// until it is dropped, which removes the containers before it lets the file
/// go; the step it awaits is answered in place with [`Live::answer`].
pub struct Live<C = Sandbox> {
    record: PathBuf,
    projects: Projects,
    models: ModelMap,
    prepared: Option<Prepared<C>>,
    kept: Kept,
}

impl<C> fmt::Debug for Live<C> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Live")
            .field("record", &self.record)
            .finish_non_exhaustive()
    }
}

impl<C: Container> Live<C> {
    /// Where the run stopped once the step it awaits for `instance` is answered
    /// with `text`, or for a router's step with `route`, as [`answer`] answers
    /// the run a record file holds; or why the answer was refused, the run held as it was.
    // @A held run answered in place and driven on,IMPL_RUNNER_LIVE_ANSWER,impl,[CREQ_RUNNER_ANSWERS, CREQ_RUNNER_ANSWERS_WITH_ROUTE, CREQ_RUNNER_INVOKED_STEP_AWAITED, CREQ_RUNNER_ANSWERS_IN_PLACE, CREQ_RUNNER_REFUSED_ANSWER_KEEPS_THE_RUN],[DEC_ANSWER_ONCE_BY_THE_KEEPER, DEC_INVOKED_ENDING_SETTLES_THE_STEP, DEC_PERSON_ANSWERED_FROM_STANDARD_INPUT]
    pub async fn answer(
        &mut self,
        instance: &str,
        text: Option<&str>,
        route: Option<&[String]>,
    ) -> Result<Stopped, Refusal> {
        let Self {
            record,
            projects,
            models,
            prepared,
            kept,
        } = self;
        let held = kept.latest.clone();
        let project = projects.root();
        let tree = Tree { projects, models };
        let level = Level {
            project,
            record: record.as_path(),
            budget: budget_in(&held).unwrap_or(None),
        };

        // A step inside an invoked run is answered only by the path the run
        // awaits, found without running anything.
        let path: Vec<String> = instance.split('/').map(str::to_owned).collect();
        let (awaited, by_its_command) = tree.awaited_path(level, &held)?;
        if (path.len() > 1 || awaited.len() > 1) && path != awaited {
            return Err(Refusal::Run(ScriptedRefusal::NotAwaited {
                answered: instance.to_owned(),
                offered: (!awaited.is_empty()).then(|| awaited.join("/")),
            }));
        }
        // @A text refused for a step that goes on from its command,IMPL_RUNNER_NO_TEXT_FOR_A_COMMAND,impl,[CREQ_RUNNER_REFUSES_TEXT_FOR_A_COMMAND, CREQ_RUNNER_REFUSES_TEXT_FOR_A_LIST],[DEC_TOOL_ENDS_BY_EXIT_STATUS, DEC_TOOL_PRINTS_A_LIST]
        if let Some(node_type) = by_its_command.filter(|_| path == awaited) {
            return Err(Refusal::ByItsCommand {
                step: instance.to_owned(),
                node_type,
            });
        }
        let (outcome, below) = match path.as_slice() {
            [_, rest @ ..] if !rest.is_empty() => (
                awaited_step(project.definition(), &held),
                Some(Below {
                    path: rest,
                    text,
                    route,
                }),
            ),
            _ => {
                let behaviours = project.behaviours();
                let outcome = answer_scripted(
                    project.definition(),
                    &behaviours,
                    models.roster(),
                    &held,
                    instance,
                    text,
                    route,
                    project.limits(),
                    |record| kept.keep(record),
                )
                .await
                .map(|(outcome, _)| outcome);
                (outcome, None)
            }
        };
        let reached = tree
            .settle(level, prepared.as_mut(), kept, outcome, below)
            .await;
        stopped(&tree, record, kept, reached)
    }
}

/// Every reason a run of the project `sources` names would be refused that
/// does not depend on its arguments or a record, empty when there is none.
/// Nothing runs or is written; the engine is asked only what it holds.
pub fn check(sources: Sources<'_>) -> Vec<Finding> {
    check_in(sources, Sandbox::new)
}

/// [`check`], asking the container `make` makes whether its image is ready.
// @What would refuse a run found without running it,IMPL_RUNNER_CHECK,impl,[CREQ_RUNNER_CHECKS, CREQ_RUNNER_CHECKS_TOOLS, CREQ_RUNNER_CHECKS_TOOL_ENVIRONMENT, CREQ_RUNNER_CHECKS_INVOKED, CREQ_RUNNER_CHECKS_DOCKER, CREQ_RUNNER_REFUSES_UNBUDGETED],[DEC_UNREACHABLE_ENGINE_REFUSES_NO_RUN, DEC_INVOKED_RUN_IN_CONTAINERS_OF_ITS_OWN]
fn check_in<C: Container>(
    sources: Sources<'_>,
    make: impl FnOnce(&Grants, &Path) -> C,
) -> Vec<Finding> {
    let mut findings = Vec::new();
    let projects = read_projects(sources.manifest);
    if let Err(fault) = &projects {
        findings.push(Finding::Project(fault.clone()));
    }
    let models = match sources
        .models
        .map(|models| read_models(models, environment))
    {
        Some(Err(fault)) => {
            findings.push(Finding::Models(fault));
            None
        }
        read => read.and_then(Result::ok),
    };
    if let Ok(projects) = projects {
        if let Some(models) = &models {
            findings.extend(
                unbudgeted(&projects, models)
                    .into_iter()
                    .map(Finding::NoBudget),
            );
        }
        for project in projects.each() {
            let definition = project.definition();
            let within = |finding: Finding| {
                if std::ptr::eq(project, projects.root()) {
                    finding
                } else {
                    Finding::Invoked {
                        manifest: project.manifest().to_owned(),
                        finding: Box::new(finding),
                    }
                }
            };
            findings.extend(
                validate_wiring(definition)
                    .into_iter()
                    .map(Finding::Wiring)
                    .map(within),
            );
            // @A document's faulty sections refused by check,IMPL_RUNNER_CHECKS_SECTIONS,impl,[CREQ_RUNNER_CHECKS_SECTIONS],[DEC_SECTIONS_READ_APART]
            findings.extend(
                section_defects(project.sections())
                    .into_iter()
                    .map(Finding::Sections)
                    .map(within),
            );
            findings.extend(
                faulty_defaults(project)
                    .into_iter()
                    .map(Finding::Default)
                    .map(within),
            );
            findings.extend(
                project
                    .behaviours()
                    .faults(definition)
                    .into_iter()
                    .map(Finding::Script)
                    .map(within),
            );
        }
        match prepared(
            sources,
            &projects,
            Path::new(""),
            make,
            Unreachable::Refuses,
        ) {
            Ok(_) => {}
            Err(Refusal::NoGrants) => findings.push(Finding::NoGrants),
            Err(Refusal::Grants(fault)) => findings.push(Finding::Grants(fault)),
            Err(Refusal::Ungranted(faults)) => {
                findings.extend(faults.into_iter().map(Finding::Tool));
            }
            Err(other) => unreachable!("preparing refuses for the grants alone, not {other}"),
        }
    }
    findings
}

/// Every project the manifest `sources` names reaches, and the model mapping -
/// or the first refusal: reading either, then the wiring or the scripts of a
/// workflow the run may invoke, which a start of the run's own would not find
/// until that workflow's step.
// @Every workflow a run may invoke read and checked before it starts,IMPL_RUNNER_READ,impl,[CREQ_RUNNER_CHECKS_INVOKED, CREQ_RUNNER_REFUSES_UNBUDGETED],[DEC_INVOKED_NAMED_IN_THE_MANIFEST, DEC_STEPS_BOUNDED_BY_PRICE_OR_COUNT]
fn read(sources: Sources<'_>) -> Result<(Projects, ModelMap), Refusal> {
    let projects = read_projects(sources.manifest).map_err(Refusal::Project)?;
    let models = match sources.models {
        Some(models) => read_models(models, environment),
        None => ModelMap::none(),
    }
    .map_err(Refusal::Models)?;
    if let Some(missing) = unbudgeted(&projects, &models).into_iter().next() {
        return Err(Refusal::NoBudget(missing));
    }
    for project in projects.each().skip(1) {
        let definition = project.definition();
        let defects = validate_wiring(definition);
        let refusal = if !defects.is_empty() {
            ScriptedRefusal::Start(agconflo_core::StartRefusal::Wiring(defects))
        } else {
            let faults = project.behaviours().faults(definition);
            if faults.is_empty() {
                continue;
            }
            ScriptedRefusal::Behaviours(faults)
        };
        return Err(Refusal::Invoked {
            manifest: project.manifest().to_owned(),
            refusal: Box::new(refusal),
        });
    }
    Ok((projects, models))
}

/// The run's spending counted as what the model calls the record `record`
/// holds cost at the prices of `models`, or the refusal of a record naming a
/// model `models` does not define. A record that cannot be read adds nothing.
// @What a resumed run spent counted from its record at the mapping's prices,IMPL_RUNNER_COUNTED,impl,[CREQ_RUNNER_COUNTS_RECORDED_SPEND, CREQ_RUNNER_REFUSES_UNKNOWN_RECORDED_MODEL],[DEC_SPEND_LIMIT_PER_RUN, DEC_RECORD_HOLDS_THE_MODEL]
fn counted(models: &ModelMap, record: &str) -> Result<(), Refusal> {
    let roster = models.roster();
    let mut spent = 0.0;
    for (model, tokens) in tokens_in(record).unwrap_or_default() {
        if !roster.defines(&model) {
            return Err(Refusal::UnknownModel { model });
        }
        if let (Some(price), Some(tokens)) = (roster.price(&model), tokens) {
            spent += price.of(tokens);
        }
    }
    roster.spend(spent);
    Ok(())
}

/// The budget a run of `project` is held to: its manifest's where `models`
/// maps a role to a model without a price, and none otherwise.
// @A run held to its budget only where a role has no price,IMPL_RUNNER_HELD_TO,impl,[CREQ_RUNNER_BUDGET_ONLY_UNPRICED],[DEC_STEPS_BOUNDED_BY_PRICE_OR_COUNT]
fn held_to(project: &Project, models: &ModelMap) -> Option<usize> {
    models.unpriced().and(project.budget())
}

/// Each workflow of `projects` that gives no budget where `models` maps a role
/// to a model without a price, in the order they were read, the run's own first.
// @A workflow without a budget found where a role has no price,IMPL_RUNNER_UNBUDGETED,impl,[CREQ_RUNNER_REFUSES_UNBUDGETED],[DEC_STEPS_BOUNDED_BY_PRICE_OR_COUNT]
fn unbudgeted(projects: &Projects, models: &ModelMap) -> Vec<NoBudget> {
    let Some((role, model)) = models.unpriced() else {
        return Vec::new();
    };
    projects
        .each()
        .filter(|project| project.budget().is_none())
        .map(|project| NoBudget {
            manifest: project.manifest().to_owned(),
            role: role.to_owned(),
            model: model.to_owned(),
        })
        .collect()
}

/// A variable of this process's environment, when it is set to text.
fn environment(name: &str) -> Option<String> {
    std::env::var(name).ok()
}

/// Each argument as a context of its parameter's type or of the global's own, issued by `source`, or
/// a refusal for the first naming neither; the texts for a parameter whose argument is taken part
/// by part are the items of one list.
// @Each argument made a context of the type its parameter declares,IMPL_RUNNER_ARGUMENTS,impl,[CREQ_RUNNER_ARGUMENTS_AS_TEXT, CREQ_RUNNER_REFUSES_UNKNOWN_ARGUMENT, CREQ_RUNNER_GLOBAL_AS_TEXT, CREQ_RUNNER_TEXTS_A_LIST],[DEC_ARGUMENTS_AS_TEXT_PER_PARAMETER, DEC_GLOBAL_FROM_AN_INSTANCE_OR_AN_ARGUMENT, DEC_EACH_ARGUMENT_TEXT_AN_ITEM]
fn supplied(
    definition: &WorkflowDefinition,
    arguments: &[Argument],
    source: &mut IdSource,
) -> Result<Arguments, Refusal> {
    let mut listed: Vec<(&str, &str)> = Vec::new();
    arguments
        .iter()
        .try_fold(Arguments::new(), |supplied, argument| {
            let mut made = |declared: ContextType, text: &str| {
                Context::text(source, declared, text)
                    .expect("a new source has identifiers to issue")
            };
            let (at, filled, text) = match argument {
                Argument::Parameter {
                    instance,
                    parameter,
                    text,
                } => (instance, parameter, text),
                Argument::Global { global, text } => {
                    let global = ContextType::new(global).map_err(|_| Refusal::UnnamedGlobal)?;
                    return Ok(supplied.supply_global(made(global, text)));
                }
            };
            let declared = declared(definition, at, filled).ok_or_else(|| Refusal::Argument {
                instance: at.clone(),
                parameter: filled.clone(),
            })?;
            if !taken_by_parts(definition, at, filled) {
                return Ok(supplied.supply(at, filled, made(declared.clone(), text)));
            }
            if listed.contains(&(at, filled)) {
                return Ok(supplied);
            }
            listed.push((at, filled));
            let items: Vec<Context> = arguments
                .iter()
                .filter_map(|given| match given {
                    Argument::Parameter {
                        instance,
                        parameter,
                        text,
                    } if (instance, parameter) == (at, filled) => {
                        Some(made(declared.clone(), text))
                    }
                    _ => None,
                })
                .collect();
            let list = Context::compose(source, declared.clone(), &items, "\n")
                .expect("a new source has identifiers to issue");
            Ok(supplied.supply(at, filled, list))
        })
}

/// Whether the instance `at` of `definition` takes the workflow's argument for `parameter` part by
/// part.
fn taken_by_parts(definition: &WorkflowDefinition, at: &str, parameter: &str) -> bool {
    let mut instances = definition.instances.iter();
    instances
        .find(|instance| instance.name == at)
        .is_some_and(|instance| {
            let mut bindings = instance.bindings.iter();
            bindings.any(|own| own.parameter == parameter && own.argument && own.each)
        })
}

/// The type `parameter` of `instance` declares in `definition`, or `None` where it has neither.
fn declared<'d>(
    definition: &'d WorkflowDefinition,
    instance: &str,
    parameter: &str,
) -> Option<&'d ContextType> {
    let mut instances = definition.instances.iter();
    let instance = instances.find(|known| known.name == instance)?;
    let mut node_types = definition.node_types.iter();
    let node_type = node_types.find(|known| known.name == instance.node_type)?;
    let mut parameters = node_type.required.iter();
    let parameter = parameters.find(|known| known.name == parameter)?;
    Some(&parameter.context_type)
}

/// Whether a container engine that cannot be reached refuses what is asked.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Unreachable {
    /// It is reported: a check.
    Refuses,
    /// The run goes on, and its first tool step meets it: a start, a resume or
    /// an answer.
    GoesOn,
}

/// The containers a run's tool steps are performed in, and the grants' image
/// a tool naming none runs in.
struct Prepared<C> {
    container: C,
    image: String,
    settings: Vec<Setting>,
}

/// `projects` with each call dropped to a tool naming a setting under `when` that the
/// grants `prepared` came from give no text: all of them, where nothing was prepared.
// @Tools a run does not provide dropped from what models and scripts may call,IMPL_RUNNER_PROVIDED,impl,[CREQ_RUNNER_DROPS_UNPROVIDED_CALLS, CREQ_RUNNER_DROPS_UNPROVIDED_USES, CREQ_RUNNER_WITHHELD_CALLS_COUNTED],[DEC_TOOL_PROVIDED_WHEN_ITS_SETTING_IS_SET, DEC_GLOBAL_WAITED_FOR]
fn provided<C>(projects: Projects, prepared: Option<&Prepared<C>>) -> Projects {
    let settings = prepared.map_or(&[][..], |prepared| prepared.settings.as_slice());
    projects.offering(|tool| {
        tool.when.as_ref().is_none_or(|when| {
            settings
                .iter()
                .any(|setting| setting.name == *when && !setting.text.is_empty())
        })
    })
}

/// The containers a run's tool steps are performed in, made by `make` from the
/// grants `sources` names for the run whose record file is `record` - or
/// `None` for a run none of whose projects names a tool and that was given no
/// grants. Refused for the grants' absence when a project names a tool, for
/// grants that cannot be read, and for every tool they do not provide for; an
/// engine out of reach refuses only when `unreachable` says it does.
// @Grants read and the run's tools provided for before anything else,IMPL_RUNNER_PREPARED,impl,[CREQ_RUNNER_REFUSES_WITHOUT_GRANTS, CREQ_RUNNER_REFUSES_UNGRANTED, CREQ_RUNNER_REFUSES_UNGRANTED_IMAGE, CREQ_RUNNER_CHECKS_INVOKED, CREQ_RUNNER_REFUSES_UNREADY_DOCKER, CREQ_RUNNER_REFUSES_UNGRANTED_FOLDER, CREQ_RUNNER_REFUSES_UNGRANTED_COPY, CREQ_RUNNER_REFUSES_UNPASSED_PARAMETER],[DEC_GRANTS_IN_A_FILE_OF_THEIR_OWN, DEC_IMAGE_BY_DIGEST_NEVER_PULLED, DEC_GRANTS_LIST_IMAGES, DEC_UNREACHABLE_ENGINE_REFUSES_NO_RUN, DEC_INVOKED_RUN_IN_CONTAINERS_OF_ITS_OWN, DEC_TOOL_NAMES_ITS_FOLDERS, DEC_ARGUMENTS_NAMED_IN_ORDER]
fn prepared<C: Container>(
    sources: Sources<'_>,
    projects: &Projects,
    record: &Path,
    make: impl FnOnce(&Grants, &Path) -> C,
    unreachable: Unreachable,
) -> Result<Option<Prepared<C>>, Refusal> {
    let tools = projects.each().any(|project| !project.tools().is_empty());
    let grants = match sources.grants {
        Some(grants) => read_grants(grants).map_err(Refusal::Grants)?,
        None if !tools => return Ok(None),
        None => return Err(Refusal::NoGrants),
    };
    let container = make(&grants, record);
    let mut faults = ungranted(projects, &grants, &container);
    if unreachable == Unreachable::GoesOn {
        faults.retain(|fault| !matches!(fault, ToolFault::NotReady(NotReady::Engine(_))));
    }
    if faults.is_empty() {
        Ok(Some(Prepared {
            container,
            image: grants.image().to_owned(),
            settings: grants.settings().to_vec(),
        }))
    } else {
        Err(Refusal::Ungranted(faults))
    }
}

/// Every reason `grants` do not provide for the tools of `projects`, each named
/// within its workflow when that is not the run's own: an action, a parameter, a
/// folder or an image not provided for, and each image not ready in `container`.
fn ungranted(projects: &Projects, grants: &Grants, container: &impl Container) -> Vec<ToolFault> {
    let mut faults = Vec::new();
    let mut images: Vec<&str> = Vec::new();
    for project in projects.each() {
        let within = |fault: ToolFault| {
            if std::ptr::eq(project, projects.root()) {
                fault
            } else {
                ToolFault::Invoked {
                    manifest: project.manifest().to_owned(),
                    fault: Box::new(fault),
                }
            }
        };
        for tool in project.tools() {
            if !grants.allows(tool.action) {
                faults.push(within(ToolFault::NotGranted {
                    node_type: tool.node_type.clone(),
                    action: tool.action,
                }));
            }
            let declared = project
                .definition()
                .node_types
                .iter()
                .find(|node_type| node_type.name == tool.node_type);
            let takes: Vec<&str> = match &tool.fixed {
                Some(fixed) => fixed.arguments.iter().map(String::as_str).collect(),
                None => parameters(tool.action).to_vec(),
            };
            for parameter in &takes {
                let has = declared.is_none_or(|node_type| {
                    let mut globals = node_type.globals.iter();
                    node_type
                        .required
                        .iter()
                        .any(|declared| declared.name == *parameter)
                        || globals.any(|global| global.as_str() == *parameter)
                });
                if !has {
                    faults.push(within(ToolFault::MissingParameter {
                        node_type: tool.node_type.clone(),
                        action: tool.action,
                        parameter: (*parameter).to_owned(),
                    }));
                }
            }
            if let (Some(_), Some(node_type)) = (&tool.fixed, declared) {
                for parameter in &node_type.required {
                    if !takes.contains(&parameter.name.as_str()) {
                        faults.push(within(ToolFault::Unpassed {
                            node_type: tool.node_type.clone(),
                            parameter: parameter.name.clone(),
                        }));
                    }
                }
            }
            // @A tool not handed a global its node type reads refused,IMPL_RUNNER_GLOBAL_PASSED,impl,[CREQ_RUNNER_REFUSES_UNPASSED_GLOBAL],[DEC_GLOBAL_GIVEN_AS_AN_INPUT]
            for global in declared.iter().flat_map(|declared| &declared.globals) {
                if !takes.contains(&global.as_str()) {
                    faults.push(within(ToolFault::GlobalUnpassed {
                        node_type: tool.node_type.clone(),
                        global: global.as_str().to_owned(),
                    }));
                }
            }
            for (folder, view) in &tool.folders {
                let node_type = tool.node_type.clone();
                let folder = folder.clone();
                match grants
                    .folders()
                    .iter()
                    .find(|granted| granted.name == folder)
                {
                    None => faults.push(within(ToolFault::FolderNotGranted { node_type, folder })),
                    Some(granted) if *view == View::Copy && !granted.writable => {
                        faults.push(within(ToolFault::CopyNotGranted { node_type, folder }));
                    }
                    Some(_) => {}
                }
            }
            // @A secret a tool names given by the grants or refused,IMPL_RUNNER_SECRET_GRANTED,impl,[CREQ_RUNNER_REFUSES_UNGRANTED_SECRET],[DEC_TOOL_SECRET_GRANTED_AND_NAMED]
            for secret in &tool.secrets {
                if grants.secret(secret).is_none() {
                    faults.push(within(ToolFault::SecretNotGranted {
                        node_type: tool.node_type.clone(),
                        secret: secret.clone(),
                    }));
                }
            }
            // @A setting a tool names given by the grants or refused,IMPL_RUNNER_SETTING_GIVEN,impl,[CREQ_RUNNER_REFUSES_SETTING_NOT_GIVEN],[DEC_TOOL_SETTINGS_IN_THE_GRANTS]
            let named: std::collections::BTreeSet<&String> =
                tool.settings.iter().chain(&tool.when).collect();
            for setting in named {
                if grants.setting(setting).is_none() {
                    faults.push(within(ToolFault::SettingNotGiven {
                        node_type: tool.node_type.clone(),
                        setting: setting.clone(),
                    }));
                }
            }
            let image = tool.image.as_deref().unwrap_or(grants.image());
            if !grants.allows_image(image) {
                faults.push(within(ToolFault::ImageNotGranted {
                    node_type: tool.node_type.clone(),
                    image: image.to_owned(),
                }));
            } else if !images.contains(&image) {
                images.push(image);
            }
        }
        faults.extend(parts_of_no_list(project).into_iter().map(within));
        // @Any call to a tool of a container holding a secret refused,IMPL_RUNNER_SECRET_NEVER_CALLED,impl,[CREQ_RUNNER_REFUSES_CALLED_SECRET],[DEC_SECRET_CONTAINER_NEVER_CALLED]
        let held: Vec<&str> = project
            .tools()
            .iter()
            .filter(|tool| !tool.secrets.is_empty())
            .map(|tool| tool.container.as_str())
            .collect();
        for instance in &project.definition().instances {
            for called in &instance.calls {
                if let Some(tool) = project.tool(called)
                    && held.contains(&tool.container.as_str())
                {
                    faults.push(within(ToolFault::SecretCalled {
                        instance: instance.name.clone(),
                        node_type: called.clone(),
                        container: tool.container.clone(),
                    }));
                }
            }
            // @A tool offered only where its setting is set performs no instance,IMPL_RUNNER_WHEN_ONLY_CALLED,impl,[CREQ_RUNNER_REFUSES_WHEN_PERFORMED],[DEC_TOOL_PROVIDED_WHEN_ITS_SETTING_IS_SET]
            if let Some(tool) = project.tool(&instance.node_type)
                && let Some(when) = &tool.when
            {
                faults.push(within(ToolFault::WhenPerformed {
                    instance: instance.name.clone(),
                    node_type: tool.node_type.clone(),
                    when: when.clone(),
                }));
            }
        }
    }
    let mut reached = true;
    for image in images {
        match container.ready(image) {
            Ok(()) => {}
            Err(why @ NotReady::Engine(_)) => {
                faults.push(ToolFault::NotReady(why));
                reached = false;
                break;
            }
            Err(why) => faults.push(ToolFault::NotReady(why)),
        }
    }
    let tools = projects.each().any(|project| !project.tools().is_empty());
    if let Some(docker) = grants.docker()
        && reached
        && tools
    {
        faults.extend(
            container
                .ready_docker(docker)
                .into_iter()
                .map(ToolFault::NotReady),
        );
    }
    faults
}

/// Each binding of `project`'s workflow taking part by part what a tool's step gives back where
/// that is no list; an instance itself run once for each part gives back their results as one.
// @Parts taken of what a tool gives back refused where it prints no list,IMPL_RUNNER_PARTS_OF_NO_LIST,impl,[CREQ_RUNNER_REFUSES_PARTS_OF_NO_LIST],[DEC_PARTS_OF_A_TOOL_NEED_ITS_LIST]
fn parts_of_no_list(project: &Project) -> Vec<ToolFault> {
    let instances = &project.definition().instances;
    let no_list = |source: &str| {
        let made_by = instances.iter().find(|instance| instance.name == source)?;
        if made_by.bindings.iter().any(|binding| binding.each) {
            return None;
        }
        project
            .tool(&made_by.node_type)
            .filter(|tool| tool.list.is_none())
    };
    let mut faults = Vec::new();
    for instance in instances {
        for binding in instance.bindings.iter().filter(|binding| binding.each) {
            let sources = binding.sources();
            if let Some(tool) = sources.iter().find_map(|(source, ..)| no_list(source)) {
                faults.push(ToolFault::PartsOfNoList {
                    instance: instance.name.clone(),
                    parameter: binding.parameter.clone(),
                    node_type: tool.node_type.clone(),
                });
            }
        }
    }
    faults
}

/// Leave for one resume, asked for or none by default, to begin anew the step it goes on with. It
/// ends once a record of the runs sharing it has grown.
#[derive(Clone, Debug, Default)]
struct Anew(Rc<Cell<bool>>);

impl Anew {
    fn asked() -> Self {
        Self(Rc::new(Cell::new(true)))
    }

    /// Whether a step that failed with `failure` may be begun anew; no other may where it is not
    /// for a failure other answers do not help, as what failed is to be tried again as it was.
    // @A step begun anew only for a failure other answers may help,IMPL_RUNNER_MAY_BEGIN_ANEW,impl,[CREQ_RUNNER_BEGINS_ANEW],[DEC_ANEW_ONLY_WHERE_ANSWERS_HELP]
    fn may_begin(&self, failure: &ScriptFailure) -> bool {
        self.0.set(self.0.get() && failure.other_answers_may_help());
        self.0.get()
    }

    fn end(&self) {
        self.0.set(false);
    }
}

/// What a person asked of a run, heeded by every run of its tree: to pause, where the run asked
/// for is asked to, and to begin anew the step it was stopped in.
#[derive(Clone)]
struct Told {
    pause: PauseRequest,
    anew: Anew,
}

/// A record keeper, the latest record the run handed it, and what was asked of the run.
struct Kept {
    keeper: RecordKeeper,
    latest: String,
    told: Told,
}

impl Kept {
    /// What keeps the record of the run asked for, in `record`. A request to pause left there is
    /// of a run that is no more, as this one holds the record, and is cleared.
    // @A request left by an earlier run cleared once the record is held,IMPL_RUNNER_CLEARS_A_PAUSE,impl,[CREQ_RUNNER_HEEDS_NO_OLD_PAUSE],[DEC_PAUSE_ASKED_BESIDE_THE_RECORD]
    fn of_the_run(keeper: RecordKeeper, record: &Path) -> Self {
        let pause = PauseRequest::of(record);
        pause.clear();
        let anew = Anew::default();
        Self::invoked(keeper, Told { pause, anew })
    }

    /// What keeps the record of a run invoked, told what the run asked for is.
    fn invoked(keeper: RecordKeeper, told: Told) -> Self {
        Self {
            keeper,
            latest: String::new(),
            told,
        }
    }

    /// `record` kept in the file, and held as the latest; and whether the run goes on after it.
    // @A run told to pause after the record it handed over,IMPL_RUNNER_TELLS_TO_PAUSE,impl,[CREQ_RUNNER_PAUSES_BETWEEN_STEPS],[DEC_PAUSE_BETWEEN_TWO_STEPS, DEC_PAUSE_ASKED_BESIDE_THE_RECORD]
    fn keep(&mut self, record: String) -> Onward {
        self.keeper.keep(&record);
        if record != self.latest {
            self.told.anew.end();
        }
        self.latest = record;
        if self.told.pause.made() {
            Onward::Pause
        } else {
            Onward::On
        }
    }
}

/// The run performed now, the last of those `nested` or else the one of `level`, with what keeps its
/// record and what it has of the runs it invoked.
fn innermost<'a, 'p>(
    nested: &'a mut [Box<Nested<'p>>],
    level: Level<'p, 'a>,
    kept: &'a mut Kept,
    below: &'a mut Under,
) -> (Level<'p, 'a>, &'a mut Kept, &'a mut Under) {
    match nested.last_mut() {
        None => (level, kept, below),
        Some(run) => {
            let level = Level {
                project: run.project,
                record: &run.record,
                budget: run.budget,
            };
            (level, &mut run.kept, &mut run.below)
        }
    }
}

/// What every run of a tree is performed against: every project its
/// manifest reaches, and the models.
struct Tree<'p> {
    projects: &'p Projects,
    models: &'p ModelMap,
}

/// One run of a tree: its project, its record file, and the budget it was
/// started with, or `None` for none.
#[derive(Clone, Copy)]
struct Level<'p, 'r> {
    project: &'p Project,
    record: &'r Path,
    budget: Option<usize>,
}

/// Where a run of a tree stopped: how, the workflow whose step it awaits
/// when it awaits one, the instances of the invoking steps above that step,
/// the engine's failure a tool step was left for, and the record file of an
/// invoked run that does not hold its latest record.
struct Reached<'p> {
    outcome: Result<Outcome, ScriptedRefusal>,
    awaiting_in: &'p WorkflowDefinition,
    path: Vec<String>,
    engine: Option<EngineFailure>,
    unkept: Option<Unkept>,
}

impl<'p> Reached<'p> {
    /// `outcome`, reached by the run of `level` itself.
    fn here(level: Level<'p, '_>, outcome: Result<Outcome, ScriptedRefusal>) -> Self {
        Self {
            outcome,
            awaiting_in: level.project.definition(),
            path: Vec::new(),
            engine: None,
            unkept: None,
        }
    }
}

/// An answer for a step awaited inside an invoked run: the path of instances
/// to it below the run it is handed to, and its text or route.
#[derive(Clone, Copy)]
struct Below<'a> {
    path: &'a [String],
    text: Option<&'a str>,
    route: Option<&'a [String]>,
}

/// How a step another workflow performs came out: settled, with the step's instance, what the
/// invoked run spent and where its record is, or stopped inside that run.
enum Performed<'p> {
    Settled {
        instance: String,
        activations: usize,
        place: String,
        came_out: Came,
        unkept: Option<Unkept>,
    },
    Stopped(Reached<'p>),
}

/// How an invoked run came out, owned: its result, with the ending it reached where it ended at
/// one, a failure, one that is the whole run's, or the budget handed on to it run out.
enum Came {
    Made(Context, Option<String>),
    Failed(String),
    FailedForTheRun(String),
    OverBudget,
}

/// A run another invoked, under way: the step of that run it performs, the workflow it is a run of,
/// its record file and what keeps it.
struct Nested<'p> {
    step: Activation,
    invoked: &'p Invoked,
    project: &'p Project,
    record: PathBuf,
    /// The record file as the step's answer names it.
    place: String,
    /// What the run invoking it had left of its budget, and the budget it was started with.
    left: Option<usize>,
    budget: Option<usize>,
    kept: Kept,
    below: Under,
}

/// What a run has of the runs it invoked: what the last of them spent, and the record file of one
/// that does not hold its latest record.
#[derive(Default)]
struct Under {
    spent: usize,
    unkept: Option<Unkept>,
}

/// What the run performed now goes on from, or where it stopped.
enum Now<'p> {
    GoesOn(Result<Outcome, ScriptedRefusal>),
    Stopped(Reached<'p>),
}

/// Where a run performed by itself halted: at a step another workflow performs, or stopped.
enum Halted<'p> {
    Invoking(Activation, &'p Invoked),
    Stopped(Reached<'p>),
}

/// What a step another workflow performs was begun as: a run of that workflow, how far it came and
/// what is left to answer in it, or, where that run could not be started, the step settled.
enum Begun<'p, 'b> {
    Run(
        Box<Nested<'p>>,
        Result<Outcome, ScriptedRefusal>,
        Option<Below<'b>>,
    ),
    Settled(Performed<'p>),
}

impl<'p> Tree<'p> {
    /// The run of `level`, from `outcome`: while it awaits a step of a node type a tool or another
    /// workflow performs, that step performed and the run continued from it, each record kept by
    /// `kept`; then where it stopped. `below`, when given, answers a step inside the first it awaits.
    // @Each run invoked performed beside the one invoking it and settled as its step,IMPL_RUNNER_NESTED,impl,[CREQ_RUNNER_PERFORMS_INVOKED, CREQ_RUNNER_INVOKED_TOOLS, CREQ_RUNNER_INVOKED_STEP_AWAITED, CREQ_RUNNER_NESTS_WITHOUT_STACK],[DEC_WORKFLOW_PERFORMED_BY_THE_RUNNER, DEC_NESTED_RUNS_IN_A_LIST]
    async fn settle<C: Container>(
        &self,
        level: Level<'p, '_>,
        mut prepared: Option<&mut Prepared<C>>,
        kept: &mut Kept,
        outcome: Result<Outcome, ScriptedRefusal>,
        mut below: Option<Below<'_>>,
    ) -> Result<Reached<'p>, Refusal> {
        // Each run invoked and not ended performs the step the one before it awaits.
        let mut nested: Vec<Box<Nested<'p>>> = Vec::new();
        let mut under = Under::default();
        let mut now = Now::GoesOn(outcome);
        loop {
            let deep = nested.len() + 1;
            let (run, keeps, _) = innermost(&mut nested, level, kept, &mut under);
            let halted = match now {
                Now::Stopped(reached) => Halted::Stopped(reached),
                Now::GoesOn(outcome) => {
                    self.drive(run, prepared.as_deref_mut(), keeps, outcome)
                        .await
                }
            };
            let performed = match halted {
                Halted::Invoking(step, invoked) => {
                    let told = keeps.told.clone();
                    let begun = self.begin(run, step, invoked, deep, below.take(), told);
                    match begun.await? {
                        Begun::Settled(performed) => performed,
                        Begun::Run(run, outcome, next) => {
                            nested.push(run);
                            below = next;
                            now = Now::GoesOn(outcome);
                            continue;
                        }
                    }
                }
                Halted::Stopped(mut reached) => match nested.pop() {
                    Some(run) => self.end(*run, reached, prepared.as_deref_mut()),
                    None => {
                        reached.unkept = reached.unkept.or(under.unkept);
                        return Ok(reached);
                    }
                },
            };
            now = match performed {
                Performed::Stopped(reached) => Now::Stopped(reached),
                Performed::Settled {
                    instance,
                    activations,
                    place,
                    came_out,
                    unkept,
                } => {
                    let (run, keeps, under) = innermost(&mut nested, level, kept, &mut under);
                    under.spent = activations;
                    under.unkept = under.unkept.take().or(unkept);
                    let came_out = match &came_out {
                        Came::Made(output, ending) => CameOut::Made {
                            output,
                            ending: ending.as_deref(),
                        },
                        Came::Failed(reason) => CameOut::Failed(reason),
                        Came::FailedForTheRun(reason) => CameOut::FailedForTheRun(reason),
                        Came::OverBudget => CameOut::OverBudget,
                    };
                    let held = keeps.latest.clone();
                    let settled = settle_scripted(
                        run.project.definition(),
                        &run.project.behaviours(),
                        self.models.roster(),
                        &held,
                        &instance,
                        Elsewhere {
                            activations,
                            place: &place,
                            came_out,
                        },
                        run.project.limits(),
                        |record| keeps.keep(record),
                    )
                    .await;
                    Now::GoesOn(settled.map(|(outcome, _)| outcome))
                }
            };
        }
    }

    /// The run of `level` by itself, from `outcome`: each tool step it awaits performed and the run
    /// continued from it, each record kept by `kept`, up to where it halts. A tool step the engine
    /// failed to perform is handed back as awaited, with the engine's failure.
    // @Each awaited tool step performed and the run continued from it,IMPL_RUNNER_TOOLS,impl,[CREQ_RUNNER_PERFORMS_TOOLS, CREQ_RUNNER_ENGINE_FAILURE_STOPS, CREQ_RUNNER_STEPS_IN_THEIR_ENVIRONMENT, CREQ_RUNNER_INVOKED_TOOLS, CREQ_RUNNER_STEPS_IN_THEIR_RUNS_CONTAINERS, CREQ_RUNNER_STEPS_IN_THEIR_FOLDERS],[DEC_TOOL_PERFORMED_BY_THE_RUNNER, DEC_ENGINE_FAILURE_LEAVES_THE_STEP, DEC_ONE_CONTAINER_PER_NAME, DEC_TOOL_NAMES_ITS_ENVIRONMENT, DEC_INVOKED_RUN_IN_CONTAINERS_OF_ITS_OWN]
    async fn drive<C: Container>(
        &self,
        level: Level<'p, '_>,
        mut prepared: Option<&mut Prepared<C>>,
        kept: &mut Kept,
        mut outcome: Result<Outcome, ScriptedRefusal>,
    ) -> Halted<'p> {
        let project = level.project;
        let behaviours = project.behaviours();
        let reached = loop {
            // @A step that failed again on what its record holds begun anew,IMPL_RUNNER_BEGINS_ANEW,impl,[CREQ_RUNNER_BEGINS_ANEW],[DEC_ANEW_TOLD_BY_THE_REPLAY, DEC_ANEW_IS_ANOTHER_ACTIVATION]
            if let Ok(Outcome::Ended(RunEnding::NodeFailed { failure, .. })) = &outcome
                && kept.told.anew.may_begin(failure)
            {
                let held = kept.latest.clone();
                let begun = anew_scripted(
                    project.definition(),
                    &behaviours,
                    self.models.roster(),
                    &held,
                    project.limits(),
                    |record| kept.keep(record),
                )
                .await;
                if let Some(begun) = begun.transpose() {
                    outcome = begun.map(|(outcome, _)| outcome);
                    continue;
                }
            }
            let Ok(Outcome::Awaiting(activation)) = &outcome else {
                break Reached::here(level, outcome);
            };
            let activation = activation.clone();
            let instance = activation.instance().to_owned();
            // A person's step stops the run as it is, and a call is part of a step begun.
            // @A tool's or a workflow's step not begun once a pause was asked for,IMPL_RUNNER_PAUSED,impl,[CREQ_RUNNER_PAUSES_BETWEEN_STEPS],[DEC_PAUSE_BETWEEN_TWO_STEPS]
            let performed_here = project.tool(activation.node_type()).is_some()
                || project.invoking(activation.node_type()).is_some();
            if performed_here && activation.call().is_none() && kept.told.pause.made() {
                break Reached::here(level, Ok(Outcome::Paused(activation)));
            }
            if let Some(tool) = project.tool(activation.node_type()) {
                let Some(Prepared {
                    container,
                    image,
                    settings,
                }) = prepared.as_deref_mut()
                else {
                    break Reached::here(level, outcome);
                };
                // @A tool's step handed its secrets and settings and what it asks for,IMPL_RUNNER_HANDS_REACH,impl,[CREQ_RUNNER_HANDS_THE_TOOL_ITS_REACH, CREQ_RUNNER_HANDS_THE_ENGINE_ASKED, CREQ_RUNNER_HANDS_THE_TOOL_ITS_SETTINGS],[DEC_TOOL_SECRET_GRANTED_AND_NAMED, DEC_NETWORK_ASKED_BY_THE_TOOL, DEC_ENGINE_ASKED_BY_THE_TOOL, DEC_SETTING_AS_AN_ENVIRONMENT_VARIABLE]
                let given: Vec<Setting> = settings
                    .iter()
                    .filter(|setting| tool.settings.contains(&setting.name))
                    .cloned()
                    .collect();
                let environment = Environment::new(
                    &tool.container,
                    tool.image.as_deref().unwrap_or(image.as_str()),
                    level.record,
                )
                .seeing(&tool.folders)
                .holding(&tool.secrets)
                .online(tool.network)
                .with_engine(tool.docker)
                .given(&given);
                // @A model's call answered as any and a step by its command,IMPL_RUNNER_TOOL_ANSWERED,impl,[CREQ_RUNNER_ENDS_A_TOOLS_STEP, CREQ_RUNNER_FAILS_A_TOOL_THAT_HAD_TO_SUCCEED, CREQ_RUNNER_FAILS_A_STEP_WITHOUT_AN_ANSWER, CREQ_RUNNER_ANSWERS_A_MODELS_CALL_AS_ANY],[DEC_MODELS_CALL_ANSWERED_AS_ANY]
                let performed = match &tool.fixed {
                    Some(fixed) => {
                        let of_a_model = made_by_a_model(&activation);
                        let apart = tool.list.is_some() && !of_a_model;
                        run_fixed(fixed, apart, environment, activation.inputs(), container).map(
                            |ran| match of_a_model {
                                true => Answer::Output(ran.as_any()),
                                false => settled(tool, project.endings_of(&tool.node_type), ran),
                            },
                        )
                    }
                    None => perform(tool.action, environment, activation.inputs(), container)
                        .map(Answer::Output),
                };
                let answer = match performed {
                    Ok(answer) => answer,
                    Err(failure) => {
                        let mut reached = Reached::here(level, outcome);
                        reached.engine = Some(failure);
                        break reached;
                    }
                };
                let held = kept.latest.clone();
                outcome = supply_scripted(
                    project.definition(),
                    &behaviours,
                    self.models.roster(),
                    &held,
                    &instance,
                    answer.supply(),
                    project.limits(),
                    |record| kept.keep(record),
                )
                .await
                .map(|(outcome, _)| outcome);
                continue;
            }
            let Some(invoked) = project.invoking(activation.node_type()) else {
                break Reached::here(level, outcome);
            };
            return Halted::Invoking(activation, invoked);
        };
        Halted::Stopped(reached)
    }

    /// The step `step` of the run of `level` begun as a run of the workflow `invoked`, `deep` runs
    /// below the one asked for: started, or where it has a record resumed or answered with `below`.
    /// Where no record of it can be kept, the step failed for the whole run.
    // @A step begun as a run of the workflow that performs it,IMPL_RUNNER_INVOKE,impl,[CREQ_RUNNER_PERFORMS_INVOKED, CREQ_RUNNER_INVOKED_RECORD, CREQ_RUNNER_RESUMES_INVOKED, CREQ_RUNNER_HANDS_ON_THE_BUDGET, CREQ_RUNNER_CARRIES_PARTS, CREQ_RUNNER_FAILS_A_STEP_WITHOUT_A_RECORD],[DEC_WORKFLOW_PERFORMED_BY_THE_RUNNER, DEC_PARTS_ACROSS_AN_INVOCATION, DEC_INVOKED_RECORD_BESIDE_ITS_STEP, DEC_ONE_BUDGET_OR_NONE_FOR_AN_INVOCATION, DEC_NESTING_ENDS_WHERE_NO_RECORD_FITS]
    async fn begin<'b>(
        &self,
        level: Level<'p, '_>,
        step: Activation,
        invoked: &'p Invoked,
        deep: usize,
        below: Option<Below<'b>>,
        told: Told,
    ) -> Result<Begun<'p, 'b>, Refusal> {
        let project = self.projects.of(invoked);
        let definition = project.definition();
        let behaviours = project.behaviours();
        let file = format!("{}-{}.toml", step.number(), step.instance());
        let folder = invoked_folder(level.record);
        let record = folder.join(&file);
        let place = format!(
            "{}/{file}",
            folder
                .file_name()
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or_default()
        );
        let left = level
            .budget
            .map(|budget| budget.saturating_sub(step.number()));
        let budget = left.map(|left| project.budget().map_or(left, |own| own.min(left)));
        let mut next = None;

        let (kept, outcome) = if record.exists() {
            let (keeper, text) = RecordKeeper::resume(&record).map_err(Refusal::Record)?;
            let mut kept = Kept::invoked(keeper, told);
            kept.latest = text.clone();
            let outcome = match below {
                Some(Below {
                    path: [instance],
                    text: answer,
                    route,
                }) => answer_scripted(
                    definition,
                    &behaviours,
                    self.models.roster(),
                    &text,
                    instance,
                    answer,
                    route,
                    project.limits(),
                    |record| kept.keep(record),
                )
                .await
                .map(|(outcome, _)| outcome),
                Some(Below {
                    path: [_, rest @ ..],
                    text: answer,
                    route,
                }) => {
                    next = Some(Below {
                        path: rest,
                        text: answer,
                        route,
                    });
                    awaited_step(definition, &text)
                }
                _ => resume_scripted(
                    definition,
                    &behaviours,
                    self.models.roster(),
                    &text,
                    project.limits(),
                    |record| kept.keep(record),
                )
                .await
                .map(|(outcome, _)| outcome),
            };
            (kept, outcome)
        } else {
            let mut source = IdSource::new();
            // The step's input `input` made anew; one of another type than `declared`, which
            // is a step's failure, as its text of that type.
            let mut given = |input: &str, declared: &ContextType| {
                let mut inputs = step.inputs().iter();
                let (_, context) = inputs.find(|(given, _)| given == input)?;
                let anew = if context.declared_type() == declared {
                    context.made_anew(&mut source)
                } else {
                    Context::text(&mut source, declared.clone(), &*context.render())
                };
                Some(anew.expect("a new source has identifiers to issue"))
            };
            let mut supplied = Arguments::new();
            for (parameter, instance, filled) in invoked.fills() {
                let input = declared(definition, instance, filled)
                    .and_then(|declared| given(parameter, declared));
                if let Some(context) = input {
                    supplied = supplied.supply(instance, filled, context);
                }
            }
            // @An invoked run given each global it needs from the run invoking it,IMPL_RUNNER_HANDS_ON_GLOBALS,impl,[CREQ_RUNNER_HANDS_ON_GLOBALS],[DEC_GLOBAL_HANDED_ON_BY_THE_INVOKING_RUN, DEC_PARTS_ACROSS_AN_INVOCATION]
            for read in definition.globals_needed() {
                if let Some(context) = given(read.context_type.as_str(), &read.context_type) {
                    supplied = supplied.supply_global(context);
                }
            }
            // A folder that cannot be made is told by the keeper, which finds none.
            let _ = std::fs::create_dir_all(&folder);
            let keeper = match RecordKeeper::new_run(&record) {
                Ok(keeper) => keeper,
                Err(refusal) => {
                    let reason = format!(
                        "the workflow {} was not started: its record {place}, nested {deep} deep, cannot be kept: {}",
                        self.named(invoked),
                        refusal.why()
                    );
                    return Ok(Begun::Settled(Performed::Settled {
                        instance: step.instance().to_owned(),
                        activations: 0,
                        place,
                        came_out: Came::FailedForTheRun(reason),
                        unkept: None,
                    }));
                }
            };
            let mut kept = Kept::invoked(keeper, told);
            let outcome = run_scripted(
                definition,
                &behaviours,
                self.models.roster(),
                supplied,
                &mut source,
                budget,
                project.limits(),
                |record| kept.keep(record),
            )
            .await;
            (kept, outcome)
        };

        let run = Nested {
            step,
            invoked,
            project,
            record,
            place,
            left,
            budget,
            kept,
            below: Under::default(),
        };
        Ok(Begun::Run(Box::new(run), outcome, next))
    }

    /// How the step `run` performs came out, `run` having stopped as `reached`: its containers
    /// released where it ended, and its record file let go.
    // @An invoked run's ending settled as the step it performed,IMPL_RUNNER_INVOKED_ENDED,impl,[CREQ_RUNNER_SETTLES_INVOKED_ENDING, CREQ_RUNNER_RELEASES_INVOKED, CREQ_RUNNER_HANDS_ON_THE_BUDGET],[DEC_INVOKED_ENDING_SETTLES_THE_STEP, DEC_INVOKED_RUN_IN_CONTAINERS_OF_ITS_OWN]
    fn end<C: Container>(
        &self,
        run: Nested<'p>,
        reached: Reached<'p>,
        prepared: Option<&mut Prepared<C>>,
    ) -> Performed<'p> {
        let Nested {
            step,
            invoked,
            project,
            record,
            place,
            left,
            budget,
            kept,
            below,
        } = run;
        let instance = step.instance().to_owned();
        let own_smaller = |left: usize| project.budget().is_some_and(|own| own < left);
        // @An invoked run's containers kept while it awaits and released once it ends,IMPL_RUNNER_RELEASES_ENDED,impl,[CREQ_RUNNER_RELEASES_INVOKED, CREQ_RUNNER_KEEPS_AN_AWAITING_INVOKED_RUN],[DEC_INVOKED_RUN_IN_CONTAINERS_OF_ITS_OWN, DEC_PERSON_ANSWERED_FROM_STANDARD_INPUT]
        if let Some(prepared) = prepared
            && matches!(reached.outcome, Ok(Outcome::Ended(_)))
        {
            prepared.container.release(&record);
        }
        let unkept = kept.keeper.release().or(reached.unkept).or(below.unkept);
        let manifest = self.named(invoked);
        let ending = match reached.outcome {
            Ok(Outcome::Ended(ending)) => ending,
            // @A step failed for handing in no list where its workflow takes one,IMPL_RUNNER_NO_LIST_HANDED_IN,impl,[CREQ_RUNNER_FAILS_A_STEP_HANDING_NO_LIST],[DEC_ARGUMENT_TAKEN_PART_BY_PART]
            Err(ScriptedRefusal::Start(refusal)) if of_no_list(&refusal) => {
                return Performed::Settled {
                    instance,
                    activations: 0,
                    place,
                    came_out: Came::Failed(format!(
                        "the workflow {manifest} was not started: {refusal}"
                    )),
                    unkept,
                };
            }
            outcome => {
                let mut path = reached.path;
                path.insert(0, instance);
                return Performed::Stopped(Reached {
                    outcome,
                    unkept,
                    path,
                    ..reached
                });
            }
        };
        let failed = matches!(ending, RunEnding::NodeFailed { .. });
        // What a router's branch gave back; one of another type than the step declares, which
        // is a step's failure, as its text of that type.
        let as_declared = |result: Context| match step.output() {
            Some(declared) if result.declared_type() != declared => {
                Context::text(&mut IdSource::new(), declared.clone(), &*result.render())
                    .expect("a new source has identifiers to issue")
            }
            _ => result,
        };
        let came_out = match ending {
            RunEnding::Completed(result) => Came::Made(result, None),
            // @An invoked run's ending passed on as its step's,IMPL_RUNNER_PASSES_THE_ENDING,impl,[CREQ_RUNNER_PASSES_THE_INVOKED_ENDING],[DEC_ENDING_A_BRANCH_OF_ITS_INSTANCE]
            RunEnding::CompletedAt { ending, result } => {
                Came::Made(as_declared(result), Some(ending))
            }
            // @An invoked run's failure that is the whole run's settled as the run's,IMPL_RUNNER_RUNS_FAILURE_CROSSES,impl,[CREQ_RUNNER_RUNS_FAILURE_CROSSES],[DEC_ITEM_FAILURE_IS_ITS_OWN]
            RunEnding::NodeFailed { instance, failure } => {
                // @A failure passed up through runs of one workflow told once of it,IMPL_RUNNER_FAILURE_TOLD_ONCE,impl,[CREQ_RUNNER_SETTLES_INVOKED_ENDING],[DEC_NESTED_FAILURE_TOLD_ONCE]
                let ended =
                    format!("the workflow {manifest} ended with the node {instance} failed: ");
                let mut reason = failure.to_string();
                if !reason.contains(&ended) {
                    reason.insert_str(0, &ended);
                }
                if failure.is_the_runs() {
                    Came::FailedForTheRun(reason)
                } else {
                    Came::Failed(reason)
                }
            }
            RunEnding::Quiescent { waiting } => Came::Failed(format!(
                "the workflow {manifest} could make no further progress; nothing came from {}",
                waiting.join(", ")
            )),
            RunEnding::BudgetExceeded { budget: own } if left.is_some_and(own_smaller) => {
                Came::Failed(format!(
                    "the workflow {manifest} stopped at its own budget of {own} activations"
                ))
            }
            RunEnding::BudgetExceeded { .. } => Came::OverBudget,
        };
        // A run ended any other way handed over a record after all it spent.
        let spent = if failed {
            spent_by(project, &kept.latest, below.spent)
        } else {
            spent_in(&kept.latest).ok()
        };
        Performed::Settled {
            instance,
            activations: spent.unwrap_or(budget.unwrap_or(0)),
            place,
            came_out,
            unkept,
        }
    }

    /// The workflow `invoked` as a failure names it.
    fn named(&self, invoked: &Invoked) -> String {
        let manifest = from_folder(invoked.path(), self.projects.folder());
        manifest.display().to_string()
    }
}

/// The activations a run of `project` that failed, `record` being its latest record, spent as a
/// resume would count them: up to the activation in progress when it stopped and, where a workflow
/// performed that one, the `inside` its run spent.
// @What a stopped run spent counted as a resume would,IMPL_RUNNER_SPENT_BY,impl,[CREQ_RUNNER_HANDS_ON_THE_BUDGET],[DEC_ONE_BUDGET_OR_NONE_FOR_AN_INVOCATION]
fn spent_by(project: &Project, record: &str, inside: usize) -> Option<usize> {
    let Ok(Outcome::Awaiting(activation)) = awaited_step(project.definition(), record) else {
        return spent_in(record).ok();
    };
    let invoked = project.invoking(activation.node_type()).is_some();
    Some(activation.number() + if invoked { inside } else { 0 })
}

/// Whether `activation` performs a call a model made, rather than an instance's own step or a
/// call its script made.
// @A script's call come out as a step and a model's as any,IMPL_RUNNER_MADE_BY_A_MODEL,impl,[CREQ_RUNNER_ANSWERS_A_MODELS_CALL_AS_ANY, CREQ_RUNNER_SETTLES_A_SCRIPTS_CALL_AS_A_STEP],[DEC_MODELS_CALL_ANSWERED_AS_ANY, DEC_SCRIPT_CALL_IS_AN_ACTIVATION]
fn made_by_a_model(activation: &Activation) -> bool {
    activation.call().is_some() && !activation.called_by_script()
}

/// Whether `refusal` is of arguments alone that are no list where a parameter is taken part by part.
fn of_no_list(refusal: &StartRefusal) -> bool {
    let StartRefusal::Signature(faults) = refusal else {
        return false;
    };
    let mut faults = faults.iter();
    faults.all(|fault| matches!(fault, SignatureFault::ArgumentNotAList { .. }))
}

/// The folder the records of the runs a run invokes are kept in: its record
/// file's name with `.invoked` added, beside it.
fn invoked_folder(record: &Path) -> PathBuf {
    let mut name = record.as_os_str().to_owned();
    name.push(".invoked");
    PathBuf::from(name)
}

/// The resolved `file` as a path from the resolved `folder`, a `..` for each
/// of `folder`'s folders it lies outside; `file` itself where they share no root.
// @An invoked workflow named by its file from the first manifest's folder,IMPL_RUNNER_NAMED_FROM_THE_FIRST,impl,[CREQ_RUNNER_SETTLES_INVOKED_ENDING],[DEC_INVOKED_NAMED_BY_ITS_FILE]
pub fn from_folder(file: &Path, folder: &Path) -> PathBuf {
    let file: Vec<Component> = file.components().collect();
    let folder: Vec<Component> = folder.components().collect();
    let shared = file.iter().zip(&folder).take_while(|(a, b)| a == b).count();
    if shared == 0 {
        return file.iter().collect();
    }
    let mut path: PathBuf = folder[shared..]
        .iter()
        .map(|_| Component::ParentDir)
        .collect();
    path.extend(&file[shared..]);
    path
}

impl Tree<'_> {
    /// The path of the step the run of `level`, whose record is `record`, awaits, into each invoked
    /// run that has a record, with the node type of the tool whose command that step goes on from,
    /// if it does. Empty when it awaits nothing. Found without running anything.
    fn awaited_path(
        &self,
        level: Level<'_, '_>,
        record: &str,
    ) -> Result<(Vec<String>, Option<String>), Refusal> {
        let mut path = Vec::new();
        let (mut project, mut file, mut text) =
            (level.project, level.record.to_owned(), record.to_owned());
        loop {
            let Ok(Outcome::Awaiting(activation)) = awaited_step(project.definition(), &text)
            else {
                return Ok((path, None));
            };
            path.push(activation.instance().to_owned());
            let goes_on = project
                .tool(activation.node_type())
                .filter(|_| !made_by_a_model(&activation))
                .filter(|tool| by_its_command(tool, project.endings_of(&tool.node_type)))
                .map(|tool| tool.node_type.clone());
            let Some(invoked) = project.invoking(activation.node_type()) else {
                return Ok((path, goes_on));
            };
            let name = format!("{}-{}.toml", activation.number(), activation.instance());
            file = invoked_folder(&file).join(name);
            if !file.exists() {
                return Ok((path, goes_on));
            }
            text = crate::text::read_text(&file, &file.display().to_string())
                .map_err(|fault| Refusal::Project(ProjectFault::File(fault)))?;
            project = self.projects.of(invoked);
        }
    }
}

/// The step the run `record` is a record of awaits, found without running
/// anything, as the scripted run would hand it back.
fn awaited_step(definition: &WorkflowDefinition, record: &str) -> Result<Outcome, ScriptedRefusal> {
    let (mut run, mut source) = agconflo_core::Run::<ScriptFailure>::resume(definition, record)
        .map_err(ScriptedRefusal::Resume)?;
    loop {
        match run.step() {
            Step::Activate(activation) => return Ok(Outcome::Awaiting(activation)),
            Step::Ended(ending) => return Ok(Outcome::Ended(ending)),
            // @The gatherings due made before the awaited step is named,IMPL_RUNNER_GATHERS_FIRST,impl,[CREQ_RUNNER_GATHERS_BEFORE_THE_AWAITED],[DEC_GATHERING_COMPOSED_BY_THE_CALLER]
            Step::Gather(instance) => {
                if run.gather(&mut source).is_err() {
                    return Ok(Outcome::Ended(RunEnding::NodeFailed {
                        instance,
                        failure: ScriptFailure::SourceExhausted(agconflo_core::SourceExhausted),
                    }));
                }
            }
        }
    }
}

/// Every list the run whose record `text` is, kept at `record`, and the runs it invoked took
/// short: its own first, then each invoked run's in the order it was invoked, by its path.
fn taken_short(record: &Path, text: &str) -> Vec<ShortList> {
    let mut short = Vec::new();
    // The runs not looked into yet, the next one last, each with the path of instances to it.
    let mut left = vec![(String::new(), record.to_owned(), Some(text.to_owned()))];
    while let Some((path, record, text)) = left.pop() {
        let text = text.unwrap_or_else(|| std::fs::read_to_string(&record).unwrap_or_default());
        let own = short_lists_in(&text).unwrap_or_default();
        short.extend(own.into_iter().map(|list| ShortList {
            instance: format!("{path}{}", list.instance),
            ..list
        }));
        let folder = std::fs::read_dir(invoked_folder(&record));
        let mut invoked: Vec<(usize, String, PathBuf)> = folder
            .into_iter()
            .flatten()
            .filter_map(|entry| {
                let path = entry.ok()?.path();
                let name = path.file_name()?.to_str()?.strip_suffix(".toml")?;
                let (number, instance) = name.split_once('-')?;
                Some((number.parse().ok()?, instance.to_owned(), path.clone()))
            })
            .collect();
        invoked.sort();
        let invoked = invoked.into_iter().rev();
        left.extend(invoked.map(|(_, instance, file)| (format!("{path}{instance}/"), file, None)));
    }
    short
}

/// How the run of `tree` kept at `record` stopped, with which record `kept`'s file holds when not
/// the latest, the engine's failure an awaited tool step was left for, the path to a step awaited
/// inside a run it invoked, and the lists taken short, where a workflow of `tree` names a most.
fn stopped(
    tree: &Tree<'_>,
    record: &Path,
    kept: &Kept,
    reached: Result<Reached<'_>, Refusal>,
) -> Result<Stopped, Refusal> {
    let unkept = kept.keeper.unkept();
    let reached = reached?;
    let unkept = unkept.or(reached.unkept);
    let outcome = reached.outcome.map_err(Refusal::Run)?;
    let routes = match &outcome {
        Outcome::Awaiting(activation) => routes_from(reached.awaiting_in, activation),
        Outcome::Ended(_) | Outcome::Paused(_) => None,
    };
    if matches!(outcome, Outcome::Paused(_)) {
        kept.told.pause.clear();
    }
    let default = match (&outcome, &routes, &reached.engine) {
        (Outcome::Awaiting(activation), Some(_), None) => {
            default_of(reached.awaiting_in, activation)
        }
        _ => None,
    };
    // @Lists taken short read from the records once a run stops,IMPL_RUNNER_SHORT_LISTS,impl,[CREQ_RUNNER_TELLS_LISTS_TAKEN_SHORT],[DEC_SHORT_LIST_TOLD_WHERE_THE_RUN_STOPS]
    let names_a_most = |project: &Project| {
        let mut instances = project.definition().instances.iter();
        instances.any(|own| own.bindings.iter().any(|binding| binding.most.is_some()))
    };
    let short = if tree.projects.each().any(names_a_most) {
        taken_short(record, &kept.latest)
    } else {
        Vec::new()
    };
    Ok(Stopped {
        outcome,
        unkept,
        engine: reached.engine,
        routes,
        path: reached.path,
        default,
        defaults_taken: Vec::new(),
        short,
    })
}

/// Why an instance's default can never be taken.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DefaultFault {
    /// The default names no branch of its instance.
    NoSuchBranch {
        /// The instance.
        instance: String,
        /// The branch it names.
        default: String,
    },
    /// The instance is no router a person answers.
    NoPersonRoutes {
        /// The instance.
        instance: String,
    },
}

impl fmt::Display for DefaultFault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoSuchBranch { instance, default } => write!(
                f,
                "the instance '{instance}' takes '{default}' where nobody answers, which is none of its branches"
            ),
            Self::NoPersonRoutes { instance } => write!(
                f,
                "the instance '{instance}' declares a default, which only a router a person performs takes"
            ),
        }
    }
}

/// Every default of `project`'s workflow that could never be taken: one naming no branch of its
/// instance, and one on an instance that is not a router a person performs.
// @A default that could never be taken refused by check,IMPL_RUNNER_CHECKS_DEFAULTS,impl,[CREQ_RUNNER_CHECKS_DEFAULTS],[DEC_DEFAULT_ROUTE_WHERE_NOBODY_ANSWERS]
fn faulty_defaults(project: &Project) -> Vec<DefaultFault> {
    let definition = project.definition();
    let mut faults = Vec::new();
    for instance in &definition.instances {
        let Some(default) = &instance.default else {
            continue;
        };
        let routes = definition
            .node_types
            .iter()
            .any(|declared| declared.name == instance.node_type && declared.routes());
        let person = project.persons().contains(&instance.node_type);
        if !(routes && person) {
            faults.push(DefaultFault::NoPersonRoutes {
                instance: instance.name.clone(),
            });
        } else if !instance
            .branches
            .iter()
            .any(|branch| &branch.name == default)
        {
            faults.push(DefaultFault::NoSuchBranch {
                instance: instance.name.clone(),
                default: default.clone(),
            });
        }
    }
    faults
}

/// The branch the instance of a router's awaited `activation` declares as its default, with the
/// names answering with it: its instances, or its own beside another branch naming none; `None`
/// where it declares none, or names no branch it has.
// @A router's declared default found with the instances it goes on to,IMPL_RUNNER_DEFAULT_OF,impl,[CREQ_RUNNER_TAKES_THE_DEFAULT],[DEC_DEFAULT_ROUTE_WHERE_NOBODY_ANSWERS]
fn default_of(
    definition: &WorkflowDefinition,
    activation: &Activation,
) -> Option<(String, Vec<String>)> {
    let instance = definition
        .instances
        .iter()
        .find(|instance| instance.name == activation.instance())?;
    let default = instance.default.as_ref()?;
    let branch = instance
        .branches
        .iter()
        .find(|branch| &branch.name == default)?;
    // @A default naming no instance answered by its name where another names none too,IMPL_RUNNER_DEFAULT_BY_NAME,impl,[CREQ_RUNNER_TAKES_A_DEFAULT_BY_NAME],[DEC_BRANCH_TAKEN_BY_ITS_NAME]
    let naming_none = |branches: &[agconflo_core::Branch]| {
        let none = branches.iter().filter(|own| own.instances.is_empty());
        none.count()
    };
    let names = if branch.instances.is_empty() && naming_none(&instance.branches) > 1 {
        vec![default.clone()]
    } else {
        branch.instances.clone()
    };
    Some((default.clone(), names))
}

/// `stopped`, or where it awaits a person's router declaring a default, where the run stops once
/// that step, and each such step after it, is answered with its default through `live`.
// @Each awaited default taken in a run not answering from standard input,IMPL_RUNNER_DEFAULTS_TAKEN,impl,[CREQ_RUNNER_TAKES_THE_DEFAULT, CREQ_RUNNER_TELLS_THE_DEFAULTS_TAKEN],[DEC_DEFAULT_ROUTE_WHERE_NOBODY_ANSWERS]
async fn defaulted<C: Container>(
    mut stopped: Stopped,
    live: &mut Live<C>,
) -> Result<Stopped, Refusal> {
    let mut taken = Vec::new();
    while let (Outcome::Awaiting(activation), Some((branch, route))) =
        (&stopped.outcome, stopped.default.clone())
    {
        let path: Vec<String> = stopped
            .path
            .iter()
            .cloned()
            .chain(std::iter::once(activation.instance().to_owned()))
            .collect();
        let path = path.join("/");
        stopped = live.answer(&path, None, Some(&route)).await?;
        taken.push((path, branch));
    }
    stopped.defaults_taken = taken;
    Ok(stopped)
}

/// For a router's own activation, every instance an edge out of it enters, in
/// the definition's order and each once, then each branch of it naming none;
/// `None` for any other activation.
// @A router's choices handed back with its awaited step,IMPL_RUNNER_TELLS_ROUTES,impl,[CREQ_RUNNER_TELLS_ROUTES, CREQ_RUNNER_TELLS_BRANCHES_NAMING_NONE],[DEC_PERSON_ROUTE_IS_THE_ANSWER, DEC_BRANCH_TAKEN_BY_ITS_NAME]
fn routes_from(definition: &WorkflowDefinition, activation: &Activation) -> Option<Vec<String>> {
    let routes = activation.call().is_none()
        && definition
            .node_types
            .iter()
            .any(|declared| declared.name == activation.node_type() && declared.routes());
    routes.then(|| {
        let instances = definition.instances.iter();
        let own = instances
            .clone()
            .find(|instance| instance.name == activation.instance());
        let naming_none = own
            .map_or(&[][..], |instance| instance.branches.as_slice())
            .iter()
            .filter(|branch| branch.instances.is_empty())
            .map(|branch| branch.name.clone());
        instances
            .filter(|consumer| consumer.reads_from(activation.instance()))
            .map(|consumer| consumer.name.clone())
            .chain(naming_none)
            .collect()
    })
}

// --- tests -------------------------------------------------------------------
// Bare functions named after their test cases.

#[cfg(test)]
use crate::testing::{Scratch, Stub};
#[cfg(test)]
use proptest::prelude::*;

/// Every node type the tests' workflows use: one taking a brief, and five
/// types taking what came before - one asking a model, one adding to it, one a
/// person performs, one whose script fails, and a router naming nothing.
#[cfg(test)]
const TYPES: &str = "[types.begin]\nrequired = { brief = \"note\" }\noutput = \"note\"\n\n[types.ask]\nrequired = { before = \"note\" }\noutput = \"note\"\n\n[types.add]\nrequired = { before = \"note\" }\noutput = \"note\"\n\n[types.review]\nrequired = { before = \"note\" }\noutput = \"note\"\n\n[types.broken]\nrequired = { before = \"note\" }\noutput = \"note\"\n\n[types.stop]\nrequired = { before = \"note\" }\nroutes = true\n";

/// The scripts, by file.
#[cfg(test)]
const SCRIPTS: [(&str, &str); 5] = [
    (
        "begin.lua",
        "local given, host = ...\nreturn host.text(host.output, given.brief:render() .. '+a')\n",
    ),
    (
        "ask.lua",
        "local given, host = ...\nlocal answer = host.complete('helping', given.before)\nreturn host.text(host.output, answer:render() .. '+b')\n",
    ),
    (
        "add.lua",
        "local given, host = ...\nreturn host.text(host.output, given.before:render() .. '+c')\n",
    ),
    ("broken.lua", "error('broke here')\n"),
    ("stop.lua", "local given, host = ...\nhost.route({})\n"),
];

/// A project in `scratch`: `first` begins, `second` is of `middle`, `third`
/// adds; a person performs `review`; the budget is `budget`. Returns the
/// manifest's path.
#[cfg(test)]
fn project(scratch: &Scratch, middle: &str, budget: usize) -> std::path::PathBuf {
    scratch.write("types.toml", TYPES);
    for (file, text) in SCRIPTS {
        scratch.write(file, text);
    }
    scratch.write(
        "flow.toml",
        format!(
            "name = \"chain\"\noutput = \"third\"\n\n[instances.first]\nnode_type = \"begin\"\n\n[instances.second]\nnode_type = \"{middle}\"\nbindings = {{ before = \"first\" }}\n\n[instances.third]\nnode_type = \"add\"\nbindings = {{ before = \"second\" }}\n"
        ),
    );
    scratch.write(
        "manifest.toml",
        format!(
            "workflow = \"flow.toml\"\ntypes = [\"types.toml\"]\nbudget = {budget}\npersons = [\"review\"]\n\n[scripts]\nbegin = \"begin.lua\"\nask = \"ask.lua\"\nadd = \"add.lua\"\nbroken = \"broken.lua\"\nstop = \"stop.lua\"\n"
        ),
    )
}

/// A model mapping in `scratch` whose one role has no price, so that a run is
/// held to its manifest's budget.
#[cfg(test)]
fn unpriced(scratch: &Scratch) -> std::path::PathBuf {
    scratch.write(
        "unpriced.toml",
        "[models]\nunpriced = \"openai::m\"\n[roles]\nunpriced = [\"unpriced\"]\n",
    )
}

/// A model mapping in `scratch` sending `helping` to `stub`, written as `file`.
#[cfg(test)]
fn models(scratch: &Scratch, file: &str, stub: &Stub) -> std::path::PathBuf {
    scratch.write(
        file,
        format!(
            "[models]\nhelping = {{ model = \"openai::helper\", endpoint = \"{}\" }}\n[roles]\nhelping = [\"helping\"]\n",
            stub.base
        ),
    )
}

/// The brief `text` for the first instance.
#[cfg(test)]
fn brief(text: &str) -> Vec<Argument> {
    vec![Argument::Parameter {
        instance: "first".to_owned(),
        parameter: "brief".to_owned(),
        text: text.to_owned(),
    }]
}

/// A runtime for one test's run, on the test's own thread.
#[cfg(test)]
fn runtime() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("a runtime")
}

/// `run`, dropped once `stub` has been sent a request: a run interrupted while
/// a model is asked.
#[cfg(test)]
async fn interrupted(
    run: impl std::future::Future<Output = Result<Stopped, Refusal>>,
    stub: &Stub,
) {
    tokio::select! {
        stopped = run => panic!("expected the run to wait on the model, got {stopped:?}"),
        () = async {
            while stub.requests().is_empty() {
                tokio::time::sleep(std::time::Duration::from_millis(5)).await;
            }
        } => {}
    }
}

/// The rendering a run completed with, or a panic naming how it stopped.
#[cfg(test)]
fn completed(stopped: Result<Stopped, Refusal>) -> String {
    match stopped {
        Ok(Stopped {
            outcome: Outcome::Ended(RunEnding::Completed(result)),
            unkept: None,
            engine: None,
            routes: _,
            path: _,
            default: _,
            defaults_taken: _,
            short: _,
        }) => result.render().into_owned(),
        other => panic!("expected the run to complete with its record kept, got {other:?}"),
    }
}

#[cfg(test)]
#[test]
fn runs_to_completion() {
    let scratch = Scratch::new("runs_to_completion");
    let manifest = project(&scratch, "ask", 5);
    let holding = Stub::holding();
    let sources = Sources {
        manifest: &manifest,
        models: Some(&models(&scratch, "holding.toml", &holding)),
        grants: None,
    };
    let record = scratch.path("interrupted.toml");

    // While the model is asked, the file already holds the record after the
    // first output.
    runtime().block_on(interrupted(start(sources, &record, &brief("x")), &holding));
    let kept = std::fs::read_to_string(&record).expect("a record kept before the model answered");
    assert!(kept.contains("x+a"), "{kept}");

    let answering = Stub::answering("M");
    let answered = models(&scratch, "answering.toml", &answering);
    let sources = Sources {
        manifest: &manifest,
        models: Some(&answered),
        grants: None,
    };
    let record = scratch.path("run.toml");
    assert_eq!(
        completed(runtime().block_on(start(sources, &record, &brief("x")))),
        "M+b+c"
    );

    // The file holds the last record: resumed, it hands the same ending back.
    assert_eq!(
        completed(runtime().block_on(resume(sources, &record))),
        "M+b+c"
    );
    assert_eq!(answering.requests().len(), 1);

    match runtime().block_on(start(sources, &record, &brief("x"))) {
        Err(Refusal::Record(KeeperRefusal::Exists { .. })) => {}
        other => panic!("expected the existing record refused, got {other:?}"),
    }
    assert_eq!(answering.requests().len(), 1);
}

#[cfg(test)]
#[test]
fn recorded_spend_counted() {
    let scratch = Scratch::new("recorded_spend_counted");
    let manifest = project(&scratch, "ask", 5);
    let answering = Stub::answering("M");
    // One token each way at a million for a million: two for the one call.
    let priced = |file: &str, price: &str| {
        let text = format!(
            "spend = 100\n\n[models]\nhelping = {{ model = \"openai::helper\", endpoint = \"{}\", price = {{ {price} }} }}\n[roles]\nhelping = [\"helping\"]\n",
            answering.base
        );
        read_models(&scratch.write(file, text), environment).expect("the mapping reads")
    };
    let mapping = scratch.write(
        "paid.toml",
        format!(
            "spend = 100\n\n[models]\nhelping = {{ model = \"openai::helper\", endpoint = \"{}\", price = {{ input = 1000000, output = 1000000 }} }}\n[roles]\nhelping = [\"helping\"]\n",
            answering.base
        ),
    );
    let sources = Sources {
        manifest: &manifest,
        models: Some(&mapping),
        grants: None,
    };
    let record = scratch.path("run.toml");
    assert_eq!(
        completed(runtime().block_on(start(sources, &record, &brief("x")))),
        "M+b+c"
    );
    let text = std::fs::read_to_string(&record).expect("the record");

    let paid = priced("again.toml", "input = 1000000, output = 1000000");
    counted(&paid, &text).expect("defined");
    assert_eq!(paid.roster().spent(), 2.0);

    let dearer = priced("dearer.toml", "input = 3000000, output = 0");
    counted(&dearer, &text).expect("defined");
    assert_eq!(
        dearer.roster().spent(),
        3.0,
        "at the prices of the mapping given"
    );

    let free = priced("free.toml", "input = 0, output = 0");
    counted(&free, &text).expect("defined");
    assert_eq!(free.roster().spent(), 0.0);

    // The role now prefers a free model; the record says the paid one answered.
    let behind = read_models(
        &scratch.write(
            "behind.toml",
            format!(
                "spend = 100\n\n[models]\nlocal = {{ model = \"openai::local\", endpoint = \"{0}\", price = {{ input = 0, output = 0 }} }}\nhelping = {{ model = \"openai::helper\", endpoint = \"{0}\", price = {{ input = 1000000, output = 1000000 }} }}\n[roles]\nhelping = [\"local\", \"helping\"]\n",
                answering.base
            ),
        ),
        environment,
    )
    .expect("the mapping reads");
    counted(&behind, &text).expect("defined");
    assert_eq!(
        behind.roster().spent(),
        2.0,
        "at the price of the model that answered"
    );

    counted(&paid, "not a record").expect("nothing to refuse");
    assert_eq!(
        paid.roster().spent(),
        2.0,
        "an unreadable record adds nothing"
    );
}

#[cfg(test)]
#[test]
fn resumed_run_counts_its_spend() {
    let scratch = Scratch::new("resumed_run_counts_its_spend");
    let manifest = project(&scratch, "ask", 10);
    scratch.write(
        "flow.toml",
        "name = \"chain\"\noutput = \"third\"\n\n[instances.first]\nnode_type = \"begin\"\n\n[instances.second]\nnode_type = \"ask\"\nbindings = { before = \"first\" }\n\n[instances.third]\nnode_type = \"ask\"\nbindings = { before = \"second\" }\n",
    );
    // One token each way at a million for a million: two for each call.
    let mapping = |file: &str, stub: &Stub, spend: u32| {
        scratch.write(
            file,
            format!(
                "spend = {spend}\n\n[models]\nhelping = {{ model = \"openai::helper\", endpoint = \"{}\", price = {{ input = 1000000, output = 1000000 }} }}\n[roles]\nhelping = [\"helping\"]\n",
                stub.base
            ),
        )
    };
    // Interrupted while the second call is held: the record holds the first.
    let interrupt = |record: &std::path::Path| {
        let once = Stub::answering_then_holding("M", 1);
        let mapping = mapping("start.toml", &once, 100);
        let sources = Sources {
            manifest: &manifest,
            models: Some(&mapping),
            grants: None,
        };
        let arguments = brief("x");
        runtime().block_on(async {
            tokio::select! {
                stopped = start(sources, record, &arguments) => panic!("expected the run held, got {stopped:?}"),
                () = async {
                    while once.requests().len() < 2 {
                        tokio::time::sleep(std::time::Duration::from_millis(5)).await;
                    }
                } => {}
            }
        });
    };
    let answering = Stub::answering("M");
    let resumed = |record: &std::path::Path, spend: u32| {
        let mapping = mapping("resume.toml", &answering, spend);
        let sources = Sources {
            manifest: &manifest,
            models: Some(&mapping),
            grants: None,
        };
        format!("{:?}", runtime().block_on(resume(sources, record)))
    };

    let spent = scratch.path("spent.toml");
    interrupt(&spent);
    let stopped = resumed(&spent, 2);
    assert!(stopped.contains("SpendLimit"), "{stopped}");
    assert!(
        answering.requests().is_empty(),
        "the record's 2 spent the limit"
    );

    let room = scratch.path("room.toml");
    interrupt(&room);
    let stopped = resumed(&room, 3);
    assert!(stopped.contains("Completed"), "{stopped}");
    assert_eq!(answering.requests().len(), 1);
}

#[cfg(test)]
#[test]
fn answered_run_counts_its_spend() {
    let scratch = Scratch::new("answered_run_counts_its_spend");
    let manifest = project(&scratch, "ask", 10);
    scratch.write(
        "flow.toml",
        "name = \"chain\"\noutput = \"fourth\"\n\n[instances.first]\nnode_type = \"begin\"\n\n[instances.second]\nnode_type = \"ask\"\nbindings = { before = \"first\" }\n\n[instances.third]\nnode_type = \"review\"\nbindings = { before = \"second\" }\n\n[instances.fourth]\nnode_type = \"ask\"\nbindings = { before = \"third\" }\n",
    );
    let answering = Stub::answering("M");
    // One token each way at a million for a million: two for each call.
    let mapping = |file: &str, spend: u32| {
        scratch.write(
            file,
            format!(
                "spend = {spend}\n\n[models]\nhelping = {{ model = \"openai::helper\", endpoint = \"{}\", price = {{ input = 1000000, output = 1000000 }} }}\n[roles]\nhelping = [\"helping\"]\n",
                answering.base
            ),
        )
    };
    let started = |record: &std::path::Path| {
        let mapping = mapping("start.toml", 100);
        let sources = Sources {
            manifest: &manifest,
            models: Some(&mapping),
            grants: None,
        };
        awaiting(runtime().block_on(start(sources, record, &brief("x"))));
    };
    let answered = |record: &std::path::Path, spend: u32| {
        let mapping = mapping("answer.toml", spend);
        let sources = Sources {
            manifest: &manifest,
            models: Some(&mapping),
            grants: None,
        };
        format!(
            "{:?}",
            runtime().block_on(answer(sources, record, "third", Some("fine"), None))
        )
    };

    let spent = scratch.path("spent.toml");
    started(&spent);
    assert_eq!(answering.requests().len(), 1);
    let stopped = answered(&spent, 2);
    assert!(stopped.contains("SpendLimit"), "{stopped}");
    assert_eq!(
        answering.requests().len(),
        1,
        "the record's 2 spent the limit"
    );

    let room = scratch.path("room.toml");
    started(&room);
    let stopped = answered(&room, 3);
    assert!(stopped.contains("Completed"), "{stopped}");
    assert_eq!(answering.requests().len(), 3);
}

#[cfg(test)]
#[test]
fn unknown_recorded_model_refused() {
    let scratch = Scratch::new("unknown_recorded_model_refused");
    let manifest = project(&scratch, "ask", 10);
    scratch.write(
        "flow.toml",
        "name = \"chain\"\noutput = \"fourth\"\n\n[instances.first]\nnode_type = \"begin\"\n\n[instances.second]\nnode_type = \"ask\"\nbindings = { before = \"first\" }\n\n[instances.third]\nnode_type = \"review\"\nbindings = { before = \"second\" }\n\n[instances.fourth]\nnode_type = \"ask\"\nbindings = { before = \"third\" }\n",
    );
    let answering = Stub::answering("M");
    let mapping = |file: &str, model: &str| {
        scratch.write(
            file,
            format!(
                "spend = 100\n\n[models]\n{model} = {{ model = \"openai::helper\", endpoint = \"{}\", price = {{ input = 1000000, output = 1000000 }} }}\n[roles]\nhelping = [\"{model}\"]\n",
                answering.base
            ),
        )
    };
    let record = scratch.path("run.toml");
    let started = mapping("start.toml", "helping");
    let defining = Sources {
        manifest: &manifest,
        models: Some(&started),
        grants: None,
    };
    awaiting(runtime().block_on(start(defining, &record, &brief("x"))));
    let held = std::fs::read_to_string(&record).expect("the record");
    assert_eq!(answering.requests().len(), 1);

    let renamed = mapping("renamed.toml", "renamed");
    let lacking = Sources {
        manifest: &manifest,
        models: Some(&renamed),
        grants: None,
    };
    let answered = runtime().block_on(answer(lacking, &record, "third", Some("fine"), None));
    let resumed = runtime().block_on(resume(lacking, &record));
    for refused in [answered, resumed] {
        match refused {
            Err(refusal @ Refusal::UnknownModel { .. }) => assert_eq!(
                refusal.to_string(),
                "the record names the model helping, which the model mapping does not define; define it to go on with the run"
            ),
            other => panic!("expected the record's model refused, got {other:?}"),
        }
    }
    assert_eq!(answering.requests().len(), 1, "nothing sent");
    assert_eq!(
        std::fs::read_to_string(&record).expect("the record"),
        held,
        "the record left as it was"
    );

    // An exchange whose provider reported no tokens names its model all the same.
    let at = held.find(", tokens = [").expect("the tokens written");
    let end = at + held[at..].find(']').expect("closed") + 1;
    let tokenless = format!("{}{}", &held[..at], &held[end..]);
    assert!(!tokenless.contains("tokens ="), "{tokenless}");
    std::fs::write(&record, &tokenless).expect("the record written");
    match runtime().block_on(answer(lacking, &record, "third", Some("fine"), None)) {
        Err(Refusal::UnknownModel { model }) => assert_eq!(model, "helping"),
        other => panic!("expected the record's model refused without tokens, got {other:?}"),
    }

    // The mapping defining it again, the same record goes on.
    let stopped = runtime().block_on(answer(defining, &record, "third", Some("fine"), None));
    assert!(format!("{stopped:?}").contains("Completed"), "{stopped:?}");
}

#[cfg(test)]
proptest! {
    #![proptest_config(ProptestConfig::with_cases(32))]
    // @Few cases for runs that each build a model client,TRACE_RUNNER_PROPERTY_CASES,trace,[],[NOTE_RUNNER_PROPERTY_CASES]
    #[test]
    fn arguments_kept_exactly(wanted in "( |\r\n|\n|[a-z])*", extra in "( |\r\n|\n|[A-Z])*") {
        let scratch = Scratch::new("arguments_kept_exactly");
        let manifest = project(&scratch, "add", 5);
        scratch.write(
            "types.toml",
            TYPES.replace("required = { brief = \"note\" }", "required = { brief = \"note\", extra = \"other\" }"),
        );
        scratch.write(
            "begin.lua",
            "local given, host = ...\nreturn host.compose(host.output, {given.brief, given.extra}, '|')\n",
        );
        let arguments = [
            Argument::Parameter { instance: "first".to_owned(), parameter: "brief".to_owned(), text: wanted.clone() },
            Argument::Parameter { instance: "first".to_owned(), parameter: "extra".to_owned(), text: extra.clone() },
        ];
        let sources = Sources { manifest: &manifest, models: None, grants: None };

        let stopped = runtime().block_on(start(sources, &scratch.path("run.toml"), &arguments));

        prop_assert_eq!(completed(stopped), format!("{wanted}|{extra}+c+c"));
    }
}

#[cfg(test)]
#[test]
fn unknown_argument_refused() {
    let scratch = Scratch::new("unknown_argument_refused");
    let manifest = project(&scratch, "add", 5);
    let sources = Sources {
        manifest: &manifest,
        models: None,
        grants: None,
    };
    let record = scratch.path("run.toml");

    for (instance, parameter) in [("ghost", "brief"), ("first", "brif")] {
        let arguments = [Argument::Parameter {
            instance: instance.to_owned(),
            parameter: parameter.to_owned(),
            text: "x".to_owned(),
        }];
        match runtime().block_on(start(sources, &record, &arguments)) {
            Err(Refusal::Argument {
                instance: named,
                parameter: which,
            }) => assert_eq!((named.as_str(), which.as_str()), (instance, parameter)),
            other => panic!("expected {instance}.{parameter} refused, got {other:?}"),
        }
        assert!(!record.exists());
        assert!(!scratch.path("run.toml.lock").exists());
    }

    // The control: a parameter a binding fills is declared, so the runner
    // makes the context and leaves the question to the run, which refuses it
    // as no parameter of the workflow's.
    let arguments = [
        brief("x").remove(0),
        Argument::Parameter {
            instance: "second".to_owned(),
            parameter: "before".to_owned(),
            text: "given".to_owned(),
        },
    ];
    match runtime().block_on(start(sources, &scratch.path("bound.toml"), &arguments)) {
        Err(Refusal::Run(ScriptedRefusal::Start(agconflo_core::StartRefusal::Signature(
            faults,
        )))) => assert_eq!(
            faults,
            [agconflo_core::SignatureFault::ArgumentMatchesNothing {
                instance: "second".to_owned(),
                parameter: "before".to_owned(),
            }]
        ),
        other => panic!("expected the run to refuse second.before, got {other:?}"),
    }
}

#[cfg(test)]
#[test]
fn argument_for_any_instance_taken() {
    let scratch = Scratch::new("argument_for_any_instance_taken");
    let manifest = project(&scratch, "add", 5);
    // The middle instance leaves its parameter to the run, as the first does.
    scratch.write(
        "flow.toml",
        "name = \"open\"\noutput = \"third\"\n\n[instances.first]\nnode_type = \"begin\"\n\n[instances.second]\nnode_type = \"add\"\n\n[instances.third]\nnode_type = \"add\"\nbindings = { before = \"second\" }\n",
    );
    let mut arguments = brief("unused");
    arguments.push(Argument::Parameter {
        instance: "second".to_owned(),
        parameter: "before".to_owned(),
        text: "middle".to_owned(),
    });
    let sources = Sources {
        manifest: &manifest,
        models: None,
        grants: None,
    };

    let stopped = runtime().block_on(start(sources, &scratch.path("run.toml"), &arguments));

    assert_eq!(completed(stopped), "middle+c+c");
}

#[cfg(test)]
#[test]
fn resumes_an_interrupted_run() {
    let scratch = Scratch::new("resumes_an_interrupted_run");
    let manifest = project(&scratch, "ask", 5);
    let holding = Stub::holding();
    let held = models(&scratch, "holding.toml", &holding);
    let record = scratch.path("run.toml");
    let sources = Sources {
        manifest: &manifest,
        models: Some(&held),
        grants: None,
    };
    runtime().block_on(interrupted(start(sources, &record, &brief("x")), &holding));

    // Resumed against a provider that does not answer, the file is held for as
    // long as the resume waits.
    let waiting = Stub::holding();
    let sources = Sources {
        manifest: &manifest,
        models: Some(&models(&scratch, "waiting.toml", &waiting)),
        grants: None,
    };
    runtime().block_on(async {
        tokio::select! {
            stopped = resume(sources, &record) => panic!("expected the resume to wait, got {stopped:?}"),
            () = async {
                while waiting.requests().is_empty() {
                    tokio::time::sleep(std::time::Duration::from_millis(5)).await;
                }
                assert!(matches!(
                    RecordKeeper::resume(&record),
                    Err(KeeperRefusal::Held { .. })
                ));
            } => {}
        }
    });

    let answering = Stub::answering("M");
    let sources = Sources {
        manifest: &manifest,
        models: Some(&models(&scratch, "answering.toml", &answering)),
        grants: None,
    };
    assert_eq!(
        completed(runtime().block_on(resume(sources, &record))),
        "M+b+c"
    );
    let (_, last) = RecordKeeper::resume(&record).expect("the file is free");
    assert!(last.contains("M+b+c"), "{last}");
}

#[cfg(test)]
#[test]
fn answers_the_awaited_step() {
    let scratch = Scratch::new("answers_the_awaited_step");
    let manifest = project(&scratch, "review", 5);
    let sources = Sources {
        manifest: &manifest,
        models: None,
        grants: None,
    };
    let record = scratch.path("run.toml");

    match runtime().block_on(start(sources, &record, &brief("x"))) {
        Ok(Stopped {
            outcome: Outcome::Awaiting(activation),
            unkept: None,
            engine: None,
            routes: _,
            path: _,
            default: _,
            defaults_taken: _,
            short: _,
        }) => assert_eq!(activation.instance(), "second"),
        other => panic!("expected the run to await a person, got {other:?}"),
    }
    let awaiting = std::fs::read_to_string(&record).expect("the record");

    let text = "ok\r\nfine\n";
    assert_eq!(
        completed(runtime().block_on(answer(sources, &record, "second", Some(text), None))),
        format!("{text}+c")
    );
    assert_ne!(
        std::fs::read_to_string(&record).expect("the record"),
        awaiting
    );

    match runtime().block_on(answer(sources, &record, "second", Some(text), None)) {
        Err(Refusal::Run(ScriptedRefusal::NotAwaited { .. })) => {}
        other => panic!("expected a second answer refused, got {other:?}"),
    }
}

#[cfg(test)]
#[test]
fn answer_elsewhere_leaves_the_file() {
    let scratch = Scratch::new("answer_elsewhere_leaves_the_file");
    let manifest = project(&scratch, "review", 5);
    let sources = Sources {
        manifest: &manifest,
        models: None,
        grants: None,
    };
    let record = scratch.path("run.toml");
    runtime()
        .block_on(start(sources, &record, &brief("x")))
        .expect("the run awaits a person");
    let before = std::fs::read(&record).expect("the record");

    match runtime().block_on(answer(sources, &record, "third", Some("text"), None)) {
        Err(Refusal::Run(ScriptedRefusal::NotAwaited { .. })) => {}
        other => panic!("expected the answer refused, got {other:?}"),
    }

    assert_eq!(std::fs::read(&record).expect("the record"), before);
    RecordKeeper::resume(&record).expect("the file is free");
}

/// A chain of `first`, the two steps a person performs `second` and `third`,
/// and `fourth` adding to what they made. Returns the manifest.
#[cfg(test)]
fn two_reviews(scratch: &Scratch) -> std::path::PathBuf {
    let manifest = project(scratch, "review", 5);
    scratch.write(
        "flow.toml",
        "name = \"chain\"\noutput = \"fourth\"\n\n[instances.first]\nnode_type = \"begin\"\n\n[instances.second]\nnode_type = \"review\"\nbindings = { before = \"first\" }\n\n[instances.third]\nnode_type = \"review\"\nbindings = { before = \"second\" }\n\n[instances.fourth]\nnode_type = \"add\"\nbindings = { before = \"third\" }\n",
    );
    manifest
}

#[cfg(test)]
#[test]
fn answers_in_place() {
    let scratch = Scratch::new("answers_in_place");
    let manifest = two_reviews(&scratch);
    let record = scratch.path("run.toml");
    let held = |record: &Path| {
        matches!(
            RecordKeeper::resume(record),
            Err(KeeperRefusal::Held { .. })
        )
    };
    let kept = || std::fs::read_to_string(&record).expect("the record");

    // Handed back at the first step, its file held with it.
    let (stopped, mut live) = runtime()
        .block_on(start_live_in(
            plain(&manifest),
            &record,
            &brief("x"),
            |_, _| echoing(),
        ))
        .expect("it starts");
    assert_eq!(awaiting(Ok(stopped)).instance(), "second");
    assert!(held(&record));

    // Each answer goes on to the next step, and is kept before it.
    let step = awaiting(runtime().block_on(live.answer("second", Some("one"), None)));
    assert_eq!(
        (step.instance(), input(&step, "before").as_str()),
        ("third", "one")
    );
    assert!(kept().contains("text = \"one\""), "{}", kept());
    assert!(held(&record));
    assert_eq!(
        completed(runtime().block_on(live.answer("third", Some("two"), None))),
        "two+c"
    );
    assert!(held(&record), "held until it is let go");
    match runtime().block_on(live.answer("third", Some("again"), None)) {
        Err(Refusal::Run(ScriptedRefusal::NotAwaited { offered: None, .. })) => {}
        other => panic!("expected an answer to the ended run refused, got {other:?}"),
    }
    drop(live);
    assert!(!held(&record));
    assert!(kept().contains("two+c"), "{}", kept());

    // Held through its record file, then resumed and handed back.
    let resumed = scratch.path("resumed.toml");
    awaiting(runtime().block_on(start(plain(&manifest), &resumed, &brief("x"))));
    let (stopped, mut live) = runtime()
        .block_on(resume_live_in(
            plain(&manifest),
            &resumed,
            Anew::default(),
            |_, _| echoing(),
        ))
        .expect("it resumes");
    assert_eq!(awaiting(Ok(stopped)).instance(), "second");
    assert!(held(&resumed));
    awaiting(runtime().block_on(live.answer("second", Some("one"), None)));
    assert_eq!(
        completed(runtime().block_on(live.answer("third", Some("two"), None))),
        "two+c"
    );
    drop(live);

    // Answered through its record file, and handed back at the next step.
    let answered = scratch.path("answered.toml");
    awaiting(runtime().block_on(start(plain(&manifest), &answered, &brief("x"))));
    let (stopped, mut live) = runtime()
        .block_on(answer_live_in(
            plain(&manifest),
            &answered,
            "second",
            Some("one"),
            None,
            |_, _| echoing(),
        ))
        .expect("it is answered");
    assert_eq!(awaiting(Ok(stopped)).instance(), "third");
    assert!(held(&answered));
    assert_eq!(
        completed(runtime().block_on(live.answer("third", Some("two"), None))),
        "two+c"
    );
}

#[cfg(test)]
#[test]
fn refused_answer_keeps_the_run_held() {
    let scratch = Scratch::new("refused_answer_keeps_the_run_held");
    let manifest = two_reviews(&scratch);
    let record = scratch.path("run.toml");
    let (_, mut live) = runtime()
        .block_on(start_live_in(
            plain(&manifest),
            &record,
            &brief("x"),
            |_, _| echoing(),
        ))
        .expect("it starts");
    let before = std::fs::read(&record).expect("the record");

    let elsewhere = runtime().block_on(live.answer("third", Some("t"), None));
    assert!(
        matches!(&elsewhere, Err(Refusal::Run(ScriptedRefusal::NotAwaited { offered: Some(offered), .. })) if offered == "second"),
        "{elsewhere:?}"
    );
    let untexted = runtime().block_on(live.answer("second", None, None));
    assert!(
        matches!(
            &untexted,
            Err(Refusal::Run(ScriptedRefusal::TextMissing { .. }))
        ),
        "{untexted:?}"
    );
    let routed = runtime().block_on(live.answer("second", Some("t"), Some(&["third".to_owned()])));
    assert!(
        matches!(
            &routed,
            Err(Refusal::Run(ScriptedRefusal::RouteNotTaken { .. }))
        ),
        "{routed:?}"
    );
    let inside = runtime().block_on(live.answer("second/inner", Some("t"), None));
    assert!(
        matches!(&inside, Err(Refusal::Run(ScriptedRefusal::NotAwaited { offered: Some(offered), .. })) if offered == "second"),
        "{inside:?}"
    );
    assert_eq!(std::fs::read(&record).expect("the record"), before);
    assert!(matches!(
        RecordKeeper::resume(&record),
        Err(KeeperRefusal::Held { .. })
    ));

    // The same run, answered rightly, goes on.
    let step = awaiting(runtime().block_on(live.answer("second", Some("one"), None)));
    assert_eq!(step.instance(), "third");
}

#[cfg(test)]
#[test]
fn answers_an_invoked_step_in_place() {
    let scratch = Scratch::new("answers_an_invoked_step_in_place");
    let grants = granting(&scratch, "\"run\"");
    stage(
        &scratch,
        "stage",
        &[],
        20,
        &["review"],
        "\n[tools]\nexec = \"run\"\n",
    );
    scratch.write("stage/types.toml", format!("{TYPES}{STAGED}{TOOL_TYPES}"));
    scratch.write(
        "stage/flow.toml",
        "name = \"stage\"\noutput = \"s2\"\n\n[instances.first]\nnode_type = \"begin\"\n\n[instances.s1]\nnode_type = \"exec\"\nbindings = { command = \"first\" }\n\n[instances.s2]\nnode_type = \"review\"\nbindings = { before = \"s1\" }\n",
    );
    let manifest = invoking(&scratch, 30, "");
    let sources = Sources {
        manifest: &manifest,
        models: None,
        grants: Some(&grants),
    };
    let record = scratch.path("run.toml");
    let stand_in = echoing();

    let (stopped, mut live) = runtime()
        .block_on(start_live_in(sources, &record, &brief("x"), |_, _| {
            stand_in.clone()
        }))
        .expect("it starts");
    let (path, step) = awaiting_inside(Ok(stopped));
    assert_eq!(
        (path.as_slice(), step.instance()),
        (&["second".to_owned()][..], "s2")
    );
    assert_eq!(
        stand_in.released(),
        Vec::<PathBuf>::new(),
        "kept while it awaits"
    );

    match runtime().block_on(live.answer("s2", Some("ok"), None)) {
        Err(Refusal::Run(ScriptedRefusal::NotAwaited { offered, .. })) => {
            assert_eq!(offered.as_deref(), Some("second/s2"));
        }
        other => panic!("expected the bare instance refused, got {other:?}"),
    }
    match runtime().block_on(live.answer("second/s2", None, None)) {
        Err(Refusal::Run(ScriptedRefusal::TextMissing { .. })) => {}
        other => panic!("expected an answer without text refused, got {other:?}"),
    }
    assert_eq!(
        stand_in.released(),
        Vec::<PathBuf>::new(),
        "kept after refusals"
    );

    assert_eq!(
        completed(runtime().block_on(live.answer("second/s2", Some("ok"), None))),
        "ok+c"
    );
    assert_eq!(steps(&stand_in), [Asked::Run("x+a+a".to_owned())]);
    assert_eq!(
        stand_in.released(),
        [scratch.path("run.toml.invoked/2-second.toml")]
    );
}

#[cfg(test)]
#[test]
fn model_call_answered_in_place() {
    let scratch = Scratch::new("model_call_answered_in_place");
    let grants = granting(&scratch, "\"run\"");
    let flow = "name = \"asking\"\noutput = \"asker\"\n\n[instances.first]\nnode_type = \"begin\"\n\n[instances.asker]\nnode_type = \"ask\"\nbindings = { before = \"first\" }\ncalls = [\"exec\", \"review\"]\n";
    let manifest = tooled(
        &scratch,
        flow,
        &["review"],
        &[("exec", "run")],
        "\n[limits]\nmodel_calls = 8\n",
    );
    let call = |id: &str, node_type: &str, arguments: &str| {
        (id.to_owned(), node_type.to_owned(), arguments.to_owned())
    };
    let stub = Stub::replying(vec![
        (
            String::new(),
            vec![call("c1", "exec", "{\"command\": \"x\"}")],
        ),
        (
            String::new(),
            vec![call("c2", "review", "{\"before\": \"q\"}")],
        ),
        ("done".to_owned(), Vec::new()),
    ]);
    let models = models(&scratch, "models.toml", &stub);
    let sources = Sources {
        manifest: &manifest,
        models: Some(&models),
        grants: Some(&grants),
    };
    let stand_in = exiting_3();

    let (stopped, mut live) = runtime()
        .block_on(start_live_in(
            sources,
            &scratch.path("run.toml"),
            &brief("x"),
            |_, _| stand_in.clone(),
        ))
        .expect("it starts");
    let step = awaiting(Ok(stopped));
    assert_eq!(step.node_type(), "review");
    let answered = runtime().block_on(live.answer(step.instance(), Some("ok"), None));

    assert_eq!(completed(answered), "done+b");
    let bodies = stub.bodies();
    assert_eq!(bodies.len(), 3, "no request sent twice");
    assert_eq!(
        tool_results(&bodies[2]),
        [
            ("c1".to_owned(), "exit status 3\nout\n".to_owned()),
            ("c2".to_owned(), "ok".to_owned())
        ]
    );
    assert_eq!(steps(&stand_in), [Asked::Run("x".to_owned())]);
}

#[cfg(test)]
#[test]
fn answered_in_place_counts_its_spend_once() {
    let scratch = Scratch::new("answered_in_place_counts_its_spend_once");
    let manifest = project(&scratch, "ask", 10);
    scratch.write(
        "flow.toml",
        "name = \"chain\"\noutput = \"fourth\"\n\n[instances.first]\nnode_type = \"begin\"\n\n[instances.second]\nnode_type = \"ask\"\nbindings = { before = \"first\" }\n\n[instances.third]\nnode_type = \"review\"\nbindings = { before = \"second\" }\n\n[instances.fourth]\nnode_type = \"ask\"\nbindings = { before = \"third\" }\n",
    );
    let answering = Stub::answering("M");
    // One token each way at a million for a million: two for each call.
    let answered = |name: &str, spend: u32| {
        let mapping = scratch.write(
            &format!("{name}-models.toml"),
            format!(
                "spend = {spend}\n\n[models]\nhelping = {{ model = \"openai::helper\", endpoint = \"{}\", price = {{ input = 1000000, output = 1000000 }} }}\n[roles]\nhelping = [\"helping\"]\n",
                answering.base
            ),
        );
        let sources = Sources {
            manifest: &manifest,
            models: Some(&mapping),
            grants: None,
        };
        let (stopped, mut live) = runtime()
            .block_on(start_live(
                sources,
                &scratch.path(&format!("{name}.toml")),
                &brief("x"),
            ))
            .expect("it starts");
        awaiting(Ok(stopped));
        format!(
            "{:?}",
            runtime().block_on(live.answer("third", Some("fine"), None))
        )
    };

    // The 2 spent before the answer leave room for the call after it under 3,
    // counted once.
    let stopped = answered("room", 3);
    assert!(stopped.contains("Completed"), "{stopped}");
    assert_eq!(answering.requests().len(), 2);

    // Under 2 they leave none: counted at all.
    let stopped = answered("spent", 2);
    assert!(stopped.contains("SpendLimit"), "{stopped}");
    assert_eq!(answering.requests().len(), 3);
}

#[cfg(test)]
#[test]
fn held_run_keeps_its_copy() {
    needs_docker();
    let scratch = Scratch::new("held_run_keeps_its_copy");
    std::fs::create_dir_all(scratch.path("w")).expect("the folder");
    let copy = "{ action = \"run\", container = \"w\", folders = { w = \"copy\" } }";
    let (manifest, grants) = stepping(
        &scratch,
        &[
            ("mark", copy, "echo marked > w/mark && echo wrote"),
            ("look", copy, "cat w/mark 2>/dev/null || echo none"),
        ],
        "\n[instances.reviewed]\nnode_type = \"review\"\nbindings = { before = \"mark_done\" }\n",
        "look_done",
        &format!(
            "image = \"{IMAGE}\"\nactions = [\"run\"]\n\n[folders.w]\npath = \"w\"\nwritable = true\n"
        ),
    );
    // look runs after the person's step: its command waits on the review.
    let flow = std::fs::read_to_string(scratch.path("flow.toml"))
        .expect("the flow")
        .replace(
            "[instances.look_said]\nnode_type = \"look_says\"\nbindings = { before = \"first\" }",
            "[instances.look_said]\nnode_type = \"look_says\"\nbindings = { before = \"reviewed\" }",
        );
    assert!(flow.contains("before = \"reviewed\" }\n\n[instances.look_done]"));
    scratch.write("flow.toml", flow);
    let sources = Sources {
        manifest: &manifest,
        models: None,
        grants: Some(&grants),
    };

    // Answered in place, the step after the person's sees the copy's mark.
    let record = scratch.path("run.toml");
    let (stopped, mut live) = runtime()
        .block_on(start_live(sources, &record, &brief("x")))
        .expect("it starts");
    assert_eq!(awaiting(Ok(stopped)).instance(), "reviewed");
    assert_ne!(labelled(&record), Vec::<String>::new(), "kept while held");
    assert_eq!(
        completed(runtime().block_on(live.answer("reviewed", Some("ok"), None))),
        "exit status 0\nmarked\n"
    );
    drop(live);
    assert_eq!(labelled(&record), Vec::<String>::new());
    assert!(!scratch.path("w/mark").exists());

    // The control: answered through its record file, the copy is new.
    let apart = scratch.path("apart.toml");
    awaiting(runtime().block_on(start(sources, &apart, &brief("x"))));
    assert_eq!(
        completed(runtime().block_on(answer(sources, &apart, "reviewed", Some("ok"), None))),
        "exit status 0\nnone\n"
    );
    assert_eq!(labelled(&apart), Vec::<String>::new());
}

/// A container answering every step, which says as it is dropped whether the
/// record file `record` was still held.
#[cfg(test)]
struct Telling {
    record: PathBuf,
    held: std::rc::Rc<std::cell::Cell<Option<bool>>>,
}

#[cfg(test)]
impl Drop for Telling {
    fn drop(&mut self) {
        let held = matches!(
            RecordKeeper::resume(&self.record),
            Err(KeeperRefusal::Held { .. })
        );
        self.held.set(Some(held));
    }
}

#[cfg(test)]
impl Container for Telling {
    fn ready(&self, _: &str) -> Result<(), NotReady> {
        Ok(())
    }
    fn ready_docker(&self, _: &crate::Docker) -> Vec<NotReady> {
        Vec::new()
    }
    fn read(&mut self, _: Environment<'_>, path: &str) -> Result<crate::Done, EngineFailure> {
        self.run(Environment::new("", "", Path::new("")), path)
    }
    fn write(
        &mut self,
        _: Environment<'_>,
        path: &str,
        _: &str,
    ) -> Result<crate::Done, EngineFailure> {
        self.run(Environment::new("", "", Path::new("")), path)
    }
    fn run(&mut self, _: Environment<'_>, command: &str) -> Result<crate::Done, EngineFailure> {
        Ok(crate::Done::ended(0, command.to_owned()))
    }
    fn run_fixed(
        &mut self,
        _: Environment<'_>,
        command: &str,
        _: &[String],
    ) -> Result<crate::Done, EngineFailure> {
        self.run(Environment::new("", "", Path::new("")), command)
    }
    fn release(&mut self, _: &Path) {}
}

#[cfg(test)]
#[test]
fn containers_go_before_the_record() {
    let scratch = Scratch::new("containers_go_before_the_record");
    let grants = granting(&scratch, "\"read\", \"run\"");
    let manifest = tooled(
        &scratch,
        TOOL_FLOW,
        &["review"],
        &[("fetch", "read"), ("exec", "run")],
        "",
    );
    let sources = Sources {
        manifest: &manifest,
        models: None,
        grants: Some(&grants),
    };
    let record = scratch.path("run.toml");
    let held = std::rc::Rc::new(std::cell::Cell::new(None));
    let telling = |held: &std::rc::Rc<_>| {
        let held = std::rc::Rc::clone(held);
        let record = record.clone();
        move |_: &Grants, _: &Path| Telling { record, held }
    };

    // Held until the person answers, and let go once it is dropped.
    let (stopped, live) = runtime()
        .block_on(start_live_in(sources, &record, &brief("x"), telling(&held)))
        .expect("it starts");
    awaiting(Ok(stopped));
    assert_eq!(held.get(), None, "the containers kept while it is held");
    drop(live);
    assert_eq!(held.get(), Some(true), "removed while the file was held");

    // A run that is not handed back is let go the same way.
    held.set(None);
    let answered = runtime().block_on(answer_in(
        sources,
        &record,
        "reviewed",
        Some("ok"),
        None,
        telling(&held),
    ));
    assert_eq!(completed(answered), "ok");
    assert_eq!(held.get(), Some(true));
}

#[cfg(test)]
#[test]
fn check_finds_unstarted_loop() {
    let scratch = Scratch::new("check_finds_unstarted_loop");
    let manifest = project(&scratch, "add", 5);
    let sources = Sources {
        manifest: &manifest,
        models: None,
        grants: None,
    };
    // `second` and `third` read each other, no binding declaring a first
    // context: found by the check, which runs nothing to find it.
    let looping = |before: &str| {
        format!(
            "name = \"looping\"\noutput = \"third\"\n\n[instances.first]\nnode_type = \"begin\"\n\n[instances.second]\nnode_type = \"add\"\nbindings = {{ before = {before} }}\n\n[instances.third]\nnode_type = \"add\"\nbindings = {{ before = \"second\" }}\n"
        )
    };
    scratch.write("flow.toml", looping("\"third\""));
    let findings = check(sources);
    match findings.as_slice() {
        [Finding::Wiring(WiringDefect::CycleUnstarted { instances })] => {
            assert_eq!(instances, &["second", "third"]);
        }
        other => panic!("expected the loop found, got {other:?}"),
    }
    assert!(
        findings[0].to_string().contains("'second', 'third'"),
        "{}",
        findings[0]
    );

    // The control: the loop's binding declaring its first context, nothing is
    // found.
    scratch.write(
        "flow.toml",
        looping("{ from = \"third\", first = { text = \"start\" } }"),
    );
    let findings = check(sources);
    assert!(findings.is_empty(), "{findings:?}");
    assert!(!scratch.path("run.toml").exists());
}

#[cfg(test)]
#[test]
fn check_runs_nothing() {
    let scratch = Scratch::new("check_runs_nothing");
    let manifest = project(&scratch, "add", 5);
    for (file, _) in SCRIPTS {
        scratch.write(file, "while true do end\n");
    }
    let limits = format!(
        "{}\n[limits]\ninstructions = {}\n",
        std::fs::read_to_string(&manifest).expect("the manifest"),
        i64::MAX
    );
    std::fs::write(&manifest, limits).expect("the manifest");
    let sources = Sources {
        manifest: &manifest,
        models: None,
        grants: None,
    };
    let findings = check(sources);
    assert!(findings.is_empty(), "{findings:?}");

    scratch.write(
        "flow.toml",
        "name = \"broken\"\noutput = \"third\"\n\n[instances.first]\nnode_type = \"begin\"\n\n[instances.second]\nnode_type = \"add\"\nbindings = { before = \"nobody\" }\n\n[instances.third]\nnode_type = \"add\"\nbindings = { before = \"gone\" }\n",
    );
    scratch.write("add.lua", "local given, host = ...\nreturn (\n");
    let findings = check(sources);
    let wiring = findings
        .iter()
        .filter(|f| matches!(f, Finding::Wiring(_)))
        .count();
    let scripts = findings
        .iter()
        .filter(|f| matches!(f, Finding::Script(_)))
        .count();
    assert_eq!((wiring, scripts), (2, 1), "{findings:?}");

    let unset = scratch.write(
        "models.toml",
        "[models]\nhelping = { model = \"openai::helper\", key_env = \"AGCONFLO_TEST_NEVER_SET_KEY\" }\n[roles]\nhelping = [\"helping\"]\n",
    );
    let findings = check(Sources {
        manifest: &manifest,
        models: Some(&unset),
        grants: None,
    });
    assert!(
        findings
            .iter()
            .any(|f| matches!(f, Finding::Models(ModelsFault::UnsetVariable { .. }))),
        "{findings:?}"
    );
}

#[cfg(test)]
#[test]
fn refused_start_takes_nothing() {
    let scratch = Scratch::new("refused_start_takes_nothing");
    let manifest = project(&scratch, "add", 5);
    let record = scratch.path("run.toml");
    let lock = scratch.path("run.toml.lock");

    let absent = scratch.path("absent.toml");
    let sources = Sources {
        manifest: &absent,
        models: None,
        grants: None,
    };
    assert!(matches!(
        runtime().block_on(start(sources, &record, &brief("x"))),
        Err(Refusal::Project(_))
    ));
    assert!(!record.exists() && !lock.exists());

    let broken = scratch.write("models.toml", "[roles\n");
    let sources = Sources {
        manifest: &manifest,
        models: Some(&broken),
        grants: None,
    };
    assert!(matches!(
        runtime().block_on(start(sources, &record, &brief("x"))),
        Err(Refusal::Models(_))
    ));
    assert!(!record.exists() && !lock.exists());

    let sources = Sources {
        manifest: &manifest,
        models: None,
        grants: None,
    };
    assert_eq!(
        completed(runtime().block_on(start(sources, &record, &brief("x")))),
        "x+a+c+c"
    );
}

#[cfg(test)]
#[test]
fn endings_handed_back() {
    let scratch = Scratch::new("endings_handed_back");
    let mapping = unpriced(&scratch);
    let run = |middle: &str, budget: usize, file: &str| {
        let manifest = project(&scratch, middle, budget);
        let sources = Sources {
            manifest: &manifest,
            models: Some(&mapping),
            grants: None,
        };
        runtime().block_on(start(sources, &scratch.path(file), &brief("x")))
    };

    assert_eq!(completed(run("add", 5, "completes.toml")), "x+a+c+c");
    assert!(matches!(
        run("review", 5, "awaits.toml"),
        Ok(Stopped {
            outcome: Outcome::Awaiting(_),
            unkept: None,
            engine: None,
            routes: _,
            path: _,
            default: _,
            defaults_taken: _,
            short: _,
        })
    ));
    match run("broken", 5, "fails.toml") {
        Ok(Stopped {
            outcome:
                Outcome::Ended(RunEnding::NodeFailed {
                    instance,
                    failure: ScriptFailure::Raised { message },
                }),
            unkept: None,
            engine: None,
            routes: _,
            path: _,
            default: _,
            defaults_taken: _,
            short: _,
        }) => {
            assert_eq!(instance, "second");
            assert!(message.contains("broke here"), "{message}");
        }
        other => panic!("expected the node to fail, got {other:?}"),
    }
    assert!(matches!(
        run("add", 1, "budget.toml"),
        Ok(Stopped {
            outcome: Outcome::Ended(RunEnding::BudgetExceeded { budget: 1 }),
            unkept: None,
            engine: None,
            routes: _,
            path: _,
            default: _,
            defaults_taken: _,
            short: _,
        })
    ));

    // A router naming nothing, the designated output on its branch.
    project(&scratch, "add", 5);
    scratch.write(
        "flow.toml",
        "name = \"stopped\"\noutput = \"third\"\n\n[instances.first]\nnode_type = \"begin\"\n\n[instances.second]\nnode_type = \"stop\"\nbindings = { before = \"first\" }\nbranches = { on = [\"third\"] }\n\n[instances.third]\nnode_type = \"add\"\nbindings = { before = { from = \"second\", input = \"before\" } }\n",
    );
    let sources = Sources {
        manifest: &scratch.path("manifest.toml"),
        models: None,
        grants: None,
    };
    match runtime().block_on(start(sources, &scratch.path("stuck.toml"), &brief("x"))) {
        Ok(Stopped {
            outcome: Outcome::Ended(RunEnding::Quiescent { waiting }),
            unkept: None,
            engine: None,
            routes: _,
            path: _,
            default: _,
            defaults_taken: _,
            short: _,
        }) => assert_eq!(waiting, ["third"]),
        other => panic!("expected the run stuck, got {other:?}"),
    }

    // Every write blocked by a directory where the new record goes.
    let record = scratch.path("unkept.toml");
    std::fs::create_dir_all(scratch.path("unkept.toml.new/inside")).expect("the block");
    let manifest = project(&scratch, "add", 5);
    let sources = Sources {
        manifest: &manifest,
        models: None,
        grants: None,
    };
    match runtime().block_on(start(sources, &record, &brief("x"))) {
        Ok(Stopped {
            outcome: Outcome::Ended(RunEnding::Completed(result)),
            unkept: Some(unkept),
            engine: None,
            routes: _,
            path: _,
            default: _,
            defaults_taken: _,
            short: _,
        }) => {
            assert_eq!(result.render(), "x+a+c+c");
            assert_eq!(unkept.holds, 0);
            assert!(unkept.handed > 0);
        }
        other => panic!("expected the run completed with its record not kept, got {other:?}"),
    }
}

#[cfg(test)]
use crate::testing::{Asked, IMAGE, PYTHON, StandIn, labelled, needs_docker, needs_image};
#[cfg(test)]
use agconflo_lua::Supplied;

/// The node types a tool performs in the tests' workflows: `fetch` reads a
/// path, `exec` runs a command.
#[cfg(test)]
const TOOL_TYPES: &str = "[types.fetch]\nrequired = { path = \"note\" }\noutput = \"note\"\n\n[types.exec]\nrequired = { command = \"note\" }\noutput = \"note\"\n";

/// A chain from `first` through `fetch` reading what `first` made, `exec`
/// running what that read, `add`, and a person's review.
#[cfg(test)]
const TOOL_FLOW: &str = "name = \"tooled\"\noutput = \"reviewed\"\n\n[instances.first]\nnode_type = \"begin\"\n\n[instances.fetched]\nnode_type = \"fetch\"\nbindings = { path = \"first\" }\n\n[instances.executed]\nnode_type = \"exec\"\nbindings = { command = \"fetched\" }\n\n[instances.joined]\nnode_type = \"add\"\nbindings = { before = \"executed\" }\n\n[instances.reviewed]\nnode_type = \"review\"\nbindings = { before = \"joined\" }\n";

/// A project in `scratch` whose workflow is `flow`, with the tests' scripts,
/// `persons` performing what they name, `tools` naming each tool's node type
/// and action, and `extra` at the manifest's end. Returns the manifest.
#[cfg(test)]
fn tooled(
    scratch: &Scratch,
    flow: &str,
    persons: &[&str],
    tools: &[(&str, &str)],
    extra: &str,
) -> std::path::PathBuf {
    project(scratch, "add", 20);
    scratch.write("tools.toml", TOOL_TYPES);
    scratch.write("flow.toml", flow);
    let persons: Vec<String> = persons.iter().map(|p| format!("\"{p}\"")).collect();
    let tools: String = tools
        .iter()
        .map(|(node_type, action)| match action.starts_with('{') {
            true => format!("{node_type} = {action}\n"),
            false => format!("{node_type} = \"{action}\"\n"),
        })
        .collect();
    scratch.write(
        "manifest.toml",
        format!(
            "workflow = \"flow.toml\"\ntypes = [\"types.toml\", \"tools.toml\"]\nbudget = 20\npersons = [{}]\n\n[scripts]\nbegin = \"begin.lua\"\nask = \"ask.lua\"\nadd = \"add.lua\"\nbroken = \"broken.lua\"\n\n[tools]\n{tools}{extra}",
            persons.join(", ")
        ),
    )
}

/// A grants file in `scratch` of the test image, allowing `actions`, written
/// as a TOML array's items.
#[cfg(test)]
fn granting(scratch: &Scratch, actions: &str) -> std::path::PathBuf {
    scratch.write(
        "grants.toml",
        format!("image = \"{IMAGE}\"\nimages = [\"{PYTHON}\"]\nactions = [{actions}]\n"),
    )
}

/// A stand-in answering a read of a path with `read <path>` and a run of a
/// command with `ran <command>`.
#[cfg(test)]
fn echoing() -> StandIn {
    StandIn::with(|asked| {
        let output = match asked {
            Asked::Read(path) => format!("read {path}"),
            Asked::Run(command) => format!("ran {command}"),
            other => format!("{other:?}"),
        };
        Ok(crate::Done::ended(0, output))
    })
}

/// The steps a stand-in was asked to perform, leaving out whether the image
/// is ready.
#[cfg(test)]
fn steps(stand_in: &StandIn) -> Vec<Asked> {
    stand_in
        .asked()
        .into_iter()
        .filter(|asked| *asked != Asked::Ready)
        .collect()
}

/// The step a run awaits, its record kept and no engine failure beside it, or
/// a panic naming how it stopped.
#[cfg(test)]
fn awaiting(stopped: Result<Stopped, Refusal>) -> Activation {
    match stopped {
        Ok(Stopped {
            outcome: Outcome::Awaiting(activation),
            unkept: None,
            engine: None,
            routes: _,
            path: _,
            default: _,
            defaults_taken: _,
            short: _,
        }) => activation,
        other => panic!("expected the run to await a step, got {other:?}"),
    }
}

/// The rendering of `activation`'s input for `parameter`.
#[cfg(test)]
fn input(activation: &Activation, parameter: &str) -> String {
    activation
        .inputs()
        .iter()
        .find(|(name, _)| name == parameter)
        .map(|(_, context)| context.render().into_owned())
        .unwrap_or_else(|| panic!("no input {parameter}"))
}

#[cfg(test)]
#[test]
fn performs_tool_steps() {
    let scratch = Scratch::new("performs_tool_steps");
    let grants = granting(&scratch, "\"read\", \"run\"");
    let manifest = tooled(
        &scratch,
        TOOL_FLOW,
        &["review"],
        &[("fetch", "read"), ("exec", "run")],
        "",
    );
    let sources = Sources {
        manifest: &manifest,
        models: None,
        grants: Some(&grants),
    };
    let stand_in = echoing();

    let awaited = awaiting(runtime().block_on(start_in(
        sources,
        &scratch.path("run.toml"),
        &brief("x"),
        |_, _| stand_in.clone(),
    )));

    assert_eq!(awaited.instance(), "reviewed");
    assert_eq!(input(&awaited, "before"), "exit status 0\nran read x+a+c");
    assert_eq!(
        steps(&stand_in),
        [
            Asked::Read("x+a".to_owned()),
            Asked::Run("read x+a".to_owned())
        ]
    );

    // A record awaiting the run step: exec performed by a person when it was
    // made, and by a tool when it is resumed.
    let as_person = tooled(
        &scratch,
        TOOL_FLOW,
        &["review", "exec"],
        &[("fetch", "read")],
        "",
    );
    let record = scratch.path("awaiting-exec.toml");
    let stand_in = echoing();
    let awaited = awaiting(runtime().block_on(start_in(
        Sources {
            manifest: &as_person,
            models: None,
            grants: Some(&grants),
        },
        &record,
        &brief("y"),
        |_, _| stand_in.clone(),
    )));
    assert_eq!(awaited.instance(), "executed");

    let as_tool = tooled(
        &scratch,
        TOOL_FLOW,
        &["review"],
        &[("fetch", "read"), ("exec", "run")],
        "",
    );
    let stand_in = echoing();
    let awaited = awaiting(runtime().block_on(resume_in(
        Sources {
            manifest: &as_tool,
            models: None,
            grants: Some(&grants),
        },
        &record,
        |_, _| stand_in.clone(),
    )));
    assert_eq!(awaited.instance(), "reviewed");
    assert_eq!(input(&awaited, "before"), "exit status 0\nran read y+a+c");
    assert_eq!(steps(&stand_in), [Asked::Run("read y+a".to_owned())]);
}

/// Text of ASCII and wider characters with every kind of line ending, empty
/// among them.
#[cfg(test)]
fn any_answer() -> impl Strategy<Value = String> {
    let piece = prop_oneof![
        Just("\n".to_owned()),
        Just("\r\n".to_owned()),
        Just("\r".to_owned()),
        Just("\u{e9}".to_owned()),
        Just("\u{1f600}".to_owned()),
        "[ -~]{0,6}",
    ];
    prop::collection::vec(piece, 0..12).prop_map(|pieces| pieces.concat())
}

#[cfg(test)]
proptest! {
    #![proptest_config(ProptestConfig::with_cases(32))]
    // @Few cases for runs that each build a model client,TRACE_RUNNER_TOOL_PROPERTY_CASES,trace,[],[NOTE_RUNNER_PROPERTY_CASES]
    #[test]
    fn tool_text_is_the_output(text in any_answer()) {
        let scratch = Scratch::new("tool_text_is_the_output");
        let grants = granting(&scratch, "\"read\"");
        let manifest = tooled(
            &scratch,
            "name = \"fetching\"\noutput = \"fetched\"\n\n[instances.first]\nnode_type = \"begin\"\n\n[instances.fetched]\nnode_type = \"fetch\"\nbindings = { path = \"first\" }\n",
            &["review"],
            &[("fetch", "read")],
            "",
        );
        let answer = text.clone();
        let stand_in = StandIn::with(move |_| Ok(crate::Done::ended(0, answer.clone())));
        let sources = Sources { manifest: &manifest, models: None, grants: Some(&grants) };

        let stopped = runtime().block_on(start_in(sources, &scratch.path("run.toml"), &brief("x"), |_, _| stand_in.clone()));

        match stopped {
            Ok(Stopped { outcome: Outcome::Ended(RunEnding::Completed(result)), unkept: None, engine: None , routes: _, path: _, default: _, defaults_taken: _, short: _ }) => {
                prop_assert_eq!(result.render(), text);
                prop_assert_eq!(result.declared_type().as_str(), "note");
            }
            other => panic!("expected the run completed, got {other:?}"),
        }
    }
}

#[cfg(test)]
#[test]
fn recorded_tool_step_not_repeated() {
    let scratch = Scratch::new("recorded_tool_step_not_repeated");
    let grants = granting(&scratch, "\"read\", \"run\"");
    let manifest = tooled(
        &scratch,
        TOOL_FLOW,
        &["review"],
        &[("fetch", "read"), ("exec", "run")],
        "",
    );
    let sources = Sources {
        manifest: &manifest,
        models: None,
        grants: Some(&grants),
    };
    let record = scratch.path("run.toml");
    let first = echoing();
    awaiting(
        runtime().block_on(start_in(sources, &record, &brief("x"), |_, _| {
            first.clone()
        })),
    );
    assert_eq!(steps(&first).len(), 2);

    let fresh = echoing();
    let awaited = awaiting(runtime().block_on(resume_in(sources, &record, |_, _| fresh.clone())));

    assert_eq!(awaited.instance(), "reviewed");
    assert_eq!(steps(&fresh), []);
}

/// A workflow of `first` and an asker whose model may call `fetch` `calls`
/// times, the asker designated.
#[cfg(test)]
fn asking_flow(calls: usize) -> String {
    let calls = vec!["\"fetch\""; calls].join(", ");
    format!(
        "name = \"asking\"\noutput = \"asker\"\n\n[instances.first]\nnode_type = \"begin\"\n\n[instances.asker]\nnode_type = \"ask\"\nbindings = {{ before = \"first\" }}\ncalls = [{calls}]\n"
    )
}

/// A stub reply calling `fetch` under `id` with `path`.
#[cfg(test)]
fn fetching(id: &str, path: &str) -> (String, Vec<crate::testing::Call>) {
    (
        String::new(),
        vec![(
            id.to_owned(),
            "fetch".to_owned(),
            format!("{{\"path\": \"{path}\"}}"),
        )],
    )
}

#[cfg(test)]
#[test]
fn tool_steps_count_against_budget() {
    let scratch = Scratch::new("tool_steps_count_against_budget");
    let grants = granting(&scratch, "\"read\"");
    let manifest = tooled(
        &scratch,
        &asking_flow(12),
        &["review"],
        &[("fetch", "read")],
        "\n[limits]\nmodel_calls = 20\n",
    );
    let text = std::fs::read_to_string(&manifest)
        .expect("the manifest")
        .replace("budget = 20", "budget = 5");
    std::fs::write(&manifest, text).expect("the manifest");
    let stub = Stub::replying((0..12).map(|i| fetching(&format!("c{i}"), "a")).collect());
    let models = models(&scratch, "models.toml", &stub);
    let stand_in = echoing();

    let stopped = runtime().block_on(start_in(
        Sources {
            manifest: &manifest,
            models: Some(&models),
            grants: Some(&grants),
        },
        &scratch.path("run.toml"),
        &brief("x"),
        |_, _| stand_in.clone(),
    ));

    assert!(
        matches!(
            stopped,
            Ok(Stopped {
                outcome: Outcome::Ended(RunEnding::BudgetExceeded { budget: 5 }),
                unkept: None,
                engine: None,
                routes: _,
                path: _,
                default: _,
                defaults_taken: _,
                short: _,
            })
        ),
        "{stopped:?}"
    );
    let performed = steps(&stand_in).len();
    assert!((1..5).contains(&performed), "{performed}");
}

#[cfg(test)]
#[test]
fn model_calls_a_tool() {
    let scratch = Scratch::new("model_calls_a_tool");
    let grants = granting(&scratch, "\"read\"");
    let manifest = tooled(
        &scratch,
        &asking_flow(2),
        &["review"],
        &[("fetch", "read")],
        "\n[limits]\nmodel_calls = 8\n",
    );
    let stub = Stub::replying(vec![
        fetching("c1", "notes/one"),
        fetching("c2", "notes/two"),
        ("It says one and two.".to_owned(), Vec::new()),
    ]);
    let models = models(&scratch, "models.toml", &stub);
    let stand_in = echoing();

    let stopped = runtime().block_on(start_in(
        Sources {
            manifest: &manifest,
            models: Some(&models),
            grants: Some(&grants),
        },
        &scratch.path("run.toml"),
        &brief("x"),
        |_, _| stand_in.clone(),
    ));

    assert_eq!(completed(stopped), "It says one and two.+b");
    assert_eq!(
        steps(&stand_in),
        [
            Asked::Read("notes/one".to_owned()),
            Asked::Read("notes/two".to_owned())
        ]
    );
    let bodies = stub.bodies();
    assert_eq!(bodies.len(), 3);
    assert!(
        bodies[2].contains("read notes/one") && bodies[2].contains("read notes/two"),
        "{}",
        bodies[2]
    );
}

/// A `fetch` tool whose command its entry fixes, handed the path as `$1`.
#[cfg(test)]
const FIXED_FETCH: &str =
    "{ action = \"run\", command = 'cat -n -- \"$1\"', arguments = [\"path\"] }";

#[cfg(test)]
#[test]
fn model_calls_a_fixed_tool() {
    let scratch = Scratch::new("model_calls_a_fixed_tool");
    let manifest = tooled(
        &scratch,
        &asking_flow(1),
        &["review"],
        &[("fetch", FIXED_FETCH)],
        "\n[limits]\nmodel_calls = 8\n",
    );
    let stub = Stub::replying(vec![
        fetching("c1", "notes/$(echo INJECTED) -n"),
        ("It says one.".to_owned(), Vec::new()),
    ]);
    let models = models(&scratch, "models.toml", &stub);
    let start = |grants: &std::path::Path, stand_in: StandIn| {
        runtime().block_on(start_in(
            Sources {
                manifest: &manifest,
                models: Some(&models),
                grants: Some(grants),
            },
            &scratch.path("run.toml"),
            &brief("x"),
            |_, _| stand_in,
        ))
    };

    // A fixed command runs a command, so a grant of reading alone refuses it.
    let reading = granting(&scratch, "\"read\"");
    match start(&reading, echoing()) {
        Err(Refusal::Ungranted(faults)) => assert_eq!(
            faults,
            [ToolFault::NotGranted {
                node_type: "fetch".to_owned(),
                action: Action::Run,
            }]
        ),
        other => panic!("expected the fixed tool refused, got {other:?}"),
    }

    let running = granting(&scratch, "\"run\"");
    let stand_in = echoing();
    assert_eq!(
        completed(start(&running, stand_in.clone())),
        "It says one.+b"
    );
    assert_eq!(
        steps(&stand_in),
        [Asked::Fixed(
            "cat -n -- \"$1\"".to_owned(),
            vec!["notes/$(echo INJECTED) -n".to_owned()]
        )]
    );
    let bodies = stub.bodies();
    assert_eq!(bodies.len(), 2);
    assert!(bodies[1].contains("exit status 0"), "{}", bodies[1]);
}

#[cfg(test)]
#[test]
fn fixed_tool_parameters_refused() {
    let scratch = Scratch::new("fixed_tool_parameters_refused");
    let grants = granting(&scratch, "\"read\", \"run\"");
    let record = scratch.path("run.toml");
    let fixed = |arguments: &str| {
        tooled(
            &scratch,
            TOOL_FLOW,
            &["review"],
            &[
                ("fetch", "read"),
                (
                    "exec",
                    &format!("{{ action = \"run\", command = 'true', arguments = [{arguments}] }}"),
                ),
            ],
            "",
        )
    };
    let findings = |manifest: &std::path::Path| -> Vec<ToolFault> {
        check_in(
            Sources {
                manifest,
                models: None,
                grants: Some(&grants),
            },
            |_, _| echoing(),
        )
        .into_iter()
        .map(|finding| match finding {
            Finding::Tool(fault) => fault,
            other => panic!("expected a tool's fault, got {other:?}"),
        })
        .collect()
    };

    // exec declares `command`: an entry naming `path` names a parameter it lacks
    // and leaves its own out, and the run is refused before anything is taken.
    let wrong = fixed("\"path\"");
    let expected = [
        ToolFault::MissingParameter {
            node_type: "exec".to_owned(),
            action: Action::Run,
            parameter: "path".to_owned(),
        },
        ToolFault::Unpassed {
            node_type: "exec".to_owned(),
            parameter: "command".to_owned(),
        },
    ];
    assert_eq!(findings(&wrong), expected);
    assert_eq!(
        expected[1].to_string(),
        "the tool exec fixes its command and names no argument command, which its node type declares, so what is given for it would be dropped"
    );
    match runtime().block_on(start_in(
        Sources {
            manifest: &wrong,
            models: None,
            grants: Some(&grants),
        },
        &record,
        &brief("x"),
        |_, _| echoing(),
    )) {
        Err(Refusal::Ungranted(faults)) => assert_eq!(faults, expected),
        other => panic!("expected the run refused for its tools, got {other:?}"),
    }
    assert!(!record.exists() && !scratch.path("run.toml.lock").exists());

    // No argument at all leaves `command` out alone.
    assert_eq!(
        findings(&fixed("")),
        [ToolFault::Unpassed {
            node_type: "exec".to_owned(),
            parameter: "command".to_owned(),
        }]
    );
    // Each fault removed, nothing is found.
    assert_eq!(findings(&fixed("\"command\"")), []);
}

/// A run step's reader: its status and its output, or that it has no parts.
#[cfg(test)]
const STATUS_READ: &str = "local given, host = ...\nlocal parts = given.ran:parts()\nif #parts == 0 then\n  return host.text(host.output, 'no parts|' .. given.ran:render())\nend\nlocal line, printed = table.unpack(parts)\nreturn host.text(host.output, line:parts()[2]:render() .. '|' .. printed:render())\n";

/// A project in `scratch` whose `first` says its brief, `ran` runs it with
/// `exec`, and `read` reads that as [`STATUS_READ`]. Returns the manifest.
#[cfg(test)]
fn reading_a_status(scratch: &Scratch) -> std::path::PathBuf {
    let manifest = tooled(
        scratch,
        "name = \"reading\"\noutput = \"read\"\n\n[instances.first]\nnode_type = \"begin\"\n\n[instances.ran]\nnode_type = \"exec\"\nbindings = { command = \"first\" }\n\n[instances.read]\nnode_type = \"status\"\nbindings = { ran = \"ran\" }\n",
        &["review"],
        &[("exec", "run")],
        "",
    );
    scratch.write(
        "tools.toml",
        format!(
            "{TOOL_TYPES}\n[types.status]\nrequired = {{ ran = \"note\" }}\noutput = \"note\"\n"
        ),
    );
    scratch.write("status.lua", STATUS_READ);
    let text = std::fs::read_to_string(&manifest)
        .expect("the manifest")
        .replace("[scripts]\n", "[scripts]\nstatus = \"status.lua\"\n");
    std::fs::write(&manifest, text).expect("the manifest");
    manifest
}

/// A stand-in answering every run with status 3 and `out`.
#[cfg(test)]
fn exiting_3() -> StandIn {
    StandIn::with(|_| Ok(crate::Done::ended(3, "out\n".to_owned())))
}

#[cfg(test)]
#[test]
fn script_reads_status_apart() {
    let scratch = Scratch::new("script_reads_status_apart");
    let grants = granting(&scratch, "\"run\"");
    let manifest = reading_a_status(&scratch);
    let stand_in = exiting_3();

    let stopped = runtime().block_on(start_in(
        Sources {
            manifest: &manifest,
            models: None,
            grants: Some(&grants),
        },
        &scratch.path("run.toml"),
        &brief("x"),
        |_, _| stand_in.clone(),
    ));

    assert_eq!(completed(stopped), "3|out\n");
    assert_eq!(steps(&stand_in), [Asked::Run("x+a".to_owned())]);
}

#[cfg(test)]
#[test]
fn hand_answered_run_has_no_status() {
    let scratch = Scratch::new("hand_answered_run_has_no_status");
    let grants = granting(&scratch, "\"run\"");
    let manifest = reading_a_status(&scratch);
    let sources = Sources {
        manifest: &manifest,
        models: None,
        grants: Some(&grants),
    };
    let record = scratch.path("run.toml");

    // The engine fails, the step is left awaiting, and a person answers it
    // with the text a run step would have rendered.
    let failing = StandIn::failing("the engine is gone");
    let stopped = runtime().block_on(start_in(sources, &record, &brief("x"), |_, _| {
        failing.clone()
    }));
    assert!(
        matches!(&stopped, Ok(Stopped { engine: Some(_), outcome: Outcome::Awaiting(step), .. }) if step.instance() == "ran"),
        "{stopped:?}"
    );
    let answered = runtime().block_on(answer_in(
        sources,
        &record,
        "ran",
        Some("exit status 0\nby hand\n"),
        None,
        |_, _| exiting_3(),
    ));

    // The run goes on; the reader finds no parts, so no status.
    assert_eq!(completed(answered), "no parts|exit status 0\nby hand\n");
}

#[cfg(test)]
#[test]
fn model_sees_run_as_before() {
    let scratch = Scratch::new("model_sees_run_as_before");
    let grants = granting(&scratch, "\"run\"");
    let flow = "name = \"asking\"\noutput = \"asker\"\n\n[instances.first]\nnode_type = \"begin\"\n\n[instances.asker]\nnode_type = \"ask\"\nbindings = { before = \"first\" }\ncalls = [\"exec\"]\n";
    let manifest = tooled(
        &scratch,
        flow,
        &["review"],
        &[("exec", "run")],
        "\n[limits]\nmodel_calls = 8\n",
    );
    let call = (
        "c1".to_owned(),
        "exec".to_owned(),
        "{\"command\": \"x\"}".to_owned(),
    );
    let stub = Stub::replying(vec![
        (String::new(), vec![call]),
        ("done".to_owned(), Vec::new()),
    ]);
    let models = models(&scratch, "models.toml", &stub);
    let stand_in = exiting_3();

    let stopped = runtime().block_on(start_in(
        Sources {
            manifest: &manifest,
            models: Some(&models),
            grants: Some(&grants),
        },
        &scratch.path("run.toml"),
        &brief("x"),
        |_, _| stand_in.clone(),
    ));

    // The call's result is the one text a run step's output was before.
    assert_eq!(completed(stopped), "done+b");
    let bodies = stub.bodies();
    assert_eq!(bodies.len(), 2);
    assert_eq!(
        tool_results(&bodies[1]),
        [("c1".to_owned(), "exit status 3\nout\n".to_owned())]
    );
}

/// Each tool message a request's body sends: the call it answers and its
/// content, in order.
#[cfg(test)]
fn tool_results(body: &str) -> Vec<(String, String)> {
    let sent: serde_json::Value = serde_json::from_str(body).expect("JSON");
    sent["messages"]
        .as_array()
        .expect("messages")
        .iter()
        .filter(|message| message["role"] == "tool")
        .map(|message| {
            let text = |key: &str| message[key].as_str().expect("a string").to_owned();
            (text("tool_call_id"), text("content"))
        })
        .collect()
}

#[cfg(test)]
#[test]
fn model_sees_replayed_run_as_before() {
    let scratch = Scratch::new("model_sees_replayed_run_as_before");
    let grants = granting(&scratch, "\"run\"");
    let flow = "name = \"asking\"\noutput = \"asker\"\n\n[instances.first]\nnode_type = \"begin\"\n\n[instances.asker]\nnode_type = \"ask\"\nbindings = { before = \"first\" }\ncalls = [\"exec\", \"review\"]\n";
    let manifest = tooled(
        &scratch,
        flow,
        &["review"],
        &[("exec", "run")],
        "\n[limits]\nmodel_calls = 8\n",
    );
    let call = |id: &str, node_type: &str, arguments: &str| {
        (id.to_owned(), node_type.to_owned(), arguments.to_owned())
    };
    let stub = Stub::replying(vec![
        (
            String::new(),
            vec![call("c1", "exec", "{\"command\": \"x\"}")],
        ),
        (
            String::new(),
            vec![call("c2", "review", "{\"before\": \"q\"}")],
        ),
        ("done".to_owned(), Vec::new()),
    ]);
    let models = models(&scratch, "models.toml", &stub);
    let sources = Sources {
        manifest: &manifest,
        models: Some(&models),
        grants: Some(&grants),
    };
    let record = scratch.path("run.toml");

    // The model calls the run tool, then a person's node type: the run stops
    // mid-activation, and the answer replays the asker from the record.
    let step =
        awaiting(runtime().block_on(start_in(sources, &record, &brief("x"), |_, _| exiting_3())));
    assert_eq!(step.node_type(), "review");
    let answered = runtime().block_on(answer_in(
        sources,
        &record,
        step.instance(),
        Some("ok"),
        None,
        |_, _| exiting_3(),
    ));

    assert_eq!(completed(answered), "done+b");
    let bodies = stub.bodies();
    assert_eq!(bodies.len(), 3);
    assert_eq!(
        tool_results(&bodies[2]),
        [
            ("c1".to_owned(), "exit status 3\nout\n".to_owned()),
            ("c2".to_owned(), "ok".to_owned())
        ]
    );
}

#[cfg(test)]
#[test]
fn refuses_without_grants() {
    let scratch = Scratch::new("refuses_without_grants");
    let manifest = tooled(
        &scratch,
        TOOL_FLOW,
        &["review"],
        &[("fetch", "read"), ("exec", "run")],
        "",
    );
    let record = scratch.path("run.toml");
    let lock = scratch.path("run.toml.lock");
    let stand_in = echoing();
    let without = Sources {
        manifest: &manifest,
        models: None,
        grants: None,
    };

    let refusals = [
        runtime().block_on(start_in(without, &record, &brief("x"), |_, _| {
            stand_in.clone()
        })),
        runtime().block_on(resume_in(without, &record, |_, _| stand_in.clone())),
        runtime().block_on(answer_in(
            without,
            &record,
            "fetched",
            Some("t"),
            None,
            |_, _| stand_in.clone(),
        )),
    ];
    for refused in refusals {
        assert!(matches!(refused, Err(Refusal::NoGrants)), "{refused:?}");
    }
    let absent = scratch.path("absent-grants.toml");
    let unreadable = runtime().block_on(start_in(
        Sources {
            grants: Some(&absent),
            ..without
        },
        &record,
        &brief("x"),
        |_, _| stand_in.clone(),
    ));
    assert!(
        matches!(unreadable, Err(Refusal::Grants(GrantsFault::File(_)))),
        "{unreadable:?}"
    );
    assert!(!record.exists() && !lock.exists());
    assert_eq!(stand_in.asked(), []);

    // The same manifest without its tools needs no grants.
    let untooled = project(&scratch, "add", 5);
    assert_eq!(
        completed(runtime().block_on(start_in(
            Sources {
                manifest: &untooled,
                models: None,
                grants: None,
            },
            &record,
            &brief("x"),
            |_, _| stand_in.clone(),
        ))),
        "x+a+c+c"
    );
}

#[cfg(test)]
#[test]
fn refuses_ungranted() {
    let scratch = Scratch::new("refuses_ungranted");
    let record = scratch.path("run.toml");
    let taken = || record.exists() || scratch.path("run.toml.lock").exists();
    let refused = |manifest: &std::path::Path, grants: &std::path::Path, stand_in: StandIn| {
        let stopped = runtime().block_on(start_in(
            Sources {
                manifest,
                models: None,
                grants: Some(grants),
            },
            &record,
            &brief("x"),
            |_, _| stand_in,
        ));
        match stopped {
            Err(Refusal::Ungranted(faults)) => faults,
            other => panic!("expected the run refused for its tools, got {other:?}"),
        }
    };

    let manifest = tooled(
        &scratch,
        TOOL_FLOW,
        &["review"],
        &[("fetch", "read"), ("exec", "run")],
        "",
    );
    let writing = granting(&scratch, "\"write\"");
    assert_eq!(
        refused(&manifest, &writing, echoing()),
        [
            ToolFault::NotGranted {
                node_type: "fetch".to_owned(),
                action: Action::Read,
            },
            ToolFault::NotGranted {
                node_type: "exec".to_owned(),
                action: Action::Run,
            },
        ]
    );
    assert!(!taken());

    let all = granting(&scratch, "\"read\", \"run\"");
    scratch.write(
        "tools.toml",
        format!("{TOOL_TYPES}\n[types.bare]\nrequired = {{ other = \"note\" }}\noutput = \"note\"\n\n[types.loose]\nrequired = {{ path = \"note\" }}\noutput = \"note\"\n"),
    );
    let text = std::fs::read_to_string(&manifest).expect("the manifest");
    std::fs::write(&manifest, format!("{text}bare = \"read\"\n")).expect("the manifest");
    assert_eq!(
        refused(&manifest, &all, echoing()),
        [ToolFault::MissingParameter {
            node_type: "bare".to_owned(),
            action: Action::Read,
            parameter: "path".to_owned(),
        }]
    );
    assert!(!taken());

    std::fs::write(&manifest, format!("{text}loose = \"read\"\n")).expect("the manifest");
    let absent = crate::NotReady::Absent {
        image: IMAGE.to_owned(),
    };
    assert_eq!(
        refused(&manifest, &all, echoing().not_ready(absent.clone())),
        [ToolFault::NotReady(absent)]
    );
    assert!(!taken());

    // Its path declared, the image the grants name ready: the same manifest
    // starts.
    let stand_in = echoing();
    awaiting(runtime().block_on(start_in(
        Sources {
            manifest: &manifest,
            models: None,
            grants: Some(&all),
        },
        &record,
        &brief("x"),
        |_, _| stand_in.clone(),
    )));
}

#[cfg(test)]
#[test]
fn engine_failure_leaves_the_step() {
    let scratch = Scratch::new("engine_failure_leaves_the_step");
    let grants = granting(&scratch, "\"read\", \"run\"");
    let manifest = tooled(
        &scratch,
        TOOL_FLOW,
        &["review"],
        &[("fetch", "read"), ("exec", "run")],
        "",
    );
    let sources = Sources {
        manifest: &manifest,
        models: None,
        grants: Some(&grants),
    };
    let record = scratch.path("run.toml");
    let failing = StandIn::with(|asked| match asked {
        Asked::Run(_) => Err(EngineFailure {
            message: "the engine went away".to_owned(),
        }),
        _ => Ok(crate::Done::ended(0, "R".to_owned())),
    });

    match runtime().block_on(start_in(sources, &record, &brief("x"), |_, _| {
        failing.clone()
    })) {
        Ok(Stopped {
            outcome: Outcome::Awaiting(activation),
            unkept: None,
            engine: Some(EngineFailure { message }),
            routes: _,
            path: _,
            default: _,
            defaults_taken: _,
            short: _,
        }) => {
            assert_eq!(activation.instance(), "executed");
            assert_eq!(message, "the engine went away");
        }
        other => panic!("expected the run left awaiting the step, got {other:?}"),
    }
    let copy = scratch.write("copy.toml", std::fs::read(&record).expect("the record"));

    let answering = echoing();
    let awaited =
        awaiting(runtime().block_on(resume_in(sources, &record, |_, _| answering.clone())));
    assert_eq!(awaited.instance(), "reviewed");
    assert_eq!(input(&awaited, "before"), "exit status 0\nran R+c");

    let untouched = echoing();
    let awaited = awaiting(runtime().block_on(answer_in(
        sources,
        &copy,
        "executed",
        Some("typed"),
        None,
        |_, _| untouched.clone(),
    )));
    assert_eq!(input(&awaited, "before"), "typed+c");
    assert_eq!(steps(&untouched), []);
}

#[cfg(test)]
#[test]
fn check_reports_tools() {
    let scratch = Scratch::new("check_reports_tools");
    let manifest = tooled(
        &scratch,
        TOOL_FLOW,
        &["review"],
        &[("fetch", "read"), ("exec", "run")],
        "",
    );
    let stand_in = echoing();
    let checked = |grants: Option<&std::path::Path>, stand_in: StandIn| {
        check_in(
            Sources {
                manifest: &manifest,
                models: None,
                grants,
            },
            |_, _| stand_in,
        )
    };

    let findings = checked(None, stand_in.clone());
    assert!(
        matches!(findings.as_slice(), [Finding::NoGrants]),
        "{findings:?}"
    );

    let reading = granting(&scratch, "\"read\"");
    let findings = checked(Some(&reading), stand_in.clone());
    assert!(
        matches!(
            findings.as_slice(),
            [Finding::Tool(ToolFault::NotGranted { node_type, action: Action::Run })] if node_type == "exec"
        ),
        "{findings:?}"
    );

    let all = granting(&scratch, "\"read\", \"run\"");
    let absent = crate::NotReady::Absent {
        image: IMAGE.to_owned(),
    };
    let not_ready = echoing().not_ready(absent.clone());
    let findings = checked(Some(&all), not_ready.clone());
    assert!(
        matches!(findings.as_slice(), [Finding::Tool(ToolFault::NotReady(why))] if *why == absent),
        "{findings:?}"
    );

    // Everything provided for: nothing found, and still no container asked for.
    let findings = checked(Some(&all), stand_in.clone());
    assert!(findings.is_empty(), "{findings:?}");

    assert_eq!(stand_in.asked(), [Asked::Ready, Asked::Ready]);
    assert_eq!(not_ready.asked(), [Asked::Ready]);
}

#[cfg(test)]
#[test]
fn tool_steps_end_to_end() {
    needs_docker();
    let scratch = Scratch::new("tool_steps_end_to_end");
    scratch.write(
        "tools.toml",
        "[types.name]\nrequired = { before = \"note\" }\noutput = \"note\"\n\n[types.save]\nrequired = { path = \"note\", text = \"note\" }\noutput = \"note\"\n\n[types.command]\nrequired = { before = \"note\" }\noutput = \"note\"\n\n[types.exec]\nrequired = { command = \"note\" }\noutput = \"note\"\n",
    );
    project(&scratch, "add", 5);
    scratch.write(
        "name.lua",
        "local given, host = ...\nreturn host.text(host.output, 'w/made.txt')\n",
    );
    scratch.write(
        "command.lua",
        "local given, host = ...\nreturn host.text(host.output, 'cat w/made.txt')\n",
    );
    scratch.write(
        "flow.toml",
        "name = \"end-to-end\"\noutput = \"reviewed\"\n\n[instances.first]\nnode_type = \"begin\"\n\n[instances.named]\nnode_type = \"name\"\nbindings = { before = \"first\" }\n\n[instances.saved]\nnode_type = \"save\"\nbindings = { path = \"named\", text = \"first\" }\n\n[instances.commanded]\nnode_type = \"command\"\nbindings = { before = \"saved\" }\n\n[instances.catted]\nnode_type = \"exec\"\nbindings = { command = \"commanded\" }\n\n[instances.reviewed]\nnode_type = \"review\"\nbindings = { before = \"catted\" }\n",
    );
    let manifest = scratch.write(
        "manifest.toml",
        "workflow = \"flow.toml\"\ntypes = [\"types.toml\", \"tools.toml\"]\nbudget = 10\npersons = [\"review\"]\n\n[scripts]\nbegin = \"begin.lua\"\nname = \"name.lua\"\ncommand = \"command.lua\"\n\n[tools]\nsave = \"write\"\nexec = \"run\"\n",
    );
    scratch.write("w/.keep", "");
    let grants = scratch.write(
        "grants.toml",
        format!(
            "image = \"{IMAGE}\"\nactions = [\"write\", \"run\"]\n\n[folders.w]\npath = \"w\"\nwritable = true\n"
        ),
    );
    let record = scratch.path("run.toml");

    let awaited = awaiting(runtime().block_on(start(
        Sources {
            manifest: &manifest,
            models: None,
            grants: Some(&grants),
        },
        &record,
        &brief("x"),
    )));

    assert_eq!(
        std::fs::read_to_string(scratch.path("w/made.txt")).expect("the file"),
        "x+a"
    );
    assert_eq!(awaited.instance(), "reviewed");
    assert_eq!(input(&awaited, "before"), "exit status 0\nx+a");
    assert_eq!(labelled(&record), Vec::<String>::new());
}

#[cfg(test)]
#[test]
fn steps_in_their_environment() {
    let scratch = Scratch::new("steps_in_their_environment");
    let grants = granting(&scratch, "\"read\", \"run\"");
    let build = format!("{{ action = \"run\", container = \"build\", image = \"{PYTHON}\" }}");
    let manifest = tooled(
        &scratch,
        TOOL_FLOW,
        &["review"],
        &[("fetch", "read"), ("exec", &build)],
        "",
    );
    let stand_in = echoing();
    awaiting(runtime().block_on(start_in(
        Sources {
            manifest: &manifest,
            models: None,
            grants: Some(&grants),
        },
        &scratch.path("run.toml"),
        &brief("x"),
        |_, _| stand_in.clone(),
    )));
    assert_eq!(
        stand_in.environments(),
        [
            ("tools".to_owned(), IMAGE.to_owned()),
            ("build".to_owned(), PYTHON.to_owned())
        ]
    );

    // A model's call to a tool is performed in the called tool's environment.
    let manifest = tooled(
        &scratch,
        &asking_flow(1),
        &["review"],
        &[("fetch", "{ action = \"read\", container = \"other\" }")],
        "\n[limits]\nmodel_calls = 4\n",
    );
    let stub = Stub::replying(vec![
        fetching("c1", "notes/one"),
        ("Read it.".to_owned(), Vec::new()),
    ]);
    let models = models(&scratch, "models.toml", &stub);
    let stand_in = echoing();
    let stopped = runtime().block_on(start_in(
        Sources {
            manifest: &manifest,
            models: Some(&models),
            grants: Some(&grants),
        },
        &scratch.path("called.toml"),
        &brief("x"),
        |_, _| stand_in.clone(),
    ));
    assert_eq!(completed(stopped), "Read it.+b");
    assert_eq!(
        stand_in.environments(),
        [("other".to_owned(), IMAGE.to_owned())]
    );
}

#[cfg(test)]
#[test]
fn refuses_ungranted_image() {
    let scratch = Scratch::new("refuses_ungranted_image");
    let grants = granting(&scratch, "\"read\", \"run\"");
    let record = scratch.path("run.toml");
    let unlisted = format!("python@sha256:{}", "9".repeat(64));
    let unlisted_too = format!("python@sha256:{}", "8".repeat(64));
    let start = |manifest: &std::path::Path, stand_in: StandIn| {
        runtime().block_on(start_in(
            Sources {
                manifest,
                models: None,
                grants: Some(&grants),
            },
            &record,
            &brief("x"),
            |_, _| stand_in,
        ))
    };

    let manifest = tooled(
        &scratch,
        TOOL_FLOW,
        &["review"],
        &[
            (
                "fetch",
                &format!("{{ action = \"read\", container = \"f\", image = \"{unlisted}\" }}"),
            ),
            (
                "exec",
                &format!("{{ action = \"run\", container = \"e\", image = \"{unlisted_too}\" }}"),
            ),
        ],
        "",
    );
    match start(&manifest, echoing()) {
        Err(Refusal::Ungranted(faults)) => assert_eq!(
            faults,
            [
                ToolFault::ImageNotGranted {
                    node_type: "fetch".to_owned(),
                    image: unlisted.clone(),
                },
                ToolFault::ImageNotGranted {
                    node_type: "exec".to_owned(),
                    image: unlisted_too.clone(),
                },
            ]
        ),
        other => panic!("expected both images refused, got {other:?}"),
    }
    assert!(!record.exists());

    let python = format!("{{ action = \"run\", container = \"py\", image = \"{PYTHON}\" }}");
    let manifest = tooled(
        &scratch,
        TOOL_FLOW,
        &["review"],
        &[("fetch", "read"), ("exec", &python)],
        "",
    );
    let absent = crate::NotReady::Absent {
        image: PYTHON.to_owned(),
    };
    let stand_in = echoing().not_ready_for(PYTHON, absent.clone());
    match start(&manifest, stand_in.clone()) {
        Err(Refusal::Ungranted(faults)) => assert_eq!(faults, [ToolFault::NotReady(absent)]),
        other => panic!("expected the absent image refused, got {other:?}"),
    }
    assert_eq!(stand_in.images(), [IMAGE.to_owned(), PYTHON.to_owned()]);
    assert!(!record.exists());

    // The grants' own image, named by its digest, is granted.
    let own = format!("{{ action = \"run\", container = \"x\", image = \"{IMAGE}\" }}");
    let manifest = tooled(
        &scratch,
        TOOL_FLOW,
        &["review"],
        &[("fetch", "read"), ("exec", &own)],
        "",
    );
    awaiting(start(&manifest, echoing()));
}

#[cfg(test)]
#[test]
fn steps_in_their_folders() {
    let scratch = Scratch::new("steps_in_their_folders");
    std::fs::create_dir_all(scratch.path("project")).expect("the folder");
    let grants = scratch.write(
        "grants.toml",
        format!(
            "image = \"{IMAGE}\"\nactions = [\"read\", \"run\"]\n\n[folders.project]\npath = \"project\"\nwritable = true\n"
        ),
    );
    let manifest = tooled(
        &scratch,
        TOOL_FLOW,
        &["review"],
        &[
            (
                "fetch",
                "{ action = \"read\", container = \"look\", folders = { project = \"read-only\" } }",
            ),
            ("exec", "run"),
        ],
        "",
    );
    let stand_in = echoing();
    awaiting(runtime().block_on(start_in(
        Sources {
            manifest: &manifest,
            models: None,
            grants: Some(&grants),
        },
        &scratch.path("run.toml"),
        &brief("x"),
        |_, _| stand_in.clone(),
    )));
    assert_eq!(
        stand_in.views(),
        [
            std::collections::BTreeMap::from([("project".to_owned(), crate::View::ReadOnly)]),
            std::collections::BTreeMap::new(),
        ]
    );
    assert_eq!(
        stand_in.environments(),
        [
            ("look".to_owned(), IMAGE.to_owned()),
            ("tools".to_owned(), IMAGE.to_owned())
        ]
    );
}

/// A grants file in `scratch` allowing reads and runs and giving the secret
/// `github`, a dummy file.
#[cfg(test)]
fn granting_secret(scratch: &Scratch) -> std::path::PathBuf {
    scratch.write("keys/app.pem", "dummy");
    scratch.write(
        "grants.toml",
        format!(
            "image = \"{IMAGE}\"\nactions = [\"read\", \"run\"]\n\n[secrets]\ngithub = \"keys/app.pem\"\n"
        ),
    )
}

#[cfg(test)]
#[test]
fn refuses_ungranted_secret() {
    let scratch = Scratch::new("refuses_ungranted_secret");
    let grants = granting_secret(&scratch);
    let record = scratch.path("run.toml");
    let sources = |manifest| Sources {
        manifest,
        models: None,
        grants: Some(&grants),
    };
    let manifest = tooled(
        &scratch,
        TOOL_FLOW,
        &["review"],
        &[
            ("fetch", "read"),
            (
                "exec",
                "{ action = \"run\", container = \"gh\", secrets = [\"search\", \"github\"] }",
            ),
        ],
        "",
    );
    let expected = [ToolFault::SecretNotGranted {
        node_type: "exec".to_owned(),
        secret: "search".to_owned(),
    }];

    let stand_in = echoing();
    match runtime().block_on(start_in(
        sources(&manifest),
        &record,
        &brief("x"),
        |_, _| stand_in.clone(),
    )) {
        Err(Refusal::Ungranted(faults)) => {
            assert_eq!(faults, expected);
            assert_eq!(
                faults[0].to_string(),
                "the tool exec names the secret search, which the grants do not give"
            );
        }
        other => panic!("expected the secret refused, got {other:?}"),
    }
    assert_eq!(steps(&stand_in), []);
    assert!(!record.exists());
    let findings = check_in(sources(&manifest), |_, _| echoing());
    let tools: Vec<&ToolFault> = findings
        .iter()
        .filter_map(|finding| match finding {
            Finding::Tool(fault) => Some(fault),
            _ => None,
        })
        .collect();
    assert_eq!(tools, expected.iter().collect::<Vec<_>>());

    // The control: a secret the grants give.
    let manifest = tooled(
        &scratch,
        TOOL_FLOW,
        &["review"],
        &[
            ("fetch", "read"),
            (
                "exec",
                "{ action = \"run\", container = \"gh\", secrets = [\"github\"] }",
            ),
        ],
        "",
    );
    awaiting(runtime().block_on(start_in(
        sources(&manifest),
        &record,
        &brief("x"),
        |_, _| echoing(),
    )));
}

#[cfg(test)]
#[test]
fn hands_the_tool_its_reach() {
    let scratch = Scratch::new("hands_the_tool_its_reach");
    let grants = granting_secret(&scratch);
    let manifest = tooled(
        &scratch,
        TOOL_FLOW,
        &["review"],
        &[
            ("fetch", "read"),
            (
                "exec",
                "{ action = \"run\", container = \"gh\", secrets = [\"github\"], network = true }",
            ),
        ],
        "",
    );
    let stand_in = echoing();
    awaiting(runtime().block_on(start_in(
        Sources {
            manifest: &manifest,
            models: None,
            grants: Some(&grants),
        },
        &scratch.path("run.toml"),
        &brief("x"),
        |_, _| stand_in.clone(),
    )));
    assert_eq!(
        stand_in.reaches(),
        [(Vec::new(), false), (vec!["github".to_owned()], true)]
    );
}

#[cfg(test)]
#[test]
fn hands_the_engine_asked() {
    let scratch = Scratch::new("hands_the_engine_asked");
    let grants = granting_secret(&scratch);
    let manifest = tooled(
        &scratch,
        TOOL_FLOW,
        &["review"],
        &[
            ("fetch", "read"),
            (
                "exec",
                "{ action = \"run\", container = \"gate\", docker = true }",
            ),
        ],
        "",
    );
    let stand_in = echoing();
    awaiting(runtime().block_on(start_in(
        Sources {
            manifest: &manifest,
            models: None,
            grants: Some(&grants),
        },
        &scratch.path("run.toml"),
        &brief("x"),
        |_, _| stand_in.clone(),
    )));
    assert_eq!(stand_in.engines_asked(), [false, true]);
}

/// A grants file in `scratch` allowing reads and runs and giving `settings`, the lines of a
/// `[settings]` table.
#[cfg(test)]
fn granting_settings(scratch: &Scratch, name: &str, settings: &str) -> std::path::PathBuf {
    scratch.write(
        name,
        format!("image = \"{IMAGE}\"\nactions = [\"read\", \"run\"]\n\n[settings]\n{settings}"),
    )
}

#[cfg(test)]
#[test]
fn hands_the_tool_its_settings() {
    let scratch = Scratch::new("hands_the_tool_its_settings");
    let grants = granting_settings(&scratch, "grants.toml", "graph = \"g\"\nother = \"o\"\n");
    let manifest = tooled(
        &scratch,
        TOOL_FLOW,
        &["review"],
        &[
            ("fetch", "read"),
            ("exec", "{ action = \"run\", settings = [\"graph\"] }"),
        ],
        "",
    );
    let stand_in = echoing();
    awaiting(runtime().block_on(start_in(
        Sources {
            manifest: &manifest,
            models: None,
            grants: Some(&grants),
        },
        &scratch.path("run.toml"),
        &brief("x"),
        |_, _| stand_in.clone(),
    )));
    assert_eq!(
        stand_in.given(),
        [Vec::new(), vec![("graph".to_owned(), "g".to_owned())]]
    );
}

#[cfg(test)]
#[test]
fn refuses_setting_not_given() {
    let scratch = Scratch::new("refuses_setting_not_given");
    let grants = granting_settings(&scratch, "grants.toml", "graph = \"g\"\n");
    let manifest = tooled(
        &scratch,
        TOOL_FLOW,
        &["review"],
        &[
            (
                "fetch",
                "{ action = \"read\", settings = [\"graph\", \"graph_files\"] }",
            ),
            (
                "exec",
                "{ action = \"run\", settings = [\"impact\"], when = \"impact\" }",
            ),
        ],
        "",
    );
    let sources = Sources {
        manifest: &manifest,
        models: None,
        grants: Some(&grants),
    };
    let expected = [
        ToolFault::SettingNotGiven {
            node_type: "fetch".to_owned(),
            setting: "graph_files".to_owned(),
        },
        ToolFault::SettingNotGiven {
            node_type: "exec".to_owned(),
            setting: "impact".to_owned(),
        },
    ];

    let record = scratch.path("run.toml");
    match runtime().block_on(start_in(sources, &record, &brief("x"), |_, _| echoing())) {
        Err(Refusal::Ungranted(faults)) => {
            assert_eq!(faults[..2], expected);
            assert_eq!(
                faults[0].to_string(),
                "the tool fetch names the setting graph_files, which the grants do not give; give it under [settings], as \"\" where the project has none"
            );
        }
        other => panic!("expected the settings refused, got {other:?}"),
    }
    assert!(!record.exists());
    let findings = check_in(sources, |_, _| echoing());
    for fault in expected {
        assert!(
            findings
                .iter()
                .any(|found| matches!(found, Finding::Tool(found) if *found == fault)),
            "{fault:?} in {findings:?}"
        );
    }
}

#[cfg(test)]
#[test]
fn refuses_when_performed() {
    let scratch = Scratch::new("refuses_when_performed");
    let grants = granting_settings(&scratch, "grants.toml", "graph = \"g\"\n");
    let manifest = tooled(
        &scratch,
        TOOL_FLOW,
        &["review"],
        &[
            ("fetch", "read"),
            ("exec", "{ action = \"run\", when = \"graph\" }"),
        ],
        "",
    );
    let sources = Sources {
        manifest: &manifest,
        models: None,
        grants: Some(&grants),
    };
    let expected = ToolFault::WhenPerformed {
        instance: "executed".to_owned(),
        node_type: "exec".to_owned(),
        when: "graph".to_owned(),
    };

    match runtime().block_on(start_in(
        sources,
        &scratch.path("run.toml"),
        &brief("x"),
        |_, _| echoing(),
    )) {
        Err(Refusal::Ungranted(faults)) => {
            assert_eq!(faults, std::slice::from_ref(&expected));
            assert_eq!(
                faults[0].to_string(),
                "the instance executed is performed by the tool exec, which is offered only where the setting graph is set and so may only be called"
            );
        }
        other => panic!("expected the instance refused, got {other:?}"),
    }
    assert!(
        check_in(sources, |_, _| echoing())
            .iter()
            .any(|found| matches!(found, Finding::Tool(found) if *found == expected))
    );
}

#[cfg(test)]
#[test]
fn offers_a_tool_only_where_set() {
    let scratch = Scratch::new("offers_a_tool_only_where_set");
    let flow = "name = \"asking\"\noutput = \"asker\"\n\n[instances.first]\nnode_type = \"begin\"\n\n[instances.asker]\nnode_type = \"ask\"\nbindings = { before = \"first\" }\ncalls = [\"fetch\", \"exec\"]\n";
    let manifest = tooled(
        &scratch,
        flow,
        &["review"],
        &[
            ("fetch", FIXED_FETCH),
            ("exec", "{ action = \"run\", when = \"graph\" }"),
        ],
        "\n[limits]\nmodel_calls = 8\n",
    );
    let offered = |settings: &str, run: &str| {
        let stub = Stub::replying(vec![("done".to_owned(), Vec::new())]);
        let models = models(&scratch, "models.toml", &stub);
        let grants = granting_settings(&scratch, "grants.toml", settings);
        let reached = runtime().block_on(start_in(
            Sources {
                manifest: &manifest,
                models: Some(&models),
                grants: Some(&grants),
            },
            &scratch.path(run),
            &brief("x"),
            |_, _| echoing(),
        ));
        completed(reached);
        let sent: serde_json::Value = serde_json::from_str(&stub.bodies()[0]).expect("JSON");
        sent["tools"]
            .as_array()
            .map(|tools| {
                tools
                    .iter()
                    .map(|tool| {
                        tool["function"]["name"]
                            .as_str()
                            .expect("a name")
                            .to_owned()
                    })
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default()
    };

    assert_eq!(offered("graph = \"g\"\n", "set.toml"), ["fetch", "exec"]);
    assert_eq!(offered("graph = \"\"\n", "empty.toml"), ["fetch"]);
}

#[cfg(test)]
#[test]
fn drops_unprovided_calls_in_invoked_workflows() {
    let scratch = Scratch::new("drops_unprovided_calls_in_invoked_workflows");
    stage(
        &scratch,
        "stage",
        &["add"],
        20,
        &[],
        "\n[tools]\nfetch = \"read\"\nexec = { action = \"run\", when = \"graph\" }\n",
    );
    scratch.write("stage/types.toml", format!("{TYPES}{STAGED}{TOOL_TYPES}"));
    scratch.write(
        "stage/flow.toml",
        "name = \"stage\"\noutput = \"s1\"\n\n[instances.first]\nnode_type = \"begin\"\n\n[instances.s1]\nnode_type = \"ask\"\nbindings = { before = \"first\" }\ncalls = [\"fetch\", \"exec\"]\n",
    );
    let outer = invoking(&scratch, 20, "");
    let projects = read_projects(&outer).expect("the projects read");
    assert_eq!(projects.each().count(), 2);
    let set = |text: &str| Prepared {
        container: echoing(),
        image: IMAGE.to_owned(),
        settings: vec![Setting {
            name: "graph".to_owned(),
            text: text.to_owned(),
        }],
    };
    let calls = |projects: &Projects| {
        projects
            .each()
            .last()
            .expect("a project")
            .definition()
            .instances[1]
            .calls
            .clone()
    };
    assert_eq!(
        calls(&provided(projects.clone(), Some(&set("g")))),
        ["fetch", "exec"]
    );
    assert_eq!(
        calls(&provided(projects.clone(), Some(&set("")))),
        ["fetch"]
    );
    assert_eq!(calls(&provided::<StandIn>(projects, None)), ["fetch"]);
}

#[cfg(test)]
#[test]
fn refuses_called_secret() {
    let scratch = Scratch::new("refuses_called_secret");
    let grants = granting_secret(&scratch);
    let record = scratch.path("run.toml");
    let sources = |manifest| Sources {
        manifest,
        models: None,
        grants: Some(&grants),
    };
    let calling = |calls: &str| {
        TOOL_FLOW.replace(
            "[instances.joined]\nnode_type = \"add\"\nbindings = { before = \"executed\" }\n",
            &format!(
                "[instances.joined]\nnode_type = \"add\"\nbindings = {{ before = \"executed\" }}\ncalls = [{calls}]\n"
            ),
        )
    };
    let flow = calling("\"fetch\", \"exec\"");
    assert_ne!(flow, TOOL_FLOW);
    // fetch shares exec's container, so it names the secret too.
    let manifest = tooled(
        &scratch,
        &flow,
        &["review"],
        &[
            (
                "fetch",
                "{ action = \"read\", container = \"gh\", secrets = [\"github\"] }",
            ),
            (
                "exec",
                "{ action = \"run\", container = \"gh\", secrets = [\"github\"] }",
            ),
        ],
        "",
    );
    let expected: Vec<ToolFault> = ["fetch", "exec"]
        .into_iter()
        .map(|node_type| ToolFault::SecretCalled {
            instance: "joined".to_owned(),
            node_type: node_type.to_owned(),
            container: "gh".to_owned(),
        })
        .collect();
    let stand_in = echoing();
    match runtime().block_on(start_in(
        sources(&manifest),
        &record,
        &brief("x"),
        |_, _| stand_in.clone(),
    )) {
        Err(Refusal::Ungranted(faults)) => {
            assert_eq!(faults, expected);
            assert_eq!(
                faults[1].to_string(),
                "the instance joined offers its model the tool exec, which runs in the container gh holding a secret; no model may be offered a tool of that container"
            );
        }
        other => panic!("expected the calls refused, got {other:?}"),
    }
    assert_eq!(steps(&stand_in), []);
    assert!(!record.exists());

    // The control: a call to a tool of another container.
    let manifest = tooled(
        &scratch,
        &calling("\"fetch\""),
        &["review"],
        &[
            ("fetch", "{ action = \"read\", container = \"look\" }"),
            (
                "exec",
                "{ action = \"run\", container = \"gh\", secrets = [\"github\"] }",
            ),
        ],
        "",
    );
    let findings = check_in(sources(&manifest), |_, _| echoing());
    assert!(
        !findings
            .iter()
            .any(|finding| matches!(finding, Finding::Tool(_))),
        "{findings:?}"
    );

    // In an invoked workflow, named within it.
    stage(
        &scratch,
        "stage",
        &["add"],
        20,
        &[],
        "\n[tools]\nexec = { action = \"run\", container = \"gh\", secrets = [\"github\"] }\n",
    );
    scratch.write("stage/types.toml", format!("{TYPES}{STAGED}{TOOL_TYPES}"));
    scratch.write(
        "stage/flow.toml",
        "name = \"stage\"\noutput = \"s1\"\n\n[instances.first]\nnode_type = \"begin\"\n\n[instances.s1]\nnode_type = \"add\"\nbindings = { before = \"first\" }\ncalls = [\"exec\"]\n",
    );
    let manifest = invoking(&scratch, 20, "");
    let invoked = scratch.path("stage/manifest.toml").display().to_string();
    let findings = check_in(sources(&manifest), |_, _| echoing());
    assert!(
        findings.iter().any(|finding| matches!(
            finding,
            Finding::Tool(ToolFault::Invoked { manifest, fault })
                if *manifest == invoked
                    && **fault == ToolFault::SecretCalled {
                        instance: "s1".to_owned(),
                        node_type: "exec".to_owned(),
                        container: "gh".to_owned(),
                    }
        )),
        "{findings:?}"
    );
}

#[cfg(test)]
#[test]
fn refuses_ungranted_folder() {
    let scratch = Scratch::new("refuses_ungranted_folder");
    std::fs::create_dir_all(scratch.path("project")).expect("the folder");
    let grants = scratch.write(
        "grants.toml",
        format!(
            "image = \"{IMAGE}\"\nactions = [\"read\", \"run\"]\n\n[folders.project]\npath = \"project\"\n"
        ),
    );
    let record = scratch.path("run.toml");
    let sources = |manifest| Sources {
        manifest,
        models: None,
        grants: Some(&grants),
    };
    let manifest = tooled(
        &scratch,
        TOOL_FLOW,
        &["review"],
        &[
            (
                "fetch",
                "{ action = \"read\", container = \"look\", folders = { notes = \"read-only\", project = \"read-only\" } }",
            ),
            (
                "exec",
                "{ action = \"run\", container = \"other\", folders = { cache = \"read-only\", project = \"copy\" } }",
            ),
        ],
        "",
    );
    let expected = [
        ToolFault::FolderNotGranted {
            node_type: "fetch".to_owned(),
            folder: "notes".to_owned(),
        },
        ToolFault::FolderNotGranted {
            node_type: "exec".to_owned(),
            folder: "cache".to_owned(),
        },
        ToolFault::CopyNotGranted {
            node_type: "exec".to_owned(),
            folder: "project".to_owned(),
        },
    ];

    let stand_in = echoing();
    match runtime().block_on(start_in(
        sources(&manifest),
        &record,
        &brief("x"),
        |_, _| stand_in.clone(),
    )) {
        Err(Refusal::Ungranted(faults)) => {
            assert_eq!(faults, expected);
            assert_eq!(
                faults[0].to_string(),
                "the tool fetch names the folder notes, which the grants do not grant"
            );
            assert_eq!(
                faults[2].to_string(),
                "the tool exec works on a copy of the folder project, which the grants do not make writable"
            );
        }
        other => panic!("expected the folders refused, got {other:?}"),
    }
    assert_eq!(steps(&stand_in), []);
    assert!(!record.exists());
    assert!(!scratch.path("run.toml.lock").exists());

    let findings = check_in(sources(&manifest), |_, _| echoing());
    let tools: Vec<&ToolFault> = findings
        .iter()
        .filter_map(|finding| match finding {
            Finding::Tool(fault) => Some(fault),
            _ => None,
        })
        .collect();
    assert_eq!(tools, expected.iter().collect::<Vec<_>>());

    // The control: a read-only view of a folder granted read-only.
    let manifest = tooled(
        &scratch,
        TOOL_FLOW,
        &["review"],
        &[
            (
                "fetch",
                "{ action = \"read\", container = \"look\", folders = { project = \"read-only\" } }",
            ),
            ("exec", "run"),
        ],
        "",
    );
    awaiting(runtime().block_on(start_in(
        sources(&manifest),
        &record,
        &brief("x"),
        |_, _| echoing(),
    )));

    // The control: a copy of a folder granted writable.
    let writable = scratch.write(
        "writable.toml",
        format!(
            "image = \"{IMAGE}\"\nactions = [\"read\", \"run\"]\n\n[folders.project]\npath = \"project\"\nwritable = true\n"
        ),
    );
    let manifest = tooled(
        &scratch,
        TOOL_FLOW,
        &["review"],
        &[
            ("fetch", "read"),
            (
                "exec",
                "{ action = \"run\", container = \"try\", folders = { project = \"copy\" } }",
            ),
        ],
        "",
    );
    awaiting(runtime().block_on(start_in(
        Sources {
            manifest: &manifest,
            models: None,
            grants: Some(&writable),
        },
        &scratch.path("copied.toml"),
        &brief("x"),
        |_, _| echoing(),
    )));
}

#[cfg(test)]
#[test]
fn docker_not_ready_refused() {
    let scratch = Scratch::new("docker_not_ready_refused");
    let manifest = tooled(
        &scratch,
        TOOL_FLOW,
        &["review"],
        &[("fetch", "read"), ("exec", "run")],
        "",
    );
    let record = scratch.path("run.toml");
    let docker = format!("\n[docker]\nimage = \"{IMAGE}\"\nruntime = \"sysbox-runc\"\n");
    let with = scratch.write(
        "with.toml",
        format!("image = \"{IMAGE}\"\nactions = [\"read\", \"run\"]\n{docker}"),
    );
    let without = granting(&scratch, "\"read\", \"run\"");
    let sources = |grants| Sources {
        manifest: &manifest,
        models: None,
        grants: Some(grants),
    };
    let missing = NotReady::NoRuntime {
        runtime: "sysbox-runc".to_owned(),
    };
    let unready = || echoing().docker_not_ready(vec![missing.clone()]);

    let stand_in = unready();
    let started = runtime().block_on(start_in(sources(&with), &record, &brief("x"), |_, _| {
        stand_in.clone()
    }));
    match started {
        Err(Refusal::Ungranted(faults)) => {
            assert_eq!(faults, [ToolFault::NotReady(missing.clone())]);
        }
        other => panic!("expected the engine refused, got {other:?}"),
    }
    assert!(!record.exists());
    assert_eq!(stand_in.asked(), [Asked::Ready, Asked::ReadyDocker]);

    let findings = check_in(sources(&with), |_, _| unready());
    assert!(
        matches!(
            findings.as_slice(),
            [Finding::Tool(ToolFault::NotReady(NotReady::NoRuntime { runtime }))] if runtime == "sysbox-runc"
        ),
        "{findings:?}"
    );

    // Without the grant, the same stand-in is never asked about an engine.
    let stand_in = unready();
    awaiting(
        runtime().block_on(start_in(sources(&without), &record, &brief("x"), |_, _| {
            stand_in.clone()
        })),
    );
    assert!(!stand_in.asked().contains(&Asked::ReadyDocker));
    std::fs::remove_file(&record).expect("the record removed");

    // The engine found makeable, the run starts.
    awaiting(
        runtime().block_on(start_in(sources(&with), &record, &brief("x"), |_, _| {
            echoing()
        })),
    );
}

#[cfg(test)]
#[test]
fn unreachable_engine_not_refused() {
    let scratch = Scratch::new("unreachable_engine_not_refused");
    let grants = granting(&scratch, "\"read\", \"run\"");
    let manifest = tooled(
        &scratch,
        TOOL_FLOW,
        &["review"],
        &[("fetch", "read"), ("exec", "run")],
        "",
    );
    let sources = Sources {
        manifest: &manifest,
        models: None,
        grants: Some(&grants),
    };
    let record = scratch.path("run.toml");
    let failure = EngineFailure {
        message: "error during connect".to_owned(),
    };
    let unreachable =
        || StandIn::failing(&failure.message).not_ready(NotReady::Engine(failure.clone()));
    let left = |stopped: Result<Stopped, Refusal>| match stopped {
        Ok(Stopped {
            outcome: Outcome::Awaiting(activation),
            unkept: None,
            engine: Some(engine),
            routes: _,
            path: _,
            default: _,
            defaults_taken: _,
            short: _,
        }) => {
            assert_eq!(engine, failure);
            activation.instance().to_owned()
        }
        other => panic!("expected the step left for the engine, got {other:?}"),
    };

    let started = runtime().block_on(start_in(sources, &record, &brief("x"), |_, _| {
        unreachable()
    }));
    assert_eq!(left(started), "fetched");

    let answered = runtime().block_on(answer_in(
        sources,
        &record,
        "fetched",
        Some("typed"),
        None,
        |_, _| unreachable(),
    ));
    assert_eq!(left(answered), "executed");

    let findings = check_in(sources, |_, _| unreachable());
    assert!(
        matches!(
            findings.as_slice(),
            [Finding::Tool(ToolFault::NotReady(NotReady::Engine(_)))]
        ),
        "{findings:?}"
    );
}

#[cfg(test)]
#[test]
fn check_reports_tool_environment() {
    let scratch = Scratch::new("check_reports_tool_environment");
    let grants = granting(&scratch, "\"read\", \"run\"");
    let unlisted = format!("python@sha256:{}", "9".repeat(64));
    let checked = |exec: &str, stand_in: StandIn| {
        let manifest = tooled(
            &scratch,
            TOOL_FLOW,
            &["review"],
            &[("fetch", "read"), ("exec", exec)],
            "",
        );
        check_in(
            Sources {
                manifest: &manifest,
                models: None,
                grants: Some(&grants),
            },
            |_, _| stand_in,
        )
    };

    let stand_in = echoing();
    let findings = checked(
        &format!("{{ action = \"run\", container = \"e\", image = \"{unlisted}\" }}"),
        stand_in.clone(),
    );
    assert!(
        matches!(
            findings.as_slice(),
            [Finding::Tool(ToolFault::ImageNotGranted { node_type, image })] if node_type == "exec" && *image == unlisted
        ),
        "{findings:?}"
    );

    let absent = crate::NotReady::Absent {
        image: PYTHON.to_owned(),
    };
    let findings = checked(
        &format!("{{ action = \"run\", container = \"py\", image = \"{PYTHON}\" }}"),
        stand_in.clone().not_ready_for(PYTHON, absent.clone()),
    );
    assert!(
        matches!(findings.as_slice(), [Finding::Tool(ToolFault::NotReady(why))] if *why == absent),
        "{findings:?}"
    );
    assert_eq!(steps(&stand_in), []);
}

/// A project in `scratch` whose `first` is followed by each of `steps` - a
/// command a script names, performed by a tool of its own - and then by
/// `after`, from the tests' types beside a `pair` joining two notes. Each
/// step is `(tool, entry, command)`: the tool's node type, its manifest
/// entry, and the command its script gives. `after` is the instances that
/// follow, as the workflow document writes them, and `output` the designated
/// instance.
#[cfg(test)]
fn stepping(
    scratch: &Scratch,
    steps: &[(&str, &str, &str)],
    after: &str,
    output: &str,
    grants: &str,
) -> (std::path::PathBuf, std::path::PathBuf) {
    project(scratch, "add", 5);
    let mut types = String::from(
        "[types.pair]\nrequired = { a = \"note\", b = \"note\" }\noutput = \"note\"\n",
    );
    let mut flow = format!(
        "name = \"stepping\"\noutput = \"{output}\"\n\n[instances.first]\nnode_type = \"begin\"\n"
    );
    let mut scripts = String::from("begin = \"begin.lua\"\npair = \"pair.lua\"\n");
    let mut tools = String::new();
    scratch.write(
        "pair.lua",
        "local given, host = ...\nreturn host.compose(host.output, {given.a, given.b}, '|')\n",
    );
    for (tool, entry, command) in steps {
        types.push_str(&format!(
            "\n[types.{tool}_says]\nrequired = {{ before = \"note\" }}\noutput = \"note\"\n\n[types.{tool}]\nrequired = {{ command = \"note\" }}\noutput = \"note\"\n"
        ));
        flow.push_str(&format!(
            "\n[instances.{tool}_said]\nnode_type = \"{tool}_says\"\nbindings = {{ before = \"first\" }}\n\n[instances.{tool}_done]\nnode_type = \"{tool}\"\nbindings = {{ command = \"{tool}_said\" }}\n"
        ));
        scratch.write(
            &format!("{tool}_says.lua"),
            format!("local given, host = ...\nreturn host.text(host.output, [==[{command}]==])\n"),
        );
        scripts.push_str(&format!("{tool}_says = \"{tool}_says.lua\"\n"));
        tools.push_str(&format!("{tool} = {entry}\n"));
    }
    flow.push_str(after);
    scratch.write("steps.toml", types);
    scratch.write("flow.toml", flow);
    let manifest = scratch.write(
        "manifest.toml",
        format!(
            "workflow = \"flow.toml\"\ntypes = [\"types.toml\", \"steps.toml\"]\nbudget = 20\npersons = [\"review\"]\n\n[scripts]\n{scripts}\n[tools]\n{tools}"
        ),
    );
    let grants = scratch.write("grants.toml", grants);
    (manifest, grants)
}

#[cfg(test)]
#[test]
fn environments_end_to_end() {
    needs_docker();
    needs_image(PYTHON);
    let scratch = Scratch::new("environments_end_to_end");
    let python = format!("{{ action = \"run\", container = \"py\", image = \"{PYTHON}\" }}");
    let (manifest, grants) = stepping(
        &scratch,
        &[
            (
                "inpy",
                &python,
                "python3 -c 'print(2 + 3)'; cd ~ && touch here && echo home",
            ),
            (
                "plain",
                "\"run\"",
                "command -v python3 || echo no-python; cd ~ && touch here && echo home",
            ),
        ],
        "\n[instances.both]\nnode_type = \"pair\"\nbindings = { a = \"inpy_done\", b = \"plain_done\" }\n",
        "both",
        &format!("image = \"{IMAGE}\"\nimages = [\"{PYTHON}\"]\nactions = [\"run\"]\n"),
    );
    let record = scratch.path("run.toml");

    let result = completed(runtime().block_on(start(
        Sources {
            manifest: &manifest,
            models: None,
            grants: Some(&grants),
        },
        &record,
        &brief("x"),
    )));

    assert_eq!(
        result,
        "exit status 0\n5\nhome\n|exit status 0\nno-python\nhome\n"
    );
    assert_eq!(labelled(&record), Vec::<String>::new());
}

#[cfg(test)]
#[test]
fn environment_shared_end_to_end() {
    needs_docker();
    let scratch = Scratch::new("environment_shared_end_to_end");
    let build = "{ action = \"run\", container = \"build\" }";
    let (manifest, grants) = stepping(
        &scratch,
        &[
            ("make", build, "echo made > /tmp/shared && echo ok"),
            ("usemade", build, "cat /tmp/shared"),
            (
                "peek",
                "{ action = \"run\", container = \"other\" }",
                "cat /tmp/shared 2>/dev/null || echo none",
            ),
        ],
        "\n[instances.seen]\nnode_type = \"pair\"\nbindings = { a = \"usemade_done\", b = \"peek_done\" }\n\n[instances.reviewed]\nnode_type = \"review\"\nbindings = { before = \"seen\" }\n",
        "reviewed",
        &format!("image = \"{IMAGE}\"\nactions = [\"run\"]\n"),
    );
    // make runs before usemade: usemade's command waits on make's output.
    let flow = std::fs::read_to_string(scratch.path("flow.toml"))
        .expect("the flow")
        .replace(
            "[instances.usemade_said]\nnode_type = \"usemade_says\"\nbindings = { before = \"first\" }",
            "[instances.usemade_said]\nnode_type = \"usemade_says\"\nbindings = { before = \"make_done\" }",
        )
        .replace(
            "[instances.peek_said]\nnode_type = \"peek_says\"\nbindings = { before = \"first\" }",
            "[instances.peek_said]\nnode_type = \"peek_says\"\nbindings = { before = \"make_done\" }",
        );
    scratch.write("flow.toml", flow);
    let record = scratch.path("run.toml");

    let awaited = awaiting(runtime().block_on(start(
        Sources {
            manifest: &manifest,
            models: None,
            grants: Some(&grants),
        },
        &record,
        &brief("x"),
    )));

    assert_eq!(awaited.instance(), "reviewed");
    assert_eq!(
        input(&awaited, "before"),
        "exit status 0\nmade\n|exit status 0\nnone\n"
    );
    assert_eq!(labelled(&record), Vec::<String>::new());
}

#[cfg(test)]
#[test]
fn views_end_to_end() {
    needs_docker();
    let scratch = Scratch::new("views_end_to_end");
    scratch.write("w/seed.txt", "seed\n");
    let (manifest, grants) = stepping(
        &scratch,
        &[
            (
                "look",
                "{ action = \"run\", container = \"look\", folders = { w = \"read-only\" } }",
                "cat w/seed.txt; echo look > w/look.txt || echo refused",
            ),
            ("make", "\"run\"", "echo made > w/made.txt && echo made"),
            (
                "try",
                "{ action = \"run\", container = \"try\", folders = { w = \"copy\" } }",
                "echo tried > w/try.txt && echo more >> w/seed.txt && cat w/seed.txt w/try.txt",
            ),
        ],
        "\n[instances.both]\nnode_type = \"pair\"\nbindings = { a = \"look_done\", b = \"make_done\" }\n\n[instances.all]\nnode_type = \"pair\"\nbindings = { a = \"both\", b = \"try_done\" }\n",
        "all",
        &format!(
            "image = \"{IMAGE}\"\nactions = [\"run\"]\n\n[folders.w]\npath = \"w\"\nwritable = true\n"
        ),
    );
    let record = scratch.path("run.toml");

    let result = completed(runtime().block_on(start(
        Sources {
            manifest: &manifest,
            models: None,
            grants: Some(&grants),
        },
        &record,
        &brief("x"),
    )));

    let parts: Vec<&str> = result.split('|').collect();
    let [look, make, tried] = parts[..] else {
        panic!("expected three outputs, got {result}");
    };
    assert!(
        look.starts_with("exit status 0\nseed\n")
            && look.contains("Read-only file system")
            && look.ends_with("refused\n"),
        "{look}"
    );
    assert_eq!(make, "exit status 0\nmade\n");
    assert_eq!(tried, "exit status 0\nseed\nmore\ntried\n");
    assert!(!scratch.path("w/look.txt").exists());
    assert!(!scratch.path("w/try.txt").exists());
    assert_eq!(
        std::fs::read_to_string(scratch.path("w/made.txt")).expect("made.txt"),
        "made\n"
    );
    assert_eq!(
        std::fs::read_to_string(scratch.path("w/seed.txt")).expect("seed.txt"),
        "seed\n"
    );
    assert_eq!(labelled(&record), Vec::<String>::new());
}

#[cfg(test)]
#[test]
fn person_routes() {
    let scratch = Scratch::new("person_routes");
    let manifest = project(&scratch, "add", 10);
    // `second` becomes a router a person performs, with `third` and a fourth
    // instance after it.
    scratch.write(
        "types.toml",
        format!("{TYPES}\n[types.choose]\nrequired = {{ before = \"note\" }}\nroutes = true\n"),
    );
    scratch.write(
        "flow.toml",
        "name = \"routed\"\noutput = \"third\"\n\n[instances.first]\nnode_type = \"begin\"\n\n[instances.second]\nnode_type = \"choose\"\nbindings = { before = \"first\" }\nbranches = { third = [\"third\"], fourth = [\"fourth\"] }\n\n[instances.third]\nnode_type = \"add\"\nbindings = { before = { from = \"second\", input = \"before\" } }\n\n[instances.fourth]\nnode_type = \"add\"\nbindings = { before = { from = \"second\", input = \"before\" } }\n",
    );
    let text = std::fs::read_to_string(&manifest).expect("the manifest");
    std::fs::write(
        &manifest,
        text.replace("persons = [\"review\"]", "persons = [\"choose\"]"),
    )
    .expect("the manifest");
    let sources = Sources {
        manifest: &manifest,
        models: None,
        grants: None,
    };
    let record = scratch.path("run.toml");

    // Stopped at the router's step, with the instances it may name.
    let stopped = runtime()
        .block_on(start(sources, &record, &brief("x")))
        .expect("it starts");
    let Outcome::Awaiting(step) = &stopped.outcome else {
        panic!("the router's step is awaited: {stopped:?}")
    };
    assert_eq!(step.instance(), "second");
    assert_eq!(
        stopped.routes,
        Some(vec!["third".to_owned(), "fourth".to_owned()])
    );

    // Answered through the record's file with a route and no text, the run
    // goes on where named, given what the router was given.
    let answered = runtime().block_on(answer(
        sources,
        &record,
        "second",
        None,
        Some(&["third".to_owned()]),
    ));
    assert_eq!(completed(answered), "x+a+c");
}

/// `person_routes`' project, its router `second` declaring `default`, its routes to `third`,
/// the output, and to `fourth`.
#[cfg(test)]
fn defaulting(scratch: &Scratch, default: &str) -> PathBuf {
    let manifest = project(scratch, "add", 10);
    scratch.write(
        "types.toml",
        format!("{TYPES}\n[types.choose]\nrequired = {{ before = \"note\" }}\nroutes = true\n"),
    );
    scratch.write(
        "flow.toml",
        format!("name = \"routed\"\noutput = \"third\"\n\n[instances.first]\nnode_type = \"begin\"\n\n[instances.second]\nnode_type = \"choose\"\nbindings = {{ before = \"first\" }}\nbranches = {{ third = [\"third\"], fourth = [\"fourth\"] }}\n{default}\n\n[instances.third]\nnode_type = \"add\"\nbindings = {{ before = {{ from = \"second\", input = \"before\" }} }}\n\n[instances.fourth]\nnode_type = \"add\"\nbindings = {{ before = {{ from = \"second\", input = \"before\" }} }}\n"),
    );
    let text = std::fs::read_to_string(&manifest).expect("the manifest");
    std::fs::write(
        &manifest,
        text.replace("persons = [\"review\"]", "persons = [\"choose\"]"),
    )
    .expect("the manifest");
    manifest
}

#[cfg(test)]
#[test]
fn person_router_takes_its_default_where_nobody_answers() {
    let scratch = Scratch::new("person_router_takes_its_default_where_nobody_answers");
    let manifest = defaulting(&scratch, "default = \"third\"");
    let sources = Sources {
        manifest: &manifest,
        models: None,
        grants: None,
    };
    let record = scratch.path("run.toml");

    // Started without asking, the run goes past the router on its default, saying so.
    let stopped = runtime()
        .block_on(start(sources, &record, &brief("x")))
        .expect("it starts");
    assert_eq!(
        stopped.defaults_taken,
        [("second".to_owned(), "third".to_owned())]
    );
    assert_eq!(completed(Ok(stopped)), "x+a+c");

    // The record holds the route as any answered: a resume replays it and asks nothing.
    let resumed = runtime().block_on(resume(sources, &record));
    assert_eq!(completed(resumed), "x+a+c");

    // A run held at the router, as one asking leaves it, resumed without asking takes the default.
    let later = scratch.path("later.toml");
    let (stopped, live) = runtime()
        .block_on(start_live(sources, &later, &brief("x")))
        .expect("it starts");
    assert!(
        matches!(&stopped.outcome, Outcome::Awaiting(_)),
        "{stopped:?}"
    );
    drop(live);
    let resumed = runtime()
        .block_on(resume(sources, &later))
        .expect("it resumes");
    assert_eq!(
        resumed.defaults_taken,
        [("second".to_owned(), "third".to_owned())]
    );
    assert_eq!(completed(Ok(resumed)), "x+a+c");

    // Held in this process, as a run answering from standard input is, it asks: the default is
    // offered, not taken, and the route given is the one followed.
    let held = scratch.path("held.toml");
    let (stopped, mut live) = runtime()
        .block_on(start_live(sources, &held, &brief("x")))
        .expect("it starts");
    assert!(
        matches!(&stopped.outcome, Outcome::Awaiting(step) if step.instance() == "second"),
        "{stopped:?}"
    );
    assert_eq!(
        stopped.default,
        Some(("third".to_owned(), vec!["third".to_owned()]))
    );
    assert!(stopped.defaults_taken.is_empty());
    let answered = runtime().block_on(live.answer("second", None, Some(&["fourth".to_owned()])));
    let Ok(Stopped {
        outcome: Outcome::Ended(RunEnding::Quiescent { .. }),
        ..
    }) = answered
    else {
        panic!("the run went on to fourth, which is not its output: {answered:?}")
    };
}

#[cfg(test)]
#[test]
fn default_taken_after_an_answer() {
    let scratch = Scratch::new("default_taken_after_an_answer");
    let manifest = defaulting(&scratch, "default = \"third\"");
    // A person's step `rev` before the router, which a person answers with text.
    let flow = scratch.path("flow.toml");
    let text = std::fs::read_to_string(&flow).expect("the flow");
    let text = text
        .replace(
            "[instances.second]\nnode_type = \"choose\"\nbindings = { before = \"first\" }",
            "[instances.rev]\nnode_type = \"review\"\nbindings = { before = \"first\" }\n\n[instances.second]\nnode_type = \"choose\"\nbindings = { before = \"rev\" }",
        );
    std::fs::write(&flow, text).expect("the flow");
    let text = std::fs::read_to_string(&manifest).expect("the manifest");
    std::fs::write(
        &manifest,
        text.replace(
            "persons = [\"choose\"]",
            "persons = [\"review\", \"choose\"]",
        ),
    )
    .expect("the manifest");
    let sources = Sources {
        manifest: &manifest,
        models: None,
        grants: None,
    };
    let record = scratch.path("run.toml");

    // Held at the step with no default, as before.
    let stopped = runtime()
        .block_on(start(sources, &record, &brief("x")))
        .expect("it starts");
    assert!(
        matches!(&stopped.outcome, Outcome::Awaiting(step) if step.instance() == "rev"),
        "{stopped:?}"
    );
    assert!(stopped.defaults_taken.is_empty());

    // Answered without asking, the run takes the router's default after the answer.
    let answered = runtime()
        .block_on(answer(sources, &record, "rev", Some("ok"), None))
        .expect("it is answered");
    assert_eq!(
        answered.defaults_taken,
        [("second".to_owned(), "third".to_owned())]
    );
    assert_eq!(completed(Ok(answered)), "ok+c");
}

#[cfg(test)]
#[test]
fn defaults_that_cannot_be_taken_refused_by_check() {
    let scratch = Scratch::new("defaults_that_cannot_be_taken_refused_by_check");
    let manifest = defaulting(&scratch, "default = \"gone\"");
    let sources = Sources {
        manifest: &manifest,
        models: None,
        grants: None,
    };
    let said: Vec<String> = check(sources).iter().map(ToString::to_string).collect();
    assert_eq!(
        said,
        ["the instance 'second' takes 'gone' where nobody answers, which is none of its branches"]
    );

    // On a router no person performs, a default could never be taken either.
    let text = std::fs::read_to_string(&manifest).expect("the manifest");
    std::fs::write(
        &manifest,
        text.replace("persons = [\"choose\"]", "persons = [\"review\"]"),
    )
    .expect("the manifest");
    scratch.write(
        "choose.lua",
        "local given, host = ...\nhost.route({ \"third\" })\n",
    );
    let text = std::fs::read_to_string(&manifest).expect("the manifest");
    std::fs::write(
        &manifest,
        text.replace("[scripts]\n", "[scripts]\nchoose = \"choose.lua\"\n"),
    )
    .expect("the manifest");
    let manifest_flow = scratch.path("flow.toml");
    let flow = std::fs::read_to_string(&manifest_flow).expect("the flow");
    std::fs::write(
        &manifest_flow,
        flow.replace("default = \"gone\"", "default = \"third\""),
    )
    .expect("the flow");
    let said: Vec<String> = check(sources).iter().map(ToString::to_string).collect();
    assert_eq!(
        said,
        ["the instance 'second' declares a default, which only a router a person performs takes"]
    );
}

#[cfg(test)]
#[test]
fn person_routes_into_an_alternative() {
    let scratch = Scratch::new("person_routes_into_an_alternative");
    let manifest = project(&scratch, "add", 10);
    // A router a person performs, and `join` entered from it only through
    // the second source its binding names.
    scratch.write(
        "types.toml",
        format!("{TYPES}\n[types.choose]\nrequired = {{ before = \"note\" }}\nroutes = true\n"),
    );
    scratch.write(
        "flow.toml",
        "name = \"routed\"\noutput = \"join\"\n\n[instances.first]\nnode_type = \"begin\"\n\n[instances.second]\nnode_type = \"choose\"\nbindings = { before = \"first\" }\nbranches = { third = [\"third\"], skip = [\"join\"] }\n\n[instances.third]\nnode_type = \"add\"\nbindings = { before = { from = \"second\", input = \"before\" } }\n\n[instances.join]\nnode_type = \"add\"\nbindings = { before = { either = [\"third\", { from = \"second\", input = \"before\" }] } }\n",
    );
    let text = std::fs::read_to_string(&manifest).expect("the manifest");
    std::fs::write(
        &manifest,
        text.replace("persons = [\"review\"]", "persons = [\"choose\"]"),
    )
    .expect("the manifest");
    let sources = Sources {
        manifest: &manifest,
        models: None,
        grants: None,
    };

    // The router's choices name `join`; each way gives it what was made.
    for (file, route, result) in [
        ("skip.toml", "join", "x+a+c"),
        ("third.toml", "third", "x+a+c+c"),
    ] {
        let record = scratch.path(file);
        let stopped = runtime()
            .block_on(start(sources, &record, &brief("x")))
            .expect("it starts");
        assert_eq!(
            stopped.routes,
            Some(vec!["third".to_owned(), "join".to_owned()])
        );
        let answered = runtime().block_on(answer(
            sources,
            &record,
            "second",
            None,
            Some(&[route.to_owned()]),
        ));
        assert_eq!(completed(answered), result);
    }
}

// --- workflows invoked as nodes ---------------------------------------------------

/// A node type the invoking workflows' steps are of, performed by the
/// workflow in `stage/`, filling its instance `first`.
#[cfg(test)]
const STAGED: &str = "\n[types.staged]\nrequired = { first = \"note\" }\noutput = \"note\"\n";

/// The scripts' table every test manifest names.
#[cfg(test)]
const SCRIPTS_TABLE: &str = "[scripts]\nbegin = \"begin.lua\"\nask = \"ask.lua\"\nadd = \"add.lua\"\nbroken = \"broken.lua\"\nstop = \"stop.lua\"\n";

/// The manifest of a workflow in `scratch`'s folder `folder`: `first` begins from its brief, then
/// `s1`, `s2` and on, of the node types of `rest`, each take what came before, the last
/// designated. `persons` perform what they name, and `extra` follows its scripts' table.
#[cfg(test)]
fn stage(
    scratch: &Scratch,
    folder: &str,
    rest: &[&str],
    budget: usize,
    persons: &[&str],
    extra: &str,
) -> std::path::PathBuf {
    scratch.write(&format!("{folder}/types.toml"), format!("{TYPES}{STAGED}"));
    for (file, text) in SCRIPTS {
        scratch.write(&format!("{folder}/{file}"), text);
    }
    let mut instances = "[instances.first]\nnode_type = \"begin\"\n".to_owned();
    let mut before = "first".to_owned();
    for (n, node_type) in rest.iter().enumerate() {
        let name = format!("s{}", n + 1);
        instances.push_str(&format!(
            "\n[instances.{name}]\nnode_type = \"{node_type}\"\nbindings = {{ before = \"{before}\" }}\n"
        ));
        before = name;
    }
    scratch.write(
        &format!("{folder}/flow.toml"),
        format!("name = \"{folder}\"\noutput = \"{before}\"\n\n{instances}"),
    );
    let persons: Vec<String> = persons.iter().map(|p| format!("\"{p}\"")).collect();
    scratch.write(
        &format!("{folder}/manifest.toml"),
        format!(
            "workflow = \"flow.toml\"\ntypes = [\"types.toml\"]\nbudget = {budget}\npersons = [{}]\n\n{SCRIPTS_TABLE}{extra}",
            persons.join(", ")
        ),
    )
}

/// The manifest of the invoking workflow in `scratch`: `first` begins, `second` is a step the
/// workflow in `stage/` performs, given what `first` made, and `third` adds. A person performs
/// `review`, and `extra` follows its workflows' table.
#[cfg(test)]
fn invoking(scratch: &Scratch, budget: usize, extra: &str) -> std::path::PathBuf {
    project(scratch, "add", budget);
    scratch.write("types.toml", format!("{TYPES}{STAGED}"));
    scratch.write(
        "flow.toml",
        "name = \"invoking\"\noutput = \"third\"\n\n[instances.first]\nnode_type = \"begin\"\n\n[instances.second]\nnode_type = \"staged\"\nbindings = { first = \"first\" }\n\n[instances.third]\nnode_type = \"add\"\nbindings = { before = \"second\" }\n",
    );
    scratch.write(
        "manifest.toml",
        format!(
            "workflow = \"flow.toml\"\ntypes = [\"types.toml\"]\nbudget = {budget}\npersons = [\"review\"]\n\n{SCRIPTS_TABLE}\n[workflows]\nstaged = \"stage/manifest.toml\"\n{extra}"
        ),
    )
}

/// The sources of a run of `manifest` with no model mapping and no grants.
#[cfg(test)]
fn plain(manifest: &std::path::Path) -> Sources<'_> {
    Sources {
        manifest,
        models: None,
        grants: None,
    }
}

/// The run of `manifest` with the mapping `models` and no grants.
#[cfg(test)]
fn mapped<'a>(manifest: &'a std::path::Path, models: &'a std::path::Path) -> Sources<'a> {
    Sources {
        manifest,
        models: Some(models),
        grants: None,
    }
}

/// The value a record's text gives `key` at its top, as written.
#[cfg(test)]
fn top_value(record: &str, key: &str) -> String {
    record
        .lines()
        .find_map(|line| line.strip_prefix(&format!("{key} = ")))
        .unwrap_or_else(|| panic!("no {key} in {record}"))
        .trim_matches('"')
        .to_owned()
}

/// The step a run awaits inside a workflow it invoked, with the path to it,
/// its record kept and no engine failure beside it - or a panic naming how
/// it stopped.
#[cfg(test)]
fn awaiting_inside(stopped: Result<Stopped, Refusal>) -> (Vec<String>, Activation) {
    match stopped {
        Ok(Stopped {
            outcome: Outcome::Awaiting(activation),
            unkept: None,
            engine: None,
            routes: _,
            path,
            default: _,
            defaults_taken: _,
            short: _,
        }) => (path, activation),
        other => panic!("expected the run to await a step, got {other:?}"),
    }
}

#[cfg(test)]
#[test]
fn performs_invoked() {
    let scratch = Scratch::new("performs_invoked");
    stage(&scratch, "stage", &["add"], 20, &[], "");
    let manifest = invoking(&scratch, 20, "");
    let record = scratch.path("run.toml");

    let stopped = runtime().block_on(start(plain(&manifest), &record, &brief("x")));
    // first x+a; second the invoked run: its own first x+a+a, then s1 +c;
    // third +c.
    assert_eq!(completed(stopped), "x+a+a+c+c");

    // The invoked run was given what first made, under its own first, and
    // nothing of it went to the invoking workflow's first.
    let inner = std::fs::read_to_string(scratch.path("run.toml.invoked/2-second.toml"))
        .expect("the invoked run's record");
    assert!(inner.contains("text = \"x+a\""), "{inner}");
    let outer = std::fs::read_to_string(&record).expect("the record");
    assert!(outer.contains("text = \"x\""), "{outer}");
    assert!(!outer.contains("text = \"x+a+a\"\n\n[context"), "{outer}");
}

#[cfg(test)]
proptest! {
    #![proptest_config(ProptestConfig::with_cases(48))]
    /// For any text, given as the input of a step whose workflow hands its
    /// argument back as its result, the step's output is that text.
    #[test]
    fn invoked_text_kept_exactly(text in any_answer()) {
        let scratch = Scratch::new("invoked_text_kept_exactly");
        let echo = "\n[types.echo]\nrequired = { brief = \"note\" }\noutput = \"note\"\n";
        let script = "local given, host = ...\nreturn host.text(host.output, given.brief:render())\n";
        for folder in ["", "stage/"] {
            scratch.write(&format!("{folder}types.toml"), format!("{TYPES}{STAGED}{echo}"));
            scratch.write(&format!("{folder}echo.lua"), script);
        }
        scratch.write(
            "stage/flow.toml",
            "name = \"stage\"\noutput = \"first\"\n\n[instances.first]\nnode_type = \"echo\"\n",
        );
        scratch.write(
            "stage/manifest.toml",
            "workflow = \"flow.toml\"\ntypes = [\"types.toml\"]\nbudget = 5\n\n[scripts]\necho = \"echo.lua\"\n",
        );
        scratch.write(
            "flow.toml",
            "name = \"invoking\"\noutput = \"second\"\n\n[instances.given]\nnode_type = \"echo\"\n\n[instances.second]\nnode_type = \"staged\"\nbindings = { first = \"given\" }\n",
        );
        let manifest = scratch.write(
            "manifest.toml",
            "workflow = \"flow.toml\"\ntypes = [\"types.toml\"]\nbudget = 5\n\n[scripts]\necho = \"echo.lua\"\n\n[workflows]\nstaged = \"stage/manifest.toml\"\n",
        );
        let arguments = [Argument::Parameter {
            instance: "given".to_owned(),
            parameter: "brief".to_owned(),
            text: text.clone(),
        }];
        let stopped = runtime().block_on(start(plain(&manifest), &scratch.path("run.toml"), &arguments));
        prop_assert_eq!(completed(stopped), text);
    }
}

#[cfg(test)]
#[test]
fn model_calls_an_invoked_workflow() {
    // The invoked workflow's last script makes a text, or a composition of the same text.
    let whole = called_by_a_model(None);
    let composing = "local given, host = ...\nreturn host.compose(host.output, { given.before, host.text('sign', '+c') }, '')\n";
    assert_eq!(called_by_a_model(Some(composing)), whole);
}

/// What a model is sent that calls twice for a step a workflow performs, whose last script is
/// `last` where given.
#[cfg(test)]
fn called_by_a_model(last: Option<&str>) -> Vec<String> {
    let scratch = Scratch::new("model_calls_an_invoked_workflow");
    stage(&scratch, "stage", &["add"], 20, &[], "");
    if let Some(last) = last {
        scratch.write("stage/add.lua", last);
    }
    invoking(&scratch, 20, "");
    scratch.write(
        "flow.toml",
        "name = \"asking\"\noutput = \"asker\"\n\n[instances.first]\nnode_type = \"begin\"\n\n[instances.asker]\nnode_type = \"ask\"\nbindings = { before = \"first\" }\ncalls = [\"staged\"]\n",
    );
    let manifest = scratch.path("manifest.toml");
    let text = std::fs::read_to_string(&manifest).expect("the manifest");
    scratch.write(
        "manifest.toml",
        format!("{text}\n[limits]\nmodel_calls = 4\n"),
    );
    let staging = |id: &str, first: &str| {
        (
            String::new(),
            vec![(
                id.to_owned(),
                "staged".to_owned(),
                format!("{{\"first\": \"{first}\"}}"),
            )],
        )
    };
    let stub = Stub::replying(vec![
        staging("c1", "one"),
        staging("c2", "two"),
        ("Both came back.".to_owned(), Vec::new()),
    ]);
    let models = models(&scratch, "models.toml", &stub);

    let stopped = runtime().block_on(start(
        Sources {
            manifest: &manifest,
            models: Some(&models),
            grants: None,
        },
        &scratch.path("run.toml"),
        &brief("x"),
    ));

    assert_eq!(completed(stopped), "Both came back.+b");
    let bodies = stub.bodies();
    assert_eq!(bodies.len(), 3);
    assert!(
        bodies[2].contains("one+a+c") && bodies[2].contains("two+a+c"),
        "{}",
        bodies[2]
    );
    let kept = std::fs::read_to_string(scratch.path("run.toml")).expect("the record");
    assert_eq!(kept.contains("type = \"sign\""), last.is_some(), "{kept}");
    bodies
}

#[cfg(test)]
#[test]
fn invoked_record_beside() {
    let scratch = Scratch::new("invoked_record_beside");
    stage(&scratch, "stage", &["add"], 20, &[], "");
    invoking(&scratch, 20, "");
    scratch.write(
        "flow.toml",
        "name = \"asking\"\noutput = \"asker\"\n\n[instances.first]\nnode_type = \"begin\"\n\n[instances.asker]\nnode_type = \"ask\"\nbindings = { before = \"first\" }\ncalls = [\"staged\"]\n",
    );
    let manifest = scratch.path("manifest.toml");
    let text = std::fs::read_to_string(&manifest).expect("the manifest");
    scratch.write(
        "manifest.toml",
        format!("{text}\n[limits]\nmodel_calls = 4\n"),
    );
    let staging = |id: &str, first: &str| {
        (
            String::new(),
            vec![(
                id.to_owned(),
                "staged".to_owned(),
                format!("{{\"first\": \"{first}\"}}"),
            )],
        )
    };
    let stub = Stub::replying(vec![
        staging("c1", "one"),
        staging("c2", "two"),
        ("Both came back.".to_owned(), Vec::new()),
    ]);
    let models = models(&scratch, "models.toml", &stub);
    let record = scratch.path("run.toml");
    let stopped = runtime().block_on(start(
        Sources {
            manifest: &manifest,
            models: Some(&models),
            grants: None,
        },
        &record,
        &brief("x"),
    ));
    assert_eq!(completed(stopped), "Both came back.+b");

    // One instance invoking twice: first is 1, asker 2, its first call 3 and
    // the two that call spent elsewhere bring the second call to 6.
    let mut files: Vec<String> = std::fs::read_dir(scratch.path("run.toml.invoked"))
        .expect("the folder")
        .map(|entry| {
            entry
                .expect("an entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .filter(|name| name.ends_with(".toml"))
        .collect();
    files.sort();
    assert_eq!(files, ["3-asker.toml", "6-asker.toml"]);
    let one = std::fs::read_to_string(scratch.path("run.toml.invoked/3-asker.toml")).expect("one");
    let two = std::fs::read_to_string(scratch.path("run.toml.invoked/6-asker.toml")).expect("two");
    assert!(
        one.contains("text = \"one\"") && !one.contains("text = \"two\""),
        "{one}"
    );
    assert!(
        two.contains("text = \"two\"") && !two.contains("text = \"one\""),
        "{two}"
    );
    let outer = std::fs::read_to_string(&record).expect("the record");
    assert!(
        outer.contains("place = \"run.toml.invoked/3-asker.toml\"")
            && outer.contains("place = \"run.toml.invoked/6-asker.toml\""),
        "{outer}"
    );
}

#[cfg(test)]
#[test]
fn resumes_inside_invoked() {
    let scratch = Scratch::new("resumes_inside_invoked");
    stage(&scratch, "stage", &["review"], 20, &["review"], "");
    let manifest = invoking(&scratch, 20, "");
    let record = scratch.path("run.toml");
    let inner = scratch.path("run.toml.invoked/2-second.toml");

    let (path, step) =
        awaiting_inside(runtime().block_on(start(plain(&manifest), &record, &brief("x"))));
    assert_eq!(
        (path.as_slice(), step.instance()),
        (&["second".to_owned()][..], "s1")
    );
    let kept = std::fs::read_to_string(&inner).expect("the invoked run's record");
    assert_eq!(kept.matches("instance = \"first\"\noutput").count(), 1);

    for _ in 0..2 {
        let (path, step) = awaiting_inside(runtime().block_on(resume(plain(&manifest), &record)));
        assert_eq!(
            (path.as_slice(), step.instance()),
            (&["second".to_owned()][..], "s1")
        );
        assert_eq!(
            std::fs::read_to_string(&inner).expect("the invoked run's record"),
            kept,
            "nothing performed again"
        );
    }

    // The run's folder moved elsewhere: resumed there, its invoked run is
    // found by where the run's record is, and not started again.
    let moved = Scratch::new("resumes_inside_invoked_moved");
    std::fs::copy(&record, moved.path("run.toml")).expect("the record copied");
    std::fs::create_dir_all(moved.path("run.toml.invoked")).expect("the folder");
    std::fs::copy(&inner, moved.path("run.toml.invoked/2-second.toml")).expect("copied");
    let (path, step) =
        awaiting_inside(runtime().block_on(resume(plain(&manifest), &moved.path("run.toml"))));
    assert_eq!(
        (path.as_slice(), step.instance()),
        (&["second".to_owned()][..], "s1")
    );
    assert_eq!(
        std::fs::read_to_string(moved.path("run.toml.invoked/2-second.toml")).expect("kept"),
        kept
    );

    // Answered by its path, the invoked run ends and the run goes on.
    let answered = runtime().block_on(answer(
        plain(&manifest),
        &record,
        "second/s1",
        Some("seen"),
        None,
    ));
    assert_eq!(completed(answered), "seen+c");
}

/// The workflow two levels below the invoking one, in `deeper/`: `first`
/// begins, `s1` is a router a person performs with one branch, to `s2`, a
/// person's review, and `s3` adds and is designated.
#[cfg(test)]
fn deeper(scratch: &Scratch) {
    scratch.write("deeper/types.toml", TYPES);
    for (file, text) in SCRIPTS {
        scratch.write(&format!("deeper/{file}"), text);
    }
    scratch.write(
        "deeper/flow.toml",
        "name = \"deeper\"\noutput = \"s3\"\n\n[instances.first]\nnode_type = \"begin\"\n\n[instances.s1]\nnode_type = \"stop\"\nbindings = { before = \"first\" }\nbranches = { on = [\"s2\"] }\n\n[instances.s2]\nnode_type = \"review\"\nbindings = { before = { from = \"s1\", input = \"before\" } }\n\n[instances.s3]\nnode_type = \"add\"\nbindings = { before = \"s2\" }\n",
    );
    scratch.write(
        "deeper/manifest.toml",
        "workflow = \"flow.toml\"\ntypes = [\"types.toml\"]\nbudget = 20\npersons = [\"stop\", \"review\"]\n\n[scripts]\nbegin = \"begin.lua\"\nadd = \"add.lua\"\n",
    );
}

#[cfg(test)]
#[test]
fn invoked_person_step_by_path() {
    let scratch = Scratch::new("invoked_person_step_by_path");
    deeper(&scratch);
    stage(
        &scratch,
        "stage",
        &[],
        20,
        &[],
        "\n[workflows]\nstaged = \"../deeper/manifest.toml\"\n",
    );
    scratch.write(
        "stage/flow.toml",
        "name = \"stage\"\noutput = \"s1\"\n\n[instances.first]\nnode_type = \"begin\"\n\n[instances.s1]\nnode_type = \"staged\"\nbindings = { first = \"first\" }\n",
    );
    let manifest = invoking(&scratch, 30, "");
    let record = scratch.path("run.toml");
    let files = [
        record.clone(),
        scratch.path("run.toml.invoked/2-second.toml"),
        scratch.path("run.toml.invoked/2-second.toml.invoked/2-s1.toml"),
    ];
    let read = || -> Vec<String> {
        files
            .iter()
            .map(|file| std::fs::read_to_string(file).expect("a record"))
            .collect()
    };

    let stopped = runtime()
        .block_on(start(plain(&manifest), &record, &brief("x")))
        .expect("it starts");
    let Outcome::Awaiting(step) = &stopped.outcome else {
        panic!("a step inside is awaited: {stopped:?}")
    };
    assert_eq!(
        (stopped.path.as_slice(), step.instance()),
        (&["second".to_owned(), "s1".to_owned()][..], "s1")
    );
    assert_eq!(stopped.routes, Some(vec!["s2".to_owned()]));
    let before = read();

    // Named by anything but its path, refused naming the path, every record
    // file as it was.
    for wrong in ["s1", "second/s1", "second/s2/s1"] {
        match runtime().block_on(answer(
            plain(&manifest),
            &record,
            wrong,
            None,
            Some(&["s2".to_owned()]),
        )) {
            Err(Refusal::Run(ScriptedRefusal::NotAwaited { answered, offered })) => {
                assert_eq!(answered, wrong);
                assert_eq!(offered.as_deref(), Some("second/s1/s1"));
            }
            other => panic!("expected {wrong} refused, got {other:?}"),
        }
        assert_eq!(read(), before, "nothing written for {wrong}");
    }

    // While the run's record is held, an answer is refused by its lock.
    let holder = RecordKeeper::resume(&record).expect("the record held");
    match runtime().block_on(answer(
        plain(&manifest),
        &record,
        "second/s1/s1",
        None,
        Some(&["s2".to_owned()]),
    )) {
        Err(Refusal::Record(KeeperRefusal::Held { .. })) => {}
        other => panic!("expected the held record to refuse, got {other:?}"),
    }
    drop(holder);
    assert_eq!(read(), before);

    // Answered by the path: the router's route, then the review two levels
    // down, whose text comes up through both to the run's result.
    let (path, step) = awaiting_inside(runtime().block_on(answer(
        plain(&manifest),
        &record,
        "second/s1/s1",
        None,
        Some(&["s2".to_owned()]),
    )));
    assert_eq!(
        (path.as_slice(), step.instance()),
        (&["second".to_owned(), "s1".to_owned()][..], "s2")
    );
    let answered = runtime().block_on(answer(
        plain(&manifest),
        &record,
        "second/s1/s2",
        Some("ok"),
        None,
    ));
    assert_eq!(completed(answered), "ok+c+c");
}

#[cfg(test)]
#[test]
fn ended_invoked_run_read() {
    let scratch = Scratch::new("ended_invoked_run_read");
    let stage_manifest = stage(&scratch, "stage", &["review"], 20, &["review"], "");
    let manifest = invoking(&scratch, 20, "");
    let record = scratch.path("run.toml");
    let inner = scratch.path("run.toml.invoked/2-second.toml");
    awaiting_inside(runtime().block_on(start(plain(&manifest), &record, &brief("x"))));

    // The invoked run answered and ended on its own, the invoking record still
    // awaiting the step: as a run interrupted after the invoked run ended.
    let inner_ended = runtime().block_on(answer(
        plain(&stage_manifest),
        &inner,
        "s1",
        Some("seen"),
        None,
    ));
    assert_eq!(completed(inner_ended), "seen");
    let ended = std::fs::read_to_string(&inner).expect("the invoked run's record");

    let stopped = runtime().block_on(resume(plain(&manifest), &record));
    assert_eq!(completed(stopped), "seen+c");
    assert_eq!(
        std::fs::read_to_string(&inner).expect("the invoked run's record"),
        ended,
        "read, not run again"
    );
}

#[cfg(test)]
#[test]
fn budget_handed_on() {
    let scratch = Scratch::new("budget_handed_on");
    stage(&scratch, "stage", &["add", "add"], 20, &[], "");
    let manifest = invoking(&scratch, 10, "");
    let held = unpriced(&scratch);
    let record = scratch.path("run.toml");
    let stopped = runtime().block_on(start(mapped(&manifest, &held), &record, &brief("x")));
    assert_eq!(completed(stopped), "x+a+a+c+c+c");
    let inner = std::fs::read_to_string(scratch.path("run.toml.invoked/2-second.toml"))
        .expect("the invoked run's record");
    assert_eq!(top_value(&inner, "budget"), "8", "ten less the step's two");
    let outer = std::fs::read_to_string(&record).expect("the record");
    assert!(outer.contains("activations = \"3\""), "{outer}");
    // first 1, second 2, three spent for it, third 6.
    assert_eq!(top_value(&outer, "spent"), "6");

    // The invoked manifest's own budget, when smaller.
    let scratch = Scratch::new("budget_handed_on_own");
    stage(&scratch, "stage", &["add", "add"], 3, &[], "");
    let manifest = invoking(&scratch, 10, "");
    let held = unpriced(&scratch);
    let stopped = runtime().block_on(start(
        mapped(&manifest, &held),
        &scratch.path("run.toml"),
        &brief("x"),
    ));
    assert_eq!(completed(stopped), "x+a+a+c+c+c");
    let inner = std::fs::read_to_string(scratch.path("run.toml.invoked/2-second.toml"))
        .expect("the invoked run's record");
    assert_eq!(top_value(&inner, "budget"), "3");
}

/// A mapping in `scratch` playing `local` by a model priced at nothing.
#[cfg(test)]
fn free(scratch: &Scratch) -> std::path::PathBuf {
    scratch.write(
        "free.toml",
        "[models]\nlocal = { model = \"openai::q\", price = { input = 0, output = 0 } }\n[roles]\nlocal = [\"local\"]\n",
    )
}

/// Whether the record at `path` holds a budget.
#[cfg(test)]
fn holds_a_budget(path: &std::path::Path) -> bool {
    let text = std::fs::read_to_string(path).expect("a record");
    text.lines().any(|line| line.starts_with("budget = "))
}

#[cfg(test)]
#[test]
fn priced_run_not_counted() {
    let scratch = Scratch::new("priced_run_not_counted");
    // Three activations, under a budget of one.
    let manifest = project(&scratch, "add", 1);
    let free = free(&scratch);
    for (models, file) in [
        (None, "no-mapping.toml"),
        (Some(free.as_path()), "free-run.toml"),
    ] {
        let sources = Sources {
            manifest: &manifest,
            models,
            grants: None,
        };
        let record = scratch.path(file);
        let stopped = runtime().block_on(start(sources, &record, &brief("x")));
        assert_eq!(completed(stopped), "x+a+c+c", "{file}");
        assert!(!holds_a_budget(&record), "{file}");
    }

    // The control: a role without a price holds the same run to its budget.
    let held = unpriced(&scratch);
    let stopped = runtime().block_on(start(
        mapped(&manifest, &held),
        &scratch.path("held.toml"),
        &brief("x"),
    ));
    assert!(
        matches!(
            stopped,
            Ok(Stopped {
                outcome: Outcome::Ended(RunEnding::BudgetExceeded { budget: 1 }),
                ..
            })
        ),
        "{stopped:?}"
    );

    // A paid role with a spending limit: past the budget, its call paid for.
    let manifest = project(&scratch, "ask", 1);
    let answering = Stub::answering("M");
    let paid = scratch.write(
        "paid.toml",
        format!(
            "spend = 100\n\n[models]\nhelping = {{ model = \"openai::helper\", endpoint = \"{}\", price = {{ input = 1000000, output = 1000000 }} }}\n[roles]\nhelping = [\"helping\"]\n",
            answering.base
        ),
    );
    let record = scratch.path("paid-run.toml");
    let stopped = runtime().block_on(start(mapped(&manifest, &paid), &record, &brief("x")));
    assert_eq!(completed(stopped), "M+b+c");
    assert!(!holds_a_budget(&record));

    // Two paid calls, each costing two, on a spending limit of one: the run
    // goes past its budget of one and is stopped by what it spent.
    scratch.write(
        "flow.toml",
        "name = \"chain\"\noutput = \"third\"\n\n[instances.first]\nnode_type = \"begin\"\n\n[instances.second]\nnode_type = \"ask\"\nbindings = { before = \"first\" }\n\n[instances.third]\nnode_type = \"ask\"\nbindings = { before = \"second\" }\n",
    );
    let tight = scratch.write(
        "tight.toml",
        format!(
            "spend = 1\n\n[models]\nhelping = {{ model = \"openai::helper\", endpoint = \"{}\", price = {{ input = 1000000, output = 1000000 }} }}\n[roles]\nhelping = [\"helping\"]\n",
            answering.base
        ),
    );
    let stopped = runtime().block_on(start(
        mapped(&manifest, &tight),
        &scratch.path("tight-run.toml"),
        &brief("x"),
    ));
    match stopped {
        Ok(Stopped {
            outcome:
                Outcome::Ended(RunEnding::NodeFailed {
                    instance,
                    failure: ScriptFailure::SpendLimit,
                }),
            ..
        }) => assert_eq!(instance, "third"),
        other => panic!("expected the spending limit to stop the run, got {other:?}"),
    }

    // No mapping and no budget at all: nothing counts the run.
    let given = project(&scratch, "add", 1);
    let text = std::fs::read_to_string(&given).expect("the manifest");
    let manifest = scratch.write("manifest.toml", text.replace("budget = 1\n", ""));
    let stopped = runtime().block_on(start(
        plain(&manifest),
        &scratch.path("bare-run.toml"),
        &brief("x"),
    ));
    assert_eq!(completed(stopped), "x+a+c+c");
}

#[cfg(test)]
#[test]
fn unbudgeted_refused() {
    let scratch = Scratch::new("unbudgeted_refused");
    let given = project(&scratch, "add", 5);
    let text = std::fs::read_to_string(&given).expect("the manifest");
    let manifest = scratch.write("manifest.toml", text.replace("budget = 5\n", ""));
    let held = unpriced(&scratch);
    let record = scratch.path("run.toml");
    let missing = match runtime().block_on(start(mapped(&manifest, &held), &record, &brief("x"))) {
        Err(Refusal::NoBudget(missing)) => missing,
        other => panic!("expected a refusal for the missing budget, got {other:?}"),
    };
    assert_eq!(
        missing,
        NoBudget {
            manifest: manifest.display().to_string(),
            role: "unpriced".to_owned(),
            model: "unpriced".to_owned(),
        }
    );
    let told = Refusal::NoBudget(missing.clone()).to_string();
    assert_eq!(
        told,
        format!(
            "the workflow {} gives no budget, and the model mapping maps the role unpriced to the model unpriced, which has no price; give the workflow a budget = <activations>, or the model a price",
            manifest.display()
        )
    );
    assert!(!record.exists(), "nothing taken");
    let findings = check(mapped(&manifest, &held));
    assert!(
        matches!(findings.as_slice(), [Finding::NoBudget(found)] if *found == missing),
        "{findings:?}"
    );

    // Priced at nothing, the same manifest needs none.
    let free = free(&scratch);
    assert!(check(mapped(&manifest, &free)).is_empty());
    let stopped = runtime().block_on(start(
        mapped(&manifest, &free),
        &scratch.path("free-run.toml"),
        &brief("x"),
    ));
    assert_eq!(completed(stopped), "x+a+c+c");

    // An invoked workflow giving none, where the run's own gives one.
    let scratch = Scratch::new("unbudgeted_refused_invoked");
    let inner = stage(&scratch, "stage", &["add", "add"], 20, &[], "");
    let text = std::fs::read_to_string(&inner).expect("the invoked manifest");
    scratch.write("stage/manifest.toml", text.replace("budget = 20\n", ""));
    let manifest = invoking(&scratch, 10, "");
    let held = unpriced(&scratch);
    let record = scratch.path("run.toml");
    match runtime().block_on(start(mapped(&manifest, &held), &record, &brief("x"))) {
        Err(Refusal::NoBudget(NoBudget {
            manifest: named,
            role,
            model,
        })) => {
            assert!(named.ends_with("stage/manifest.toml"), "{named}");
            assert_eq!((role.as_str(), model.as_str()), ("unpriced", "unpriced"));
        }
        other => panic!("expected a refusal for the invoked workflow's budget, got {other:?}"),
    }
    assert!(!record.exists(), "nothing taken");
    assert!(
        matches!(
            check(mapped(&manifest, &held)).as_slice(),
            [Finding::NoBudget(_)]
        ),
        "check finds it"
    );
}

#[cfg(test)]
#[test]
fn answered_run_hands_on_its_recorded_budget() {
    // Started under one mapping, answered under the other: the invoked run is
    // held to a budget exactly when the invoking run's record holds one.
    for (started, answered, inner_held) in [("unpriced", "free", true), ("free", "unpriced", false)]
    {
        let scratch = Scratch::new(&format!(
            "answered_run_hands_on_its_recorded_budget_{started}"
        ));
        stage(&scratch, "stage", &["add"], 20, &[], "");
        let manifest = invoking(&scratch, 10, "");
        scratch.write(
            "flow.toml",
            "name = \"invoking\"\noutput = \"third\"\n\n[instances.first]\nnode_type = \"begin\"\n\n[instances.mid]\nnode_type = \"review\"\nbindings = { before = \"first\" }\n\n[instances.second]\nnode_type = \"staged\"\nbindings = { first = \"mid\" }\n\n[instances.third]\nnode_type = \"add\"\nbindings = { before = \"second\" }\n",
        );
        let held = unpriced(&scratch);
        let free = free(&scratch);
        let mapping = |name: &str| {
            if name == "free" {
                free.clone()
            } else {
                held.clone()
            }
        };
        let record = scratch.path("run.toml");
        let started_with = mapping(started);
        let first = runtime().block_on(start(
            mapped(&manifest, &started_with),
            &record,
            &brief("x"),
        ));
        assert_eq!(awaiting(first).instance(), "mid");
        let answered_with = mapping(answered);
        let done = runtime().block_on(answer(
            mapped(&manifest, &answered_with),
            &record,
            "mid",
            Some("ok"),
            None,
        ));
        assert_eq!(completed(done), "ok+a+c+c", "started {started}");
        assert_eq!(
            holds_a_budget(&scratch.path("run.toml.invoked/3-second.toml")),
            inner_held,
            "started {started}, answered {answered}"
        );
    }
}

#[cfg(test)]
#[test]
fn resumed_run_hands_on_its_recorded_budget() {
    // Interrupted while a model is asked under one mapping, resumed under the
    // other: the invoked run is held to a budget exactly when the record is.
    for (started_free, inner_held) in [(false, true), (true, false)] {
        let scratch = Scratch::new(&format!(
            "resumed_run_hands_on_its_recorded_budget_{started_free}"
        ));
        stage(&scratch, "stage", &["add"], 20, &[], "");
        let manifest = invoking(&scratch, 10, "");
        scratch.write(
            "flow.toml",
            "name = \"invoking\"\noutput = \"third\"\n\n[instances.first]\nnode_type = \"begin\"\n\n[instances.mid]\nnode_type = \"ask\"\nbindings = { before = \"first\" }\n\n[instances.second]\nnode_type = \"staged\"\nbindings = { first = \"mid\" }\n\n[instances.third]\nnode_type = \"add\"\nbindings = { before = \"second\" }\n",
        );
        let mapping = |file: &str, stub: &Stub, free: bool| {
            let price = if free {
                ", price = { input = 0, output = 0 }"
            } else {
                ""
            };
            scratch.write(
                file,
                format!(
                    "[models]\nhelping = {{ model = \"openai::helper\", endpoint = \"{}\"{price} }}\n[roles]\nhelping = [\"helping\"]\n",
                    stub.base
                ),
            )
        };
        let holding = Stub::holding();
        let first = mapping("first.toml", &holding, started_free);
        let record = scratch.path("run.toml");
        runtime().block_on(interrupted(
            start(mapped(&manifest, &first), &record, &brief("x")),
            &holding,
        ));
        let answering = Stub::answering("M");
        let then = mapping("then.toml", &answering, !started_free);
        let done = runtime().block_on(resume(mapped(&manifest, &then), &record));
        assert_eq!(completed(done), "M+b+a+c+c", "started free: {started_free}");
        assert_eq!(
            holds_a_budget(&scratch.path("run.toml.invoked/3-second.toml")),
            inner_held,
            "started free: {started_free}"
        );
    }
}

#[cfg(test)]
#[test]
fn no_budget_handed_on() {
    let scratch = Scratch::new("no_budget_handed_on");
    // Budgets of two, where each run needs three.
    stage(&scratch, "stage", &["add", "add"], 2, &[], "");
    let manifest = invoking(&scratch, 2, "");
    let free = free(&scratch);
    let record = scratch.path("run.toml");
    let stopped = runtime().block_on(start(mapped(&manifest, &free), &record, &brief("x")));
    assert_eq!(completed(stopped), "x+a+a+c+c+c");
    assert!(!holds_a_budget(&record));
    assert!(!holds_a_budget(
        &scratch.path("run.toml.invoked/2-second.toml")
    ));
}

#[cfg(test)]
#[test]
fn recursion_stops_at_budget() {
    let scratch = Scratch::new("recursion_stops_at_budget");
    project(&scratch, "add", 12);
    scratch.write(
        "types.toml",
        format!("{TYPES}\n[types.again]\nrequired = {{ first = \"note\" }}\noutput = \"note\"\n"),
    );
    scratch.write(
        "flow.toml",
        "name = \"again\"\noutput = \"second\"\n\n[instances.first]\nnode_type = \"begin\"\n\n[instances.second]\nnode_type = \"again\"\nbindings = { first = \"first\" }\n",
    );
    let manifest = scratch.write(
        "manifest.toml",
        format!(
            "workflow = \"flow.toml\"\ntypes = [\"types.toml\"]\nbudget = 12\n\n{SCRIPTS_TABLE}\n[workflows]\nagain = \"manifest.toml\"\n"
        ),
    );
    let held = unpriced(&scratch);
    let record = scratch.path("run.toml");
    let stopped = runtime().block_on(start(mapped(&manifest, &held), &record, &brief("x")));
    assert!(
        matches!(
            stopped,
            Ok(Stopped {
                outcome: Outcome::Ended(RunEnding::BudgetExceeded { budget: 12 }),
                ..
            })
        ),
        "{stopped:?}"
    );

    // Each run spends two and hands on what is left: 12, 10, ..., 0. Every
    // activation of the tree came out of the one budget of 12.
    let mut level = record.clone();
    for budget in (0..=12).rev().step_by(2) {
        let text = std::fs::read_to_string(&level).expect("a run's record");
        assert_eq!(top_value(&text, "budget"), budget.to_string(), "{level:?}");
        level = invoked_folder(&level).join("2-second.toml");
    }
    assert!(!level.exists(), "no run past the one given nothing");
}

/// The manifest of a workflow in `scratch`'s folder `folder`: `first` begins, `second` invokes the
/// workflow in the folder `other` with that, its failure kept as its result, and `third` takes either.
#[cfg(test)]
fn handing_on(scratch: &Scratch, folder: &str, other: &str) -> std::path::PathBuf {
    let write = |file: &str, text: &str| scratch.write(&format!("{folder}/{file}"), text);
    write(
        "types.toml",
        "[types.begin]\nrequired = { brief = \"note\" }\noutput = \"note\"\n\n[types.on]\nrequired = { first = \"note\" }\noutput = \"note\"\n\n[types.last]\nrequired = { came = \"note\" }\noutput = \"note\"\n",
    );
    write(
        "flow.toml",
        "name = \"handing on\"\noutput = \"third\"\n\n[instances.first]\nnode_type = \"begin\"\n\n[instances.second]\nnode_type = \"on\"\nfailed = \"lost\"\nbindings = { first = \"first\" }\n\n[instances.third]\nnode_type = \"last\"\nbindings = { came = { either = [\"second\", { failure = \"second\" }] } }\n",
    );
    write("begin.lua", SCRIPTS[0].1);
    write(
        "last.lua",
        "local given, host = ...\nreturn host.text(host.output, given.came:render())\n",
    );
    write(
        "manifest.toml",
        &format!(
            "workflow = \"flow.toml\"\ntypes = [\"types.toml\"]\n\n[scripts]\nbegin = \"begin.lua\"\nlast = \"last.lua\"\n\n[workflows]\non = \"../{other}/manifest.toml\"\n"
        ),
    )
}

/// Why the step `second` of a run failed for the whole run, or a panic naming how it stopped.
#[cfg(test)]
fn failed_for_the_run(stopped: Result<Stopped, Refusal>) -> String {
    match stopped {
        Ok(Stopped {
            outcome:
                Outcome::Ended(RunEnding::NodeFailed {
                    instance,
                    failure: ScriptFailure::ReportedForTheRun { reason },
                }),
            unkept: None,
            ..
        }) => {
            assert_eq!(instance, "second");
            reason
        }
        other => panic!("expected the invoking step failed for the run, got {other:?}"),
    }
}

#[cfg(test)]
#[test]
fn nesting_without_a_budget_ends() {
    // A workflow invoking itself, and two invoking each other, each keeping its step's failure as
    // a result to go on with: no level goes on.
    for (test, other, named) in [
        ("one", "ours", &["manifest.toml"][..]),
        (
            "two",
            "theirs",
            &["manifest.toml", "../theirs/manifest.toml"],
        ),
    ] {
        let scratch = Scratch::new(&format!("nesting_without_a_budget_ends_{test}"));
        let manifest = handing_on(&scratch, "ours", other);
        if other != "ours" {
            handing_on(&scratch, other, "ours");
        }
        let record = scratch.path("run.toml");
        let started = runtime().block_on(start(plain(&manifest), &record, &brief("x")));
        let reason = failed_for_the_run(started);

        let mut records = vec![record.clone()];
        loop {
            let last = &records[records.len() - 1];
            let next = invoked_folder(last).join("2-second.toml");
            if !next.exists() {
                break;
            }
            records.push(next);
        }
        let deep = records.len();
        assert!(deep > 40, "{deep} runs");
        let why = format!(
            "the workflow {} was not started: its record 2-second.toml.invoked/2-second.toml, nested {deep} deep, cannot be kept: ",
            named[deep % named.len()]
        );
        assert_eq!(reason.matches(&why).count(), 1, "{reason}");
        // Each workflow once, however many runs of it the failure came up through.
        for name in named {
            let ended = format!("the workflow {name} ended with the node second failed: ");
            assert_eq!(reason.matches(&ended).count(), 1, "{reason}");
        }
        assert!(reason.len() < 600, "{reason}");

        // Resumed, it goes down the same runs, starts none again and ends the same.
        let texts = || -> Vec<String> {
            let read = |file| std::fs::read_to_string(file).expect("a record");
            records.iter().map(read).collect()
        };
        let before = texts();
        let resumed = runtime().block_on(resume(plain(&manifest), &record));
        assert_eq!(failed_for_the_run(resumed), reason);
        assert_eq!(texts(), before);
    }
}

#[cfg(test)]
#[test]
fn nested_far_on_a_small_stack() {
    // Each run adds an `x` and invokes the workflow again until there are 150, where a person is
    // asked; each then adds a point to what came back.
    let scratch = Scratch::new("nested_far_on_a_small_stack");
    for (file, text) in [
        (
            "types.toml",
            "[types.begin]\nrequired = { brief = \"note\" }\noutput = \"note\"\n\n[types.way]\nrequired = { text = \"note\" }\nroutes = true\n\n[types.again]\nrequired = { first = \"note\" }\noutput = \"note\"\n\n[types.review]\nrequired = { text = \"note\" }\noutput = \"note\"\n\n[types.last]\nrequired = { came = \"note\" }\noutput = \"note\"\n",
        ),
        (
            "flow.toml",
            "name = \"far\"\noutput = \"last\"\n\n[instances.first]\nnode_type = \"begin\"\n\n[instances.way]\nnode_type = \"way\"\nbindings = { text = \"first\" }\nbranches = { on = [\"in\"], up = [\"ask\"] }\n\n[instances.in]\nnode_type = \"again\"\nbindings = { first = { from = \"way\", input = \"text\" } }\n\n[instances.ask]\nnode_type = \"review\"\nbindings = { text = { from = \"way\", input = \"text\" } }\n\n[instances.last]\nnode_type = \"last\"\nbindings = { came = { either = [\"in\", \"ask\"] } }\n",
        ),
        (
            "begin.lua",
            "local given, host = ...\nreturn host.text(host.output, given.brief:render() .. 'x')\n",
        ),
        (
            "way.lua",
            "local given, host = ...\nhost.route(#given.text:render() < 150 and 'on' or 'up')\n",
        ),
        (
            "last.lua",
            "local given, host = ...\nreturn host.text(host.output, given.came:render() .. '.')\n",
        ),
        (
            "manifest.toml",
            "workflow = \"flow.toml\"\ntypes = [\"types.toml\"]\npersons = [\"review\"]\n\n[scripts]\nbegin = \"begin.lua\"\nway = \"way.lua\"\nlast = \"last.lua\"\n\n[workflows]\nagain = \"manifest.toml\"\n",
        ),
    ] {
        scratch.write(file, text);
    }
    let (manifest, record) = (scratch.path("manifest.toml"), scratch.path("run.toml"));
    let far = move || {
        let (path, step) =
            awaiting_inside(runtime().block_on(start(plain(&manifest), &record, &brief(""))));
        assert_eq!(path, vec!["in"; 149]);
        assert_eq!(step.instance(), "ask");
        let step = format!("{}/ask", path.join("/"));
        let answered = answer(plain(&manifest), &record, &step, Some("seen"), None);
        completed(runtime().block_on(answered))
    };
    let small = std::thread::Builder::new().stack_size(1024 * 1024);
    let made = small.spawn(far).expect("a thread").join();
    assert_eq!(made.expect("ended"), format!("seen{}", ".".repeat(150)));
}

#[cfg(test)]
#[test]
fn step_without_a_record_fails_the_run() {
    // A file where the folder of the invoked runs' records is to be. A list keeping what its items
    // fail for keeps no such failure.
    for each in [false, true] {
        let scratch = Scratch::new(&format!("step_without_a_record_fails_the_run_{each}"));
        stage(&scratch, "stage", &["add"], 20, &[], "");
        let manifest = if each {
            invoking_each(&scratch, 20)
        } else {
            invoking(&scratch, 20, "")
        };
        let record = scratch.path("run.toml");
        let in_the_way = scratch.write("run.toml.invoked", "");
        let started = runtime().block_on(start(plain(&manifest), &record, &brief("x")));
        let reason = failed_for_the_run(started);
        assert!(
            reason.starts_with("the workflow stage/manifest.toml was not started: its record run.toml.invoked/2-second.toml, nested 1 deep, cannot be kept: "),
            "{reason}"
        );

        // Out of the way, a resume performs the step.
        std::fs::remove_file(in_the_way).expect("the file");
        let resumed = runtime().block_on(resume(plain(&manifest), &record));
        let expected = if each { "x+a+c+c" } else { "x+a+a+c+c" };
        assert_eq!(completed(resumed), expected);
    }
}

/// A workflow in `scratch`'s folder `deeper` of the node types of `rest`, invoked by the one in
/// `stage`, as `invoked_person_step_by_path` has it.
#[cfg(test)]
fn stage_invoking_deeper(scratch: &Scratch, rest: &[&str]) {
    stage(scratch, "deeper", rest, 20, &[], "");
    let deeper = "\n[workflows]\nstaged = \"../deeper/manifest.toml\"\n";
    stage(scratch, "stage", &[], 20, &[], deeper);
    scratch.write(
        "stage/flow.toml",
        "name = \"stage\"\noutput = \"s1\"\n\n[instances.first]\nnode_type = \"begin\"\n\n[instances.s1]\nnode_type = \"staged\"\nbindings = { first = \"first\" }\n",
    );
}

#[cfg(test)]
#[test]
fn failure_two_invocations_down_counted() {
    // Each item's invoked run invokes one that fails at its third step: three activations there,
    // two in the run between, five of the item's.
    let scratch = Scratch::new("failure_two_invocations_down_counted");
    stage_invoking_deeper(&scratch, &["add", "broken"]);
    let manifest = invoking_each(&scratch, 30);
    let record = scratch.path("run.toml");
    let stopped = runtime().block_on(start(plain(&manifest), &record, &brief("a\nb")));
    let text = completed(stopped);
    assert_eq!(text.matches("node s2 failed").count(), 2, "{text}");
    let outer = std::fs::read_to_string(&record).expect("the record");
    assert_eq!(outer.matches("activations = \"5\"").count(), 2, "{outer}");
    assert_eq!(
        top_value(&outer, "spent"),
        "14",
        "split, two items of 6, third"
    );
}

#[cfg(test)]
#[test]
fn record_unkept_two_invocations_down_told() {
    let scratch = Scratch::new("record_unkept_two_invocations_down_told");
    stage_invoking_deeper(&scratch, &["add"]);
    let manifest = invoking(&scratch, 20, "");
    // Every write of the lowest record blocked by a directory where it goes first.
    let blocked = "run.toml.invoked/2-second.toml.invoked/2-s1.toml";
    let block = scratch.path(&format!("{blocked}.new/inside"));
    std::fs::create_dir_all(block).expect("the block");
    let stopped = runtime()
        .block_on(start(
            plain(&manifest),
            &scratch.path("run.toml"),
            &brief("x"),
        ))
        .expect("the run starts");
    assert!(
        matches!(&stopped.outcome, Outcome::Ended(RunEnding::Completed(_))),
        "{stopped:?}"
    );
    let unkept = stopped.unkept.expect("told");
    assert_eq!(unkept.file, scratch.path(blocked).display().to_string());
    assert_eq!(unkept.holds, 0);
}

#[cfg(test)]
#[test]
fn short_lists_told_in_the_order_invoked() {
    // A list of two of its three lines, each handed to a workflow taking one of the line's words.
    let scratch = Scratch::new("short_lists_told_in_the_order_invoked");
    let words = "\n[types.words]\nrequired = { brief = \"note\" }\noutput = \"note\"\n";
    stage(&scratch, "stage", &["add"], 20, &[], "");
    scratch.write("stage/types.toml", format!("{TYPES}{words}"));
    scratch.write(
        "stage/words.lua",
        "local given, host = ...\nlocal parts = {}\nfor word in given.brief:render():gmatch('%S+') do parts[#parts + 1] = host.text(host.output, word) end\nreturn host.compose(host.output, parts, ' ')\n",
    );
    scratch.write(
        "stage/flow.toml",
        "name = \"stage\"\noutput = \"s1\"\n\n[instances.first]\nnode_type = \"words\"\n\n[instances.s1]\nnode_type = \"add\"\nbindings = { before = { from = \"first\", each = true, most = 1 } }\n",
    );
    let text = std::fs::read_to_string(scratch.path("stage/manifest.toml")).expect("written");
    let text = text.replace("[scripts]\n", "[scripts]\nwords = \"words.lua\"\n");
    scratch.write("stage/manifest.toml", text);
    let manifest = invoking_each(&scratch, 30);
    let flow = std::fs::read_to_string(scratch.path("flow.toml")).expect("written");
    let flow = flow.replace("each = true, ", "each = true, most = 2, ");
    scratch.write("flow.toml", flow);

    let stopped = runtime()
        .block_on(start(
            plain(&manifest),
            &scratch.path("run.toml"),
            &brief("a b c\nd e\nf"),
        ))
        .expect("the run starts");
    let told: Vec<(&str, usize, usize)> = stopped
        .short
        .iter()
        .map(|list| (list.instance.as_str(), list.taken, list.of))
        .collect();
    assert_eq!(
        told,
        [("second", 2, 3), ("second/s1", 1, 3), ("second/s1", 1, 2)],
        "{stopped:?}"
    );
}

#[cfg(test)]
#[test]
fn invoked_failure_fails_step() {
    let scratch = Scratch::new("invoked_failure_fails_step");
    let failed = |stopped: Result<Stopped, Refusal>| match stopped {
        Ok(Stopped {
            outcome:
                Outcome::Ended(RunEnding::NodeFailed {
                    instance,
                    failure: ScriptFailure::Reported { reason },
                }),
            ..
        }) => {
            assert_eq!(instance, "second");
            reason
        }
        other => panic!("expected the invoking step failed, got {other:?}"),
    };

    stage(&scratch, "stage", &["broken"], 20, &[], "");
    let manifest = invoking(&scratch, 20, "");
    let reason = failed(runtime().block_on(start(
        plain(&manifest),
        &scratch.path("broken.toml"),
        &brief("x"),
    )));
    assert!(
        reason.contains("stage/manifest.toml")
            && reason.contains("node s1 failed")
            && reason.contains("broke here"),
        "{reason}"
    );

    // A router naming nothing: the instance on its branch never activates.
    stage(&scratch, "stage", &["add"], 20, &[], "");
    scratch.write(
        "stage/flow.toml",
        "name = \"stage\"\noutput = \"s2\"\n\n[instances.first]\nnode_type = \"begin\"\n\n[instances.s1]\nnode_type = \"stop\"\nbindings = { before = \"first\" }\nbranches = { on = [\"s2\"] }\n\n[instances.s2]\nnode_type = \"add\"\nbindings = { before = { from = \"s1\", input = \"before\" } }\n",
    );
    let reason = failed(runtime().block_on(start(
        plain(&manifest),
        &scratch.path("stuck.toml"),
        &brief("x"),
    )));
    assert!(reason.contains("nothing came from s2"), "{reason}");

    // Its own budget of 1, with two steps, where a role has no price.
    stage(&scratch, "stage", &["add"], 1, &[], "");
    let held = unpriced(&scratch);
    let record = scratch.path("own.toml");
    let reason = failed(runtime().block_on(start(mapped(&manifest, &held), &record, &brief("x"))));
    assert!(reason.contains("its own budget of 1"), "{reason}");
    let outer = std::fs::read_to_string(&record).expect("the record");
    assert!(!outer.contains("instance = \"third\""), "{outer}");
}

/// The invoking workflow of [`invoking`] with its brief split into lines, `second` taking them
/// part by part and keeping a failed one as a `lost`. Returns the manifest.
#[cfg(test)]
fn invoking_each(scratch: &Scratch, budget: usize) -> std::path::PathBuf {
    let manifest = invoking(scratch, budget, "");
    scratch.write(
        "types.toml",
        format!(
            "{TYPES}{STAGED}\n[types.split]\nrequired = {{ brief = \"note\" }}\noutput = \"note\"\n"
        ),
    );
    scratch.write(
        "split.lua",
        "local given, host = ...\nlocal parts = {}\nfor line in given.brief:render():gmatch('[^\\n]+') do parts[#parts + 1] = host.text(host.output, line) end\nreturn host.compose(host.output, parts, '\\n')\n",
    );
    scratch.write(
        "flow.toml",
        "name = \"invoking\"\noutput = \"third\"\n\n[instances.first]\nnode_type = \"split\"\n\n[instances.second]\nnode_type = \"staged\"\nbindings = { first = { from = \"first\", each = true, failed = \"lost\" } }\n\n[instances.third]\nnode_type = \"add\"\nbindings = { before = \"second\" }\n",
    );
    let text = std::fs::read_to_string(&manifest).expect("the manifest");
    scratch.write(
        "manifest.toml",
        text.replace(
            "begin = \"begin.lua\"",
            "begin = \"begin.lua\"\nsplit = \"split.lua\"",
        ),
    )
}

#[cfg(test)]
#[test]
fn item_failures_of_invocations() {
    let scratch = Scratch::new("item_failures_of_invocations");

    // Every item's invoked run fails at its second step: each failure is its item's, the run goes
    // on to the end, and each invocation's two activations are counted, the failing one among them.
    stage(&scratch, "stage", &["broken"], 20, &[], "");
    let manifest = invoking_each(&scratch, 30);
    let held = unpriced(&scratch);
    let record = scratch.path("broken.toml");
    let stopped = runtime()
        .block_on(start(mapped(&manifest, &held), &record, &brief("a\nb")))
        .expect("the run starts");
    let Outcome::Ended(RunEnding::Completed(result)) = &stopped.outcome else {
        panic!("the run completes: {:?}", stopped.outcome)
    };
    let text = result.render();
    assert_eq!(text.matches("node s1 failed").count(), 2, "{text}");
    assert!(text.ends_with("+c"), "third ran on: {text}");
    let outer = std::fs::read_to_string(&record).expect("the record");
    assert_eq!(outer.matches("activations = \"2\"").count(), 2, "{outer}");
    assert_eq!(outer.matches("\nfailed = ").count(), 2, "{outer}");
    assert_eq!(
        top_value(&outer, "spent"),
        "8",
        "split, two items of 3, third"
    );

    // The spending limit spent inside the second item's invoked run is the run's: the run ends,
    // although the binding keeps failed items.
    stage(&scratch, "stage", &["ask"], 20, &[], "");
    let answering = Stub::answering("M");
    // One token each way at a million for a million: two for each call.
    let limited = scratch.write(
        "limited.toml",
        format!(
            "spend = 2\n\n[models]\nhelping = {{ model = \"openai::helper\", endpoint = \"{}\", price = {{ input = 1000000, output = 1000000 }} }}\n[roles]\nhelping = [\"helping\"]\n",
            answering.base
        ),
    );
    let record = scratch.path("limited.toml.record");
    let stopped = runtime()
        .block_on(start(mapped(&manifest, &limited), &record, &brief("a\nb")))
        .expect("the run starts");
    match &stopped.outcome {
        Outcome::Ended(RunEnding::NodeFailed {
            instance,
            failure: failure @ ScriptFailure::ReportedForTheRun { reason },
        }) => {
            assert_eq!(instance, "second");
            assert!(failure.is_the_runs());
            assert!(reason.contains("spent its spending limit"), "{reason}");
        }
        other => panic!("the run ends with the run's failure: {other:?}"),
    }
    assert_eq!(answering.requests().len(), 1, "the first item's call alone");
    let outer = std::fs::read_to_string(&record).expect("the record");
    assert!(!outer.contains("\nfailed = "), "{outer}");

    // The budget handed on running out inside the second item's invoked run is the run's: of 8,
    // the list and the first item's 5 leave the second item's run 1 of the 4 it needs.
    stage(&scratch, "stage", &["add", "add", "add"], 20, &[], "");
    let manifest = invoking_each(&scratch, 8);
    let record = scratch.path("budget.toml");
    let stopped = runtime()
        .block_on(start(mapped(&manifest, &held), &record, &brief("a\nb")))
        .expect("the run starts");
    assert!(
        matches!(
            stopped.outcome,
            Outcome::Ended(RunEnding::BudgetExceeded { budget: 8 })
        ),
        "the run ends over its budget: {:?}",
        stopped.outcome
    );
    let outer = std::fs::read_to_string(&record).expect("the record");
    assert!(!outer.contains("\nfailed = "), "{outer}");
}

/// A project in `scratch` whose run performs a tool's step, then a workflow of a script's and two
/// tools' steps, then a script's: its manifest and the grants for it.
#[cfg(test)]
fn tools_at_two_depths(scratch: &Scratch) -> (PathBuf, PathBuf) {
    let grants = granting(scratch, "\"read\", \"run\"");
    stage(
        scratch,
        "stage",
        &["add"],
        20,
        &[],
        "\n[tools]\nexec = \"run\"\n",
    );
    scratch.write("stage/types.toml", format!("{TYPES}{STAGED}{TOOL_TYPES}"));
    scratch.write(
        "stage/flow.toml",
        "name = \"stage\"\noutput = \"s2\"\n\n[instances.first]\nnode_type = \"begin\"\n\n[instances.ran]\nnode_type = \"exec\"\nbindings = { command = \"first\" }\n\n[instances.s2]\nnode_type = \"exec\"\nbindings = { command = \"ran\" }\n",
    );
    invoking(scratch, 20, "\n[tools]\nfetch = \"read\"\n");
    scratch.write("types.toml", format!("{TYPES}{STAGED}{TOOL_TYPES}"));
    scratch.write(
        "flow.toml",
        "name = \"invoking\"\noutput = \"third\"\n\n[instances.first]\nnode_type = \"begin\"\n\n[instances.fetched]\nnode_type = \"fetch\"\nbindings = { path = \"first\" }\n\n[instances.second]\nnode_type = \"staged\"\nbindings = { first = \"fetched\" }\n\n[instances.third]\nnode_type = \"add\"\nbindings = { before = \"second\" }\n",
    );
    (scratch.path("manifest.toml"), grants)
}

/// Asked to pause while its `asked`th tool's step is performed, the run performs no further step,
/// at whatever depth, stops before the next, and resumed comes to what it would have.
#[cfg(test)]
#[test]
fn pauses_at_every_depth() {
    let scratch = Scratch::new("pauses_at_every_depth");
    let (manifest, grants) = tools_at_two_depths(&scratch);
    let sources = Sources {
        manifest: &manifest,
        models: None,
        grants: Some(&grants),
    };
    let before: [(&[&str], &str); 3] = [(&[], "second"), (&["second"], "s2"), (&[], "third")];
    for (n, (path, instance)) in before.into_iter().enumerate() {
        let record = scratch.path(&format!("run-{n}.toml"));
        let performed = std::rc::Rc::new(std::cell::Cell::new(0));
        let (counted, asking) = (performed.clone(), record.clone());
        let stand_in = StandIn::with(move |asked| {
            counted.set(counted.get() + 1);
            if counted.get() == n + 1 {
                crate::ask_to_pause(&asking).expect("the run holds its record");
            }
            Ok(crate::Done::ended(
                0,
                match asked {
                    Asked::Read(path) => format!("read {path}"),
                    Asked::Run(command) => format!("ran {command}"),
                    other => format!("{other:?}"),
                },
            ))
        });
        let stopped = runtime()
            .block_on(start_in(sources, &record, &brief("x"), |_, _| {
                stand_in.clone()
            }))
            .expect("it starts");
        let Outcome::Paused(step) = &stopped.outcome else {
            panic!("asked in tool step {n}, it pauses: {stopped:?}")
        };
        assert_eq!(
            (stopped.path.as_slice(), step.instance()),
            (
                path.iter()
                    .map(|&p| p.to_owned())
                    .collect::<Vec<_>>()
                    .as_slice(),
                instance
            )
        );
        assert_eq!(steps(&stand_in).len(), n + 1, "no step after it");
        assert!(
            !scratch.path(&format!("run-{n}.toml.pause")).exists(),
            "the request is taken back once heeded"
        );

        let rest = echoing();
        let resumed = runtime().block_on(resume_in(sources, &record, |_, _| rest.clone()));
        assert_eq!(
            completed(resumed),
            "exit status 0\nran exit status 0\nran read x+a+a+c"
        );
        assert_eq!(steps(&rest).len(), 2 - n, "only the steps left");
    }
}

#[cfg(test)]
#[test]
fn pause_waits_for_every_call_of_a_step() {
    let scratch = Scratch::new("pause_waits_for_every_call_of_a_step");
    let grants = granting(&scratch, "\"run\"");
    let flow = "name = \"asking\"\noutput = \"last\"\n\n[instances.first]\nnode_type = \"begin\"\n\n[instances.asker]\nnode_type = \"ask\"\nbindings = { before = \"first\" }\ncalls = [\"gate\"]\n\n[instances.last]\nnode_type = \"add\"\nbindings = { before = \"asker\" }\n";
    let manifest = gating(&scratch, flow, "", "");
    let text = std::fs::read_to_string(&manifest).expect("the manifest");
    scratch.write(
        "manifest.toml",
        format!("{text}\n[limits]\nmodel_calls = 8\n"),
    );
    let call = |id: &str| {
        let arguments = "{\"pattern\": \"x\"}".to_owned();
        (id.to_owned(), "gate".to_owned(), arguments)
    };
    let stub = Stub::replying(vec![
        (String::new(), vec![call("c1")]),
        (String::new(), vec![call("c2")]),
        ("done".to_owned(), Vec::new()),
    ]);
    let models = models(&scratch, "models.toml", &stub);
    let sources = Sources {
        manifest: &manifest,
        models: Some(&models),
        grants: Some(&grants),
    };
    let record = scratch.path("run.toml");
    let asking = record.clone();
    let stand_in = StandIn::with(move |_| {
        crate::ask_to_pause(&asking).expect("the run holds its record");
        Ok(crate::Done::ended(0, "ok".to_owned()))
    });

    // Asked while the first call of its second step is performed.
    let stopped = runtime()
        .block_on(start_in(sources, &record, &brief("x"), |_, _| {
            stand_in.clone()
        }))
        .expect("it starts");
    match &stopped.outcome {
        Outcome::Paused(step) => assert_eq!(step.instance(), "last"),
        other => panic!("expected it paused after the step, got {other:?}"),
    }
    assert_eq!(steps(&stand_in).len(), 2, "both calls of the step");
    assert_eq!(stub.requests().len(), 3, "and its last answer");

    let resumed = runtime().block_on(resume_in(sources, &record, |_, _| echoing()));
    assert_eq!(completed(resumed), "done+b+c");
    assert_eq!(stub.requests().len(), 3, "nothing is asked twice");
}

#[cfg(test)]
#[test]
fn request_of_an_earlier_run_heeded_by_none() {
    let scratch = Scratch::new("request_of_an_earlier_run_heeded_by_none");
    let manifest = project(&scratch, "add", 20);
    let request = scratch.write("run.toml.pause", "");
    let record = scratch.path("run.toml");
    let started = runtime().block_on(start(plain(&manifest), &record, &brief("x")));
    let result = completed(started);
    assert!(!request.exists(), "a start clears it");

    scratch.write("run.toml.pause", "");
    let resumed = runtime().block_on(resume(plain(&manifest), &record));
    assert_eq!(completed(resumed), result);
    assert!(!request.exists(), "a resume clears it");
}

#[cfg(test)]
#[test]
fn invoked_tool_steps() {
    let scratch = Scratch::new("invoked_tool_steps");
    let (manifest, grants) = tools_at_two_depths(&scratch);
    let sources = Sources {
        manifest: &manifest,
        models: None,
        grants: Some(&grants),
    };
    let stand_in = echoing();
    let stopped = runtime().block_on(start_in(
        sources,
        &scratch.path("run.toml"),
        &brief("x"),
        |_, _| stand_in.clone(),
    ));
    assert_eq!(
        completed(stopped),
        "exit status 0\nran exit status 0\nran read x+a+a+c"
    );
    assert_eq!(
        steps(&stand_in),
        [
            Asked::Read("x+a".to_owned()),
            Asked::Run("read x+a+a".to_owned()),
            Asked::Run("exit status 0\nran read x+a+a".to_owned()),
        ]
    );
    let containers: Vec<String> = stand_in
        .environments()
        .into_iter()
        .map(|(container, _)| container)
        .collect();
    assert_eq!(containers, ["tools", "tools", "tools"], "one name");
    // The invoked run's two steps in containers of its own run, released once
    // it returned, and the run's own step in the run's.
    let runs = stand_in.runs();
    assert_eq!(runs[0], scratch.path("run.toml"));
    assert_eq!(runs[1], runs[2]);
    assert_eq!(
        runs[1].parent(),
        Some(scratch.path("run.toml.invoked").as_path())
    );
    assert_eq!(stand_in.released(), [runs[1].clone()]);

    // The engine failing the invoked run's second tool step: the run awaits
    // that step by its path, and a resume performs it.
    let calls = std::rc::Rc::new(std::cell::Cell::new(0));
    let counted = calls.clone();
    let failing = StandIn::with(move |asked| {
        counted.set(counted.get() + 1);
        match counted.get() {
            3 => Err(crate::EngineFailure {
                message: "the engine went away".to_owned(),
            }),
            _ => Ok(crate::Done::ended(0, format!("{asked:?}"))),
        }
    });
    let record = scratch.path("failing.toml");
    let stopped = runtime()
        .block_on(start_in(sources, &record, &brief("x"), |_, _| {
            failing.clone()
        }))
        .expect("it starts");
    let Outcome::Awaiting(step) = &stopped.outcome else {
        panic!("the tool step is awaited: {stopped:?}")
    };
    assert_eq!(
        (stopped.path.as_slice(), step.instance()),
        (&["second".to_owned()][..], "s2")
    );
    assert!(stopped.engine.is_some(), "{stopped:?}");
    let stand_in = echoing();
    let resumed = runtime().block_on(resume_in(sources, &record, |_, _| stand_in.clone()));
    assert!(completed(resumed).ends_with("+c"));
    assert_eq!(steps(&stand_in).len(), 1, "only the step left is performed");
}

#[cfg(test)]
#[test]
fn invoked_tool_in_its_own_environment() {
    needs_docker();
    needs_image(PYTHON);
    let scratch = Scratch::new("invoked_tool_in_its_own_environment");
    let note = |name: &str, parameter: &str| {
        format!("[types.{name}]\nrequired = {{ {parameter} = \"note\" }}\noutput = \"note\"\n\n")
    };
    scratch.write(
        "types.toml",
        format!(
            "{}{}{}",
            note("given", "text"),
            note("outer", "command"),
            note("staged", "cmd")
        ),
    );
    scratch.write(
        "flow.toml",
        "name = \"outer\"\noutput = \"inner\"\n\n[instances.command]\nnode_type = \"given\"\n\n[instances.outer]\nnode_type = \"outer\"\nbindings = { command = \"command\" }\n\n[instances.inner]\nnode_type = \"staged\"\nbindings = { cmd = \"outer\" }\n",
    );
    scratch.write(
        "given.lua",
        "local given, host = ...\nreturn host.text(host.output, given.text:render())\n",
    );
    let manifest = scratch.write(
        "manifest.toml",
        "workflow = \"flow.toml\"\ntypes = [\"types.toml\"]\n\n[scripts]\ngiven = \"given.lua\"\n\n[tools]\nouter = { action = \"run\", container = \"c\" }\n\n[workflows]\nstaged = \"stage/manifest.toml\"\n",
    );
    scratch.write(
        "stage/types.toml",
        format!("{}{}", note("fixed", "x"), note("inner", "command")),
    );
    scratch.write(
        "stage/flow.toml",
        "name = \"stage\"\noutput = \"inner\"\n\n[instances.cmd]\nnode_type = \"fixed\"\n\n[instances.inner]\nnode_type = \"inner\"\nbindings = { command = \"cmd\" }\n",
    );
    scratch.write(
        "stage/fixed.lua",
        "local given, host = ...\nreturn host.text(host.output, \"cat /tmp/outer 2>/dev/null || echo unseen; python3 -c 'print(6 * 7)' || echo no python\")\n",
    );
    scratch.write(
        "stage/manifest.toml",
        format!(
            "workflow = \"flow.toml\"\ntypes = [\"types.toml\"]\n\n[scripts]\nfixed = \"fixed.lua\"\n\n[tools]\ninner = {{ action = \"run\", image = \"{PYTHON}\", container = \"c\" }}\n"
        ),
    );
    let grants = scratch.write(
        "grants.toml",
        format!("image = \"{IMAGE}\"\nimages = [\"{PYTHON}\"]\nactions = [\"run\"]\n"),
    );
    let record = scratch.path("run.toml");
    let sources = Sources {
        manifest: &manifest,
        models: None,
        grants: Some(&grants),
    };
    let brief = [Argument::Parameter {
        instance: "command".to_owned(),
        parameter: "text".to_owned(),
        text: "echo left > /tmp/outer".to_owned(),
    }];

    let result = completed(runtime().block_on(start(sources, &record, &brief)));

    assert_eq!(result, "exit status 0\nunseen\n42\n");
    assert_eq!(labelled(&record), Vec::<String>::new());
}

#[cfg(test)]
#[test]
fn check_reports_invoked() {
    let scratch = Scratch::new("check_reports_invoked");
    let grants = granting(&scratch, "\"read\"");
    stage(
        &scratch,
        "stage",
        &["add"],
        20,
        &[],
        "\n[tools]\nexec = \"run\"\n",
    );
    scratch.write("stage/types.toml", format!("{TYPES}{STAGED}{TOOL_TYPES}"));
    // s1 bound to an instance there is none of.
    scratch.write(
        "stage/flow.toml",
        "name = \"stage\"\noutput = \"s1\"\n\n[instances.first]\nnode_type = \"begin\"\n\n[instances.s1]\nnode_type = \"add\"\nbindings = { before = \"nowhere\" }\n",
    );
    let manifest = invoking(&scratch, 20, "");
    let sources = Sources {
        manifest: &manifest,
        models: None,
        grants: Some(&grants),
    };
    let stand_in = echoing();
    let findings = check_in(sources, |_, _| stand_in.clone());
    let invoked = scratch.path("stage/manifest.toml").display().to_string();
    let mut wiring = 0;
    let mut tools = 0;
    for finding in &findings {
        match finding {
            Finding::Invoked { manifest, finding } if *manifest == invoked => {
                if matches!(**finding, Finding::Wiring(_)) {
                    wiring += 1;
                }
            }
            Finding::Tool(ToolFault::Invoked { manifest, fault }) if *manifest == invoked => {
                if matches!(**fault, ToolFault::NotGranted { .. }) {
                    tools += 1;
                }
            }
            _ => {}
        }
    }
    assert!(wiring >= 1 && tools == 1, "{findings:?}");

    let record = scratch.path("run.toml");
    match runtime().block_on(start_in(sources, &record, &brief("x"), |_, _| {
        stand_in.clone()
    })) {
        Err(Refusal::Invoked { manifest, .. }) => assert_eq!(manifest, invoked),
        other => panic!("expected the start refused for the invoked workflow, got {other:?}"),
    }
    assert!(!record.exists(), "no record file taken");
    assert!(!scratch.path("run.toml.lock").exists(), "nor its lock");
}

// --- loops nested in and following one another through invoked workflows -----

/// The node types of the loop workflows below: a list and its next line, an
/// attempt and its router, the results gathered and their router.
#[cfg(test)]
const LOOP_TYPES: &str = r#"[types.given]
required = { text = "note" }
output = "note"

[types.pick]
required = { list = "note", sofar = "note" }
output = "note"

[types.attempt]
required = { item = "note", tried = "note" }
output = "note"

[types.imore]
required = { tried = "note" }
routes = true

[types.result]
required = { tried = "note" }
output = "note"

[types.gather]
required = { sofar = "note", result = "note" }
output = "note"

[types.omore]
required = { list = "note", sofar = "note" }
routes = true

[types.out]
required = { sofar = "note" }
output = "note"

[types.retry]
required = { item = "note" }
output = "note"

[types.each]
required = { list = "note" }
output = "note"
"#;

/// The loop workflows' scripts but the attempt's, by file: a list's first line
/// not yet handled, two attempts and the results' lines, each router's turn.
#[cfg(test)]
const LOOP_SCRIPTS: [(&str, &str); 7] = [
    (
        "given.lua",
        "local given, host = ...\nreturn host.text(host.output, given.text:render())\n",
    ),
    (
        "pick.lua",
        r#"local given, host = ...
local items, done = {}, 0
for line in given.list:render():gmatch("[^\n]+") do items[#items + 1] = line end
for _ in given.sofar:render():gmatch("[^\n]+") do done = done + 1 end
return host.text(host.output, items[done + 1] or "")
"#,
    ),
    (
        "imore.lua",
        r#"local given, host = ...
local n = 0
for _ in given.tried:render():gmatch("[^\n]+") do n = n + 1 end
if n >= 2 then host.route({ "result" }) else host.route({ "attempt" }) end
"#,
    ),
    (
        "result.lua",
        "local given, host = ...\nreturn host.text(host.output, given.tried:render())\n",
    ),
    (
        "gather.lua",
        r#"local given, host = ...
local sofar = given.sofar:render()
local line = given.result:render():gsub("\n", " | ")
if sofar == "" then return host.text(host.output, line) end
return host.text(host.output, sofar .. "\n" .. line)
"#,
    ),
    (
        "omore.lua",
        r#"local given, host = ...
local items, done = 0, 0
for _ in given.list:render():gmatch("[^\n]+") do items = items + 1 end
for _ in given.sofar:render():gmatch("[^\n]+") do done = done + 1 end
if done < items then host.route({ "pick", "gather" }) else host.route({ "out" }) end
"#,
    ),
    (
        "out.lua",
        "local given, host = ...\nreturn host.text(host.output, given.sofar:render())\n",
    ),
];

/// An attempt at an item: the attempts before it, then a line naming the item
/// and the attempt's count.
#[cfg(test)]
const ATTEMPT: &str = r#"local given, host = ...
local tried = given.tried:render()
local n = 0
for _ in tried:gmatch("[^\n]+") do n = n + 1 end
local line = given.item:render() .. " try " .. (n + 1)
if tried == "" then return host.text(host.output, line) end
return host.text(host.output, tried .. "\n" .. line)
"#;

/// [`ATTEMPT`], raising an error at the second attempt at the item `b`.
#[cfg(test)]
const ATTEMPT_BREAKING_ON_B: &str = r#"local given, host = ...
local tried = given.tried:render()
if given.item:render() == "b" and tried ~= "" then error("broke on b") end
local line = given.item:render() .. " try 1"
if tried == "" then return host.text(host.output, line) end
return host.text(host.output, tried .. "\n" .. given.item:render() .. " try 2")
"#;

/// Two attempts at the one item a run is given, the second after the first.
#[cfg(test)]
const RETRY_FLOW: &str = r#"name = "retry"
output = "result"

[instances.item]
node_type = "given"

[instances.attempt]
node_type = "attempt"
bindings = { item = "item", tried = { from = "imore", input = "tried", first = { text = "" } } }

[instances.imore]
node_type = "imore"
bindings = { tried = "attempt" }
branches = { again = ["attempt"], done = ["result"] }

[instances.result]
node_type = "result"
bindings = { tried = { from = "imore", input = "tried" } }
"#;

/// A loop over the lines of a list, its router first, invoking the workflow
/// that performs `retry` for each line.
#[cfg(test)]
const EACH_FLOW: &str = r#"name = "each"
output = "out"

[instances.list]
node_type = "given"

[instances.omore]
node_type = "omore"
bindings = { list = "list", sofar = { from = "gather", first = { text = "" } } }
branches = { again = ["pick", "gather"], done = ["out"] }

[instances.pick]
node_type = "pick"
bindings = { list = "list", sofar = { from = "omore", input = "sofar" } }

[instances.each]
node_type = "retry"
bindings = { item = "pick" }

[instances.gather]
node_type = "gather"
bindings = { sofar = { from = "omore", input = "sofar" }, result = "each" }

[instances.out]
node_type = "out"
bindings = { sofar = { from = "omore", input = "sofar" } }
"#;

/// The loop over a list, then the same loop over what the first one made.
#[cfg(test)]
const NESTED_FLOW: &str = r#"name = "nested"
output = "second"

[instances.list]
node_type = "given"

[instances.first]
node_type = "each"
bindings = { list = "list" }

[instances.second]
node_type = "each"
bindings = { list = "first" }
"#;

/// The workflows in `scratch`: `retry/` attempting its item by the script
/// `attempt`, or by a person for none; `each/` invoking it for each line of
/// its list; and the one invoking `each/` twice, whose manifest is returned.
#[cfg(test)]
fn nested_loops(scratch: &Scratch, attempt: Option<&str>) -> std::path::PathBuf {
    for folder in ["", "each/", "retry/"] {
        scratch.write(&format!("{folder}types.toml"), LOOP_TYPES);
        for (file, text) in LOOP_SCRIPTS {
            scratch.write(&format!("{folder}{file}"), text);
        }
    }
    let (persons, performed) = match attempt {
        Some(script) => {
            scratch.write("retry/attempt.lua", script);
            ("", "attempt = \"attempt.lua\"\n")
        }
        None => ("persons = [\"attempt\"]\n", ""),
    };
    scratch.write("retry/flow.toml", RETRY_FLOW);
    scratch.write(
        "retry/manifest.toml",
        format!(
            "workflow = \"flow.toml\"\ntypes = [\"types.toml\"]\n{persons}\n[scripts]\ngiven = \"given.lua\"\n{performed}imore = \"imore.lua\"\nresult = \"result.lua\"\n"
        ),
    );
    scratch.write("each/flow.toml", EACH_FLOW);
    scratch.write(
        "each/manifest.toml",
        "workflow = \"flow.toml\"\ntypes = [\"types.toml\"]\n\n[scripts]\ngiven = \"given.lua\"\npick = \"pick.lua\"\ngather = \"gather.lua\"\nomore = \"omore.lua\"\nout = \"out.lua\"\n\n[workflows]\nretry = \"../retry/manifest.toml\"\n",
    );
    scratch.write("flow.toml", NESTED_FLOW);
    scratch.write(
        "manifest.toml",
        "workflow = \"flow.toml\"\ntypes = [\"types.toml\"]\n\n[scripts]\ngiven = \"given.lua\"\n\n[workflows]\neach = \"each/manifest.toml\"\n",
    )
}

/// The list `text` for the instance `list`.
#[cfg(test)]
fn listing(text: &str) -> Vec<Argument> {
    vec![Argument::Parameter {
        instance: "list".to_owned(),
        parameter: "text".to_owned(),
        text: text.to_owned(),
    }]
}

/// The text of `record` and of every record of a run it invoked, at any
/// depth, by path.
#[cfg(test)]
fn records_of(record: &Path) -> std::collections::BTreeMap<PathBuf, String> {
    let mut found = std::collections::BTreeMap::new();
    let mut pending = vec![record.to_path_buf(), invoked_folder(record)];
    while let Some(at) = pending.pop() {
        if at.is_dir() {
            for entry in std::fs::read_dir(&at).expect("a folder of records") {
                pending.push(entry.expect("an entry").path());
            }
        } else if at.extension().is_some_and(|extension| extension == "toml") {
            let text = std::fs::read_to_string(&at).expect("a record");
            found.insert(at, text);
        }
    }
    found
}

/// The paths of `records`, relative to `scratch`, in order.
#[cfg(test)]
fn relative(
    scratch: &Scratch,
    records: &std::collections::BTreeMap<PathBuf, String>,
) -> Vec<String> {
    let mut paths: Vec<String> = records
        .keys()
        .map(|path| {
            path.strip_prefix(scratch.root())
                .expect("a record in the scratch folder")
                .display()
                .to_string()
        })
        .collect();
    paths.sort();
    paths
}

#[cfg(test)]
#[test]
fn loops_nest_and_follow_by_invocation() {
    let scratch = Scratch::new("loops_nest_and_follow_by_invocation");
    let manifest = nested_loops(&scratch, Some(ATTEMPT));
    let record = scratch.path("run.toml");

    // The first loop made "a try 1 | a try 2" and the line for b; the second
    // made two attempts at each of those lines.
    let stopped = runtime().block_on(start(plain(&manifest), &record, &listing("a\nb")));
    assert_eq!(
        completed(stopped),
        "a try 1 | a try 2 try 1 | a try 1 | a try 2 try 2\nb try 1 | b try 2 try 1 | b try 1 | b try 2 try 2"
    );

    // A loop spends 11 and 6 for each of its two items: the first loop is
    // activation 2, the second 26; each item's invocation 4 and 14 within it.
    let records = records_of(&record);
    assert_eq!(
        relative(&scratch, &records),
        [
            "run.toml",
            "run.toml.invoked/2-first.toml",
            "run.toml.invoked/2-first.toml.invoked/14-each.toml",
            "run.toml.invoked/2-first.toml.invoked/4-each.toml",
            "run.toml.invoked/26-second.toml",
            "run.toml.invoked/26-second.toml.invoked/14-each.toml",
            "run.toml.invoked/26-second.toml.invoked/4-each.toml",
        ]
    );
    let one = &records[&scratch.path("run.toml.invoked/2-first.toml.invoked/4-each.toml")];
    let two = &records[&scratch.path("run.toml.invoked/2-first.toml.invoked/14-each.toml")];
    assert!(
        one.contains("text = \"a\"") && !one.contains("text = \"b\""),
        "{one}"
    );
    assert!(
        two.contains("text = \"b\"") && !two.contains("text = \"a\""),
        "{two}"
    );
    let outer = &records[&record];
    assert_eq!(outer.matches("activations = \"23\"").count(), 2, "{outer}");
    assert_eq!(top_value(outer, "spent"), "49");
}

#[cfg(test)]
#[test]
fn resumed_inside_nested_loops() {
    let scratch = Scratch::new("resumed_inside_nested_loops");
    let manifest = nested_loops(&scratch, None);
    let record = scratch.path("run.toml");

    // Each stop is resumed first, which performs nothing, then answered by its
    // path with two lines naming the item, which settles that item's attempts.
    let mut stopped = runtime().block_on(start(plain(&manifest), &record, &listing("a\nb")));
    let mut seen = Vec::new();
    for _ in 0..4 {
        let (path, step) = awaiting_inside(stopped);
        assert_eq!(step.instance(), "attempt");
        let held = records_of(&record);
        let (again, _) = awaiting_inside(runtime().block_on(resume(plain(&manifest), &record)));
        assert_eq!(again, path);
        assert_eq!(records_of(&record), held, "nothing performed again");
        let item = input(&step, "item");
        let at = path.join("/");
        seen.push(format!("{at}: {item}"));
        stopped = runtime().block_on(answer(
            plain(&manifest),
            &record,
            &format!("{at}/attempt"),
            Some(&format!("{item}!\nok")),
            None,
        ));
    }
    assert_eq!(completed(stopped), "a! | ok! | ok\nb! | ok! | ok");
    assert_eq!(
        seen,
        [
            "first/each: a",
            "first/each: b",
            "second/each: a! | ok",
            "second/each: b! | ok"
        ]
    );
}

#[cfg(test)]
#[test]
fn failure_inside_nested_loops_fails_the_run() {
    let scratch = Scratch::new("failure_inside_nested_loops_fails_the_run");
    let manifest = nested_loops(&scratch, Some(ATTEMPT_BREAKING_ON_B));
    let record = scratch.path("run.toml");
    let failed = |stopped: Result<Stopped, Refusal>| match stopped {
        Ok(Stopped {
            outcome:
                Outcome::Ended(RunEnding::NodeFailed {
                    instance,
                    failure: ScriptFailure::Reported { reason },
                }),
            ..
        }) => (instance, reason),
        other => panic!("expected the run ended with a step failed, got {other:?}"),
    };

    let (instance, reason) =
        failed(runtime().block_on(start(plain(&manifest), &record, &listing("a\nb"))));
    assert_eq!(instance, "first");
    for part in [
        "the workflow each/manifest.toml ended with the node each failed: ",
        "the workflow retry/manifest.toml ended with the node attempt failed: ",
        "broke on b",
    ] {
        assert!(reason.contains(part), "{part} in {reason}");
    }
    let named = workflows_named(&reason);
    assert_eq!(named, ["each/manifest.toml", "retry/manifest.toml"]);
    assert!(named.iter().all(|name| scratch.path(name).is_file()));

    // Item a's invocation and the loop's first pass are kept, item b's is
    // gathered by nothing, and the second loop never started.
    let held = records_of(&record);
    assert_eq!(
        relative(&scratch, &held),
        [
            "run.toml",
            "run.toml.invoked/2-first.toml",
            "run.toml.invoked/2-first.toml.invoked/14-each.toml",
            "run.toml.invoked/2-first.toml.invoked/4-each.toml",
        ]
    );
    let first = &held[&scratch.path("run.toml.invoked/2-first.toml")];
    assert_eq!(first.matches("instance = \"gather\"").count(), 1, "{first}");
    assert!(!held[&record].contains("instance = \"second\""));

    // Resumed, it ends the same way and writes nothing.
    let (again, why) = failed(runtime().block_on(resume(plain(&manifest), &record)));
    assert_eq!((again.as_str(), why.as_str()), ("first", reason.as_str()));
    assert_eq!(records_of(&record), held);

    // Started from a manifest two folders below the workflows it invokes.
    for file in ["flow.toml", "types.toml", "given.lua"] {
        let text = std::fs::read_to_string(scratch.path(file)).expect("the first run's file");
        scratch.write(&format!("from/deep/{file}"), text);
    }
    let deep = scratch.write(
        "from/deep/manifest.toml",
        "workflow = \"flow.toml\"\ntypes = [\"types.toml\"]\n\n[scripts]\ngiven = \"given.lua\"\n\n[workflows]\neach = \"../../each/manifest.toml\"\n",
    );
    let (_, reason) = failed(runtime().block_on(start(
        plain(&deep),
        &scratch.path("deep.toml"),
        &listing("a\nb"),
    )));
    let named = workflows_named(&reason);
    assert_eq!(
        named,
        ["../../each/manifest.toml", "../../retry/manifest.toml"]
    );
    assert!(
        named
            .iter()
            .all(|name| scratch.path("from/deep").join(name).is_file())
    );
}

/// The name after each "the workflow " in the failure `reason`, in order.
#[cfg(test)]
fn workflows_named(reason: &str) -> Vec<&str> {
    reason
        .split("the workflow ")
        .skip(1)
        .filter_map(|rest| rest.split(' ').next())
        .collect()
}

/// A workflow whose `work` takes `split`'s list of lines part by part, each part performed by
/// the workflow in `stage/`: `got` making a note of its item, then `ok`, a person's step.
#[cfg(test)]
fn each_invoking(scratch: &Scratch) -> std::path::PathBuf {
    scratch.write(
        "stage/types.toml",
        "[types.got]\nrequired = { text = \"item\" }\noutput = \"note\"\n\n[types.ok]\nrequired = { before = \"note\" }\noutput = \"note\"\n",
    );
    scratch.write(
        "stage/got.lua",
        "local given, host = ...\nreturn host.text(host.output, 'got ' .. given.text:render())\n",
    );
    scratch.write(
        "stage/flow.toml",
        "name = \"stage\"\noutput = \"ok\"\n\n[instances.got]\nnode_type = \"got\"\n\n[instances.ok]\nnode_type = \"ok\"\nbindings = { before = \"got\" }\n",
    );
    scratch.write(
        "stage/manifest.toml",
        "workflow = \"flow.toml\"\ntypes = [\"types.toml\"]\nbudget = 10\npersons = [\"ok\"]\n\n[scripts]\ngot = \"got.lua\"\n",
    );
    scratch.write(
        "types.toml",
        "[types.split]\nrequired = { input = \"note\" }\noutput = \"item\"\n\n[types.staged]\nrequired = { got = \"item\" }\noutput = \"note\"\n",
    );
    scratch.write(
        "split.lua",
        "local given, host = ...\nlocal parts = {}\nfor line in given.input:render():gmatch('[^\\n]+') do parts[#parts + 1] = host.text(host.output, line) end\nreturn host.compose(host.output, parts, '\\n')\n",
    );
    scratch.write(
        "flow.toml",
        "name = \"each\"\noutput = \"work\"\n\n[instances.split]\nnode_type = \"split\"\n\n[instances.work]\nnode_type = \"staged\"\nbindings = { got = { from = \"split\", each = true } }\n",
    );
    scratch.write(
        "manifest.toml",
        "workflow = \"flow.toml\"\ntypes = [\"types.toml\"]\nbudget = 30\n\n[scripts]\nsplit = \"split.lua\"\n\n[workflows]\nstaged = \"stage/manifest.toml\"\n",
    )
}

/// The record files in `folder`, sorted.
#[cfg(test)]
fn records_in(folder: &std::path::Path) -> Vec<String> {
    let mut files: Vec<String> = std::fs::read_dir(folder)
        .expect("the folder")
        .map(|entry| {
            entry
                .expect("an entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .filter(|name| name.ends_with(".toml"))
        .collect();
    files.sort();
    files
}

#[cfg(test)]
#[test]
fn each_part_invoked_apart() {
    let scratch = Scratch::new("each_part_invoked_apart");
    let manifest = each_invoking(&scratch);
    let record = scratch.path("run.toml");
    let folder = scratch.path("run.toml.invoked");
    let lines = [Argument::Parameter {
        instance: "split".to_owned(),
        parameter: "input".to_owned(),
        text: "a\nb".to_owned(),
    }];

    // The first part's run awaits its person, under the first part's number.
    let (path, step) =
        awaiting_inside(runtime().block_on(start(plain(&manifest), &record, &lines)));
    assert_eq!(
        (path.as_slice(), step.instance()),
        (&["work".to_owned()][..], "ok")
    );
    assert_eq!(records_in(&folder), ["2-work.toml"]);

    // Answered, the second part runs in a record of its own, given its part
    // alone; resumed while it waits, nothing is performed again.
    let (path, step) = awaiting_inside(runtime().block_on(answer(
        plain(&manifest),
        &record,
        "work/ok",
        Some("fine a"),
        None,
    )));
    assert_eq!(
        (path.as_slice(), step.instance()),
        (&["work".to_owned()][..], "ok")
    );
    let files = records_in(&folder);
    assert_eq!(files.len(), 2, "{files:?}");
    assert_eq!(files[0], "2-work.toml");
    let second = std::fs::read_to_string(folder.join(&files[1])).expect("the second part's run");
    assert!(
        second.contains("text = \"b\"") && !second.contains("text = \"a\""),
        "{second}"
    );
    let kept: Vec<String> = files
        .iter()
        .map(|file| std::fs::read_to_string(folder.join(file)).expect("a record"))
        .collect();
    let (path, _) = awaiting_inside(runtime().block_on(resume(plain(&manifest), &record)));
    assert_eq!(path, ["work"]);
    let again: Vec<String> = files
        .iter()
        .map(|file| std::fs::read_to_string(folder.join(file)).expect("a record"))
        .collect();
    assert_eq!(again, kept, "nothing performed again");

    // Answered too, the run gives back both answers in the parts' order,
    // joined as the list was.
    let done = runtime().block_on(answer(
        plain(&manifest),
        &record,
        "work/ok",
        Some("fine b"),
        None,
    ));
    assert_eq!(completed(done), "fine a\nfine b");
    let outer = std::fs::read_to_string(&record).expect("the record");
    assert!(outer.contains("gathered = "), "{outer}");
}

#[cfg(test)]
#[test]
fn awaited_inside_after_a_gathering_not_yet_made() {
    let scratch = Scratch::new("awaited_inside_after_a_gathering_not_yet_made");
    each_invoking(&scratch);
    // `work` by script now, and `second`, designated, performed by `stage/`,
    // given what `work` gives back.
    scratch.write(
        "types.toml",
        "[types.split]\nrequired = { input = \"note\" }\noutput = \"item\"\n\n[types.work]\nrequired = { item = \"item\" }\noutput = \"item\"\n\n[types.staged]\nrequired = { got = \"item\" }\noutput = \"note\"\n",
    );
    scratch.write(
        "work.lua",
        "local given, host = ...\nreturn host.text(host.output, 'done ' .. given.item:render())\n",
    );
    scratch.write(
        "flow.toml",
        "name = \"each\"\noutput = \"second\"\n\n[instances.split]\nnode_type = \"split\"\n\n[instances.work]\nnode_type = \"work\"\nbindings = { item = { from = \"split\", each = true } }\n\n[instances.second]\nnode_type = \"staged\"\nbindings = { got = \"work\" }\n",
    );
    let manifest = scratch.write(
        "manifest.toml",
        "workflow = \"flow.toml\"\ntypes = [\"types.toml\"]\nbudget = 30\n\n[scripts]\nsplit = \"split.lua\"\nwork = \"work.lua\"\n\n[workflows]\nstaged = \"stage/manifest.toml\"\n",
    );
    let record = scratch.path("run.toml");
    let lines = [Argument::Parameter {
        instance: "split".to_owned(),
        parameter: "input".to_owned(),
        text: "a\nb".to_owned(),
    }];
    let (path, _) = awaiting_inside(runtime().block_on(start(plain(&manifest), &record, &lines)));
    assert_eq!(path, ["second"]);

    // The record as a run stopped after the last part and before its
    // gathering left it: the gathering and its composition taken out.
    let text = std::fs::read_to_string(&record).expect("the record");
    let mut document: toml_edit::DocumentMut = text.parse().expect("TOML");
    let events = document["event"]
        .as_array_of_tables_mut()
        .expect("the events");
    let at = events
        .iter()
        .position(|event| event.contains_key("gathered"))
        .expect("a gathering is recorded");
    let id = events
        .get(at)
        .and_then(|event| event["gathered"].as_str())
        .expect("its composition")
        .to_owned();
    events.remove(at);
    document["context"]
        .as_table_mut()
        .expect("the contexts")
        .remove(&id);
    std::fs::write(&record, document.to_string()).expect("the record rewritten");

    // Answered by its path, the step inside is found once the gathering is
    // made, and the run completes with what the person gave.
    let answered = runtime().block_on(answer(
        plain(&manifest),
        &record,
        "second/ok",
        Some("seen both"),
        None,
    ));
    assert_eq!(completed(answered), "seen both");
}

/// A workflow invoking `inner/`, which ends at `done` or `early` as its gate routes, its node
/// type declaring both: `after` takes `done`, and the workflow ends at `fine` with it, or at
/// `stopped` passing on `early`. Returns the manifest.
#[cfg(test)]
fn invoking_endings(scratch: &Scratch) -> std::path::PathBuf {
    scratch.write(
        "inner/types.toml",
        "[types.gate]\nrequired = { x = \"note\" }\nroutes = true\n\n[types.done]\nrequired = { x = \"note\" }\noutput = \"note\"\n\n[types.early]\nrequired = { x = \"note\" }\noutput = \"note\"\n",
    );
    scratch.write(
        "inner/flow.toml",
        "name = \"inner\"\nendings = { done = \"done\", early = \"early\" }\n\n[instances.gate]\nnode_type = \"gate\"\nbranches = { go = [\"done\"], stop = [\"early\"] }\n\n[instances.done]\nnode_type = \"done\"\nbindings = { x = { from = \"gate\", input = \"x\" } }\n\n[instances.early]\nnode_type = \"early\"\nbindings = { x = { from = \"gate\", input = \"x\" } }\n",
    );
    scratch.write(
        "inner/gate.lua",
        "local given, host = ...\nif given.x:render() == \"stop\" then host.route({ \"early\" }) else host.route({ \"done\" }) end\n",
    );
    scratch.write(
        "inner/done.lua",
        "local given, host = ...\nreturn host.text(host.output, \"done \" .. given.x:render())\n",
    );
    scratch.write(
        "inner/early.lua",
        "local given, host = ...\nreturn host.text(host.output, \"early \" .. given.x:render())\n",
    );
    scratch.write(
        "inner/manifest.toml",
        "workflow = \"flow.toml\"\ntypes = [\"types.toml\"]\n\n[scripts]\ngate = \"gate.lua\"\ndone = \"done.lua\"\nearly = \"early.lua\"\n",
    );
    scratch.write(
        "types.toml",
        "[types.seed]\nrequired = { brief = \"note\" }\noutput = \"note\"\n\n[types.inner]\nrequired = { gate = \"note\" }\noutput = \"note\"\nendings = [\"done\", \"early\"]\n\n[types.after]\nrequired = { x = \"note\" }\noutput = \"note\"\n",
    );
    scratch.write(
        "flow.toml",
        "name = \"outer\"\nendings = { fine = \"after\", stopped = { from = \"run\", ending = \"early\" } }\n\n[instances.first]\nnode_type = \"seed\"\n\n[instances.run]\nnode_type = \"inner\"\nbindings = { gate = \"first\" }\n\n[instances.after]\nnode_type = \"after\"\nbindings = { x = { from = \"run\", ending = \"done\" } }\n",
    );
    scratch.write(
        "seed.lua",
        "local given, host = ...\nreturn host.text(host.output, given.brief:render())\n",
    );
    scratch.write(
        "after.lua",
        "local given, host = ...\nreturn host.text(host.output, \"after: \" .. given.x:render())\n",
    );
    scratch.write(
        "manifest.toml",
        "workflow = \"flow.toml\"\ntypes = [\"types.toml\"]\nbudget = 20\n\n[scripts]\nseed = \"seed.lua\"\nafter = \"after.lua\"\n\n[workflows]\ninner = \"inner/manifest.toml\"\n",
    )
}

#[cfg(test)]
#[test]
fn invoked_ending_passed_on() {
    // The ending the invoked run reached is its step's: at `done`, `after` is given what it made
    // and the run ends at `fine`; at `early`, the run ends at `stopped` with it, passed on. The
    // record holds the step's ending beside its output.
    let scratch = Scratch::new("invoked_ending_passed_on");
    let manifest = invoking_endings(&scratch);
    let findings = check(plain(&manifest));
    assert!(findings.is_empty(), "{findings:?}");
    for (given, ending, result, reached) in [
        ("go", "fine", "after: done go", "done"),
        ("stop", "stopped", "early stop", "early"),
    ] {
        let record = scratch.path(&format!("{given}.toml"));
        let arguments = [Argument::Parameter {
            instance: "first".to_owned(),
            parameter: "brief".to_owned(),
            text: given.to_owned(),
        }];
        match runtime().block_on(start(plain(&manifest), &record, &arguments)) {
            Ok(Stopped {
                outcome:
                    Outcome::Ended(RunEnding::CompletedAt {
                        ending: at,
                        result: made,
                    }),
                ..
            }) => assert_eq!((at.as_str(), made.render().as_ref()), (ending, result)),
            other => panic!("expected the run to end at {ending}, got {other:?}"),
        }
        let text = std::fs::read_to_string(&record).expect("the record");
        assert_eq!(top_value(&text, "ending"), ending);
        assert!(text.contains(&format!("ending = \"{reached}\"")), "{text}");
    }
}

// --- globals ----------------------------------------------------------------------

/// The node types of three workflows invoking one another, two of whose steps read `rules` and
/// `issue`.
#[cfg(test)]
const HANDING_TYPES: &str = "[types.given]\nrequired = { text = \"note\" }\noutput = \"note\"\n\n[types.read]\nrequired = { text = \"note\" }\noutput = \"issue\"\n\n[types.own]\nrequired = { text = \"note\" }\noutput = \"issue\"\n\n[types.ruled]\nrequired = { text = \"note\" }\nglobals = [\"rules\", \"issue\"]\noutput = \"note\"\n\n[types.mid]\nrequired = { claim = \"note\" }\noutput = \"note\"\n\n[types.low]\nrequired = { claim = \"note\" }\noutput = \"note\"\n";

/// The scripts performing them, by node type.
#[cfg(test)]
const HANDING_SCRIPTS: [(&str, &str); 4] = [
    ("given", "given.text:render()"),
    ("read", "'issue of ' .. given.text:render()"),
    ("own", "'an issue of its own'"),
    (
        "ruled",
        "given.text:render() .. ' [' .. given.rules:render() .. ' on ' .. given.issue:render() .. ']'",
    ),
];

/// Three workflows in `scratch`, each invoking the next, the first and the last ending with a step
/// reading `rules` and `issue`; `own` is added to the middle one's document, and `tools` has tools
/// perform the steps in place of scripts. Returns the first's manifest.
#[cfg(test)]
fn handing(scratch: &Scratch, own: &str, tools: bool) -> PathBuf {
    scratch.write("types.toml", HANDING_TYPES);
    let mut performed = String::from(if tools { "[tools]\n" } else { "[scripts]\n" });
    for (node_type, made) in HANDING_SCRIPTS {
        let arguments = if node_type == "ruled" {
            "\"rules\", \"issue\", \"text\""
        } else {
            "\"text\""
        };
        performed.push_str(&match tools {
            true => format!(
                "{node_type} = {{ action = \"run\", command = \"{node_type}\", arguments = [{arguments}] }}\n"
            ),
            false => format!("{node_type} = \"{node_type}.lua\"\n"),
        });
        let script = format!("local given, host = ...\nreturn host.text(host.output, {made})\n");
        for folder in ["", "mid/", "low/"] {
            scratch.write(&format!("{folder}{node_type}.lua"), &script);
        }
    }
    let claim = "[instances.claim]\nnode_type = \"given\"\n";
    for (folder, flow, below) in [
        (
            "low/",
            format!(
                "name = \"low\"\noutput = \"seen\"\n\n[instances.seen]\nnode_type = \"ruled\"\nbindings = {{ text = \"claim\" }}\n\n{claim}"
            ),
            "",
        ),
        (
            "mid/",
            format!(
                "name = \"mid\"\noutput = \"under\"\n\n[instances.under]\nnode_type = \"low\"\nbindings = {{ claim = \"claim\" }}\n\n{claim}{own}"
            ),
            "low = \"../low/manifest.toml\"\n",
        ),
        (
            "",
            "name = \"top\"\noutput = \"last\"\n\n[instances.last]\nnode_type = \"ruled\"\nbindings = { text = \"under\" }\n\n[instances.under]\nnode_type = \"mid\"\nbindings = { claim = \"start\" }\n\n[instances.start]\nnode_type = \"given\"\n\n[instances.reading]\nnode_type = \"read\"\nbindings = { text = \"start\" }\n\n[globals]\nissue = \"reading\"\n".to_owned(),
            "mid = \"mid/manifest.toml\"\n",
        ),
    ] {
        scratch.write(&format!("{folder}flow.toml"), flow);
        let types = if folder.is_empty() { "types.toml" } else { "../types.toml" };
        scratch.write(
            &format!("{folder}manifest.toml"),
            format!(
                "workflow = \"flow.toml\"\ntypes = [\"{types}\"]\nbudget = 40\n\n{performed}\n[workflows]\n{below}"
            ),
        );
    }
    scratch.path("manifest.toml")
}

/// The text of the first workflow's start, and each of `globals` with its text.
#[cfg(test)]
fn started_with(globals: &[(&str, &str)]) -> Vec<Argument> {
    let start = Argument::Parameter {
        instance: "start".to_owned(),
        parameter: "text".to_owned(),
        text: "t".to_owned(),
    };
    let globals = globals.iter().map(|(global, text)| Argument::Global {
        global: (*global).to_owned(),
        text: (*text).to_owned(),
    });
    std::iter::once(start).chain(globals).collect()
}

#[cfg(test)]
#[test]
fn globals_handed_two_workflows_deep() {
    let scratch = Scratch::new("globals_handed_two_workflows_deep");
    let record = scratch.path("run.toml");
    let rules = " keep\n\tit ü\n";
    let given = |file: &str| {
        let text = std::fs::read_to_string(scratch.path(file)).expect("a record");
        text.matches("[[global]]").count()
    };
    let inside = "run.toml.invoked/3-under.toml";

    let manifest = handing(&scratch, "", false);
    let arguments = started_with(&[("rules", rules)]);
    let stopped = runtime().block_on(start(plain(&manifest), &record, &arguments));
    let seen = format!("[{rules} on issue of t]");
    assert_eq!(completed(stopped), format!("t {seen} {seen}"));
    // Each record holds what its run was given, and none what its workflow supplies.
    assert_eq!(given("run.toml"), 1);
    assert_eq!(given(inside), 2);
    assert_eq!(given(&format!("{inside}.invoked/2-under.toml")), 2);

    // A workflow supplying the type itself uses its own, and hands that on; the step invoking it
    // no longer waits for the first's.
    std::fs::remove_file(&record).expect("the record is there");
    std::fs::remove_dir_all(scratch.path("run.toml.invoked")).expect("the invoked runs' too");
    let own = "\n[instances.reading]\nnode_type = \"own\"\nbindings = { text = \"claim\" }\n\n[globals]\nissue = \"reading\"\n";
    let manifest = handing(&scratch, own, false);
    let stopped = runtime().block_on(start(plain(&manifest), &record, &arguments));
    let own = format!("[{rules} on an issue of its own]");
    assert_eq!(completed(stopped), format!("t {own} {seen}"));
    let inside = "run.toml.invoked/2-under.toml";
    assert_eq!(given(inside), 1);
    assert_eq!(given(&format!("{inside}.invoked/3-under.toml")), 2);
}

#[cfg(test)]
#[test]
fn globals_resumed_at_every_saved_state() {
    let scratch = Scratch::new("globals_resumed_at_every_saved_state");
    let manifest = handing(&scratch, "", true);
    let grants = granting(&scratch, "\"run\"");
    let sources = Sources {
        manifest: &manifest,
        models: None,
        grants: Some(&grants),
    };
    let given = started_with(&[("rules", "r")]);
    let (asked, last) = resumed_at_every_saved_state(sources, &scratch.path("run.toml"), &given, 6);
    assert_eq!(last.len(), 3, "a record of each run");
    let ruled: Vec<&Asked> = asked
        .iter()
        .filter(|asked| matches!(asked, Asked::Fixed(command, _) if command == "ruled"))
        .collect();
    assert_eq!(ruled.len(), 2);
    for asked in ruled {
        let Asked::Fixed(_, arguments) = asked else {
            unreachable!("matched above")
        };
        assert_eq!(arguments[0], "r");
        assert!(arguments[1].contains("read("), "{arguments:?}");
    }
}

/// Runs what `sources` names, of tools alone, from `given` into `record`, then again from every
/// state its records had before one of its `count` steps, and panics where a run ends with other
/// records or performs a step again. Gives back the steps and the records at the end.
#[cfg(test)]
fn resumed_at_every_saved_state(
    sources: Sources<'_>,
    record: &Path,
    given: &[Argument],
    count: usize,
) -> (Vec<Asked>, std::collections::BTreeMap<PathBuf, String>) {
    let saved = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    // Each step answered with its command and its arguments, every record as it was before it saved.
    let performing = || {
        let (saved, record) = (saved.clone(), record.to_path_buf());
        StandIn::with(move |asked| {
            saved.borrow_mut().push(records_of(&record));
            let Asked::Fixed(command, arguments) = asked else {
                panic!("expected a fixed command, got {asked:?}")
            };
            let output = format!("{command}({})", arguments.join("|"));
            Ok(crate::Done::ended(0, output))
        })
    };
    let ended = |stopped: Result<Stopped, Refusal>| {
        completed(stopped);
        records_of(record)
    };

    let whole = performing();
    let stopped = runtime().block_on(start_in(sources, record, given, |_, _| whole.clone()));
    let last = ended(stopped);
    let asked = steps(&whole);

    let states = saved.take();
    assert_eq!(states.len(), count, "one before each tool's step");
    for (at, state) in states.iter().enumerate() {
        // As it was, and with each invoked run begun by then at its end and not yet told of.
        let mut states = vec![state.clone()];
        for begun in state.keys().filter(|path| *path != record) {
            let below = invoked_folder(begun);
            let ended = last.iter();
            let ended = ended.filter(|(path, _)| *path == begun || path.starts_with(&below));
            let mut state = state.clone();
            state.extend(ended.map(|(path, text)| (path.clone(), text.clone())));
            states.push(state);
        }
        for state in &states {
            for path in last.keys() {
                let _ = std::fs::remove_file(path);
            }
            for (path, text) in state {
                std::fs::write(path, text).expect("the record is put back");
            }
            let rest = performing();
            let resumed = runtime().block_on(resume_in(sources, record, |_, _| rest.clone()));
            assert_eq!(ended(resumed), last, "resumed before step {at}");
            let rest = steps(&rest);
            assert!(asked.ends_with(&rest), "resumed before step {at}: {rest:?}");
        }
    }
    (asked, last)
}

#[cfg(test)]
#[test]
fn globals_given_amiss_refuse_the_run() {
    let scratch = Scratch::new("globals_given_amiss_refuse_the_run");
    let manifest = handing(&scratch, "", false);
    let record = scratch.path("run.toml");
    let refused = |globals: &[(&str, &str)]| {
        let arguments = started_with(globals);
        match runtime().block_on(start(plain(&manifest), &record, &arguments)) {
            Err(refusal) => {
                assert!(!record.exists(), "{refusal}");
                refusal.to_string()
            }
            Ok(stopped) => panic!("expected {globals:?} refused, got {stopped:?}"),
        }
    };
    for (globals, told) in [
        (
            &[][..],
            "the global rules, read by last, under, is supplied by no instance and no argument gives it",
        ),
        (
            &[("rules", "r"), ("rules", "s")],
            "the global rules was given more than one argument",
        ),
        (
            &[("rules", "r"), ("lore", "l")],
            "the global lore was given as an argument, and nothing in this workflow reads it",
        ),
        (
            &[("rules", "r"), ("issue", "i")],
            "the global issue was given as an argument, and reading supplies it",
        ),
        (
            &[("rules", "r"), ("", "s")],
            "a global was given with an empty name, where its context type is named",
        ),
    ] {
        let said = refused(globals);
        assert!(said.contains(told), "{said}");
    }

    let arguments = started_with(&[("rules", "")]);
    let stopped = runtime().block_on(start(plain(&manifest), &record, &arguments));
    assert_eq!(completed(stopped), "t [ on issue of t] [ on issue of t]");
}

#[cfg(test)]
#[test]
fn person_router_and_tool_given_globals() {
    let scratch = Scratch::new("person_router_and_tool_given_globals");
    let manifest = tooled(
        &scratch,
        "name = \"asked\"\noutput = \"asked\"\n\n[instances.first]\nnode_type = \"begin\"\n\n[instances.looked]\nnode_type = \"look\"\nafter = [\"first\"]\n\n[instances.chosen]\nnode_type = \"choose\"\nbindings = { before = \"looked\" }\nbranches = { on = [\"asked\"] }\n\n[instances.asked]\nnode_type = \"answer\"\nbindings = { before = { from = \"chosen\", input = \"before\" } }\n",
        &["choose", "answer"],
        &[("look", "read")],
        "",
    );
    scratch.write(
        "tools.toml",
        "[types.look]\nglobals = [\"path\"]\noutput = \"note\"\n\n[types.choose]\nrequired = { before = \"note\" }\nglobals = [\"rules\"]\nroutes = true\n\n[types.answer]\nrequired = { before = \"note\" }\nglobals = [\"rules\", \"path\"]\noutput = \"note\"\n",
    );
    let grants = granting(&scratch, "\"read\"");
    let sources = Sources {
        manifest: &manifest,
        models: None,
        grants: Some(&grants),
    };
    let record = scratch.path("run.toml");
    let mut arguments = brief("x");
    for (global, text) in [("path", "notes/a"), ("rules", "be kind")] {
        arguments.push(Argument::Global {
            global: global.to_owned(),
            text: text.to_owned(),
        });
    }
    let inputs = |step: &Activation| -> Vec<(String, String)> {
        let named = step.inputs().iter();
        named
            .map(|(name, context)| (name.clone(), context.render().into_owned()))
            .collect()
    };
    let given = |name: &str, text: &str| (name.to_owned(), text.to_owned());

    let stand_in = echoing();
    let stopped = runtime().block_on(start_in(sources, &record, &arguments, |_, _| {
        stand_in.clone()
    }));
    assert_eq!(steps(&stand_in), [Asked::Read("notes/a".to_owned())]);
    let step = awaiting(stopped);
    assert_eq!(step.instance(), "chosen");
    let before = given("before", "read notes/a");
    assert_eq!(inputs(&step), [before.clone(), given("rules", "be kind")]);

    let stopped = runtime().block_on(answer_in(
        sources,
        &record,
        "chosen",
        None,
        Some(&["asked".to_owned()]),
        |_, _| echoing(),
    ));
    let step = awaiting(stopped);
    assert_eq!(
        inputs(&step),
        [before, given("rules", "be kind"), given("path", "notes/a")]
    );
}

#[cfg(test)]
#[test]
fn unpassed_global_refused() {
    let scratch = Scratch::new("unpassed_global_refused");
    let grants = granting(&scratch, "\"read\", \"run\"");
    let exec = |arguments: &str| {
        format!("{{ action = \"run\", command = 'true', arguments = [{arguments}] }}")
    };
    let found = |exec: &str, globals: &str| -> Vec<String> {
        let tools = [("fetch", "read"), ("exec", exec)];
        let manifest = tooled(&scratch, TOOL_FLOW, &["review"], &tools, "");
        let types = TOOL_TYPES.replace(
            "required = { command",
            &format!("globals = [{globals}]\nrequired = {{ command"),
        );
        scratch.write("tools.toml", types);
        let sources = Sources {
            manifest: &manifest,
            models: None,
            grants: Some(&grants),
        };
        check_in(sources, |_, _| echoing())
            .iter()
            .map(ToString::to_string)
            .collect()
    };
    let unpassed = |global: &str| {
        format!(
            "the tool exec is not handed the global {global}, which its node type reads, so it would be dropped; name it under the arguments of a command the tool fixes"
        )
    };

    // One left out of a fixed command's arguments, one misspelt there, and any at all where the
    // command is given.
    assert_eq!(
        found(&exec("\"command\", \"rules\""), "\"rules\", \"issue\""),
        [unpassed("issue")]
    );
    assert_eq!(
        found(&exec("\"command\", \"rule\""), "\"rules\""),
        [
            "the tool exec would run, and its node type declares no parameter rule".to_owned(),
            unpassed("rules")
        ]
    );
    assert_eq!(found("run", "\"rules\""), [unpassed("rules")]);

    // The control: each named, in any order.
    let every = exec("\"issue\", \"command\", \"rules\"");
    assert_eq!(found(&every, "\"rules\", \"issue\""), [""; 0]);
}

#[cfg(test)]
#[test]
fn called_workflow_given_globals() {
    let scratch = Scratch::new("called_workflow_given_globals");
    stage(
        &scratch,
        "stage",
        &["ruled"],
        20,
        &[],
        "ruled = \"ruled.lua\"\n",
    );
    let ruled = "\n[types.ruled]\nrequired = { before = \"note\" }\nglobals = [\"rules\"]\noutput = \"note\"\n";
    scratch.write("stage/types.toml", format!("{TYPES}{STAGED}{ruled}"));
    scratch.write(
        "stage/ruled.lua",
        "local given, host = ...\nreturn host.text(host.output, given.before:render() .. ' by ' .. given.rules:render())\n",
    );
    let manifest = invoking(&scratch, 20, "\n[limits]\nmodel_calls = 4\n");
    scratch.write(
        "flow.toml",
        "name = \"asking\"\noutput = \"asker\"\n\n[instances.first]\nnode_type = \"begin\"\n\n[instances.asker]\nnode_type = \"ask\"\nbindings = { before = \"first\" }\ncalls = [\"staged\"]\n",
    );
    let call = (
        "c1".to_owned(),
        "staged".to_owned(),
        "{\"first\": \"one\"}".to_owned(),
    );
    let stub = Stub::replying(vec![
        (String::new(), vec![call]),
        ("It came back.".to_owned(), Vec::new()),
    ]);
    let models = models(&scratch, "models.toml", &stub);
    let record = scratch.path("run.toml");
    let sources = mapped(&manifest, &models);

    // The caller is told as the one reading it, which only the workflow it may call does.
    match runtime().block_on(start(sources, &record, &brief("x"))) {
        Err(refusal) => assert!(
            refusal
                .to_string()
                .contains("the global rules, read by asker,"),
            "{refusal}"
        ),
        other => panic!("expected the run refused, got {other:?}"),
    }

    let mut arguments = brief("x");
    arguments.push(Argument::Global {
        global: "rules".to_owned(),
        text: "the book".to_owned(),
    });
    let stopped = runtime().block_on(start(sources, &record, &arguments));
    assert_eq!(completed(stopped), "It came back.+b");
    let bodies = stub.bodies();
    let sent: serde_json::Value = serde_json::from_str(&bodies[0]).expect("JSON");
    let offered = &sent["tools"][0]["function"]["parameters"]["properties"];
    let offered: Vec<&String> = offered.as_object().expect("parameters").keys().collect();
    assert_eq!(offered, ["first"], "the model fills in no global");
    assert!(bodies[1].contains("one+a by the book"), "{}", bodies[1]);
}

#[cfg(test)]
#[test]
fn withheld_calls_globals_still_needed() {
    let scratch = Scratch::new("withheld_calls_globals_still_needed");
    let manifest = tooled(
        &scratch,
        "name = \"asking\"\noutput = \"asker\"\n\n[instances.first]\nnode_type = \"begin\"\n\n[instances.asker]\nnode_type = \"ask\"\nbindings = { before = \"first\" }\ncalls = [\"exec\"]\n",
        &["review"],
        &[(
            "exec",
            "{ action = \"run\", command = 'true', arguments = [\"command\", \"rules\"], when = \"graph\" }",
        )],
        "\n[limits]\nmodel_calls = 8\n",
    );
    let types = TOOL_TYPES.replace(
        "required = { command",
        "globals = [\"rules\"]\nrequired = { command",
    );
    scratch.write("tools.toml", types);
    // The same run is given the same, whether its grants provide the tool or withhold it.
    for (setting, offered) in [("g", 1), ("", 0)] {
        let stub = Stub::answering("done");
        let models = models(&scratch, "models.toml", &stub);
        let settings = format!("graph = \"{setting}\"\n");
        let grants = granting_settings(&scratch, "grants.toml", &settings);
        let record = scratch.path(&format!("run{offered}.toml"));
        let started = |arguments: &[Argument]| {
            let sources = Sources {
                manifest: &manifest,
                models: Some(&models),
                grants: Some(&grants),
            };
            runtime().block_on(start_in(sources, &record, arguments, |_, _| echoing()))
        };
        match started(&brief("x")) {
            Err(refusal) => assert!(
                refusal
                    .to_string()
                    .contains("the global rules, read by asker,"),
                "{refusal}"
            ),
            other => panic!("expected the run refused, got {other:?}"),
        }
        let mut arguments = brief("x");
        arguments.push(Argument::Global {
            global: "rules".to_owned(),
            text: "r".to_owned(),
        });
        assert_eq!(completed(started(&arguments)), "done+b");
        let sent: serde_json::Value = serde_json::from_str(&stub.bodies()[0]).expect("JSON");
        assert_eq!(sent["tools"].as_array().map_or(0, Vec::len), offered);
    }
}

/// The node type `gate`, handed a pattern, and one reading a failure, beside the tests' own.
#[cfg(test)]
const GATE_TYPES: &str = "\n[types.gate]\nrequired = { pattern = \"note\" }\noutput = \"note\"\n";

/// A project whose `gate` tool fixes a command, with `entry` in its manifest entry and `endings`
/// in its node type, and whose workflow is `flow`.
#[cfg(test)]
fn gating(scratch: &Scratch, flow: &str, entry: &str, endings: &str) -> PathBuf {
    let tool = format!(
        "{{ action = \"run\", command = 'rg -q -e \"$1\"', arguments = [\"pattern\"]{entry} }}"
    );
    let manifest = tooled(scratch, flow, &["review"], &[("gate", &tool)], "");
    scratch.write(
        "tools.toml",
        format!("{TOOL_TYPES}{GATE_TYPES}{endings}\n[types.mend]\nrequired = {{ why = \"trouble\" }}\noutput = \"note\"\n"),
    );
    scratch.write(
        "mend.lua",
        "local given, host = ...\nreturn host.text(host.output, 'mend: ' .. given.why:render())\n",
    );
    let text = std::fs::read_to_string(&manifest).expect("the manifest");
    scratch.write(
        "manifest.toml",
        text.replace("[scripts]\n", "[scripts]\nmend = \"mend.lua\"\n"),
    )
}

/// A gate ending at `good` where it passes and at `bad` where it fails.
#[cfg(test)]
const GATE_FLOW: &str = "name = \"gated\"\nendings = { good = \"next\", bad = { from = \"gate\", ending = \"failed\" } }\n\n[instances.first]\nnode_type = \"begin\"\n\n[instances.gate]\nnode_type = \"gate\"\nbindings = { pattern = \"first\" }\n\n[instances.next]\nnode_type = \"add\"\nbindings = { before = { from = \"gate\", ending = \"passed\" } }\n";

/// A gate that had to succeed, its failure read by `sorry`, where `failed` keeps it.
#[cfg(test)]
fn must_flow(kept: bool) -> String {
    let (ends, failed, sorry) = if kept {
        (
            "endings = { good = \"next\", bad = \"sorry\" }",
            "failed = \"trouble\"\n",
            "\n[instances.sorry]\nnode_type = \"mend\"\nbindings = { why = { failure = \"gate\" } }\n",
        )
    } else {
        ("output = \"next\"", "", "")
    };
    format!(
        "name = \"must\"\n{ends}\n\n[instances.first]\nnode_type = \"begin\"\n\n[instances.gate]\nnode_type = \"gate\"\n{failed}bindings = {{ pattern = \"first\" }}\n\n[instances.next]\nnode_type = \"add\"\nbindings = {{ before = \"gate\" }}\n{sorry}"
    )
}

/// The ending a run stopped at and its result, or a panic naming how it stopped instead.
#[cfg(test)]
fn ended_at(stopped: Result<Stopped, Refusal>) -> (String, String) {
    match stopped {
        Ok(Stopped {
            outcome: Outcome::Ended(RunEnding::CompletedAt { ending, result }),
            ..
        }) => (ending, result.render().into_owned()),
        other => panic!("expected the run to end at an ending, got {other:?}"),
    }
}

/// The failure a run ended with, or a panic naming how it stopped instead.
#[cfg(test)]
fn failed_at(stopped: Result<Stopped, Refusal>) -> (String, String) {
    match stopped {
        Ok(Stopped {
            outcome: Outcome::Ended(RunEnding::NodeFailed { instance, failure }),
            ..
        }) => (instance, failure.to_string()),
        other => panic!("expected a node to fail, got {other:?}"),
    }
}

/// A stand-in whose every command came to `done`.
#[cfg(test)]
fn coming_to(done: crate::Done) -> StandIn {
    StandIn::with(move |_| Ok(done.clone()))
}

/// A command stopped before its end, having printed `half`.
#[cfg(test)]
fn stopped_halfway() -> crate::Done {
    crate::Done {
        stopped: Some("it was stopped".to_owned()),
        ..crate::Done::ended(137, "half\n")
    }
}

#[cfg(test)]
#[test]
fn tool_ends_by_its_command() {
    let scratch = Scratch::new("tool_ends_by_its_command");
    let grants = granting(&scratch, "\"run\"");
    let manifest = gating(
        &scratch,
        GATE_FLOW,
        "",
        "endings = [\"passed\", \"failed\"]\n",
    );
    let sources = Sources {
        manifest: &manifest,
        models: None,
        grants: Some(&grants),
    };
    assert!(
        check_in(sources, |_, _| echoing()).is_empty(),
        "{:?}",
        check_in(sources, |_, _| echoing())
    );

    for (name, status, ending, result) in [
        ("zero", 0, "good", "exit status 0\nout\n+c"),
        ("one", 1, "bad", "exit status 1\nout\n"),
        ("two", 101, "bad", "exit status 101\nout\n"),
        ("killed", 137, "bad", "exit status 137\nout\n"),
    ] {
        let record = scratch.path(&format!("{name}.toml"));
        let stand_in = coming_to(crate::Done::ended(status, "out\n"));
        let stopped = runtime().block_on(start_in(sources, &record, &brief("x"), |_, _| {
            stand_in.clone()
        }));
        assert_eq!(ended_at(stopped), (ending.to_owned(), result.to_owned()));
        // Resumed, it ends there again and the command is not run again.
        let resumed = runtime().block_on(resume_in(sources, &record, |_, _| echoing()));
        assert_eq!(ended_at(resumed), (ending.to_owned(), result.to_owned()));
    }

    // Stopped, or handed a NUL character: no ending, and the step fails.
    let stand_in = coming_to(stopped_halfway());
    let record = scratch.path("stopped.toml");
    let stopped = runtime().block_on(start_in(sources, &record, &brief("x"), |_, _| {
        stand_in.clone()
    }));
    assert_eq!(
        failed_at(stopped),
        (
            "gate".to_owned(),
            "the command of the tool gate gave no answer: it was stopped; it printed:\nhalf"
                .to_owned()
        )
    );
    // The run is where it was, and a resume performs the step again.
    let resumed = runtime().block_on(resume_in(sources, &record, |_, _| {
        coming_to(crate::Done::ended(0, ""))
    }));
    assert_eq!(ended_at(resumed).0, "good");

    let stand_in = echoing();
    let stopped = runtime().block_on(start_in(
        sources,
        &scratch.path("nul.toml"),
        &brief("a\u{0}b"),
        |_, _| stand_in.clone(),
    ));
    let (instance, why) = failed_at(stopped);
    assert_eq!(instance, "gate");
    assert!(
        why.starts_with("the command of the tool gate never ran: the pattern")
            && why.contains("NUL character"),
        "{why}"
    );
    assert_eq!(steps(&stand_in), []);
}

#[cfg(test)]
#[test]
fn tool_that_had_to_succeed() {
    let scratch = Scratch::new("tool_that_had_to_succeed");
    let grants = granting(&scratch, "\"run\"");
    let ran = |kept: bool, done: crate::Done| {
        let manifest = gating(&scratch, &must_flow(kept), ", must_succeed = true", "");
        let _ = std::fs::remove_file(scratch.path("run.toml"));
        runtime().block_on(start_in(
            Sources {
                manifest: &manifest,
                models: None,
                grants: Some(&grants),
            },
            &scratch.path("run.toml"),
            &brief("x"),
            |_, _| coming_to(done.clone()),
        ))
    };
    let refused =
        "the command of the tool gate has to succeed and exited with status 128; it printed:\nno";

    assert_eq!(
        completed(ran(false, crate::Done::ended(0, "ok\n"))),
        "ok\n+c"
    );
    assert_eq!(
        failed_at(ran(false, crate::Done::ended(128, "no\n"))),
        ("gate".to_owned(), refused.to_owned())
    );
    let (_, why) = failed_at(ran(false, stopped_halfway()));
    assert!(why.contains("gave no answer: it was stopped"), "{why}");

    // Kept as its pass's result, the run goes on from it.
    assert_eq!(
        ended_at(ran(true, crate::Done::ended(0, "ok\n"))),
        ("good".to_owned(), "ok\n+c".to_owned())
    );
    assert_eq!(
        ended_at(ran(true, crate::Done::ended(128, "no\n"))),
        ("bad".to_owned(), format!("mend: {refused}"))
    );
    let (ending, why) = ended_at(ran(true, stopped_halfway()));
    assert_eq!(ending, "bad");
    assert!(why.contains("gave no answer: it was stopped"), "{why}");
    // The engine's own failure is no failure of the command: the step is left awaiting.
    let manifest = gating(&scratch, &must_flow(true), ", must_succeed = true", "");
    let stopped = runtime().block_on(start_in(
        Sources {
            manifest: &manifest,
            models: None,
            grants: Some(&grants),
        },
        &scratch.path("gone.toml"),
        &brief("x"),
        |_, _| StandIn::failing("gone"),
    ));
    match stopped {
        Ok(Stopped {
            outcome: Outcome::Awaiting(step),
            engine: Some(_),
            ..
        }) => assert_eq!(step.instance(), "gate"),
        other => panic!("expected the step left awaiting, got {other:?}"),
    }
}

#[cfg(test)]
#[test]
fn models_call_answered_as_any() {
    // The gate a model calls, whatever its entry and its node type say of a step of it.
    let flow = "name = \"asking\"\noutput = \"asker\"\n\n[instances.first]\nnode_type = \"begin\"\n\n[instances.asker]\nnode_type = \"ask\"\nbindings = { before = \"first\" }\ncalls = [\"gate\"]\n";
    for (name, entry, endings) in [
        ("must", ", must_succeed = true", ""),
        ("ends", "", "endings = [\"passed\", \"failed\"]\n"),
    ] {
        let scratch = Scratch::new(&format!("models_call_answered_as_any_{name}"));
        let grants = granting(&scratch, "\"run\"");
        let manifest = gating(&scratch, flow, entry, endings);
        let text = std::fs::read_to_string(&manifest).expect("the manifest");
        scratch.write(
            "manifest.toml",
            format!("{text}\n[limits]\nmodel_calls = 8\n"),
        );
        let call = |id: &str| {
            let arguments = "{\"pattern\": \"x\"}".to_owned();
            (id.to_owned(), "gate".to_owned(), arguments)
        };
        let stub = Stub::replying(vec![
            (String::new(), vec![call("c1")]),
            (String::new(), vec![call("c2")]),
            ("done".to_owned(), Vec::new()),
        ]);
        let models = models(&scratch, "models.toml", &stub);
        let mut ran = [crate::Done::ended(2, "bad\n"), stopped_halfway()].into_iter();
        let stand_in = StandIn::with(move |_| Ok(ran.next().expect("two calls")));

        let stopped = runtime().block_on(start_in(
            Sources {
                manifest: &manifest,
                models: Some(&models),
                grants: Some(&grants),
            },
            &scratch.path("run.toml"),
            &brief("x"),
            |_, _| stand_in.clone(),
        ));

        assert_eq!(completed(stopped), "done+b", "{name}");
        let last = stub.bodies().pop().expect("a request");
        let results: Vec<String> = tool_results(&last)
            .into_iter()
            .map(|(_, result)| result)
            .collect();
        assert_eq!(
            results,
            ["exit status 2\nbad\n", "exit status 137\nhalf\n"],
            "{name}"
        );

        // A call the engine could not perform is answered by hand, as any tool's is.
        let stub = Stub::replying(vec![
            (String::new(), vec![call("c1")]),
            ("told".to_owned(), Vec::new()),
        ]);
        let models = self::models(&scratch, "again.toml", &stub);
        let sources = Sources {
            manifest: &manifest,
            models: Some(&models),
            grants: Some(&grants),
        };
        let record = scratch.path("gone.toml");
        let gone = runtime().block_on(start_in(sources, &record, &brief("x"), |_, _| {
            StandIn::failing("gone")
        }));
        assert!(
            matches!(
                &gone,
                Ok(Stopped {
                    engine: Some(_),
                    ..
                })
            ),
            "{gone:?}"
        );
        let answered = runtime().block_on(answer_in(
            sources,
            &record,
            "asker",
            Some("by hand"),
            None,
            |_, _| echoing(),
        ));
        assert_eq!(completed(answered), "told+b", "{name}");
    }
}

/// A run's sources of `manifest` under `grants`, with no model.
#[cfg(test)]
fn granted<'a>(manifest: &'a Path, grants: &'a Path) -> Sources<'a> {
    Sources {
        manifest,
        models: None,
        grants: Some(grants),
    }
}

#[cfg(test)]
#[test]
fn text_refused_for_a_command() {
    let scratch = Scratch::new("text_refused_for_a_command");
    let grants = granting(&scratch, "\"run\"");
    let gone = |manifest: &Path, record: &Path| {
        let stopped = runtime().block_on(start_in(
            granted(manifest, &grants),
            record,
            &brief("x"),
            |_, _| StandIn::failing("gone"),
        ));
        assert!(
            matches!(
                &stopped,
                Ok(Stopped {
                    engine: Some(_),
                    ..
                })
            ),
            "{stopped:?}"
        );
    };

    let manifest = gating(
        &scratch,
        GATE_FLOW,
        "",
        "endings = [\"passed\", \"failed\"]\n",
    );
    let record = scratch.path("run.toml");
    gone(&manifest, &record);
    let before = std::fs::read(&record).expect("the record");
    let answered = runtime().block_on(answer_in(
        granted(&manifest, &grants),
        &record,
        "gate",
        Some("passed"),
        None,
        |_, _| echoing(),
    ));
    match answered {
        Err(refusal @ Refusal::ByItsCommand { .. }) => assert_eq!(
            refusal.to_string(),
            "gate goes on from what the command of the tool gate comes to, which no text says; resume the run to have it performed"
        ),
        other => panic!("expected the text refused, got {other:?}"),
    }
    assert_eq!(std::fs::read(&record).expect("the record"), before);
    // Another step named is refused as before, and a resume performs the step.
    let elsewhere = runtime().block_on(answer_in(
        granted(&manifest, &grants),
        &record,
        "next",
        Some("x"),
        None,
        |_, _| echoing(),
    ));
    assert!(
        matches!(&elsewhere, Err(Refusal::Run(ScriptedRefusal::NotAwaited { offered: Some(offered), .. })) if offered == "gate"),
        "{elsewhere:?}"
    );
    let resumed = runtime().block_on(resume_in(granted(&manifest, &grants), &record, |_, _| {
        echoing()
    }));
    assert_eq!(ended_at(resumed).0, "good");

    // A step that only has to succeed is answered by hand as any tool's step.
    let manifest = gating(&scratch, &must_flow(false), ", must_succeed = true", "");
    let record = scratch.path("must.toml");
    gone(&manifest, &record);
    let answered = runtime().block_on(answer_in(
        granted(&manifest, &grants),
        &record,
        "gate",
        Some("by hand"),
        None,
        |_, _| echoing(),
    ));
    assert_eq!(completed(answered), "by hand+c");
}

/// A script making a list of the words of its input.
#[cfg(test)]
const SPLIT: &str = "local given, host = ...\nlocal parts = {}\nfor word in given.before:render():gmatch('%S+') do parts[#parts + 1] = host.text(host.output, word) end\nreturn host.compose(host.output, parts, ' ')\n";

#[cfg(test)]
#[test]
fn tool_ends_a_loop_and_a_list() {
    let scratch = Scratch::new("tool_ends_a_loop_and_a_list");
    let grants = granting(&scratch, "\"run\"");
    let two = "endings = [\"passed\", \"failed\"]\n";
    let ran = |flow: &str, record: &str, stand_in: &StandIn| {
        let manifest = gating(&scratch, flow, "", two);
        let text = std::fs::read_to_string(&manifest).expect("the manifest");
        scratch.write("split.lua", SPLIT);
        let types = std::fs::read_to_string(scratch.path("tools.toml")).expect("the types");
        scratch.write(
            "tools.toml",
            format!("{types}\n[types.split]\nrequired = {{ before = \"note\" }}\noutput = \"note\"\n\n[types.edit]\nrequired = {{ brief = \"note\", back = \"note\" }}\noutput = \"note\"\n"),
        );
        scratch.write(
            "edit.lua",
            "local given, host = ...\nreturn host.text(host.output, given.brief:render() .. '<' .. #given.back:render() .. '>')\n",
        );
        scratch.write(
            "manifest.toml",
            text.replace(
                "[scripts]\n",
                "[scripts]\nsplit = \"split.lua\"\nedit = \"edit.lua\"\n",
            ),
        );
        let sources = Sources {
            manifest: &manifest,
            models: None,
            grants: Some(&grants),
        };
        assert!(
            check_in(sources, |_, _| echoing()).is_empty(),
            "{:?}",
            check_in(sources, |_, _| echoing())
        );
        runtime().block_on(start_in(
            sources,
            &scratch.path(record),
            &brief("a b c"),
            |_, _| stand_in.clone(),
        ))
    };
    let patterns = |stand_in: &StandIn| -> Vec<String> {
        steps(stand_in)
            .into_iter()
            .map(|asked| match asked {
                Asked::Fixed(_, arguments) => arguments.join(" "),
                other => panic!("expected the gate's command, got {other:?}"),
            })
            .collect()
    };

    // Gone back to until the gate passes, each time given what the gate said.
    let looped = "name = \"looped\"\noutput = \"last\"\n\n[instances.first]\nnode_type = \"begin\"\n\n[instances.edited]\nnode_type = \"edit\"\nbindings = { brief = \"first\", back = { from = \"gate\", ending = \"failed\", first = { text = \"\" } } }\n\n[instances.gate]\nnode_type = \"gate\"\nbindings = { pattern = \"edited\" }\n\n[instances.last]\nnode_type = \"add\"\nbindings = { before = { from = \"gate\", ending = \"passed\" } }\n";
    let mut statuses = [3, 1, 0].into_iter();
    let stand_in = StandIn::with(move |_| {
        Ok(crate::Done::ended(
            statuses.next().expect("three passes"),
            "said",
        ))
    });
    assert_eq!(
        completed(ran(looped, "looped.toml", &stand_in)),
        "exit status 0\nsaid+c"
    );
    assert_eq!(
        patterns(&stand_in),
        ["a b c+a<0>", "a b c+a<18>", "a b c+a<18>"]
    );

    // An item whose command fails ends the list there, and its output goes to the second ending.
    let listed = "name = \"listed\"\nendings = { good = \"last\", bad = { from = \"gate\", ending = \"failed\" } }\n\n[instances.first]\nnode_type = \"begin\"\n\n[instances.items]\nnode_type = \"split\"\nbindings = { before = \"first\" }\n\n[instances.gate]\nnode_type = \"gate\"\nbindings = { pattern = { from = \"items\", each = true } }\n\n[instances.last]\nnode_type = \"add\"\nbindings = { before = { from = \"gate\", ending = \"passed\" } }\n";
    for (record, failing, ending, asked) in [
        ("all.toml", "none", "good", &["a", "b", "c+a"][..]),
        ("second.toml", "b", "bad", &["a", "b"][..]),
    ] {
        let stand_in = StandIn::with(move |asked| {
            let failed = matches!(asked, Asked::Fixed(_, given) if given == &[failing]);
            Ok(crate::Done::ended(i32::from(failed), ""))
        });
        assert_eq!(ended_at(ran(listed, record, &stand_in)).0, ending);
        assert_eq!(patterns(&stand_in), asked);
    }

    // Where the list goes on at that ending, every item is gated, each ending's apart.
    let judged = "name = \"judged\"\noutput = \"both\"\n\n[instances.first]\nnode_type = \"begin\"\n\n[instances.items]\nnode_type = \"split\"\nbindings = { before = \"first\" }\n\n[instances.gate]\nnode_type = \"gate\"\nbindings = { pattern = { from = \"items\", each = true, goes_on = [\"failed\"] } }\n\n[instances.both]\nnode_type = \"edit\"\nbindings = { brief = { from = \"gate\", ending = \"failed\" }, back = { from = \"gate\", ending = \"passed\" } }\n";
    let stand_in = StandIn::with(move |asked| {
        let failed = matches!(asked, Asked::Fixed(_, given) if given == &["b"]);
        Ok(crate::Done::ended(i32::from(failed), ""))
    });
    assert_eq!(
        completed(ran(judged, "judged.toml", &stand_in)),
        "exit status 1\n<29>"
    );
    assert_eq!(patterns(&stand_in), ["a", "b", "c+a"]);
}

#[cfg(test)]
#[test]
fn text_refused_for_an_invoked_command() {
    let scratch = Scratch::new("text_refused_for_an_invoked_command");
    let grants = granting(&scratch, "\"run\"");
    stage(
        &scratch,
        "stage",
        &[],
        20,
        &["review"],
        "\n[tools]\ngate = { action = \"run\", command = 'true', arguments = [\"pattern\"] }\n",
    );
    scratch.write(
        "stage/types.toml",
        format!("{TYPES}{STAGED}{GATE_TYPES}endings = [\"passed\", \"failed\"]\n"),
    );
    scratch.write(
        "stage/flow.toml",
        "name = \"stage\"\noutput = \"s2\"\n\n[instances.first]\nnode_type = \"begin\"\n\n[instances.s1]\nnode_type = \"gate\"\nbindings = { pattern = \"first\" }\n\n[instances.s2]\nnode_type = \"add\"\nbindings = { before = { either = [{ from = \"s1\", ending = \"passed\" }, { from = \"s1\", ending = \"failed\" }] } }\n",
    );
    let manifest = invoking(&scratch, 30, "");
    let sources = Sources {
        manifest: &manifest,
        models: None,
        grants: Some(&grants),
    };
    let record = scratch.path("run.toml");
    let (stopped, mut live) = runtime()
        .block_on(start_live_in(sources, &record, &brief("x"), |_, _| {
            StandIn::failing("gone")
        }))
        .expect("it starts");
    assert_eq!(stopped.path, ["second"]);
    match runtime().block_on(live.answer("second/s1", Some("passed"), None)) {
        Err(Refusal::ByItsCommand { step, node_type }) => {
            assert_eq!((step.as_str(), node_type.as_str()), ("second/s1", "gate"));
        }
        other => panic!("expected the text refused, got {other:?}"),
    }
    drop(live);
    let resumed = runtime().block_on(resume_in(sources, &record, |_, _| {
        coming_to(crate::Done::ended(1, "no"))
    }));
    assert_eq!(completed(resumed), "exit status 1\nno+c+c");
}

/// `gate`'s list gone through by `add`, once for each item, and gathered.
#[cfg(test)]
const LIST_FLOW: &str = "name = \"listed\"\noutput = \"each\"\n\n[instances.first]\nnode_type = \"begin\"\n\n[instances.gate]\nnode_type = \"gate\"\nbindings = { pattern = \"first\" }\n\n[instances.each]\nnode_type = \"add\"\nbindings = { before = { from = \"gate\", each = true } }\n";

#[cfg(test)]
#[test]
fn printed_list_gone_through() {
    let scratch = Scratch::new("printed_list_gone_through");
    let grants = granting(&scratch, "\"run\"");
    let ran = |entry: &str, record: &str, done: crate::Done| {
        let manifest = gating(&scratch, LIST_FLOW, entry, "");
        let sources = Sources {
            manifest: &manifest,
            models: None,
            grants: Some(&grants),
        };
        assert!(
            check_in(sources, |_, _| echoing()).is_empty(),
            "{:?}",
            check_in(sources, |_, _| echoing())
        );
        let stand_in = coming_to(done);
        let record = scratch.path(record);
        let stopped = runtime().block_on(start_in(sources, &record, &brief("x"), |_, _| {
            stand_in.clone()
        }));
        // Resumed once finished, it gives the same and the command is not run again.
        if let Ok(Stopped {
            outcome: Outcome::Ended(RunEnding::Completed(result)),
            ..
        }) = &stopped
        {
            let again = echoing();
            let resumed = runtime().block_on(resume_in(sources, &record, |_, _| again.clone()));
            assert_eq!(completed(resumed), result.render());
            assert_eq!(steps(&again), []);
        }
        (stopped, steps(&stand_in))
    };
    let lines = ", list = \"\\n\"";
    for (record, entry, printed, result) in [
        ("many.toml", lines, "a\nb\n\nc\n", "a+c\nb+c\nc+c"),
        ("one.toml", lines, "a", "a+c"),
        ("none.toml", lines, "\n", ""),
        (
            "apart.toml",
            ", list = \"\\n--\\n\"",
            "a\nb\n--\nc\n",
            "a\nb+c\n--\nc+c",
        ),
    ] {
        let (stopped, asked) = ran(entry, record, crate::Done::ended(0, printed));
        assert_eq!(completed(stopped), result, "{record}");
        // The command behind the one keeping its errors apart, its argument after it.
        match asked.as_slice() {
            [Asked::Fixed(_, given)] => {
                assert_eq!(given[..], ["rg -q -e \"$1\"", "x+a"]);
            }
            other => panic!("expected one command, got {other:?}"),
        }
    }

    // Failed, stopped, cut or lost, there is no list and nothing after it runs.
    let cut = crate::Done {
        lost: Some("it was cut".to_owned()),
        ..crate::Done::ended(0, "a\n[9 bytes cut]\nb\n")
    };
    for (record, done, said) in [
        (
            "failed.toml",
            crate::Done::ended(1, "fatal: no\n"),
            "has to succeed and exited with status 1; it printed:\nfatal: no",
        ),
        (
            "stopped.toml",
            stopped_halfway(),
            "gave no answer: it was stopped",
        ),
        (
            "cut.toml",
            cut,
            "the list the tool gate printed may lack items: it was cut",
        ),
    ] {
        let (instance, why) = failed_at(ran(lines, record, done).0);
        assert_eq!(instance, "gate");
        assert!(why.contains(said), "{why}");
    }
}

#[cfg(test)]
#[test]
fn list_answered_for_a_model_and_not_by_hand() {
    let scratch = Scratch::new("list_answered_for_a_model_and_not_by_hand");
    let grants = granting(&scratch, "\"run\"");
    let list = ", list = \"\\n\"";
    // By hand: refused, as no text is a list.
    let manifest = gating(&scratch, LIST_FLOW, list, "");
    let sources = Sources {
        manifest: &manifest,
        models: None,
        grants: Some(&grants),
    };
    let record = scratch.path("run.toml");
    let gone = runtime().block_on(start_in(sources, &record, &brief("x"), |_, _| {
        StandIn::failing("gone")
    }));
    assert!(
        matches!(
            &gone,
            Ok(Stopped {
                engine: Some(_),
                ..
            })
        ),
        "{gone:?}"
    );
    let answered = runtime().block_on(answer_in(
        sources,
        &record,
        "gate",
        Some("a\nb"),
        None,
        |_, _| echoing(),
    ));
    assert!(
        matches!(&answered, Err(Refusal::ByItsCommand { .. })),
        "{answered:?}"
    );

    // Called by a model: the command as it is, its status and all it printed.
    let asking = "name = \"asking\"\noutput = \"asker\"\n\n[instances.first]\nnode_type = \"begin\"\n\n[instances.asker]\nnode_type = \"ask\"\nbindings = { before = \"first\" }\ncalls = [\"gate\"]\n";
    let manifest = gating(&scratch, asking, list, "");
    let text = std::fs::read_to_string(&manifest).expect("the manifest");
    scratch.write(
        "manifest.toml",
        format!("{text}\n[limits]\nmodel_calls = 2\n"),
    );
    let call = (
        "c1".to_owned(),
        "gate".to_owned(),
        "{\"pattern\": \"p\"}".to_owned(),
    );
    let stub = Stub::replying(vec![
        (String::new(), vec![call]),
        ("done".to_owned(), Vec::new()),
    ]);
    let models = models(&scratch, "models.toml", &stub);
    let stand_in = coming_to(crate::Done::ended(0, "a\nb\n"));
    let stopped = runtime().block_on(start_in(
        Sources {
            manifest: &manifest,
            models: Some(&models),
            grants: Some(&grants),
        },
        &scratch.path("asked.toml"),
        &brief("x"),
        |_, _| stand_in.clone(),
    ));
    assert_eq!(completed(stopped), "done+b");
    assert_eq!(
        steps(&stand_in),
        [Asked::Fixed(
            "rg -q -e \"$1\"".to_owned(),
            vec!["p".to_owned()]
        )]
    );
    let last = stub.bodies().pop().expect("a request");
    assert_eq!(
        tool_results(&last),
        [("c1".to_owned(), "exit status 0\na\nb\n".to_owned())]
    );
}

#[cfg(test)]
#[test]
fn parts_of_no_list_refused() {
    let scratch = Scratch::new("parts_of_no_list_refused");
    let grants = granting(&scratch, "\"run\"");
    let told = "the instance each takes for before, part by part, what the tool gate gives back, which is no list; say in the tool's entry what separates the items its command prints, as list = \"\\n\"";
    for entry in ["", ", must_succeed = true"] {
        let manifest = gating(&scratch, LIST_FLOW, entry, "");
        let findings: Vec<String> = check_in(granted(&manifest, &grants), |_, _| echoing())
            .iter()
            .map(ToString::to_string)
            .collect();
        assert_eq!(findings, [told]);
        let record = scratch.path("run.toml");
        let stand_in = echoing();
        let started = runtime().block_on(start_in(
            granted(&manifest, &grants),
            &record,
            &brief("x"),
            |_, _| stand_in.clone(),
        ));
        match started {
            Err(Refusal::Ungranted(faults)) => {
                assert_eq!(
                    faults.iter().map(ToString::to_string).collect::<Vec<_>>(),
                    [told]
                );
            }
            other => panic!("expected the run refused, got {other:?}"),
        }
        assert_eq!(steps(&stand_in), []);
        assert!(!record.exists());
    }

    // The gathered results of a tool run once for each part are a list, whatever it prints.
    let gathered = "name = \"gathered\"\noutput = \"each\"\n\n[instances.first]\nnode_type = \"begin\"\n\n[instances.found]\nnode_type = \"gate\"\nbindings = { pattern = \"first\" }\n\n[instances.looked]\nnode_type = \"exec\"\nbindings = { command = { from = \"found\", each = true } }\n\n[instances.each]\nnode_type = \"add\"\nbindings = { before = { from = \"looked\", each = true } }\n";
    let tool = "{ action = \"run\", command = 'true', arguments = [\"pattern\"], list = \"\\n\" }";
    let manifest = tooled(
        &scratch,
        gathered,
        &["review"],
        &[("gate", tool), ("exec", "run")],
        "",
    );
    scratch.write("tools.toml", format!("{TOOL_TYPES}{GATE_TYPES}"));
    let findings = check_in(granted(&manifest, &grants), |_, _| echoing());
    assert!(findings.is_empty(), "{findings:?}");
    let stand_in = StandIn::with(|asked| {
        Ok(crate::Done::ended(
            0,
            match asked {
                Asked::Fixed(..) => "p\nq\n".to_owned(),
                other => format!("{other:?}"),
            },
        ))
    });
    let stopped = runtime().block_on(start_in(
        granted(&manifest, &grants),
        &scratch.path("gathered.toml"),
        &brief("x"),
        |_, _| stand_in.clone(),
    ));
    assert_eq!(
        completed(stopped),
        "exit status 0\nRun(\"p\")+c\nexit status 0\nRun(\"q\")+c"
    );
}

/// Tools a script calls: `commit` has to succeed, `gate` ends in two ways, `search` prints a list,
/// `push` holds a secret, and `graph` is offered only where a setting is set.
#[cfg(test)]
const CALLED_TOOLS: [(&str, &str); 5] = [
    (
        "commit",
        "{ action = \"run\", command = 'git commit -m \"$1\"', arguments = [\"it\"], must_succeed = true }",
    ),
    (
        "gate",
        "{ action = \"run\", command = 'sh gate.sh \"$1\"', arguments = [\"it\"] }",
    ),
    (
        "search",
        "{ action = \"run\", command = 'rg -l \"$1\"', arguments = [\"it\"], list = \"\\n\" }",
    ),
    (
        "push",
        "{ action = \"run\", command = 'git push \"$1\"', arguments = [\"it\"], must_succeed = true, container = \"github\", secrets = [\"key\"] }",
    ),
    (
        "graph",
        "{ action = \"run\", command = 'sh -c \"$graph\" graph \"$1\"', arguments = [\"it\"], settings = [\"graph\"], when = \"graph\" }",
    ),
];

/// A project whose one step, `asker`, runs `script`, using what `uses` lists and offering its model
/// what `calls` lists, with every tool of [`CALLED_TOOLS`] and what `extra` adds to the manifest.
#[cfg(test)]
fn calling_tools(scratch: &Scratch, script: &str, uses: &str, calls: &str, extra: &str) -> PathBuf {
    let flow = format!(
        "name = \"calling\"\noutput = \"asker\"\n\n[instances.first]\nnode_type = \"begin\"\n\n[instances.asker]\nnode_type = \"ask\"\nbindings = {{ before = \"first\" }}\nuses = [{uses}]\ncalls = [{calls}]\n"
    );
    let manifest = tooled(
        scratch,
        &flow,
        &["review"],
        &CALLED_TOOLS,
        &format!("\n[limits]\nmodel_calls = 8\n{extra}"),
    );
    let types: String = CALLED_TOOLS
        .iter()
        .map(|(name, _)| {
            let endings = if *name == "gate" {
                "endings = [\"passed\", \"failed\"]\n"
            } else {
                ""
            };
            format!(
                "\n[types.{name}]\nrequired = {{ it = \"note\" }}\noutput = \"note\"\n{endings}"
            )
        })
        .collect();
    scratch.write("tools.toml", types);
    scratch.write("ask.lua", script);
    scratch.write("key.pem", "a dummy, no key");
    manifest
}

/// Grants for [`calling_tools`], the setting `graph` given `graph` as its text.
#[cfg(test)]
fn granting_calls(scratch: &Scratch, graph: &str) -> PathBuf {
    scratch.write(
        "grants.toml",
        format!(
            "image = \"{IMAGE}\"\nactions = [\"run\"]\n\n[secrets]\nkey = \"key.pem\"\n\n[settings]\ngraph = \"{graph}\"\n"
        ),
    )
}

/// A script searching, gating each thing found, committing what passed and pushing it.
#[cfg(test)]
const WORKING: &str = "local given, host = ...\nlocal kept = {}\nfor _, found in ipairs(host.call('search', { it = 'todo' }):parts()) do\n  local said, how = host.call('gate', { it = found })\n  if how == 'passed' then kept[#kept + 1] = found:render() end\nend\nlocal committed = host.call('commit', { it = 'Mend ' .. table.concat(kept, ' and ') })\nhost.call('push', { it = 'main' })\nreturn host.text(host.output, table.concat(kept, '+') .. '/' .. committed:render())\n";

/// A stand-in for what [`WORKING`] runs: two files found, the second not passing its gate; the
/// command `failing` names exits 1.
#[cfg(test)]
fn working(failing: &'static str) -> StandIn {
    StandIn::with(move |asked| {
        let Asked::Fixed(command, given) = asked else {
            return Ok(crate::Done::ended(9, format!("{asked:?}")));
        };
        // A list's command comes as the first argument of the one keeping its errors apart.
        let command = if given.len() > 1 { &given[0] } else { command };
        let last = given.last().expect("an argument");
        if !failing.is_empty() && command.contains(failing) {
            return Ok(crate::Done::ended(1, "fatal: no\n"));
        }
        Ok(match command.as_str() {
            "rg -l \"$1\"" => crate::Done::ended(0, "a.rs\nb.rs\nc.rs\n"),
            "sh gate.sh \"$1\"" => crate::Done::ended(i32::from(last == "b.rs"), "gated\n"),
            other => crate::Done::ended(0, format!("{other} {last}")),
        })
    })
}

/// The arguments of every command asked for, in order, the last of each.
#[cfg(test)]
fn last_arguments(stand_in: &StandIn) -> Vec<String> {
    steps(stand_in)
        .iter()
        .map(|asked| match asked {
            Asked::Fixed(_, given) => given.last().expect("an argument").clone(),
            other => panic!("expected a fixed command, got {other:?}"),
        })
        .collect()
}

#[cfg(test)]
#[test]
fn script_calls_tools_and_resumes_from_every_record() {
    let scratch = Scratch::new("script_calls_tools_and_resumes_from_every_record");
    let grants = granting_calls(&scratch, "");
    let manifest = calling_tools(
        &scratch,
        WORKING,
        "\"search\", \"gate\", \"commit\", \"push\"",
        "",
        "",
    );
    let sources = granted(&manifest, &grants);
    let findings = check_in(sources, |_, _| echoing());
    assert!(findings.is_empty(), "{findings:?}");
    let every = ["todo", "a.rs", "b.rs", "c.rs", "Mend a.rs and c.rs", "main"];
    let result = "a.rs+c.rs/git commit -m \"$1\" Mend a.rs and c.rs";

    let stand_in = working("");
    let stopped = runtime().block_on(start_in(
        sources,
        &scratch.path("run.toml"),
        &brief("x"),
        |_, _| stand_in.clone(),
    ));
    assert_eq!(completed(stopped), result);
    assert_eq!(last_arguments(&stand_in), every);
    // The push ran in the container holding the secret, and no other command did.
    let secret: Vec<bool> = stand_in
        .reaches()
        .iter()
        .map(|(secrets, _)| secrets == &["key".to_owned()])
        .collect();
    assert_eq!(secret, [false, false, false, false, false, true]);

    // Stopped before each command by the engine, the run resumes there: none is run twice.
    for stopping in 0..every.len() {
        let record = scratch.path(&format!("stopped-{stopping}.toml"));
        let mut before = working("");
        let mut left = stopping;
        let running = before.clone();
        let halting = StandIn::with(move |asked| {
            if left == 0 {
                return Err(EngineFailure {
                    message: "gone".to_owned(),
                });
            }
            left -= 1;
            let Asked::Fixed(command, given) = asked else {
                panic!("a fixed command: {asked:?}")
            };
            Container::run_fixed(
                &mut before,
                Environment::new("", "", Path::new("")),
                command,
                given,
            )
        });
        let halted = runtime().block_on(start_in(sources, &record, &brief("x"), |_, _| {
            halting.clone()
        }));
        assert!(
            matches!(
                &halted,
                Ok(Stopped {
                    engine: Some(_),
                    ..
                })
            ),
            "{halted:?}"
        );
        let after = working("");
        let resumed = runtime().block_on(resume_in(sources, &record, |_, _| after.clone()));
        assert_eq!(completed(resumed), result, "{stopping}");
        assert_eq!(last_arguments(&running), every[..stopping]);
        assert_eq!(last_arguments(&after), every[stopping..]);
    }
}

#[cfg(test)]
#[test]
fn failed_call_of_a_tool_fails_the_step() {
    let scratch = Scratch::new("failed_call_of_a_tool_fails_the_step");
    let grants = granting_calls(&scratch, "");
    let manifest = calling_tools(
        &scratch,
        WORKING,
        "\"search\", \"gate\", \"commit\", \"push\"",
        "",
        "",
    );
    let sources = granted(&manifest, &grants);
    for (failing, said, asked) in [
        (
            "rg",
            "the command of the tool search has to succeed and exited with status 1; it printed:\nfatal: no",
            1,
        ),
        (
            "commit",
            "the command of the tool commit has to succeed and exited with status 1; it printed:\nfatal: no",
            5,
        ),
        (
            "push",
            "the command of the tool push has to succeed and exited with status 1; it printed:\nfatal: no",
            6,
        ),
    ] {
        let record = scratch.path(&format!("{failing}.toml"));
        let stand_in = working(failing);
        let stopped = runtime().block_on(start_in(sources, &record, &brief("x"), |_, _| {
            stand_in.clone()
        }));
        assert_eq!(failed_at(stopped), ("asker".to_owned(), said.to_owned()));
        assert_eq!(steps(&stand_in).len(), asked);
        // Resumed once mended, it goes on from the call that failed.
        let after = working("");
        let resumed = runtime().block_on(resume_in(sources, &record, |_, _| after.clone()));
        completed(resumed);
        assert_eq!(steps(&after).len(), 7 - asked);
    }
    // A gate that fails is an answer, which the script reads.
    let stand_in = working("gate");
    let stopped = runtime().block_on(start_in(
        sources,
        &scratch.path("gate.toml"),
        &brief("x"),
        |_, _| stand_in.clone(),
    ));
    assert_eq!(completed(stopped), "/git commit -m \"$1\" Mend ");

    // A call awaited for the engine's failure takes no text where it ends by its command.
    let record = scratch.path("text.toml");
    let gone = runtime().block_on(start_in(sources, &record, &brief("x"), |_, _| {
        StandIn::failing("gone")
    }));
    assert_eq!(gone.expect("it awaits").path, Vec::<String>::new());
    let answered = runtime().block_on(answer_in(
        sources,
        &record,
        "asker",
        Some("a.rs"),
        None,
        |_, _| echoing(),
    ));
    assert!(
        matches!(&answered, Err(Refusal::ByItsCommand { node_type, .. }) if node_type == "search"),
        "{answered:?}"
    );
}

#[cfg(test)]
#[test]
fn secret_tool_called_by_a_script_and_offered_to_no_model() {
    let scratch = Scratch::new("secret_tool_called_by_a_script_and_offered_to_no_model");
    let grants = granting_calls(&scratch, "");
    let script = "local given, host = ...\nlocal answer = host.complete('helping', given.before)\nlocal pushed = host.call('push', { it = answer })\nreturn host.text(host.output, table.concat(host.calls, '+') .. '/' .. table.concat(host.uses, '+') .. '/' .. pushed:render())\n";
    let manifest = calling_tools(&scratch, script, "\"push\", \"graph\"", "\"commit\"", "");
    let stub = Stub::answering("main");
    let models = models(&scratch, "models.toml", &stub);
    let sources = Sources {
        manifest: &manifest,
        models: Some(&models),
        grants: Some(&grants),
    };
    let findings = check_in(sources, |_, _| echoing());
    assert!(findings.is_empty(), "{findings:?}");
    let stand_in = working("");
    let stopped = runtime().block_on(start_in(
        sources,
        &scratch.path("run.toml"),
        &brief("x"),
        |_, _| stand_in.clone(),
    ));
    // `graph` is among neither where its setting is empty, and `push` is the script's alone.
    assert_eq!(completed(stopped), "commit/push/git push \"$1\" main");
    let bodies = stub.bodies();
    assert_eq!(bodies.len(), 1);
    assert!(
        bodies[0].contains("\"commit\"") && !bodies[0].contains("push"),
        "{}",
        bodies[0]
    );

    // Where the setting is set the script has it too, though no instance may be performed by it.
    let grants = granting_calls(&scratch, "true");
    let sources = Sources {
        grants: Some(&grants),
        ..sources
    };
    let stopped = runtime().block_on(start_in(
        sources,
        &scratch.path("set.toml"),
        &brief("x"),
        |_, _| working(""),
    ));
    assert_eq!(completed(stopped), "commit/push+graph/git push \"$1\" main");

    // Named under both, it is a model's to call, and refused.
    let manifest = calling_tools(&scratch, script, "\"push\"", "\"commit\", \"push\"", "");
    let findings: Vec<String> = check_in(
        Sources {
            manifest: &manifest,
            ..sources
        },
        |_, _| echoing(),
    )
    .iter()
    .map(ToString::to_string)
    .collect();
    assert_eq!(
        findings,
        [
            "the instance asker offers its model the tool push, which runs in the container github holding a secret; no model may be offered a tool of that container"
        ]
    );
}

#[cfg(test)]
#[test]
fn script_calls_an_invoked_workflow() {
    let scratch = Scratch::new("script_calls_an_invoked_workflow");
    stage(&scratch, "stage", &[], 20, &["review"], "");
    scratch.write(
        "stage/types.toml",
        format!("{TYPES}\n[types.judge]\nrequired = {{ it = \"note\" }}\noutput = \"note\"\nendings = [\"good\", \"bad\"]\n"),
    );
    scratch.write(
        "stage/flow.toml",
        "name = \"stage\"\nendings = { good = { from = \"judge\", ending = \"good\" }, bad = { from = \"judge\", ending = \"bad\" } }\n\n[instances.judge]\nnode_type = \"judge\"\n",
    );
    scratch.write(
        "stage/judge.lua",
        "local given, host = ...\nlocal it = given.it:render()\nif it == 'broken' then error('broke inside') end\nreturn host.text(host.output, 'judged ' .. it), it == 'b' and 'bad' or 'good'\n",
    );
    let inner = std::fs::read_to_string(scratch.path("stage/manifest.toml")).expect("its manifest");
    scratch.write(
        "stage/manifest.toml",
        inner.replace("[scripts]\n", "[scripts]\njudge = \"judge.lua\"\n"),
    );
    let script = |third: &str| {
        format!(
            "local given, host = ...\nlocal said = {{}}\nfor _, it in ipairs({{ 'a', 'b', '{third}' }}) do\n  local judged, how = host.call('judged', {{ judge = it }})\n  said[#said + 1] = judged:render() .. ' ' .. how\nend\nreturn host.text(host.output, table.concat(said, ', '))\n"
        )
    };
    project(&scratch, "add", 20);
    let ran = |record: &str, third: &str| {
        scratch.write("ask.lua", script(third));
        scratch.write(
            "types.toml",
            format!("{TYPES}\n[types.judged]\nrequired = {{ judge = \"note\" }}\noutput = \"note\"\nendings = [\"good\", \"bad\"]\n"),
        );
        scratch.write(
            "flow.toml",
            "name = \"calling\"\noutput = \"asker\"\n\n[instances.first]\nnode_type = \"begin\"\n\n[instances.asker]\nnode_type = \"ask\"\nbindings = { before = \"first\" }\nuses = [\"judged\"]\n",
        );
        let manifest = scratch.write(
            "calling.toml",
            format!("workflow = \"flow.toml\"\ntypes = [\"types.toml\"]\n\n{SCRIPTS_TABLE}\n[workflows]\njudged = \"stage/manifest.toml\"\n"),
        );
        let record = scratch.path(record);
        let stopped = runtime().block_on(start(plain(&manifest), &record, &brief("x")));
        (manifest, record, stopped)
    };

    let (manifest, record, stopped) = ran("run.toml", "c");
    let result = "judged a good, judged b bad, judged c good";
    assert_eq!(completed(stopped), result);
    // Each call's run is recorded under the number of its activation.
    let kept = records_in(&scratch.path("run.toml.invoked"));
    assert_eq!(kept, ["3-asker.toml", "5-asker.toml", "7-asker.toml"]);
    let resumed = runtime().block_on(resume(plain(&manifest), &record));
    assert_eq!(completed(resumed), result);

    let (_, _, stopped) = ran("broken.toml", "broken");
    let (instance, why) = failed_at(stopped);
    assert_eq!(instance, "asker");
    assert!(
        why.starts_with("the workflow stage/manifest.toml ended with the node judge failed: ")
            && why.contains("broke inside"),
        "{why}"
    );
}

#[cfg(test)]
#[test]
fn globals_given_to_what_a_script_calls() {
    let scratch = Scratch::new("globals_given_to_what_a_script_calls");
    stage(
        &scratch,
        "stage",
        &["ruled"],
        20,
        &[],
        "ruled = \"ruled.lua\"\n",
    );
    let ruled = "\n[types.ruled]\nrequired = { before = \"note\" }\nglobals = [\"rules\"]\noutput = \"note\"\n";
    scratch.write("stage/types.toml", format!("{TYPES}{STAGED}{ruled}"));
    scratch.write(
        "stage/ruled.lua",
        "local given, host = ...\nreturn host.text(host.output, given.before:render() .. ' by ' .. given.rules:render())\n",
    );
    let script = "local given, host = ...\nlocal said = host.call('commit', { it = 'mend' })\nlocal staged = host.call('staged', { first = 'one' })\nreturn host.text(host.output, table.concat(host.uses, '+') .. '/' .. said:render() .. '/' .. staged:render())\n";
    let manifest = calling_tools(
        &scratch,
        script,
        "\"commit\", \"graph\", \"staged\"",
        "",
        "\n[workflows]\nstaged = \"stage/manifest.toml\"\n",
    );
    // The commit is handed the rules after its text; the tool this run does not provide reads one
    // more global.
    let written = std::fs::read_to_string(&manifest).expect("the manifest");
    let handed = written
        .replace(
            "-m \"$1\"', arguments = [\"it\"]",
            "-m \"$1\"', arguments = [\"it\", \"rules\"]",
        )
        .replace(
            "graph \"$1\"', arguments = [\"it\"]",
            "graph \"$1\"', arguments = [\"it\", \"policy\"]",
        );
    assert_eq!(handed.len(), written.len() + 19, "both replaced");
    scratch.write("manifest.toml", handed);
    let types = std::fs::read_to_string(scratch.path("tools.toml")).expect("the tools' types");
    let types = types
        .replace(
            "[types.commit]\n",
            "[types.commit]\nglobals = [\"rules\"]\n",
        )
        .replace("[types.graph]\n", "[types.graph]\nglobals = [\"policy\"]\n");
    scratch.write("tools.toml", format!("{types}{STAGED}"));

    let grants = granting_calls(&scratch, "");
    let record = scratch.path("run.toml");
    let sources = Sources {
        manifest: &manifest,
        models: None,
        grants: Some(&grants),
    };
    let stand_in = StandIn::with(|asked| {
        let Asked::Fixed(_, given) = asked else {
            return Ok(crate::Done::ended(9, format!("{asked:?}")));
        };
        Ok(crate::Done::ended(0, given.join("|")))
    });
    let started = |globals: &[(&str, &str)]| {
        let mut arguments = brief("x");
        for (global, text) in globals {
            arguments.push(Argument::Global {
                global: (*global).to_owned(),
                text: (*text).to_owned(),
            });
        }
        runtime().block_on(start_in(sources, &record, &arguments, |_, _| {
            stand_in.clone()
        }))
    };
    // What the script may call reads both, the tool not provided among it.
    match started(&[("rules", "the book")]) {
        Err(refusal) => assert!(
            refusal
                .to_string()
                .contains("the global policy, read by asker,"),
            "{refusal}"
        ),
        other => panic!("expected the run refused, got {other:?}"),
    }
    let stopped = started(&[("rules", "the book"), ("policy", "p")]);
    let result = "commit+staged/mend|the book/one+a by the book";
    assert_eq!(completed(stopped), result);
    let resumed = runtime().block_on(resume_in(sources, &record, |_, _| echoing()));
    assert_eq!(completed(resumed), result);
}

// --- compositions across an invocation --------------------------------------------

/// A Lua function naming a context's type and, at every place, its parts' types and texts, as
/// `item(name=a cost=1)`.
#[cfg(test)]
const TREE: &str = "local function tree(c)\n  local inside = {}\n  for i, part in ipairs(c:parts()) do inside[i] = tree(part) end\n  if #inside == 0 then return c:type() .. '=' .. c:render() end\n  return c:type() .. '(' .. table.concat(inside, ' ') .. ')'\nend\n";

/// A workflow in `scratch` whose step `block` a workflow of one script performs, returning
/// `made`, and whose step `each` takes that part by part, telling each. Returns its manifest.
#[cfg(test)]
fn invoking_a_list(scratch: &Scratch, made: &str) -> PathBuf {
    scratch.write(
        "types.toml",
        "[types.list]\nrequired = { text = \"note\" }\noutput = \"item\"\n\n[types.block]\nrequired = { first = \"note\" }\noutput = \"item\"\n\n[types.tell]\nrequired = { item = \"item\" }\noutput = \"note\"\n",
    );
    scratch.write(
        "block/flow.toml",
        "name = \"block\"\noutput = \"first\"\n\n[instances.first]\nnode_type = \"list\"\n",
    );
    scratch.write(
        "block/list.lua",
        format!("local given, host = ...\nreturn {made}\n"),
    );
    scratch.write(
        "block/manifest.toml",
        "workflow = \"flow.toml\"\ntypes = [\"../types.toml\"]\n\n[scripts]\nlist = \"list.lua\"\n",
    );
    scratch.write(
        "flow.toml",
        "name = \"listing\"\noutput = \"each\"\n\n[instances.block]\nnode_type = \"block\"\n\n[instances.each]\nnode_type = \"tell\"\nbindings = { item = { from = \"block\", each = true } }\n",
    );
    scratch.write(
        "tell.lua",
        format!("local given, host = ...\n{TREE}return host.text(host.output, tree(given.item))\n"),
    );
    scratch.write(
        "manifest.toml",
        "workflow = \"flow.toml\"\ntypes = [\"types.toml\"]\nbudget = 20\n\n[scripts]\ntell = \"tell.lua\"\n\n[workflows]\nblock = \"block/manifest.toml\"\n",
    )
}

#[cfg(test)]
#[test]
fn invoked_list_taken_part_by_part() {
    let scratch = Scratch::new("invoked_list_taken_part_by_part");
    let record = scratch.path("run.toml");
    let given = [Argument::Parameter {
        instance: "block".to_owned(),
        parameter: "first".to_owned(),
        text: "x".to_owned(),
    }];
    let run = |made: &str| {
        let manifest = invoking_a_list(&scratch, made);
        let findings = check(plain(&manifest));
        assert!(findings.is_empty(), "{findings:?}");
        let _ = std::fs::remove_file(&record);
        let _ = std::fs::remove_dir_all(invoked_folder(&record));
        let stopped = runtime().block_on(start(plain(&manifest), &record, &given));
        (stopped, std::fs::read_to_string(&record).expect("a record"))
    };

    // Each item a step of its own, given the item's own parts, each of the type it had.
    let (stopped, kept) = run(
        "host.compose(host.output, { host.compose('item', { host.text('name', 'a'), host.text('cost', '1') }, ':'), host.text('item', 'b') }, ' | ')",
    );
    assert_eq!(completed(stopped), "item(name=a cost=1) | item=b");
    assert_eq!(top_value(&kept, "spent"), "4", "{kept}");

    // A list of no items: nothing is told, and nothing refused.
    let (stopped, kept) = run("host.compose(host.output, {}, ' | ')");
    assert_eq!(completed(stopped), "");
    assert_eq!(top_value(&kept, "spent"), "2", "{kept}");

    // What is no list of items fails the step that invoked the workflow, whose record holds none.
    for (made, told) in [
        (
            "host.text(host.output, 'a | b')",
            "block was reported producing a text, which each takes part by part for item and which has no part",
        ),
        (
            "host.compose(host.output, { host.text('item', 'a'), host.text('name', 'b') }, ' | ')",
            "which is not of the type each takes part by part for item",
        ),
    ] {
        let (stopped, kept) = run(made);
        match stopped.map(|stopped| stopped.outcome) {
            Ok(Outcome::Ended(RunEnding::NodeFailed { instance, failure })) => {
                assert_eq!(instance, "block");
                assert!(failure.to_string().contains(told), "{failure}");
            }
            other => panic!("expected {made} refused, got {other:?}"),
        }
        assert!(!kept.contains("[[event]]"), "{kept}");
    }
}

#[cfg(test)]
#[test]
fn invoked_ending_keeps_parts() {
    // What a workflow made at the ending it reached is handed on with its parts, whether a step
    // reads that ending or the run ends at it.
    let scratch = Scratch::new("invoked_ending_keeps_parts");
    let manifest = invoking_endings(&scratch);
    for ending in ["done", "early"] {
        scratch.write(
            &format!("inner/{ending}.lua"),
            "local given, host = ...\nreturn host.compose(host.output, { host.text('name', 'a'), given.x }, ' ')\n",
        );
    }
    scratch.write(
        "after.lua",
        format!("local given, host = ...\n{TREE}return host.text(host.output, tree(given.x))\n"),
    );
    let ended = |given: &str| {
        let record = scratch.path(&format!("{given}.toml"));
        match runtime().block_on(start(plain(&manifest), &record, &brief(given))) {
            Ok(Stopped {
                outcome: Outcome::Ended(RunEnding::CompletedAt { ending, result }),
                ..
            }) => (ending, result),
            other => panic!("expected the run to end at an ending, got {other:?}"),
        }
    };

    let (ending, result) = ended("go");
    assert_eq!(
        (ending.as_str(), result.render().as_ref()),
        ("fine", "note(name=a note=go)")
    );
    let (ending, result) = ended("stop");
    assert_eq!(ending, "stopped");
    let parts: Vec<(&str, String)> = result
        .parts()
        .iter()
        .map(|part| (part.declared_type().as_str(), part.render().into_owned()))
        .collect();
    assert_eq!(
        parts,
        [("name", "a".to_owned()), ("note", "stop".to_owned())]
    );
}

/// Any text or composition of them up to three levels deep, with any separators.
#[cfg(test)]
fn any_composition() -> impl Strategy<Value = Supplied> {
    let text = || proptest::collection::vec(any::<char>(), 0..6).prop_map(String::from_iter);
    text()
        .prop_map(Supplied::Text)
        .prop_recursive(3, 12, 3, move |inner| {
            (proptest::collection::vec(inner, 0..4), text())
                .prop_map(|(parts, separator)| Supplied::Composed { parts, separator })
        })
}

/// The context `described` describes, of the type `declared`, each level below it of another,
/// and the Lua that makes it.
#[cfg(test)]
fn made_as(described: &Supplied, declared: &str) -> (Context, String) {
    let quoted = |text: &str| {
        let bytes: String = text.bytes().map(|byte| format!("\\{byte:03}")).collect();
        format!("'{bytes}'")
    };
    let of_type = ContextType::new(declared).expect("a name");
    let mut source = IdSource::new();
    match described {
        Supplied::Text(text) => (
            Context::text(&mut source, of_type, text.as_str()).expect("issues"),
            format!("host.text('{declared}', {})", quoted(text)),
        ),
        Supplied::Composed { parts, separator } => {
            let below = format!("{declared}.");
            let (parts, made): (Vec<Context>, Vec<String>) =
                parts.iter().map(|part| made_as(part, &below)).unzip();
            (
                Context::compose(&mut source, of_type, &parts, separator).expect("issues"),
                format!(
                    "host.compose('{declared}', {{ {} }}, {})",
                    made.join(", "),
                    quoted(separator)
                ),
            )
        }
    }
}

/// What [`SHAPE`] says of `context`.
#[cfg(test)]
fn shape(context: &Context) -> String {
    let text = context.render();
    let inside: String = context.parts().iter().map(shape).collect();
    let declared = context.declared_type().as_str();
    format!("{declared}:{}:{text}({inside})", text.len())
}

/// A Lua function naming a context's type and text, and those of its parts at every place.
#[cfg(test)]
const SHAPE: &str = "local function shape(c)\n  local inside = {}\n  for i, part in ipairs(c:parts()) do inside[i] = shape(part) end\n  local text = c:render()\n  return c:type() .. ':' .. #text .. ':' .. text .. '(' .. table.concat(inside) .. ')'\nend\n";

#[cfg(test)]
proptest! {
    #![proptest_config(ProptestConfig::with_cases(48))]
    /// For any two compositions, one given to a step and one the run's global, a workflow two
    /// deep reads each as it was made, and what it makes of them comes back so.
    #[test]
    fn compositions_cross_two_workflows_deep(
        input in any_composition(),
        global in any_composition(),
    ) {
        let scratch = Scratch::new("compositions_cross_two_workflows_deep");
        let (input, making) = made_as(&input, "whole");
        let (global, making_lore) = made_as(&global, "lore");
        let manifest = crossing_two_deep(&scratch, &making, &making_lore);

        let stopped = runtime().block_on(start(plain(&manifest), &scratch.path("run.toml"), &[]));
        let result = match stopped.map(|stopped| stopped.outcome) {
            Ok(Outcome::Ended(RunEnding::Completed(result))) => result,
            other => return Err(TestCaseError::fail(format!("not completed: {other:?}"))),
        };
        let [read, read_global, back, back_global] = result.parts() else {
            return Err(TestCaseError::fail(format!("not four parts: {result:?}")));
        };
        prop_assert_eq!(read.render(), shape(&input));
        prop_assert_eq!(read_global.render(), shape(&global));
        prop_assert_eq!(shape(back), shape(&input));
        prop_assert_eq!(shape(back_global), shape(&global));
    }
}

/// A workflow in `scratch` that makes one context with `making` and its global with
/// `making_lore`, and hands both two workflows deep, where a script says what each is and gives
/// both back. Returns its manifest.
#[cfg(test)]
fn crossing_two_deep(scratch: &Scratch, making: &str, making_lore: &str) -> PathBuf {
    scratch.write(
        "types.toml",
        "[types.make]\nrequired = {}\noutput = \"whole\"\n\n[types.lore]\nrequired = {}\noutput = \"lore\"\n\n[types.middle]\nrequired = { first = \"whole\" }\noutput = \"whole\"\n\n[types.deep]\nrequired = { only = \"whole\" }\noutput = \"whole\"\n\n[types.look]\nrequired = { seen = \"whole\" }\nglobals = [\"lore\"]\noutput = \"whole\"\n",
    );
    for (script, returned) in [
        ("make", making),
        ("lore", making_lore),
        (
            "deep/look",
            "host.compose(host.output, { host.text('said', shape(given.seen)), host.text('said', shape(given.lore)), given.seen, given.lore }, '')",
        ),
    ] {
        scratch.write(
            &format!("{script}.lua"),
            format!("local given, host = ...\n{SHAPE}return {returned}\n"),
        );
    }
    for (folder, flow, performed) in [
        (
            "deep/",
            "name = \"deep\"\noutput = \"only\"\n\n[instances.only]\nnode_type = \"look\"\n",
            "types = [\"../types.toml\"]\n\n[scripts]\nlook = \"look.lua\"\n",
        ),
        (
            "middle/",
            "name = \"middle\"\noutput = \"first\"\n\n[instances.first]\nnode_type = \"deep\"\n",
            "types = [\"../types.toml\"]\n\n[workflows]\ndeep = \"../deep/manifest.toml\"\n",
        ),
        (
            "",
            "name = \"top\"\noutput = \"under\"\n\n[globals]\nlore = \"lore\"\n\n[instances.make]\nnode_type = \"make\"\n\n[instances.lore]\nnode_type = \"lore\"\n\n[instances.under]\nnode_type = \"middle\"\nbindings = { first = \"make\" }\n",
            "types = [\"types.toml\"]\nbudget = 20\n\n[scripts]\nmake = \"make.lua\"\nlore = \"lore.lua\"\n\n[workflows]\nmiddle = \"middle/manifest.toml\"\n",
        ),
    ] {
        scratch.write(&format!("{folder}flow.toml"), flow);
        scratch.write(
            &format!("{folder}manifest.toml"),
            format!("workflow = \"flow.toml\"\n{performed}"),
        );
    }
    scratch.path("manifest.toml")
}

#[cfg(test)]
#[test]
fn compositions_resumed_at_every_saved_state() {
    // Each item of the list a command prints handed to a workflow of two commands, and then the
    // list of what those made, each itself of two parts.
    let scratch = Scratch::new("compositions_resumed_at_every_saved_state");
    scratch.write(
        "types.toml",
        "[types.ran]\nrequired = { text = \"note\" }\noutput = \"note\"\n\n[types.look]\nrequired = { seen = \"note\" }\noutput = \"note\"\n",
    );
    let ran = "ran = { action = \"run\", command = \"ran\", arguments = [\"text\"] }\n";
    let listed = ran.replace(" }", ", list = \"(\" }");
    scratch.write(
        "look/flow.toml",
        "name = \"look\"\noutput = \"again\"\n\n[instances.seen]\nnode_type = \"ran\"\n\n[instances.again]\nnode_type = \"ran\"\nbindings = { text = \"seen\" }\n",
    );
    scratch.write(
        "look/manifest.toml",
        format!("workflow = \"flow.toml\"\ntypes = [\"../types.toml\"]\n\n[tools]\n{ran}"),
    );
    scratch.write(
        "flow.toml",
        "name = \"looking\"\noutput = \"whole\"\n\n[instances.start]\nnode_type = \"ran\"\n\n[instances.each]\nnode_type = \"look\"\nbindings = { seen = { from = \"start\", each = true } }\n\n[instances.whole]\nnode_type = \"look\"\nbindings = { seen = \"each\" }\n",
    );
    let manifest = scratch.write(
        "manifest.toml",
        format!(
            "workflow = \"flow.toml\"\ntypes = [\"types.toml\"]\nbudget = 40\n\n[tools]\n{listed}\n[workflows]\nlook = \"look/manifest.toml\"\n"
        ),
    );
    let grants = granting(&scratch, "\"run\"");
    let sources = Sources {
        manifest: &manifest,
        models: None,
        grants: Some(&grants),
    };
    let (asked, last) =
        resumed_at_every_saved_state(sources, &scratch.path("run.toml"), &started_with(&[]), 7);
    assert_eq!(last.len(), 4, "a record of each run");
    let given: Vec<String> = asked
        .into_iter()
        .map(|asked| match asked {
            Asked::Fixed(_, arguments) => arguments.concat(),
            other => panic!("expected a fixed command, got {other:?}"),
        })
        .collect();
    assert_eq!(given[3], "ran|t)", "the second item");
    assert!(given[5].contains("ran(ran|t))"), "{given:?}");
    // The last run's record holds the compositions it was given, a list of two outputs of two
    // levels each, beside the two levels of each of its own two outputs.
    let (_, whole) = last
        .iter()
        .find(|(path, _)| path.ends_with("8-whole.toml"))
        .expect("the last run's record");
    assert_eq!(whole.matches("\nparts = ").count(), 5 + 4, "{whole}");
}

#[cfg(test)]
#[test]
fn invoked_record_begun_with_a_text() {
    // A run awaiting a person in a workflow it handed a composition is answered: what is read there
    // after the answer is what the invoked run's record holds, the parts, or the text alone where
    // an earlier engine began that record.
    let scratch = Scratch::new("invoked_record_begun_with_a_text");
    scratch.write(
        "types.toml",
        "[types.lore]\nrequired = {}\noutput = \"lore\"\n\n[types.block]\nrequired = { seen = \"note\" }\noutput = \"note\"\n\n[types.look]\nrequired = { text = \"note\" }\nglobals = [\"lore\"]\noutput = \"note\"\n\n[types.review]\nrequired = { text = \"note\" }\noutput = \"note\"\n",
    );
    scratch.write(
        "lore.lua",
        "local given, host = ...\nreturn host.compose(host.output, { host.text('name', 'a'), host.text('cost', '1') }, ' ')\n",
    );
    scratch.write(
        "look.lua",
        "local given, host = ...\nreturn host.text(host.output, given.text:render() .. ', ' .. #given.lore:parts() .. ' of ' .. given.lore:render())\n",
    );
    scratch.write(
        "block/flow.toml",
        "name = \"block\"\noutput = \"last\"\n\n[instances.seen]\nnode_type = \"look\"\n\n[instances.review]\nnode_type = \"review\"\nbindings = { text = \"seen\" }\n\n[instances.last]\nnode_type = \"look\"\nbindings = { text = \"review\" }\n",
    );
    let block = scratch.write(
        "block/manifest.toml",
        "workflow = \"flow.toml\"\ntypes = [\"../types.toml\"]\nbudget = 9\npersons = [\"review\"]\n\n[scripts]\nlook = \"../look.lua\"\n",
    );
    scratch.write(
        "flow.toml",
        "name = \"top\"\noutput = \"under\"\n\n[globals]\nlore = \"lore\"\n\n[instances.lore]\nnode_type = \"lore\"\n\n[instances.under]\nnode_type = \"block\"\n",
    );
    let manifest = scratch.write(
        "manifest.toml",
        "workflow = \"flow.toml\"\ntypes = [\"types.toml\"]\nbudget = 20\n\n[scripts]\nlore = \"lore.lua\"\n\n[workflows]\nblock = \"block/manifest.toml\"\n",
    );
    let given = |instance: &str, parameter: &str| Argument::Parameter {
        instance: instance.to_owned(),
        parameter: parameter.to_owned(),
        text: "t".to_owned(),
    };
    let runtime = runtime();
    for (begun_with_a_text, read) in [(false, "2 of a 1"), (true, "0 of a 1")] {
        let record = scratch.path(&format!("{begun_with_a_text}.toml"));
        let begun = [given("under", "seen")];
        let begun = runtime.block_on(start(plain(&manifest), &record, &begun));
        let (path, step) = awaiting_inside(begun);
        assert_eq!(
            (path, step.instance()),
            (vec!["under".to_owned()], "review")
        );
        let inside = invoked_folder(&record).join("2-under.toml");
        if begun_with_a_text {
            std::fs::remove_file(&inside).expect("the invoked run's record");
            let lore = Argument::Global {
                global: "lore".to_owned(),
                text: "a 1".to_owned(),
            };
            let begun = [given("seen", "text"), lore];
            let begun = runtime.block_on(start(plain(&block), &inside, &begun));
            let _ = awaiting(begun);
        }
        let text = std::fs::read_to_string(&inside).expect("the invoked run's record");
        assert!(text.contains(&format!("text = \"t, {read}\"")), "{text}");
        let answered = answer(plain(&manifest), &record, "under/review", Some("ok"), None);
        assert_eq!(completed(runtime.block_on(answered)), format!("ok, {read}"));
    }
}

#[cfg(test)]
#[test]
fn failures_cross_an_invocation() {
    // A step's failure taken as its pass's result, and a list with the failure of an item in it,
    // handed to one workflow: the first is a text of the type its parameter declares, and in the
    // second the failure keeps its type.
    let scratch = Scratch::new("failures_cross_an_invocation");
    scratch.write(
        "types.toml",
        "[types.make]\nrequired = {}\noutput = \"note\"\n\n[types.work]\nrequired = { x = \"note\" }\noutput = \"note\"\n\n[types.block]\nrequired = { one = \"note\", many = \"note\" }\noutput = \"note\"\n\n[types.tell]\nrequired = { x = \"note\" }\noutput = \"note\"\n\n[types.join]\nrequired = { one = \"note\", many = \"note\" }\noutput = \"note\"\n",
    );
    for (script, body) in [
        (
            "make",
            "return host.compose(host.output, { host.text('note', 'a'), host.text('note', 'b') }, '+')\n",
        ),
        (
            "work",
            "if given.x:render() ~= 'a' then error('broke', 0) end\nreturn host.text(host.output, 'fine')\n",
        ),
        (
            "tell",
            "local function line(c)\n  local text = c:render():gsub('^the script raised an error: runtime error: ', '')\n  return c:type() .. '=' .. text:match('[^\\n]*')\nend\nlocal told = {}\nfor i, part in ipairs(given.x:parts()) do told[i] = line(part) end\nreturn host.text(host.output, #told > 0 and table.concat(told, ' ') or line(given.x))\n",
        ),
        (
            "join",
            "return host.text(host.output, given.one:render() .. '; ' .. given.many:render())\n",
        ),
    ] {
        scratch.write(
            &format!("{script}.lua"),
            format!("local given, host = ...\n{body}"),
        );
    }
    scratch.write(
        "block/flow.toml",
        "name = \"block\"\noutput = \"join\"\n\n[instances.one]\nnode_type = \"tell\"\n\n[instances.many]\nnode_type = \"tell\"\n\n[instances.join]\nnode_type = \"join\"\nbindings = { one = \"one\", many = \"many\" }\n",
    );
    scratch.write(
        "block/manifest.toml",
        "workflow = \"flow.toml\"\ntypes = [\"../types.toml\"]\nbudget = 9\n\n[scripts]\ntell = \"../tell.lua\"\njoin = \"../join.lua\"\n",
    );
    scratch.write(
        "flow.toml",
        "name = \"top\"\noutput = \"under\"\n\n[instances.make]\nnode_type = \"make\"\n\n[instances.whole]\nnode_type = \"work\"\nfailed = \"lost\"\nbindings = { x = \"make\" }\n\n[instances.each]\nnode_type = \"work\"\nbindings = { x = { from = \"make\", each = true, failed = \"lost\" } }\n\n[instances.under]\nnode_type = \"block\"\nbindings = { one = { either = [\"whole\", { failure = \"whole\" }] }, many = \"each\" }\n",
    );
    let manifest = scratch.write(
        "manifest.toml",
        "workflow = \"flow.toml\"\ntypes = [\"types.toml\"]\nbudget = 20\n\n[scripts]\nmake = \"make.lua\"\nwork = \"work.lua\"\n\n[workflows]\nblock = \"block/manifest.toml\"\n",
    );
    let findings = check(plain(&manifest));
    assert!(findings.is_empty(), "{findings:?}");
    let stopped = runtime().block_on(start(plain(&manifest), &scratch.path("run.toml"), &[]));
    assert_eq!(completed(stopped), "note=broke; note=fine lost=broke");
}

/// Writes each script of `bodies` into `scratch`, by its path, with `tree` before its body.
#[cfg(test)]
fn telling(scratch: &Scratch, bodies: &[(&str, &str)]) {
    for (script, body) in bodies {
        let text = format!("local given, host = ...\n{TREE}{body}\n");
        scratch.write(&format!("{script}.lua"), text);
    }
}

/// A script's body composing a sheet of each word of its brief, `name` its part, into a list.
#[cfg(test)]
const SHEETS: &str = "local sheets = {}\nfor word in given.brief:render():gmatch('%S+') do\n  sheets[#sheets + 1] = host.compose('sheet', { host.text('name', word) }, '')\nend\nreturn host.compose(host.output, sheets, ' ')";

/// The brief `text` of the step `make`.
#[cfg(test)]
fn sheets_of(text: &str) -> [Argument; 1] {
    [Argument::Parameter {
        instance: "make".to_owned(),
        parameter: "brief".to_owned(),
        text: text.to_owned(),
    }]
}

#[cfg(test)]
#[test]
fn compositions_cross_a_scripts_call() {
    // A script hands a composition to a workflow it calls and what that gives back to a second
    // call; a person answers inside each, so the script runs again with the first from the record.
    let scratch = Scratch::new("compositions_cross_a_scripts_call");
    scratch.write(
        "types.toml",
        "[types.make]\nrequired = { brief = \"note\" }\noutput = \"note\"\n\n[types.look]\nrequired = { first = \"sheet\" }\noutput = \"sheet\"\n\n[types.wrap]\nrequired = { it = \"sheet\" }\noutput = \"sheet\"\n\n[types.review]\nrequired = { it = \"sheet\" }\noutput = \"note\"\n\n[types.join]\nrequired = { said = \"note\", it = \"sheet\" }\noutput = \"sheet\"\n",
    );
    telling(
        &scratch,
        &[
            (
                "make",
                "local list = host.compose('list', { host.text('item', 'b') }, '')\nlocal sheet = host.compose('sheet', { host.text('name', given.brief:render()), list }, ' ')\nlocal once = host.call('look', { first = sheet })\nlocal twice = host.call('look', { first = once })\nreturn host.text(host.output, tree(once) .. ' | ' .. tree(twice))",
            ),
            (
                "look/wrap",
                "return host.compose(host.output, { given.it }, '')",
            ),
            (
                "look/join",
                "return host.compose(host.output, { given.said, given.it }, ': ')",
            ),
        ],
    );
    scratch.write(
        "look/flow.toml",
        "name = \"look\"\noutput = \"join\"\n\n[instances.first]\nnode_type = \"wrap\"\n\n[instances.review]\nnode_type = \"review\"\nbindings = { it = \"first\" }\n\n[instances.join]\nnode_type = \"join\"\nbindings = { said = \"review\", it = \"first\" }\n",
    );
    scratch.write(
        "look/manifest.toml",
        "workflow = \"flow.toml\"\ntypes = [\"../types.toml\"]\npersons = [\"review\"]\n\n[scripts]\nwrap = \"wrap.lua\"\njoin = \"join.lua\"\n",
    );
    scratch.write(
        "flow.toml",
        "name = \"calling\"\noutput = \"make\"\n\n[instances.make]\nnode_type = \"make\"\nuses = [\"look\"]\n",
    );
    let manifest = scratch.write(
        "manifest.toml",
        "workflow = \"flow.toml\"\ntypes = [\"types.toml\"]\nbudget = 20\n\n[scripts]\nmake = \"make.lua\"\n\n[workflows]\nlook = \"look/manifest.toml\"\n",
    );
    let findings = check(plain(&manifest));
    assert!(findings.is_empty(), "{findings:?}");

    let record = scratch.path("run.toml");
    let runtime = runtime();
    let mut stopped = runtime.block_on(start(plain(&manifest), &record, &sheets_of("a")));
    for said in ["one", "two"] {
        assert_eq!(awaiting_inside(stopped).0, ["make"]);
        let answered = answer(plain(&manifest), &record, "make/review", Some(said), None);
        stopped = runtime.block_on(answered);
    }
    let once = "sheet(note=one sheet(sheet(name=a list(item=b))))";
    let told = format!("{once} | sheet(note=two sheet({once}))");
    assert_eq!(completed(stopped), told);
    let resumed = runtime.block_on(resume(plain(&manifest), &record));
    assert_eq!(completed(resumed), told);
}

#[cfg(test)]
#[test]
fn lists_past_endings_keep_their_parts() {
    // A workflow invoked for each sheet of a list ends at `kept`, `broken` or `halt`, its result
    // naming the sheet and holding it. The list goes on past `broken` and stops at `halt`.
    let scratch = Scratch::new("lists_past_endings_keep_their_parts");
    scratch.write(
        "types.toml",
        "[types.make]\nrequired = { brief = \"note\" }\noutput = \"sheet\"\n\n[types.judge]\nrequired = { first = \"sheet\" }\noutput = \"sheet\"\nendings = [\"kept\", \"broken\", \"halt\"]\n\n[types.sort]\nrequired = { it = \"sheet\" }\noutput = \"sheet\"\nendings = [\"kept\", \"broken\", \"halt\"]\n\n[types.tell]\nrequired = { it = \"sheet\" }\noutput = \"note\"\n\n[types.join]\nrequired = { kept = \"note\", broken = \"note\" }\noutput = \"note\"\n",
    );
    telling(
        &scratch,
        &[
            ("make", SHEETS),
            (
                "judge/sort",
                "local name = given.it:render()\nlocal how = name == 'stop' and 'halt' or (name:find('!') and 'broken' or 'kept')\nreturn host.compose(host.output, { host.text('said', name), given.it }, ' '), how",
            ),
            ("tell", "return host.text(host.output, tree(given.it))"),
            (
                "join",
                "return host.text(host.output, given.kept:render() .. ' / ' .. given.broken:render())",
            ),
        ],
    );
    scratch.write(
        "judge/flow.toml",
        "name = \"judge\"\nendings = { kept = { from = \"first\", ending = \"kept\" }, broken = { from = \"first\", ending = \"broken\" }, halt = { from = \"first\", ending = \"halt\" } }\n\n[instances.first]\nnode_type = \"sort\"\n",
    );
    scratch.write(
        "judge/manifest.toml",
        "workflow = \"flow.toml\"\ntypes = [\"../types.toml\"]\n\n[scripts]\nsort = \"sort.lua\"\n",
    );
    scratch.write(
        "flow.toml",
        "name = \"judging\"\nendings = { done = \"join\", halted = \"halted\" }\n\n[instances.make]\nnode_type = \"make\"\n\n[instances.judge]\nnode_type = \"judge\"\nbindings = { first = { from = \"make\", each = true, goes_on = [\"broken\"] } }\n\n[instances.kept]\nnode_type = \"tell\"\nbindings = { it = { from = \"judge\", ending = \"kept\" } }\n\n[instances.broken]\nnode_type = \"tell\"\nbindings = { it = { from = \"judge\", ending = \"broken\", each = true } }\n\n[instances.halted]\nnode_type = \"tell\"\nbindings = { it = { from = \"judge\", ending = \"halt\" } }\n\n[instances.join]\nnode_type = \"join\"\nbindings = { kept = \"kept\", broken = \"broken\" }\n",
    );
    let manifest = scratch.write(
        "manifest.toml",
        "workflow = \"flow.toml\"\ntypes = [\"types.toml\"]\nbudget = 40\n\n[scripts]\nmake = \"make.lua\"\ntell = \"tell.lua\"\njoin = \"join.lua\"\n\n[workflows]\njudge = \"judge/manifest.toml\"\n",
    );
    let findings = check(plain(&manifest));
    assert!(findings.is_empty(), "{findings:?}");
    let judged = |name: &str| format!("sheet(said={name} sheet(name={name}))");
    let all = format!("sheet({} {}) / ", judged("a"), judged("d"));
    let all = format!("{all}{} {}", judged("b!"), judged("c!"));
    for (file, brief, ending, told) in [
        ("all.toml", "a b! c! d", "done", all),
        ("halted.toml", "a b! stop d", "halted", judged("stop")),
    ] {
        let record = scratch.path(file);
        let started = runtime().block_on(start(plain(&manifest), &record, &sheets_of(brief)));
        assert_eq!(ended_at(started), (ending.to_owned(), told.clone()));
        let resumed = runtime().block_on(resume(plain(&manifest), &record));
        assert_eq!(ended_at(resumed), (ending.to_owned(), told));
    }
}

#[cfg(test)]
#[test]
fn a_branchs_input_comes_back_as_declared() {
    // A workflow's router stops with what it was given: the list a step made, back with its
    // parts, or that step's failure, back as a text of the type the invoking step declares.
    let scratch = Scratch::new("a_branchs_input_comes_back_as_declared");
    scratch.write(
        "types.toml",
        "[types.make]\nrequired = { brief = \"note\" }\noutput = \"sheet\"\n\n[types.look]\nrequired = { first = \"sheet\" }\noutput = \"sheet\"\nendings = [\"fine\", \"stopped\"]\n\n[types.work]\nrequired = { it = \"sheet\" }\noutput = \"sheet\"\n\n[types.gate]\nrequired = { it = \"sheet\" }\nroutes = true\n\n[types.tell]\nrequired = { it = \"sheet\" }\noutput = \"note\"\n",
    );
    telling(
        &scratch,
        &[
            ("make", SHEETS),
            (
                "look/work",
                "if given.it:render() == 'bad' then error('broke', 0) end\nreturn host.compose(host.output, given.it:parts(), ' ')",
            ),
            (
                "look/gate",
                "host.route(given.it:render() == 'go' and 'on' or 'stop')",
            ),
            (
                "tell",
                "return host.text(host.output, tree(given.it):match('[^\\n]*'))",
            ),
        ],
    );
    scratch.write(
        "look/flow.toml",
        "name = \"look\"\nendings = { fine = \"fine\", stopped = { from = \"gate\", branch = \"stop\", input = \"it\" } }\n\n[instances.first]\nnode_type = \"work\"\nfailed = \"lost\"\n\n[instances.gate]\nnode_type = \"gate\"\nbindings = { it = { either = [\"first\", { failure = \"first\" }] } }\nbranches = { stop = [], on = [\"fine\"] }\n\n[instances.fine]\nnode_type = \"work\"\nbindings = { it = { from = \"gate\", input = \"it\" } }\n",
    );
    scratch.write(
        "look/manifest.toml",
        "workflow = \"flow.toml\"\ntypes = [\"../types.toml\"]\nbudget = 9\n\n[scripts]\nwork = \"work.lua\"\ngate = \"gate.lua\"\n",
    );
    scratch.write(
        "flow.toml",
        "name = \"looking\"\nendings = { fine = \"fine\", stopped = \"stopped\" }\n\n[instances.make]\nnode_type = \"make\"\n\n[instances.look]\nnode_type = \"look\"\nbindings = { first = \"make\" }\n\n[instances.fine]\nnode_type = \"tell\"\nbindings = { it = { from = \"look\", ending = \"fine\" } }\n\n[instances.stopped]\nnode_type = \"tell\"\nbindings = { it = { from = \"look\", ending = \"stopped\" } }\n",
    );
    let manifest = scratch.write(
        "manifest.toml",
        "workflow = \"flow.toml\"\ntypes = [\"types.toml\"]\nbudget = 20\n\n[scripts]\nmake = \"make.lua\"\ntell = \"tell.lua\"\n\n[workflows]\nlook = \"look/manifest.toml\"\n",
    );
    let findings = check(plain(&manifest));
    assert!(findings.is_empty(), "{findings:?}");
    for (brief, ending, told) in [
        ("go", "fine", "sheet(sheet(name=go))"),
        ("a b", "stopped", "sheet(sheet(name=a) sheet(name=b))"),
        (
            "bad",
            "stopped",
            "sheet=the script raised an error: runtime error: broke",
        ),
    ] {
        let record = scratch.path(&format!("{brief}.toml"));
        let started = runtime().block_on(start(plain(&manifest), &record, &sheets_of(brief)));
        assert_eq!(ended_at(started), (ending.to_owned(), told.to_owned()));
        let resumed = runtime().block_on(resume(plain(&manifest), &record));
        assert_eq!(ended_at(resumed), (ending.to_owned(), told.to_owned()));
    }
}

// --- an argument taken part by part -----------------------------------------------

/// A workflow in `scratch`'s folder `folder` whose one step, `go`, takes `it` from its argument part
/// by part and `about` whole, saying both. Returns its manifest.
#[cfg(test)]
fn going_through(scratch: &Scratch, folder: &str) -> PathBuf {
    scratch.write(
        &format!("{folder}types.toml"),
        "[types.say]\nrequired = { it = \"note\", about = \"note\" }\noutput = \"note\"\n",
    );
    scratch.write(
        &format!("{folder}say.lua"),
        "local given, host = ...\nreturn host.text(host.output, '(' .. given.it:render() .. '/' .. given.about:render() .. ')')\n",
    );
    scratch.write(
        &format!("{folder}flow.toml"),
        "name = \"going\"\noutput = \"go\"\n\n[instances.go]\nnode_type = \"say\"\nbindings = { it = { argument = true, each = true } }\n",
    );
    scratch.write(
        &format!("{folder}manifest.toml"),
        "workflow = \"flow.toml\"\ntypes = [\"types.toml\"]\n\n[scripts]\nsay = \"say.lua\"\n",
    )
}

/// The text `text` for the parameter `parameter` of `instance`.
#[cfg(test)]
fn text_for(instance: &str, parameter: &str, text: &str) -> Argument {
    Argument::Parameter {
        instance: instance.to_owned(),
        parameter: parameter.to_owned(),
        text: text.to_owned(),
    }
}

#[cfg(test)]
#[test]
fn texts_given_make_a_list() {
    let scratch = Scratch::new("texts_given_make_a_list");
    let manifest = going_through(&scratch, "");
    assert!(check(plain(&manifest)).is_empty());
    let record = scratch.path("run.toml");
    let ran = |arguments: &[Argument]| {
        let _ = std::fs::remove_file(&record);
        runtime().block_on(start(plain(&manifest), &record, arguments))
    };
    let it = |text: &str| text_for("go", "it", text);
    let about = text_for("go", "about", "z");

    // Each text an item as it is, in the order given, whatever stands between them.
    let result = "(x/z)\n(two\nlines /z)\n(/z)\n(x/z)";
    let given = [it("x"), it("two\nlines "), about.clone(), it(""), it("x")];
    assert_eq!(completed(ran(&given)), result);
    let resumed = runtime().block_on(resume(plain(&manifest), &record));
    assert_eq!(completed(resumed), result);
    assert_eq!(completed(ran(&[it("x"), about.clone()])), "(x/z)");

    // None is refused as for any parameter, and another is given one text alone.
    for (arguments, told) in [
        (
            vec![about.clone()],
            "go.it is declared for note and no argument fills it",
        ),
        (
            vec![it("x"), about.clone(), about],
            "go.about was given more than one argument",
        ),
    ] {
        match ran(&arguments) {
            Err(refusal) => assert!(refusal.to_string().contains(told), "{refusal}"),
            other => panic!("expected the run refused, got {other:?}"),
        }
        assert!(!record.exists());
    }
}

#[cfg(test)]
#[test]
fn text_handed_in_for_a_list_fails_its_step() {
    let scratch = Scratch::new("text_handed_in_for_a_list_fails_its_step");
    going_through(&scratch, "in/");
    scratch.write(
        "types.toml",
        "[types.say]\nrequired = { it = \"note\" }\noutput = \"note\"\n\n[types.into]\nrequired = { it = \"note\", about = \"note\" }\noutput = \"note\"\n\n[types.mend]\nrequired = { why = \"trouble\" }\noutput = \"note\"\n",
    );
    scratch.write(
        "say.lua",
        "local given, host = ...\nreturn host.text(host.output, (given.it or given.why):render())\n",
    );
    let flow = |ends: &str, kept: &str| {
        scratch.write(
            "flow.toml",
            format!("name = \"over\"\n{ends}\n\n[instances.first]\nnode_type = \"say\"\n\n[instances.into]\nnode_type = \"into\"\n{kept}"),
        );
    };
    let wired = "bindings = { it = \"first\", about = \"first\" }\n";
    flow("output = \"into\"", wired);
    let manifest = scratch.write(
        "manifest.toml",
        "workflow = \"flow.toml\"\ntypes = [\"types.toml\"]\n\n[scripts]\nsay = \"say.lua\"\nmend = \"say.lua\"\n\n[workflows]\ninto = { manifest = \"in/manifest.toml\", fills = { it = \"go.it\", about = \"go.about\" } }\n",
    );
    // What a step hands on is a list only where it is one: a text is not made an item. The step
    // fails, with nothing of the workflow run, and a resume comes to the same.
    let told = "the workflow in/manifest.toml was not started: the workflow carries 1 signature fault: go.it takes its argument part by part, as a list of note, and was given a text, which has no parts";
    let record = scratch.path("run.toml");
    let given = [text_for("first", "it", "a\nb")];
    let stopped = runtime().block_on(start(plain(&manifest), &record, &given));
    assert_eq!(failed_at(stopped), ("into".to_owned(), told.to_owned()));
    assert!(!records_in(&scratch.path("run.toml.invoked")).contains(&"2-into.toml".to_owned()));
    let resumed = runtime().block_on(resume(plain(&manifest), &record));
    assert_eq!(failed_at(resumed).1, told);

    // Kept as its pass's result, the run goes on from it.
    flow(
        "endings = { through = \"last\", stuck = \"mend\" }",
        &format!(
            "failed = \"trouble\"\n{wired}\n[instances.mend]\nnode_type = \"mend\"\nbindings = {{ why = {{ failure = \"into\" }} }}\n\n[instances.last]\nnode_type = \"say\"\nbindings = {{ it = \"into\" }}\n"
        ),
    );
    let record = scratch.path("kept.toml");
    let stopped = runtime().block_on(start(plain(&manifest), &record, &given));
    assert_eq!(ended_at(stopped), ("stuck".to_owned(), told.to_owned()));
    let resumed = runtime().block_on(resume(plain(&manifest), &record));
    assert_eq!(ended_at(resumed), ("stuck".to_owned(), told.to_owned()));
}

#[cfg(test)]
#[test]
fn list_within_a_list_gone_through() {
    // Each decision a list of its alternatives: the workflow run for each decision goes through its
    // own, and the workflow it runs for each of those through that one's points.
    let scratch = Scratch::new("list_within_a_list_gone_through");
    let into = |folder: &str, below: &str, fills: &str| {
        scratch.write(
            &format!("{folder}types.toml"),
            "[types.into]\nrequired = { it = \"note\", about = \"note\" }\noutput = \"note\"\n",
        );
        scratch.write(
            &format!("{folder}flow.toml"),
            "name = \"through\"\noutput = \"go\"\n\n[instances.go]\nnode_type = \"into\"\nbindings = { it = { argument = true, each = true } }\n",
        );
        scratch.write(
            &format!("{folder}manifest.toml"),
            format!(
                "workflow = \"flow.toml\"\ntypes = [\"types.toml\"]\n\n[workflows]\ninto = {{ manifest = \"{below}\", fills = {{ {fills} }} }}\n"
            ),
        );
    };
    let fills = "it = \"go.it\", about = \"go.about\"";
    going_through(&scratch, "points/");
    into("alternatives/", "../points/manifest.toml", fills);
    scratch.write(
        "types.toml",
        "[types.list]\nrequired = { text = \"note\" }\noutput = \"note\"\n\n[types.into]\nrequired = { it = \"note\", about = \"note\" }\noutput = \"note\"\n",
    );
    scratch.write(
        "list.lua",
        "local given, host = ...\nlocal function list(parts, by) return host.compose(host.output, parts, by) end\nlocal function text(t) return host.text(host.output, t) end\nif given.text:render() == 'flat' then return list({ list({ list({ text('p') }, ' '), text('flat') }, '|') }, '\\n') end\nreturn list({ list({ list({ text('p'), text('q') }, ' '), list({ text('r') }, ' ') }, '|'), list({}, '|'), list({ list({}, ' ') }, '|') }, '\\n')\n",
    );
    scratch.write(
        "flow.toml",
        "name = \"decisions\"\noutput = \"each\"\n\n[instances.first]\nnode_type = \"list\"\n\n[instances.each]\nnode_type = \"into\"\nbindings = { it = { from = \"first\", each = true }, about = \"first\" }\n",
    );
    let manifest = scratch.write(
        "manifest.toml",
        format!(
            "workflow = \"flow.toml\"\ntypes = [\"types.toml\"]\n\n[scripts]\nlist = \"list.lua\"\n\n[workflows]\ninto = {{ manifest = \"alternatives/manifest.toml\", fills = {{ {fills} }} }}\n"
        ),
    );
    assert!(
        check(plain(&manifest)).is_empty(),
        "{:?}",
        check(plain(&manifest))
    );

    // Two alternatives of two points and one; none; one of no points. `about` is a text on the way.
    let about = "p q|r\n\n";
    let point = |point: &str| format!("({point}/{about})");
    let result = format!("{} {}|{}\n\n", point("p"), point("q"), point("r"));
    let record = scratch.path("run.toml");
    let given = [text_for("first", "text", "x")];
    let stopped = runtime().block_on(start(plain(&manifest), &record, &given));
    assert_eq!(completed(stopped), result);
    let resumed = runtime().block_on(resume(plain(&manifest), &record));
    assert_eq!(completed(resumed), result);

    // An alternative that is a text where the others are lists: its step fails saying which.
    let record = scratch.path("flat.toml");
    let given = [text_for("first", "text", "flat")];
    let (instance, why) = failed_at(runtime().block_on(start(plain(&manifest), &record, &given)));
    assert_eq!(instance, "each");
    assert!(
        why.contains("go.it takes its argument part by part, as a list of note, and was given a text, which has no parts"),
        "{why}"
    );
}

#[cfg(test)]
#[test]
fn part_of_an_argument_failing_is_kept() {
    let scratch = Scratch::new("part_of_an_argument_failing_is_kept");
    let manifest = going_through(&scratch, "");
    scratch.write(
        "types.toml",
        "[types.say]\nrequired = { it = \"note\", about = \"note\" }\noutput = \"note\"\n\n[types.sort]\nrequired = { said = \"note\", it = \"note\" }\noutput = \"note\"\n",
    );
    scratch.write(
        "say.lua",
        "local given, host = ...\nif given.it:render() == 'bad' then error('no') end\nreturn host.text(host.output, given.it:render())\n",
    );
    scratch.write(
        "sort.lua",
        "local given, host = ...\nlocal told = {}\nfor at, part in ipairs(given.said:parts()) do told[at] = given.it:parts()[at]:render() .. '=' .. part:type() end\nreturn host.text(host.output, table.concat(told, ','))\n",
    );
    scratch.write(
        "manifest.toml",
        "workflow = \"flow.toml\"\ntypes = [\"types.toml\"]\n\n[scripts]\nsay = \"say.lua\"\nsort = \"sort.lua\"\n",
    );
    let flow = |failed: &str| {
        scratch.write(
            "flow.toml",
            format!("name = \"kept\"\noutput = \"sort\"\n\n[instances.go]\nnode_type = \"say\"\nbindings = {{ it = {{ argument = true, each = true{failed} }} }}\n\n[instances.sort]\nnode_type = \"sort\"\nbindings = {{ said = \"go\", it = {{ from = \"go\", input = \"it\" }} }}\n"),
        );
    };
    let given = ["a", "bad", "c"].map(|text| text_for("go", "it", text));
    let given = [&given[..], &[text_for("go", "about", "z")]].concat();

    // Its place in the results tells the item: the list is read beside them, whole.
    flow(", failed = \"lost\"");
    assert!(
        check(plain(&manifest)).is_empty(),
        "{:?}",
        check(plain(&manifest))
    );
    let record = scratch.path("run.toml");
    let result = "a=note,bad=lost,c=note";
    let stopped = runtime().block_on(start(plain(&manifest), &record, &given));
    assert_eq!(completed(stopped), result);
    let resumed = runtime().block_on(resume(plain(&manifest), &record));
    assert_eq!(completed(resumed), result);

    // Without it the first part to fail ends the run.
    flow("");
    let record = scratch.path("ended.toml");
    let (instance, _) = failed_at(runtime().block_on(start(plain(&manifest), &record, &given)));
    assert_eq!(instance, "go");
}

// --- a step begun anew ----------------------------------------------------------

/// A script asking twice at most until it is answered `good`, each time shown what it was answered.
#[cfg(test)]
const PICKY: &str = "local given, host = ...\nlocal prompt = given.before\nfor _ = 1, 2 do\n  local answer = host.complete('helping', prompt)\n  if answer:render() == 'good' then return host.text(host.output, given.before:render() .. '+good') end\n  prompt = host.compose('note', { prompt, answer }, ' ')\nend\nerror('no usable answer')\n";

/// The manifest's end giving each step two requests.
#[cfg(test)]
const TWO_REQUESTS: &str = "\n[limits]\nmodel_calls = 2\n";

/// A stub answering its n-th request with the n-th of `texts`.
#[cfg(test)]
fn saying(texts: &[&str]) -> Stub {
    let replies = texts.iter().map(|text| ((*text).to_owned(), Vec::new()));
    Stub::replying(replies.collect())
}

/// A mapping in `scratch` whose one model, at a million for a million tokens each way, is `base`'s,
/// a run being let spend `spend`: two for each answer of a stub.
#[cfg(test)]
fn costing(scratch: &Scratch, base: &str, spend: u32) -> PathBuf {
    scratch.write(
        "costing.toml",
        format!(
            "spend = {spend}\n\n[models]\nhelping = {{ model = \"openai::helper\", endpoint = \"{base}\", price = {{ input = 1000000, output = 1000000 }} }}\n[roles]\nhelping = [\"helping\"]\n"
        ),
    )
}

/// A run started, its record kept in `record`, and dropped once `stub` has been sent `requests`.
#[cfg(test)]
fn begun_until(sources: Sources<'_>, record: &Path, stub: &Stub, requests: usize) {
    let given = brief("x");
    runtime().block_on(async {
        tokio::select! {
            stopped = start(sources, record, &given) => panic!("expected it held, got {stopped:?}"),
            () = async {
                while stub.requests().len() < requests {
                    tokio::time::sleep(std::time::Duration::from_millis(5)).await;
                }
            } => {}
        }
    });
}

/// How many activations the record at `record` says were let go.
#[cfg(test)]
fn let_go_in(record: &Path) -> usize {
    let text = std::fs::read_to_string(record).expect("the record");
    text.matches("\nlet_go = ").count()
}

#[cfg(test)]
#[test]
fn failed_step_begun_anew_at_every_depth() {
    for depth in 0..3 {
        let scratch = Scratch::new(&format!("failed_step_begun_anew_at_every_depth-{depth}"));
        // `second` of the innermost workflow asks; each above it invokes the one below.
        let inner = "\n[workflows]\nstaged = \"../deeper/manifest.toml\"\n";
        let (manifest, asks, records) = match depth {
            0 => {
                let manifest = project(&scratch, "ask", 20);
                let text = std::fs::read_to_string(&manifest).expect("the manifest");
                scratch.write("manifest.toml", text + TWO_REQUESTS);
                (manifest, "ask.lua", vec!["run.toml"])
            }
            1 => {
                stage(&scratch, "stage", &["ask"], 20, &[], TWO_REQUESTS);
                let records = vec!["run.toml", "run.toml.invoked/2-second.toml"];
                (invoking(&scratch, 20, ""), "stage/ask.lua", records)
            }
            _ => {
                stage(&scratch, "deeper", &["ask"], 20, &[], TWO_REQUESTS);
                stage(&scratch, "stage", &["add"], 20, &[], inner);
                scratch.write(
                    "stage/flow.toml",
                    "name = \"stage\"\noutput = \"s1\"\n\n[instances.first]\nnode_type = \"begin\"\n\n[instances.s1]\nnode_type = \"staged\"\nbindings = { first = \"first\" }\n",
                );
                let records = vec![
                    "run.toml",
                    "run.toml.invoked/2-second.toml",
                    "run.toml.invoked/2-second.toml.invoked/2-s1.toml",
                ];
                (invoking(&scratch, 20, ""), "deeper/ask.lua", records)
            }
        };
        scratch.write(asks, PICKY);
        let stub = saying(&["no", "nay", "never", "not", "no", "good"]);
        let models = models(&scratch, "models.toml", &stub);
        let sources = mapped(&manifest, &models);
        let record = scratch.path("run.toml");
        let (_, why) = failed_at(runtime().block_on(start(sources, &record, &brief("x"))));
        assert!(why.contains("no usable answer"), "{why}");
        let texts = || -> Vec<String> {
            let read = |file: &&str| std::fs::read_to_string(scratch.path(file));
            let texts = records.iter().map(|file| read(file).expect("a record"));
            texts.collect()
        };
        let stopped = texts();

        // Resumed as recorded, it fails so again with no request and no record changed.
        let again = failed_at(runtime().block_on(resume(sources, &record)));
        assert_eq!(again.1, why);
        assert_eq!((stub.requests().len(), texts()), (2, stopped.clone()));

        // Told to, the innermost step alone is begun anew and asked as it first was; failing over
        // these answers as well, it is not begun a third time.
        let once = failed_at(runtime().block_on(resume_anew(sources, &record)));
        assert_eq!(once.1, why);
        let bodies = stub.bodies();
        assert_eq!(bodies.len(), 4, "at depth {depth}");
        assert_eq!(bodies[2], bodies[0]);
        let innermost = records.len() - 1;
        assert_eq!(texts()[..innermost], stopped[..innermost]);
        assert_eq!(let_go_in(&scratch.path(records[innermost])), 1);

        // Told so once more, it finds its answer and the run ends, nothing before it done again.
        let done = completed(runtime().block_on(resume_anew(sources, &record)));
        assert!(done.contains("+good"), "{done}");
        assert_eq!(stub.requests().len(), 6);
        assert_eq!(let_go_in(&scratch.path(records[innermost])), 2);
        let begun = texts()[innermost]
            .matches("instance = \"first\"\noutput")
            .count();
        assert_eq!(begun, 1);

        // The two let go count as spent, in the run they were made in and in each above it: the
        // three steps of each run, but two for a run whose step is another's, and those two.
        let spent = |text: &String| top_value(text, "spent").parse::<usize>().expect("a count");
        let counts: Vec<usize> = texts().iter().map(spent).collect();
        let expected: &[usize] = match depth {
            0 => &[5],
            1 => &[7, 4],
            _ => &[9, 6, 4],
        };
        assert_eq!(counts, expected, "at depth {depth}");
    }
}

#[cfg(test)]
#[test]
fn answers_let_go_counted_as_spent() {
    let scratch = Scratch::new("answers_let_go_counted_as_spent");
    let manifest = project(&scratch, "ask", 20);
    scratch.write("ask.lua", PICKY);
    let stub = saying(&["no", "nay", "never", "good"]);
    let with = |spend: u32| costing(&scratch, &stub.base, spend);
    let record = scratch.path("run.toml");
    let run = |spend: u32| {
        let models = with(spend);
        runtime().block_on(resume_anew(mapped(&manifest, &models), &record))
    };
    let models = with(4);
    failed_at(runtime().block_on(start(mapped(&manifest, &models), &record, &brief("x"))));
    assert_eq!(stub.requests().len(), 2, "four are spent");

    // Begun anew at the limit of four, the step is asked nothing.
    let (_, why) = failed_at(run(4));
    assert!(why.contains("spent its spending limit"), "{why}");
    assert_eq!((stub.requests().len(), let_go_in(&record)), (2, 1));

    // At five there is room for one answer more, and at seven for the last.
    let (_, why) = failed_at(run(5));
    assert!(why.contains("spent its spending limit"), "{why}");
    assert_eq!((stub.requests().len(), let_go_in(&record)), (3, 1));
    assert_eq!(completed(run(7)), "x+a+good+c");
    assert_eq!((stub.requests().len(), let_go_in(&record)), (4, 1));

    // A later resume counts all four answers, the two let go among them.
    let models = read_models(&with(100), environment).expect("the mapping reads");
    let text = std::fs::read_to_string(&record).expect("the record");
    counted(&models, &text).expect("defined");
    assert_eq!(models.roster().spent(), 8.0);
}

#[cfg(test)]
#[test]
fn answers_kept_where_another_try_is_enough() {
    let scratch = Scratch::new("answers_kept_where_another_try_is_enough");
    let manifest = project(&scratch, "ask", 20);
    scratch.write("ask.lua", PICKY);
    let record = scratch.path("run.toml");

    // Ended between two answers, then the second refused by the provider: the first is kept through
    // both.
    let once = Stub::answering_then_holding("no", 1);
    let models = costing(&scratch, &once.base, 100);
    let sources = mapped(&manifest, &models);
    begun_until(sources, &record, &once, 2);
    costing(&scratch, &crate::testing::refusing(), 100);
    let (_, why) = failed_at(runtime().block_on(resume_anew(sources, &record)));
    assert!(why.contains("a model call failed"), "{why}");
    let good = saying(&["good"]);
    costing(&scratch, &good.base, 100);
    let done = runtime().block_on(resume_anew(sources, &record));
    assert_eq!(completed(done), "x+a+good+c");
    assert_eq!((good.requests().len(), let_go_in(&record)), (1, 0));
    let asked = &good.bodies()[0];
    assert!(
        asked.contains("x+a no"),
        "asked after the first answer: {asked}"
    );

    // Failed over an answer that only this resume was given: kept for the next to weigh.
    let record = scratch.path("later.toml");
    let once = Stub::answering_then_holding("no", 1);
    costing(&scratch, &once.base, 100);
    begun_until(sources, &record, &once, 2);
    let bad = saying(&["nay", "never", "good"]);
    costing(&scratch, &bad.base, 100);
    let asked = |sources| failed_at(runtime().block_on(resume_anew(sources, &record))).1;
    assert!(asked(sources).contains("no usable answer"));
    assert_eq!((bad.requests().len(), let_go_in(&record)), (1, 0));
    let done = runtime().block_on(resume_anew(sources, &record));
    assert_eq!(completed(done), "x+a+good+c");
    assert_eq!((bad.requests().len(), let_go_in(&record)), (3, 1));
}

#[cfg(test)]
#[test]
fn changed_script_begun_anew_and_a_failed_tool_not() {
    let scratch = Scratch::new("changed_script_begun_anew_and_a_failed_tool_not");
    let manifest = project(&scratch, "ask", 20);
    let stub = saying(&["no", "good"]);
    let models = models(&scratch, "models.toml", &stub);
    let sources = mapped(&manifest, &models);
    scratch.write("ask.lua", PICKY.replace("_ = 1, 2", "_ = 1, 1"));
    let record = scratch.path("run.toml");
    failed_at(runtime().block_on(start(sources, &record, &brief("x"))));

    // Its script asks something else since: no resume goes on from its answer, but one told to
    // begin the step anew asks the question it has now.
    let asking = "local prompt = host.text('note', 'otherwise')";
    scratch.write(
        "ask.lua",
        PICKY.replace("local prompt = given.before", asking),
    );
    let (_, why) = failed_at(runtime().block_on(resume(sources, &record)));
    assert!(why.contains("sent another window"), "{why}");
    let done = runtime().block_on(resume_anew(sources, &record));
    assert_eq!(completed(done), "x+a+good+c");
    assert!(stub.bodies()[1].contains("otherwise"));
    assert_eq!((stub.requests().len(), let_go_in(&record)), (2, 1));

    // A step that is a tool's own holds no answer: it is performed once more, as by any resume.
    let grants = granting_calls(&scratch, "");
    let flow = "name = \"tool\"\noutput = \"second\"\n\n[instances.first]\nnode_type = \"begin\"\n\n[instances.second]\nnode_type = \"commit\"\nbindings = { it = \"first\" }\n";
    let manifest = calling_tools(&scratch, "error('not run')\n", "", "", "");
    scratch.write("flow.toml", flow);
    let sources = granted(&manifest, &grants);
    let record = scratch.path("tool.toml");
    let failing = coming_to(crate::Done::ended(1, "no\n"));
    let given = brief("x");
    let started = start_in(sources, &record, &given, |_, _| failing.clone());
    let why = failed_at(runtime().block_on(started));
    let resumed = resume_anew_in(sources, &record, |_, _| failing.clone());
    assert_eq!(failed_at(runtime().block_on(resumed)), why);
    assert_eq!((steps(&failing).len(), let_go_in(&record)), (2, 0));
}

/// A script asking its model what to commit and committing it.
#[cfg(test)]
const COMMITTING: &str = "local given, host = ...\nlocal what = host.complete('helping', given.before)\nreturn host.text(host.output, host.call('commit', { it = what }):render())\n";

#[cfg(test)]
#[test]
fn step_begun_anew_over_its_failed_call() {
    let scratch = Scratch::new("step_begun_anew_over_its_failed_call");
    let grants = granting_calls(&scratch, "");
    let manifest = calling_tools(&scratch, COMMITTING, "\"commit\"", "", "");
    let stub = saying(&["bad", "bad", "fine"]);
    let models = models(&scratch, "models.toml", &stub);
    let sources = Sources {
        manifest: &manifest,
        models: Some(&models),
        grants: Some(&grants),
    };
    let record = scratch.path("run.toml");
    let committing = |pausing: Option<PathBuf>| {
        StandIn::with(move |asked| {
            if let Some(record) = &pausing {
                crate::ask_to_pause(record).expect("the run holds its record");
            }
            let bad = matches!(asked, Asked::Fixed(_, given) if given == &["bad"]);
            Ok(crate::Done::ended(i32::from(bad), "said\n"))
        })
    };
    let what = |stand_in: &StandIn| -> Vec<String> {
        let given = steps(stand_in).into_iter().map(|step| match step {
            Asked::Fixed(_, given) => given.join(" "),
            other => format!("{other:?}"),
        });
        given.collect()
    };
    let stand_in = committing(None);
    let given = brief("x");
    let started = start_in(sources, &record, &given, |_, _| stand_in.clone());
    let (_, why) = failed_at(runtime().block_on(started));
    assert!(why.contains("has to succeed"), "{why}");

    // Resumed as recorded, the call alone is performed again, and fails so again.
    let again = committing(None);
    let resumed = resume_in(sources, &record, |_, _| again.clone());
    assert_eq!(failed_at(runtime().block_on(resumed)).1, why);
    assert_eq!(
        (what(&again), stub.requests().len()),
        (vec!["bad".to_owned()], 1)
    );

    // Told to, the step that made the call is begun anew after it, unless it was asked to pause
    // meanwhile: then it stops before the step, which a resume of any kind begins.
    let pausing = committing(Some(record.clone()));
    let paused = resume_anew_in(sources, &record, |_, _| pausing.clone());
    match runtime().block_on(paused).expect("resumed").outcome {
        Outcome::Paused(step) => assert_eq!((step.instance(), step.number()), ("asker", 4)),
        other => panic!("expected it paused, got {other:?}"),
    }
    assert_eq!((stub.requests().len(), let_go_in(&record)), (1, 1));

    // Its next answer fails the same; the one after does not. Each commit was performed, the ones
    // of the steps let go as well.
    let rest = committing(None);
    let resumed = resume_in(sources, &record, |_, _| rest.clone());
    assert_eq!(failed_at(runtime().block_on(resumed)).1, why);
    let resumed = resume_anew_in(sources, &record, |_, _| rest.clone());
    let done = completed(runtime().block_on(resumed));
    assert_eq!(done, "said\n");
    assert_eq!(what(&rest), ["bad", "bad", "fine"]);
    assert_eq!((stub.requests().len(), let_go_in(&record)), (3, 2));
}

#[cfg(test)]
#[test]
fn calling_step_keeps_its_answers_where_the_called_run_may_go_on() {
    let scratch = Scratch::new("calling_step_keeps_its_answers_where_the_called_run_may_go_on");
    let manifest = invoking(&scratch, 20, "");
    scratch.write(
        "ask.lua",
        "local given, host = ...\nlocal what = host.complete('helping', given.before)\nreturn host.call('staged', { first = what })\n",
    );
    scratch.write(
        "flow.toml",
        "name = \"invoking\"\noutput = \"asker\"\n\n[instances.first]\nnode_type = \"begin\"\n\n[instances.asker]\nnode_type = \"ask\"\nbindings = { before = \"first\" }\nuses = [\"staged\"]\n",
    );
    let inner = scratch.path("run.toml.invoked/3-asker.toml");
    let record = scratch.path("run.toml");

    // The run the step called could not ask its model: neither is begun anew.
    stage(&scratch, "stage", &["ask"], 20, &[], "");
    let once = Stub::answering_then_holding("what", 1);
    let models = costing(&scratch, &once.base, 100);
    let sources = mapped(&manifest, &models);
    begun_until(sources, &record, &once, 2);
    costing(&scratch, &crate::testing::refusing(), 100);
    let (_, why) = failed_at(runtime().block_on(resume_anew(sources, &record)));
    assert!(why.contains("a model call failed"), "{why}");
    assert_eq!((let_go_in(&record), let_go_in(&inner)), (0, 0));

    // It failed with no answer of its own: the step that called it is begun anew, and calls it in
    // a run of its own.
    stage(&scratch, "stage", &["broken"], 20, &[], "");
    let record = scratch.path("broken.toml");
    let stub = saying(&["what", "else"]);
    costing(&scratch, &stub.base, 100);
    failed_at(runtime().block_on(start(sources, &record, &brief("x"))));
    assert_eq!(stub.requests().len(), 1);
    let (_, why) = failed_at(runtime().block_on(resume_anew(sources, &record)));
    assert!(why.contains("broke here"), "{why}");
    assert_eq!((stub.requests().len(), let_go_in(&record)), (2, 1));
    let invoked = std::fs::read_dir(scratch.path("broken.toml.invoked")).expect("the folder");
    let mut invoked: Vec<String> = invoked
        .map(|entry| {
            entry
                .expect("an entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .filter(|name| name.ends_with(".toml"))
        .collect();
    invoked.sort();
    assert_eq!(invoked.len(), 2, "{invoked:?}");
}

#[cfg(test)]
#[test]
fn kept_failures_are_not_begun_anew() {
    let scratch = Scratch::new("kept_failures_are_not_begun_anew");
    let manifest = project(&scratch, "ask", 20);
    let types = "\n[types.split]\nrequired = { brief = \"note\" }\noutput = \"note\"\n";
    scratch.write("types.toml", format!("{TYPES}{types}"));
    scratch.write(
        "split.lua",
        "local given, host = ...\nlocal parts = {}\nfor line in given.brief:render():gmatch('[^\\n]+') do parts[#parts + 1] = host.text(host.output, line) end\nreturn host.compose(host.output, parts, '\\n')\n",
    );
    scratch.write("ask.lua", PICKY);
    let text = std::fs::read_to_string(&manifest).expect("the manifest");
    let text = text.replace(
        "begin = \"begin.lua\"",
        "split = \"split.lua\"\nbegin = \"begin.lua\"",
    );
    scratch.write("manifest.toml", text + TWO_REQUESTS);
    let flow = |failed: &str| {
        scratch.write(
            "flow.toml",
            format!(
                "name = \"items\"\noutput = \"third\"\n\n[instances.first]\nnode_type = \"split\"\n\n[instances.second]\nnode_type = \"ask\"\nbindings = {{ before = {{ from = \"first\", each = true{failed} }} }}\n\n[instances.third]\nnode_type = \"ask\"\nbindings = {{ before = \"second\" }}\n"
            ),
        )
    };

    // Item a fails and is kept, b does not, and then the step after them fails: it alone is begun
    // anew.
    flow(", failed = \"lost\"");
    let stub = saying(&["no", "nay", "good", "no", "nay", "good"]);
    let models = models(&scratch, "models.toml", &stub);
    let sources = mapped(&manifest, &models);
    let record = scratch.path("run.toml");
    let (at, _) = failed_at(runtime().block_on(start(sources, &record, &brief("a\nb"))));
    assert_eq!((at.as_str(), stub.requests().len()), ("third", 5));
    let done = completed(runtime().block_on(resume_anew(sources, &record)));
    assert!(
        done.contains("no usable answer") && done.ends_with("b+good+good"),
        "{done}"
    );
    assert_eq!((stub.requests().len(), let_go_in(&record)), (6, 1));

    // Kept by nothing, the failure of item b ends the run, and that item alone is begun anew.
    flow("");
    let stub = saying(&["good", "no", "nay", "good", "good"]);
    self::models(&scratch, "models.toml", &stub);
    let record = scratch.path("ending.toml");
    let (at, _) = failed_at(runtime().block_on(start(sources, &record, &brief("a\nb"))));
    assert_eq!((at.as_str(), stub.requests().len()), ("second", 3));
    let done = completed(runtime().block_on(resume_anew(sources, &record)));
    assert_eq!(done, "a+good\nb+good+good");
    assert_eq!((stub.requests().len(), let_go_in(&record)), (5, 1));
}
