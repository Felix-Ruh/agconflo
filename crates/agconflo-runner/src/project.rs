//! The project reader: a manifest and every file it names, read into what a
//! scripted run is started with.
//!
//! A manifest is a TOML document:
//!
//! ```toml
//! workflow = "flow.toml"            # the workflow document
//! types = ["types.toml"]            # the node type documents
//! budget = 20                       # the run's step budget
//! persons = ["review"]              # node types a person performs
//!
//! [scripts]                         # the script for each other node type
//! draft = "draft.lua"
//!
//! [modules]                         # code a script requires by its name
//! help = "lib/help.lua"
//!
//! [tools]                           # node types a tool performs, and how
//! fetch = "read"                    # read, write or run
//! test = { action = "run", image = "python@sha256:...", container = "py" }
//!
//! [workflows]                       # node types another workflow performs
//! check = "stages/check/manifest.toml"
//!
//! [limits]                          # each optional
//! instructions = 10000000
//! memory = 67108864
//! model_calls = 4
//! ```
//!
//! Every path is relative to the manifest's own directory. A manifest a
//! workflows table names is read too, and every one it names in turn, each
//! once.

use std::collections::BTreeMap;
use std::fmt;
use std::path::{Path, PathBuf};

use agconflo_core::{
    ContextType, NodeType, Parameter, ReadFault, RepeatedTypes, Sections, TypeCatalogue,
    WorkflowDefinition, read_node_types, read_sections, read_workflow,
};
use agconflo_lua::{Behaviours, Limits};

use crate::grants::{Action, View, pinned};
use crate::text::{FileFault, KeyFault, Place, Toml, path, read_text};

/// Everything a manifest names, read: the workflow with every node type its
/// documents declare, the scripts, the modules, the node types a person
/// performs, the tools, the budget and the limits.
#[derive(Clone, Debug)]
pub struct Project {
    manifest: String,
    definition: WorkflowDefinition,
    scripts: Vec<Script>,
    modules: Vec<Module>,
    persons: Vec<String>,
    tools: Vec<Tool>,
    invoked: Vec<Invoked>,
    budget: Option<usize>,
    limits: Limits,
    sections: Sections,
}

impl Project {
    /// The manifest, as it was named: as given for the one read first, and for
    /// one a workflows table reached, the naming manifest's directory as named
    /// joined to the path written there.
    pub fn manifest(&self) -> &str {
        &self.manifest
    }

    /// The node types another workflow performs, in the order the manifest
    /// lists them.
    pub fn invoked(&self) -> &[Invoked] {
        &self.invoked
    }

    /// The workflow performing `node_type`, or `None` when none performs it.
    pub fn invoking(&self, node_type: &str) -> Option<&Invoked> {
        self.invoked
            .iter()
            .find(|invoked| invoked.node_type == node_type)
    }

    /// Where each node type another workflow performs is among the definition's node types, and
    /// where among those performed so; one no document declares left out.
    fn invoking_types(&self) -> Vec<(usize, usize)> {
        let declared = &self.definition.node_types;
        self.invoked
            .iter()
            .enumerate()
            .filter_map(|(at, invoked)| {
                let named = |declared: &NodeType| declared.name == invoked.node_type;
                declared
                    .iter()
                    .position(named)
                    .map(|declared| (declared, at))
            })
            .collect()
    }

    /// The workflow, carrying every node type the node type documents declare; one another
    /// workflow performs reads the globals that workflow needs beside those its document lists.
    pub fn definition(&self) -> &WorkflowDefinition {
        &self.definition
    }

    /// The scripts, in the order the manifest lists them.
    pub fn scripts(&self) -> &[Script] {
        &self.scripts
    }

    /// The modules, in the order the manifest lists them.
    pub fn modules(&self) -> &[Module] {
        &self.modules
    }

    /// The node types a person performs, in the order the manifest lists them.
    pub fn persons(&self) -> &[String] {
        &self.persons
    }

    /// The sections its workflow document declares, and the section each instance names, read
    /// apart from the definition a run follows.
    pub fn sections(&self) -> &Sections {
        &self.sections
    }

    /// The node types a tool performs, each with its action, in the order the
    /// manifest lists them.
    pub fn tools(&self) -> &[Tool] {
        &self.tools
    }

    /// The endings `node_type` declares, none for one no document declares.
    pub(crate) fn endings_of(&self, node_type: &str) -> &[String] {
        self.definition
            .node_types
            .iter()
            .find(|declared| declared.name == node_type)
            .map_or(&[], |declared| declared.endings.as_slice())
    }

    /// The tool performing `node_type`, or `None` when no tool performs it.
    pub fn tool(&self, node_type: &str) -> Option<&Tool> {
        self.tools.iter().find(|tool| tool.node_type == node_type)
    }

    /// The run's step budget, or `None` when the manifest gives none.
    pub fn budget(&self) -> Option<usize> {
        self.budget
    }

    /// The limits each activation's script runs under.
    pub fn limits(&self) -> Limits {
        self.limits
    }

    /// What performs each node type: its script, named by the file it came
    /// from, or a person. A tool's node type, and one a workflow performs, is
    /// given as a person's: the scripted run hands each of its steps back. The
    /// modules come with them, each under its name and named by its file.
    // @A tool's steps handed back as a person's,IMPL_PROJECT_TOOLS_AS_PERSONS,impl,[CREQ_PROJECT_READS_TOOLS, CREQ_PROJECT_READS_MODULES, CREQ_PROJECT_READS_WORKFLOWS],[DEC_TOOL_PERFORMED_BY_THE_RUNNER, DEC_MODULES_IN_THE_MANIFEST, DEC_WORKFLOW_PERFORMED_BY_THE_RUNNER]
    pub fn behaviours(&self) -> Behaviours {
        let scripted = self
            .scripts
            .iter()
            .fold(Behaviours::new(), |behaviours, script| {
                behaviours.define(&script.node_type, &script.file, &script.text)
            });
        let scripted = self.modules.iter().fold(scripted, |behaviours, module| {
            behaviours.module(&module.name, &module.file, &module.text)
        });
        self.persons
            .iter()
            .chain(self.tools.iter().map(|tool| &tool.node_type))
            .chain(self.invoked.iter().map(|invoked| &invoked.node_type))
            .fold(scripted, |behaviours, node_type| {
                behaviours.person(node_type)
            })
    }
}

/// One node type another workflow performs: the node type, that workflow's
/// manifest, and the instance and parameter of that workflow each of the
/// node type's parameters fills.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Invoked {
    /// The node type it performs.
    pub node_type: String,
    /// The invoked workflow's manifest, as the naming manifest writes its path.
    pub manifest: String,
    /// Where it is named.
    named: Place,
    /// Its path joined to the naming manifest's directory, which the files it
    /// names are read beside.
    given: PathBuf,
    /// The file it resolves to, which every manifest naming it shares.
    path: PathBuf,
    /// What the entry says of the node type's parameters: each it names, the instance and the
    /// parameter it fills, joined by a dot, and where that is said.
    said: Vec<(String, String, Place)>,
    /// For each parameter of the node type, in the order it declares them: the parameter, then the
    /// instance of the invoked workflow it fills and which of that instance's parameters.
    fills: Vec<(String, String, String)>,
}

impl Invoked {
    /// For each parameter of the node type, in the order it declares them: the parameter, the
    /// instance of the invoked workflow it fills, and which of that instance's parameters.
    pub fn fills(&self) -> &[(String, String, String)] {
        &self.fills
    }

    /// The file its manifest resolves to, which every manifest naming it shares.
    pub fn path(&self) -> &Path {
        &self.path
    }
}

/// Every project one manifest reaches: the one it describes, and each one a
/// workflows table names, of it or of a manifest it reaches, read once each.
#[derive(Clone, Debug)]
pub struct Projects {
    root: PathBuf,
    read: BTreeMap<PathBuf, Project>,
}

impl Projects {
    /// The project of the manifest read first.
    pub fn root(&self) -> &Project {
        &self.read[&self.root]
    }

    /// The project of the workflow `invoked` names.
    pub fn of(&self, invoked: &Invoked) -> &Project {
        &self.read[&invoked.path]
    }

    /// The folder of the manifest read first, every link and `..` followed.
    pub fn folder(&self) -> &Path {
        self.root.parent().unwrap_or(Path::new(""))
    }

    /// The same projects, what each instance's model and script may call left without the node
    /// types of the tools `provided` says a run does not provide, and those withheld.
    pub fn offering(mut self, provided: impl Fn(&Tool) -> bool) -> Self {
        for project in self.read.values_mut() {
            let absent: Vec<String> = project
                .tools
                .iter()
                .filter(|tool| !provided(tool))
                .map(|tool| tool.node_type.clone())
                .collect();
            for instance in &mut project.definition.instances {
                for listed in [&mut instance.calls, &mut instance.uses] {
                    let (withheld, provided): (Vec<String>, Vec<String>) = std::mem::take(listed)
                        .into_iter()
                        .partition(|called| absent.contains(called));
                    *listed = provided;
                    instance.withheld.extend(withheld);
                }
            }
        }
        self
    }

    /// Every project: the one read first, then the others in the order of the
    /// files they resolve to.
    pub fn each(&self) -> impl Iterator<Item = &Project> {
        std::iter::once(self.root()).chain(
            self.read
                .iter()
                .filter(|(path, _)| **path != self.root)
                .map(|(_, project)| project),
        )
    }
}

/// How a node type a workflows table names does not match the workflow
/// performing it.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Mismatch {
    /// No node type document of the naming manifest declares it.
    Undeclared,
    /// A parameter names no instance of the invoked workflow.
    NoInstance {
        /// The parameter.
        parameter: String,
    },
    /// A parameter names an instance with none, or more than one, parameter
    /// nothing binds.
    NotOneUnbound {
        /// The parameter.
        parameter: String,
        /// The instance's parameters nothing binds.
        unbound: Vec<String>,
    },
    /// The entry says what a parameter fills that the node type does not declare.
    FillsUndeclared {
        /// The parameter, as the entry names it.
        parameter: String,
    },
    /// The entry says that a parameter fills what is no parameter the invoked workflow leaves to
    /// be filled.
    FillsNothing {
        /// The parameter.
        parameter: String,
        /// What it is said to fill, as the entry writes it.
        named: String,
        /// Whether that is a parameter a binding of the workflow fills.
        bound: bool,
    },
    /// What a parameter is said to fill names two parameters, a name holding a dot.
    FillsEither {
        /// The parameter.
        parameter: String,
        /// What it is said to fill, as the entry writes it.
        named: String,
    },
    /// The entry says of several parameters that they fill one.
    FilledTwice {
        /// The instance of the parameter filled.
        instance: String,
        /// That parameter.
        parameter: String,
        /// The parameters filling it, in the order the entry names them.
        by: Vec<String>,
    },
    /// A parameter the entry says nothing of names an instance whose every parameter nothing
    /// binds is filled by another.
    NothingLeft {
        /// The parameter.
        parameter: String,
    },
    /// A parameter is not of the type of the parameter it fills.
    ParameterType {
        /// The parameter.
        parameter: String,
        /// Its type.
        declared: String,
        /// The type of the parameter it fills.
        invoked: String,
    },
    /// A parameter of the invoked workflow nothing binds is filled by no
    /// parameter.
    Unfilled {
        /// Its instance.
        instance: String,
        /// The parameter.
        parameter: String,
    },
    /// The node type's output is not of the type of the invoked workflow's
    /// designated output.
    Output {
        /// The node type's output type, or `None` for a node type declaring
        /// none.
        declared: Option<String>,
        /// The designated output's type.
        invoked: String,
    },
    /// The node type's endings are not those the invoked workflow names.
    Endings {
        /// The node type's endings, in the order it declares them.
        declared: Vec<String>,
        /// The workflow's endings, in the order it names them.
        invoked: Vec<String>,
    },
    /// The node type lists a global the invoked workflow needs from nobody.
    GlobalNotNeeded {
        /// The global.
        global: String,
    },
    /// A parameter is named as a global the invoked workflow needs is.
    GlobalNamedAsParameter {
        /// The global.
        global: String,
    },
}

impl fmt::Display for Mismatch {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Undeclared => f.write_str("no node type document declares it"),
            Self::NoInstance { parameter } => {
                write!(
                    f,
                    "its parameter {parameter} names no instance of the workflow, and fills does not say what it fills"
                )
            }
            Self::NotOneUnbound { parameter, unbound } => {
                write!(
                    f,
                    "its parameter {parameter} names an instance with {} parameters nothing binds ({}), where it fills one",
                    unbound.len(),
                    unbound.join(", ")
                )?;
                match unbound.first() {
                    Some(first) => write!(
                        f,
                        "; say which under fills, as fills = {{ {parameter} = \"{parameter}.{first}\" }}"
                    ),
                    None => Ok(()),
                }
            }
            Self::FillsUndeclared { parameter } => write!(
                f,
                "fills says what its parameter {parameter} fills, and it declares none of that name"
            ),
            Self::FillsNothing {
                parameter,
                named,
                bound: true,
            } => write!(
                f,
                "its parameter {parameter} is said to fill {named}, which a binding of the workflow fills"
            ),
            Self::FillsNothing {
                parameter,
                named,
                bound: false,
            } => write!(
                f,
                "its parameter {parameter} is said to fill {named}, which is no parameter of the workflow; one is written as its instance, a dot and its name"
            ),
            Self::FillsEither { parameter, named } => write!(
                f,
                "its parameter {parameter} is said to fill {named}, which two parameters of the workflow are written as; name one of their instances otherwise"
            ),
            Self::FilledTwice {
                instance,
                parameter,
                by,
            } => write!(
                f,
                "its parameters {} are said to fill {instance}'s parameter {parameter}, which takes one",
                by.join(" and ")
            ),
            Self::NothingLeft { parameter } => write!(
                f,
                "its parameter {parameter} fills nothing: fills has others fill what the instance {parameter} takes"
            ),
            Self::ParameterType {
                parameter,
                declared,
                invoked,
            } => write!(
                f,
                "its parameter {parameter} is of the type {declared}, and the parameter it fills of {invoked}"
            ),
            Self::Unfilled {
                instance,
                parameter,
            } => write!(
                f,
                "no parameter of it fills {instance}'s parameter {parameter}, which nothing in the workflow binds"
            ),
            Self::Output { declared, invoked } => match declared {
                Some(declared) => write!(
                    f,
                    "its output is of the type {declared}, and the workflow's designated output of {invoked}"
                ),
                None => write!(
                    f,
                    "it declares no output, and the workflow's designated output is of the type {invoked}"
                ),
            },
            Self::Endings { declared, invoked } => {
                let ours = if declared.is_empty() {
                    "it declares no endings".to_owned()
                } else {
                    format!("it declares the endings '{}'", declared.join("', '"))
                };
                let theirs = if invoked.is_empty() {
                    "the workflow names none".to_owned()
                } else {
                    format!("the workflow ends at '{}'", invoked.join("', '"))
                };
                write!(f, "{ours}, and {theirs}")
            }
            Self::GlobalNotNeeded { global } => write!(
                f,
                "it lists the global {global}, which the workflow takes from no run invoking it"
            ),
            Self::GlobalNamedAsParameter { global } => write!(
                f,
                "its parameter {global} is named as the global {global} the workflow needs, and a step is given each input under its name; give the parameter another name and say under fills what it fills"
            ),
        }
    }
}

/// A node type a workflows table names, how it does not match its workflow,
/// and where it is named.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mismatched {
    /// Where the node type is named.
    pub place: Place,
    /// The node type.
    pub node_type: String,
    /// The invoked workflow's manifest, as the naming manifest writes it.
    pub manifest: String,
    /// How it does not match.
    pub mismatch: Mismatch,
}

impl fmt::Display for Mismatched {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}: {}, performed by the workflow {}: {}",
            self.place, self.node_type, self.manifest, self.mismatch
        )
    }
}

/// What two tools of one container cannot differ in, as a container is given it once.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Differing {
    /// The secrets they name.
    Secrets,
    /// Whether they ask for the network.
    Network,
    /// Whether they ask for a Docker engine.
    Docker,
}

/// One tool: the node type it performs, its action, the command it fixes if
/// any, the image it names, the container it runs in, and how it sees each
/// granted folder it names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tool {
    /// The node type it performs.
    pub node_type: String,
    /// What it does.
    pub action: Action,
    /// The command it runs in place of one given, or `None`.
    pub fixed: Option<Fixed>,
    /// The image it names, or `None` for the grants' image.
    pub image: Option<String>,
    /// The container it runs in, shared with every tool naming the same.
    pub container: String,
    /// Each granted folder it names by its name, with how it sees it; one it
    /// does not name it sees as granted.
    pub folders: BTreeMap<String, View>,
    /// The secrets it names, sorted and each once.
    pub secrets: Vec<String>,
    /// Whether it asks for the network.
    pub network: bool,
    /// Whether it asks for a Docker engine beside its container.
    pub docker: bool,
    /// The settings its command is handed, sorted and each once.
    pub settings: Vec<String>,
    /// The setting without whose text it is offered to no model, if it names one.
    pub when: Option<String>,
    /// Whether its command has to succeed, another exit status than 0 failing its step: as its
    /// entry says, or for the list it prints.
    pub must_succeed: bool,
    /// What separates the items of the list its command prints, or `None` for one printing none.
    pub list: Option<String>,
}

/// A run tool's command as its manifest entry fixes it, and the parameters
/// whose inputs it is handed as its arguments, in order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fixed {
    /// The command, as `sh -c` runs it.
    pub command: String,
    /// The parameters it is handed, `$1` first.
    pub arguments: Vec<String>,
}

/// The container a tool naming none runs in.
pub const SHARED_CONTAINER: &str = "tools";

/// One script: the node type it performs, its file as the manifest writes it,
/// and its text as the file holds it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Script {
    /// The node type it performs.
    pub node_type: String,
    /// Its file, as the manifest writes the path.
    pub file: String,
    /// Its text, byte for byte.
    pub text: String,
}

/// One module: the name a script requires it by, its file as the manifest
/// writes it, and its text as the file holds it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Module {
    /// The name a script requires it by.
    pub name: String,
    /// Its file, as the manifest writes the path.
    pub file: String,
    /// Its text, byte for byte.
    pub text: String,
}

/// Why a project cannot be read. Each fault names its file as the manifest
/// writes it, and the manifest as it was given.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ProjectFault {
    /// The manifest or a file it names cannot be read as text.
    File(FileFault),
    /// The manifest is not a manifest, and where.
    Manifest {
        /// Where in the manifest.
        place: Place,
        /// What is wrong there.
        fault: KeyFault,
    },
    /// A workflow or node type document cannot be read, as the topology reader
    /// refused it.
    Document(ReadFault),
    /// Node type documents declare one name more than once.
    RepeatedTypes(RepeatedTypes),
    /// The manifest names a tool with an action there is none of.
    Action {
        /// Where the tool's node type is named.
        place: Place,
        /// The node type.
        node_type: String,
        /// The action, as the manifest names it.
        action: String,
    },
    /// The manifest gives a tool an image named by neither a digest nor an
    /// image id.
    Image {
        /// Where the image is named.
        place: Place,
        /// The tool's node type.
        node_type: String,
        /// The image, as the manifest names it.
        image: String,
    },
    /// The manifest gives a tool a container name that is not lower-case
    /// letters, digits, `_`, `.` and `-`, beginning with a letter or a digit.
    Container {
        /// Where the container is named.
        place: Place,
        /// The tool's node type.
        node_type: String,
        /// The container, as the manifest names it.
        container: String,
    },
    /// The manifest gives two tools one container and different images.
    TwoImages {
        /// Where the second tool's node type is named.
        place: Place,
        /// The second tool's node type.
        node_type: String,
        /// The first tool's node type.
        first: String,
        /// The container they share.
        container: String,
    },
    /// The manifest gives a tool's folder a view there is none of.
    View {
        /// Where the view is named.
        place: Place,
        /// The tool's node type.
        node_type: String,
        /// The folder.
        folder: String,
        /// The view, as the manifest names it.
        view: String,
    },
    /// The manifest fixes a command for a tool whose action is not run.
    CommandNotRun {
        /// Where the command is written.
        place: Place,
        /// The tool's node type.
        node_type: String,
        /// Its action.
        action: Action,
    },
    /// The manifest names a tool's arguments and fixes no command for them.
    ArgumentsWithoutCommand {
        /// Where the arguments are written.
        place: Place,
        /// The tool's node type.
        node_type: String,
    },
    /// The manifest gives two tools one container and different views of the
    /// granted folders.
    TwoViews {
        /// Where the second tool's node type is named.
        place: Place,
        /// The second tool's node type.
        node_type: String,
        /// The first tool's node type.
        first: String,
        /// The container they share.
        container: String,
    },
    /// Two tools of one container name different secrets or differ in asking
    /// for the network or for a Docker engine.
    TwoReaches {
        /// Where the second tool's node type is named.
        place: Place,
        /// The second tool's node type.
        node_type: String,
        /// The first tool's node type.
        first: String,
        /// The container they share.
        container: String,
        /// What they differ in.
        differing: Differing,
    },
    /// The manifest names one node type as performed in two ways.
    PerformedTwice {
        /// Where the node type is named the second way.
        place: Place,
        /// The node type.
        node_type: String,
        /// What it is named as performed by first: a script, a person or a
        /// tool.
        first: &'static str,
        /// What it is named as performed by second.
        second: &'static str,
    },
    /// The manifest or its node type says of a tool's step what no run could make it come to.
    ToolResult {
        /// Where it is said, or where the tool is named for what its node type says.
        place: Place,
        /// The tool's node type.
        node_type: String,
        /// What is said.
        fault: ResultFault,
    },
    /// A node type the manifest names as performed by a person declares endings.
    PersonWithEndings {
        /// Where it is named as performed by a person.
        place: Place,
        /// The node type.
        node_type: String,
    },
    /// An instance's script is to call a node type the manifest names as performed by a person.
    PersonUsed {
        /// Where it is named as performed by a person.
        place: Place,
        /// The node type.
        node_type: String,
        /// The instance.
        instance: String,
    },
    /// Node types the manifest names under workflows do not match the
    /// workflows performing them: every mismatch.
    Mismatched(Vec<Mismatched>),
    /// A workflow a workflows table names cannot be read, or is refused.
    Invoked {
        /// Its manifest, as it was named.
        manifest: String,
        /// Why.
        fault: Box<ProjectFault>,
    },
}

/// What a tool's entry or its node type says of its step that no run could make it come to.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ResultFault {
    /// Its command has to succeed, and it fixes none.
    SucceedsWithoutCommand,
    /// Its command has to succeed, and its node type declares endings.
    SucceedsBesideEndings,
    /// It prints a list, and it fixes no command.
    ListWithoutCommand,
    /// It prints a list, and its node type declares endings.
    ListBesideEndings,
    /// It prints a list, and its entry says its command need not succeed.
    ListNeedNotSucceed,
    /// Its node type declares endings, and it fixes no command.
    EndingsWithoutCommand,
    /// Its node type declares this many endings, where an exit status is one of two.
    NotTwoEndings(usize),
}

impl fmt::Display for ResultFault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::SucceedsWithoutCommand => f.write_str(
                "has to succeed and fixes no command; what an exit status means is known only of a command the manifest fixes",
            ),
            Self::SucceedsBesideEndings => f.write_str(
                "has to succeed, and its node type declares endings, of which it could then reach the first alone; leave out one of the two",
            ),
            Self::ListWithoutCommand => f.write_str(
                "prints a list and fixes no command; what a command prints is known only of one the manifest fixes",
            ),
            Self::ListBesideEndings => f.write_str(
                "prints a list, and its node type declares endings, of which it could reach the first alone, as a list is there only where its command succeeds; leave out one of the two",
            ),
            Self::ListNeedNotSucceed => f.write_str(
                "prints a list, which is there only where its command succeeds, and its entry says must_succeed = false; leave that out",
            ),
            Self::EndingsWithoutCommand => f.write_str(
                "reaches none of the endings its node type declares; only a run tool whose command the manifest fixes ends by its exit status",
            ),
            Self::NotTwoEndings(declared) => write!(
                f,
                "ends by its command's exit status, at one ending for 0 and at another for any other, and its node type declares {declared}; declare two"
            ),
        }
    }
}

impl fmt::Display for ProjectFault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::File(fault) => fault.fmt(f),
            Self::Manifest { place, fault } => write!(f, "{place}: {fault}"),
            Self::Document(fault) => fault.fmt(f),
            Self::RepeatedTypes(repeated) => repeated.fmt(f),
            Self::Action {
                place,
                node_type,
                action,
            } => write!(
                f,
                "{place}: the tool {node_type} names {action}, which is not an action; the actions are read, write and run"
            ),
            Self::Image {
                place,
                node_type,
                image,
            } => write!(
                f,
                "{place}: the tool {node_type} names the image {image}, which is named by neither a digest nor an image id"
            ),
            Self::Container {
                place,
                node_type,
                container,
            } => write!(
                f,
                "{place}: the tool {node_type} names the container {container:?}; a container name is lower-case letters, digits, _, . and -, beginning with a letter or a digit"
            ),
            Self::TwoImages {
                place,
                node_type,
                first,
                container,
            } => write!(
                f,
                "{place}: the tool {node_type} runs in the container {container} with another image than the tool {first}; a container has one image, so name a container of its own for it"
            ),
            Self::View {
                place,
                node_type,
                folder,
                view,
            } => write!(
                f,
                "{place}: the tool {node_type} gives the folder {folder} the view {view:?}, which is none; the views a tool may give a granted folder are \"read-only\" and \"copy\""
            ),
            Self::CommandNotRun {
                place,
                node_type,
                action,
            } => write!(
                f,
                "{place}: the tool {node_type} fixes a command but would {action}; only a run tool runs a command"
            ),
            Self::ArgumentsWithoutCommand { place, node_type } => write!(
                f,
                "{place}: the tool {node_type} names arguments but fixes no command to hand them to"
            ),
            Self::TwoViews {
                place,
                node_type,
                first,
                container,
            } => write!(
                f,
                "{place}: the tool {node_type} runs in the container {container} seeing the granted folders otherwise than the tool {first}; a container sees them one way, so name a container of its own for it"
            ),
            Self::TwoReaches {
                place,
                node_type,
                first,
                container,
                differing,
            } => write!(
                f,
                "{place}: the tool {node_type} runs in the container {container} {} the tool {first}; a container is given its secrets, its network and its Docker engine once for all its tools, so name a container of its own for it",
                match differing {
                    Differing::Secrets => "naming other secrets than",
                    Differing::Network => "asking for the network otherwise than",
                    Differing::Docker => "asking for a Docker engine otherwise than",
                }
            ),
            Self::PerformedTwice {
                place,
                node_type,
                first,
                second,
            } => write!(
                f,
                "{place}: {node_type} is named as performed by {first} and by {second}; a node type is performed one way"
            ),
            Self::ToolResult {
                place,
                node_type,
                fault,
            } => write!(f, "{place}: the tool {node_type} {fault}"),
            Self::PersonWithEndings { place, node_type } => write!(
                f,
                "{place}: {node_type} is named as performed by a person and declares endings, and a person's answer names no ending"
            ),
            Self::PersonUsed {
                place,
                node_type,
                instance,
            } => write!(
                f,
                "{place}: {node_type} is named as performed by a person, and the script of {instance} uses it; a script waits for no person, so give the person a step of the workflow's own"
            ),
            Self::Mismatched(mismatched) => {
                let each: Vec<String> = mismatched.iter().map(ToString::to_string).collect();
                f.write_str(&each.join("; "))
            }
            Self::Invoked { manifest, fault } => {
                write!(f, "in the workflow {manifest}: {fault}")
            }
        }
    }
}

impl std::error::Error for ProjectFault {}

/// The project the manifest at `manifest` describes, or the first fault met
/// reading it: the manifest, then the node type documents, the workflow
/// document, the scripts and the modules, each in the order the manifest names
/// them.
///
/// Every manifest a workflows table reaches is read as well, and refused as
/// this one is, wrapped in the workflow it is; the project of this one alone
/// is given back. [`read_projects`] gives every one.
pub fn read_project(manifest: &Path) -> Result<Project, ProjectFault> {
    let mut projects = read_projects(manifest)?;
    let root = projects.root.clone();
    Ok(projects
        .read
        .remove(&root)
        .expect("the manifest read first is among those read"))
}

/// Every project the manifest at `manifest` reaches, or the first fault met:
/// the manifest read as [`read_project`] reads it, then each manifest a
/// workflows table of a manifest read names, once each by the file it
/// resolves to, its faults wrapped in the workflow it is; then every node type
/// a workflows table names checked against the workflow performing it, and
/// the manifest refused with every mismatch it has.
// @Every manifest a workflows table reaches read once and each invocation matched,IMPL_PROJECT_READ_WORKFLOWS,impl,[CREQ_PROJECT_READS_WORKFLOWS, CREQ_PROJECT_REFUSES_MISMATCHED_INVOCATION, CREQ_PROJECT_REFUSES_UNREADABLE],[DEC_INVOKED_NAMED_IN_THE_MANIFEST, DEC_FILLS_SAID_WHERE_NAMES_DO_NOT]
pub fn read_projects(manifest: &Path) -> Result<Projects, ProjectFault> {
    let named = manifest.display().to_string();
    let root = resolved(manifest, &named).map_err(ProjectFault::File)?;
    let mut read: BTreeMap<PathBuf, Project> = BTreeMap::new();
    let mut waiting = vec![(root.clone(), manifest.to_path_buf(), named)];
    while let Some((path, given, named)) = waiting.pop() {
        if read.contains_key(&path) {
            continue;
        }
        let within = |fault: ProjectFault| {
            if path == root {
                fault
            } else {
                ProjectFault::Invoked {
                    manifest: named.clone(),
                    fault: Box::new(fault),
                }
            }
        };
        let project = read_one(&given, &named).map_err(within)?;
        let directory = Path::new(&named).parent().unwrap_or(Path::new(""));
        for invoked in project.invoked.iter().rev() {
            let named = directory.join(&invoked.manifest).display().to_string();
            waiting.push((invoked.path.clone(), invoked.given.clone(), named));
        }
        read.insert(path, project);
    }

    let needed = globals_handed_on(&mut read);
    let mut fills = Vec::new();
    for (path, project) in &read {
        let mut mismatched = Vec::new();
        for (index, invoked) in project.invoked.iter().enumerate() {
            match matched(
                project.definition(),
                invoked,
                read[&invoked.path].definition(),
                &needed[&invoked.path],
            ) {
                Ok(filled) => fills.push((path.clone(), index, filled)),
                Err(mismatches) => {
                    mismatched.extend(mismatches.into_iter().map(|mismatch| Mismatched {
                        place: invoked.place_of(&mismatch).clone(),
                        node_type: invoked.node_type.clone(),
                        manifest: invoked.manifest.clone(),
                        mismatch,
                    }));
                }
            }
        }
        if !mismatched.is_empty() {
            let fault = ProjectFault::Mismatched(mismatched);
            return Err(if *path == root {
                fault
            } else {
                ProjectFault::Invoked {
                    manifest: project.manifest.clone(),
                    fault: Box::new(fault),
                }
            });
        }
    }
    for (path, index, filled) in fills {
        if let Some(project) = read.get_mut(&path) {
            project.invoked[index].fills = filled;
        }
    }
    Ok(Projects { root, read })
}

/// The globals each invoked workflow of `read` needs from the run invoking it, by name; each node
/// type invoking one left reading, after those its document lists, every other so needed.
// @What an invoked workflow needs read by the node type invoking it,IMPL_PROJECT_GLOBALS_HANDED_ON,impl,[CREQ_PROJECT_HANDS_ON_GLOBALS],[DEC_GLOBAL_HANDED_ON_BY_THE_INVOKING_RUN]
fn globals_handed_on(read: &mut BTreeMap<PathBuf, Project>) -> BTreeMap<PathBuf, Vec<ContextType>> {
    let mut listed = Vec::new();
    for (path, project) in read.iter_mut() {
        for (declared, _) in project.invoking_types() {
            let globals = std::mem::take(&mut project.definition.node_types[declared].globals);
            listed.push((path.clone(), declared, globals));
        }
    }
    let mut needed: BTreeMap<PathBuf, Vec<ContextType>> = BTreeMap::new();
    loop {
        let mut now = BTreeMap::new();
        for invoked in read.values().flat_map(|project| &project.invoked) {
            if !now.contains_key(&invoked.path) {
                let of = read[&invoked.path].definition.globals_needed();
                let mut of: Vec<ContextType> =
                    of.into_iter().map(|read| read.context_type).collect();
                of.sort_by(|a, b| a.as_str().cmp(b.as_str()));
                now.insert(invoked.path.clone(), of);
            }
        }
        if now == needed {
            break;
        }
        needed = now;
        for project in read.values_mut() {
            for (declared, invoked) in project.invoking_types() {
                let globals = needed[&project.invoked[invoked].path].clone();
                project.definition.node_types[declared].globals = globals;
            }
        }
    }
    for (path, declared, globals) in listed {
        if let Some(project) = read.get_mut(&path) {
            let handed = &mut project.definition.node_types[declared].globals;
            handed.retain(|global| !globals.contains(global));
            handed.splice(0..0, globals);
        }
    }
    needed
}

impl Invoked {
    /// Where `mismatch` is written: in the entry's `fills` for what that says, and otherwise where
    /// the node type is named.
    fn place_of(&self, mismatch: &Mismatch) -> &Place {
        let of = match mismatch {
            Mismatch::FillsUndeclared { parameter }
            | Mismatch::FillsNothing { parameter, .. }
            | Mismatch::FillsEither { parameter, .. }
            | Mismatch::ParameterType { parameter, .. } => Some(parameter),
            Mismatch::FilledTwice { by, .. } => by.last(),
            _ => None,
        };
        let said = self.said.iter().find(|(said, _, _)| Some(said) == of);
        said.map_or(&self.named, |(_, _, place)| place)
    }
}

/// The instance and the parameter of `workflow` that `said` has each parameter fill, of those
/// `unbound`, for each it finds one for, and what is wrong with the others.
// @What a manifest says a parameter fills found in the invoked workflow,IMPL_PROJECT_FILLS_FOUND,impl,[CREQ_PROJECT_REFUSES_FILLS],[DEC_FILLS_SAID_WHERE_NAMES_DO_NOT]
fn said_to_fill<'w>(
    said: &[(String, String, Place)],
    declared: &NodeType,
    workflow: &WorkflowDefinition,
    unbound: &'w [(String, String, ContextType)],
    mismatches: &mut Vec<Mismatch>,
) -> Vec<(String, &'w (String, String, ContextType))> {
    let mut found: Vec<(String, &(String, String, ContextType))> = Vec::new();
    for (parameter, named, _) in said {
        let parameter = parameter.clone();
        if !declared.required.iter().any(|own| own.name == parameter) {
            mismatches.push(Mismatch::FillsUndeclared { parameter });
            continue;
        }
        let written = |instance: &str, its: &str| format!("{instance}.{its}") == *named;
        let mut every = unbound.iter().filter(|(at, its, _)| written(at, its));
        match (every.next(), every.next()) {
            (Some(one), None) => found.push((parameter, one)),
            (Some(_), Some(_)) => mismatches.push(Mismatch::FillsEither {
                parameter,
                named: named.clone(),
            }),
            (None, _) => {
                let bound = workflow.instances.iter().any(|instance| {
                    let mut bindings = instance.bindings.iter().filter(|own| !own.argument);
                    bindings.any(|binding| written(&instance.name, &binding.parameter))
                });
                mismatches.push(Mismatch::FillsNothing {
                    parameter,
                    named: named.clone(),
                    bound,
                });
            }
        }
    }
    for (at, (_, filled)) in found.iter().enumerate() {
        let same = |(_, other): &&(String, &(String, String, ContextType))| other == filled;
        let by: Vec<String> = found
            .iter()
            .filter(same)
            .map(|(by, _)| by.clone())
            .collect();
        if by.len() > 1 && !found[..at].iter().any(|earlier| same(&earlier)) {
            mismatches.push(Mismatch::FilledTwice {
                instance: filled.0.clone(),
                parameter: filled.1.clone(),
                by,
            });
        }
    }
    found
}

/// The file `path` resolves to, every link and `..` followed, or why not,
/// naming it `named`.
fn resolved(path: &Path, named: &str) -> Result<PathBuf, FileFault> {
    std::fs::canonicalize(path).map_err(|error| FileFault::Unreadable {
        file: named.to_owned(),
        message: error.to_string(),
    })
}

/// For each parameter of the node type `invoked` names, in the order `invoking` declares them, the
/// instance of `workflow` and its parameter it fills: as its entry says, or the one left unfilled on
/// the instance named as it; or every way they do not match, `needed` globals among them.
fn matched(
    invoking: &WorkflowDefinition,
    invoked: &Invoked,
    workflow: &WorkflowDefinition,
    needed: &[ContextType],
) -> Result<Vec<(String, String, String)>, Vec<Mismatch>> {
    let Some(declared) = invoking
        .node_types
        .iter()
        .find(|node_type| node_type.name == invoked.node_type)
    else {
        return Err(vec![Mismatch::Undeclared]);
    };
    let unbound = unbound(workflow);
    let mut mismatches = Vec::new();
    let said = said_to_fill(&invoked.said, declared, workflow, &unbound, &mut mismatches);
    let speaks_of = |parameter: &str| invoked.said.iter().any(|(said, _, _)| said == parameter);
    let left_on = |instance: &str| -> Vec<&(String, String, ContextType)> {
        let of = unbound.iter().filter(|(at, _, _)| at == instance);
        of.filter(|left| !said.iter().any(|(_, filled)| filled == left))
            .collect()
    };

    let mut fills = Vec::new();
    for parameter in &declared.required {
        if speaks_of(&parameter.name) {
            if let Some((_, filled)) = said.iter().find(|(said, _)| *said == parameter.name) {
                fill(parameter, filled, &mut fills, &mut mismatches);
            }
            continue;
        }
        if !workflow
            .instances
            .iter()
            .any(|instance| instance.name == parameter.name)
        {
            mismatches.push(Mismatch::NoInstance {
                parameter: parameter.name.clone(),
            });
            continue;
        }
        match left_on(&parameter.name).as_slice() {
            [filled] => fill(parameter, filled, &mut fills, &mut mismatches),
            [] if said.iter().any(|(_, filled)| filled.0 == parameter.name) => {
                mismatches.push(Mismatch::NothingLeft {
                    parameter: parameter.name.clone(),
                });
            }
            others => mismatches.push(Mismatch::NotOneUnbound {
                parameter: parameter.name.clone(),
                unbound: others.iter().map(|(_, at, _)| at.clone()).collect(),
            }),
        }
    }
    for left in &unbound {
        let (instance, parameter, _) = left;
        let named_as_it = |own: &Parameter| own.name == *instance && !speaks_of(&own.name);
        let filled = said.iter().any(|(_, filled)| *filled == left);
        if !filled && !declared.required.iter().any(named_as_it) {
            mismatches.push(Mismatch::Unfilled {
                instance: instance.clone(),
                parameter: parameter.clone(),
            });
        }
    }
    // @Each ending's output held to the invoking node type's as the one output is,IMPL_PROJECT_ENDINGS_OUTPUT,impl,[CREQ_PROJECT_REFUSES_MISMATCHED_INVOCATION],[DEC_SIGNATURE_WITH_ENDINGS, DEC_WORKFLOW_ENDS_ON_A_BRANCH]
    let ends: Vec<(&String, Option<&String>)> = match workflow.designated_outputs.as_slice() {
        [designated] => vec![(designated, None)],
        _ => workflow
            .endings
            .iter()
            .map(|ending| {
                let on = ending.branch.as_ref().map(|on| &on.input);
                (&ending.instance, on.or(ending.input.as_ref()))
            })
            .collect(),
    };
    for (designated, input) in ends {
        let node_type = workflow
            .instances
            .iter()
            .find(|instance| instance.name == *designated)
            .and_then(|instance| {
                workflow
                    .node_types
                    .iter()
                    .find(|node_type| node_type.name == instance.node_type)
            });
        let made = node_type.and_then(|node_type| match input {
            Some(input) => {
                let given = node_type.required.iter().find(|own| own.name == *input);
                given.map(|parameter| &parameter.context_type)
            }
            None => node_type.output(),
        });
        if let Some(made) = made.filter(|made| declared.output() != Some(*made)) {
            mismatches.push(Mismatch::Output {
                declared: declared.output().map(|output| output.as_str().to_owned()),
                invoked: made.as_str().to_owned(),
            });
        }
    }
    // @An invoking node type's endings held to its workflow's,IMPL_PROJECT_ENDINGS_HELD,impl,[CREQ_PROJECT_REFUSES_MISMATCHED_INVOCATION],[DEC_ENDING_A_BRANCH_OF_ITS_INSTANCE]
    let invoked_endings: Vec<String> = workflow
        .endings
        .iter()
        .map(|ending| ending.name.clone())
        .collect();
    let mut ours: Vec<&String> = declared.endings.iter().collect();
    let mut theirs: Vec<&String> = invoked_endings.iter().collect();
    ours.sort();
    theirs.sort();
    if ours != theirs {
        mismatches.push(Mismatch::Endings {
            declared: declared.endings.clone(),
            invoked: invoked_endings,
        });
    }
    // @An invoking node type's globals held to what its workflow needs,IMPL_PROJECT_GLOBALS_HELD,impl,[CREQ_PROJECT_REFUSES_MISMATCHED_GLOBALS],[DEC_GLOBAL_HANDED_ON_BY_THE_INVOKING_RUN, DEC_GLOBAL_GIVEN_AS_AN_INPUT]
    for global in &declared.globals {
        if !needed.contains(global) {
            mismatches.push(Mismatch::GlobalNotNeeded {
                global: global.as_str().to_owned(),
            });
        }
    }
    for global in needed {
        let shares = |parameter: &Parameter| parameter.name == global.as_str();
        if declared.required.iter().any(shares) {
            mismatches.push(Mismatch::GlobalNamedAsParameter {
                global: global.as_str().to_owned(),
            });
        }
    }
    if mismatches.is_empty() {
        Ok(fills)
    } else {
        Err(mismatches)
    }
}

/// `parameter` filling `filled`, an instance's parameter and its type, added to `fills`, and to
/// `mismatches` where the two are of different types.
fn fill(
    parameter: &Parameter,
    (instance, filled, context_type): &(String, String, ContextType),
    fills: &mut Vec<(String, String, String)>,
    mismatches: &mut Vec<Mismatch>,
) {
    if *context_type != parameter.context_type {
        mismatches.push(Mismatch::ParameterType {
            parameter: parameter.name.clone(),
            declared: parameter.context_type.as_str().to_owned(),
            invoked: context_type.as_str().to_owned(),
        });
    }
    fills.push((parameter.name.clone(), instance.clone(), filled.clone()));
}

/// Every parameter of `workflow`'s instances that no binding fills: the
/// instance, the parameter and its type, in the order of the instances and of
/// each node type's parameters.
fn unbound(workflow: &WorkflowDefinition) -> Vec<(String, String, ContextType)> {
    let mut unbound = Vec::new();
    for instance in &workflow.instances {
        let Some(declared) = workflow
            .node_types
            .iter()
            .find(|node_type| node_type.name == instance.node_type)
        else {
            continue;
        };
        for parameter in &declared.required {
            if instance.wired(&parameter.name).is_none() {
                unbound.push((
                    instance.name.clone(),
                    parameter.name.clone(),
                    parameter.context_type.clone(),
                ));
            }
        }
    }
    unbound
}

/// The project the manifest at `manifest` describes alone, named `named`,
/// every file it names read beside `manifest` as given, and the manifests its
/// workflows table names resolved and not read.
fn read_one(manifest: &Path, named: &str) -> Result<Project, ProjectFault> {
    let text = read_text(manifest, named).map_err(ProjectFault::File)?;
    let written = Manifest::read(named, &text)
        .map_err(|(place, fault)| ProjectFault::Manifest { place, fault })?;
    let tools = tools(&written)?;
    let directory = manifest.parent().unwrap_or(Path::new(""));
    let beside = |file: &str| read_text(&directory.join(file), file).map_err(ProjectFault::File);
    let invoked = written
        .workflows
        .iter()
        .map(|entry| {
            let given = directory.join(&entry.manifest);
            Ok(Invoked {
                node_type: entry.node_type.clone(),
                manifest: entry.manifest.clone(),
                named: entry.named.clone(),
                path: resolved(&given, &entry.manifest).map_err(ProjectFault::File)?,
                given,
                said: entry.said.clone(),
                fills: Vec::new(),
            })
        })
        .collect::<Result<Vec<_>, ProjectFault>>()?;

    let mut documents = Vec::new();
    for file in &written.types {
        let text = beside(file)?;
        documents.push(read_node_types(file, &text).map_err(ProjectFault::Document)?);
    }
    let catalogue = TypeCatalogue::gather(documents).map_err(ProjectFault::RepeatedTypes)?;
    let text = beside(&written.workflow)?;
    let (definition, _) =
        read_workflow(&written.workflow, &text, &catalogue).map_err(ProjectFault::Document)?;
    let sections = read_sections(&written.workflow, &text).map_err(ProjectFault::Document)?;
    results(&written, &tools, &definition)?;
    // @A person's step with endings refused,IMPL_PROJECT_PERSON_ENDINGS,impl,[CREQ_PROJECT_REFUSES_PERSON_ENDINGS],[DEC_ENDING_A_BRANCH_OF_ITS_INSTANCE]
    if let Some((node_type, place)) = written.named_persons.iter().find(|(node_type, _)| {
        definition
            .node_types
            .iter()
            .any(|declared| declared.name == *node_type && !declared.endings.is_empty())
    }) {
        return Err(ProjectFault::PersonWithEndings {
            place: place.clone(),
            node_type: node_type.clone(),
        });
    }
    // @A person called by a script refused,IMPL_PROJECT_PERSON_USED,impl,[CREQ_PROJECT_REFUSES_PERSON_USED],[DEC_USES_APART_FROM_CALLS]
    for (node_type, place) in &written.named_persons {
        let using = definition
            .instances
            .iter()
            .find(|instance| instance.uses.contains(node_type));
        if let Some(instance) = using {
            return Err(ProjectFault::PersonUsed {
                place: place.clone(),
                node_type: node_type.clone(),
                instance: instance.name.clone(),
            });
        }
    }
    let scripts = written
        .scripts
        .into_iter()
        .map(|(node_type, file)| {
            let text = beside(&file)?;
            Ok(Script {
                node_type,
                file,
                text,
            })
        })
        .collect::<Result<_, ProjectFault>>()?;
    let modules = written
        .modules
        .into_iter()
        .map(|(name, file)| {
            let text = beside(&file)?;
            Ok(Module { name, file, text })
        })
        .collect::<Result<_, ProjectFault>>()?;

    Ok(Project {
        manifest: named.to_owned(),
        definition,
        scripts,
        modules,
        persons: written.persons,
        tools,
        invoked,
        budget: written.budget,
        limits: written.limits,
        sections,
    })
}

/// Each tool the manifest names, or the first refused: a node type named as
/// performed by more than one of a script, a person and a tool, then a tool
/// naming an action there is none of or fixing a command it cannot have.
// @Each node type performed one way and each tool by an action,IMPL_PROJECT_TOOLS,impl,[CREQ_PROJECT_READS_TOOLS, CREQ_PROJECT_REFUSES_TOOL_FAULTS],[DEC_TOOLS_NAMED_IN_THE_MANIFEST, DEC_THREE_TOOL_ACTIONS]
fn tools(manifest: &Manifest) -> Result<Vec<Tool>, ProjectFault> {
    let mut performed: Vec<(&str, &'static str)> = Vec::new();
    let named = manifest
        .named_scripts
        .iter()
        .map(|(node_type, place)| (node_type, place, "a script"))
        .chain(
            manifest
                .named_persons
                .iter()
                .map(|(node_type, place)| (node_type, place, "a person")),
        )
        .chain(
            manifest
                .tools
                .iter()
                .map(|tool| (&tool.node_type, &tool.named, "a tool")),
        )
        .chain(
            manifest
                .workflows
                .iter()
                .map(|entry| (&entry.node_type, &entry.named, "a workflow")),
        );
    for (node_type, place, way) in named {
        match performed
            .iter()
            .find(|(named, _)| *named == node_type.as_str())
        {
            Some((_, first)) if *first != way => {
                return Err(ProjectFault::PerformedTwice {
                    place: place.clone(),
                    node_type: node_type.clone(),
                    first,
                    second: way,
                });
            }
            Some(_) => {}
            None => performed.push((node_type, way)),
        }
    }

    let tools = manifest
        .tools
        .iter()
        .map(|written| {
            let action = Action::named(&written.action).ok_or_else(|| ProjectFault::Action {
                place: written.named.clone(),
                node_type: written.node_type.clone(),
                action: written.action.clone(),
            })?;
            let fixed = fixed(written, action)?;
            let mut folders = BTreeMap::new();
            for (folder, view, place) in &written.folders {
                let named = View::named(view).ok_or_else(|| ProjectFault::View {
                    place: place.clone(),
                    node_type: written.node_type.clone(),
                    folder: folder.clone(),
                    view: view.clone(),
                })?;
                folders.insert(folder.clone(), named);
            }
            let mut secrets = written.secrets.clone();
            secrets.sort();
            secrets.dedup();
            let mut settings = written.settings.clone();
            settings.sort();
            settings.dedup();
            Ok(Tool {
                node_type: written.node_type.clone(),
                action,
                fixed,
                image: written.image.as_ref().map(|(image, _)| image.clone()),
                container: written
                    .container
                    .as_ref()
                    .map_or(SHARED_CONTAINER, |(container, _)| container)
                    .to_owned(),
                folders,
                secrets,
                network: written.network,
                docker: written.docker,
                settings,
                when: written.when.clone(),
                must_succeed: written.list.is_some()
                    || written.must_succeed.as_ref().is_some_and(|(must, _)| *must),
                list: written
                    .list
                    .as_ref()
                    .map(|(separator, _)| separator.clone()),
            })
        })
        .collect::<Result<Vec<_>, ProjectFault>>()?;
    environments(manifest, &tools)?;
    Ok(tools)
}

/// Nothing, or the first tool whose entry or node type in `definition` says of its step what no
/// run could make it come to: endings its command cannot reach, or a success it is not held to.
// @What a tool's step comes to refused where no run could make it so,IMPL_PROJECT_TOOL_RESULTS,impl,[CREQ_PROJECT_REFUSES_TOOL_RESULT_FAULTS, CREQ_PROJECT_REFUSES_LIST_FAULTS],[DEC_TOOL_ENDS_BY_EXIT_STATUS, DEC_TOOL_MUST_SUCCEED, DEC_TOOL_PRINTS_A_LIST]
fn results(
    manifest: &Manifest,
    tools: &[Tool],
    definition: &WorkflowDefinition,
) -> Result<(), ProjectFault> {
    for (written, tool) in manifest.tools.iter().zip(tools) {
        let declared = definition
            .node_types
            .iter()
            .find(|node_type| node_type.name == tool.node_type)
            .map_or(0, |node_type| node_type.endings.len());
        let of_the_entry = written.must_succeed.as_ref().filter(|(must, _)| *must);
        let of_the_list = written.list.as_ref().and_then(|(_, place)| {
            let need_not = written.must_succeed.as_ref().is_some_and(|(must, _)| !must);
            if tool.fixed.is_none() {
                Some((place, ResultFault::ListWithoutCommand))
            } else if declared > 0 {
                Some((place, ResultFault::ListBesideEndings))
            } else {
                need_not.then_some((place, ResultFault::ListNeedNotSucceed))
            }
        });
        let of_its_end = match (of_the_entry, declared) {
            (Some((_, place)), _) if tool.fixed.is_none() => {
                Some((place, ResultFault::SucceedsWithoutCommand))
            }
            (Some((_, place)), 1..) => Some((place, ResultFault::SucceedsBesideEndings)),
            (None, 1..) if tool.fixed.is_none() => {
                Some((&written.named, ResultFault::EndingsWithoutCommand))
            }
            (None, 1 | 3..) => Some((&written.named, ResultFault::NotTwoEndings(declared))),
            _ => None,
        };
        if let Some((place, fault)) = of_the_list.or(of_its_end) {
            return Err(ProjectFault::ToolResult {
                place: place.clone(),
                node_type: tool.node_type.clone(),
                fault,
            });
        }
    }
    Ok(())
}

/// The command `written` fixes for a tool of `action` with its arguments, none,
/// or why not: a command for another action than run, or arguments without one.
// @A run tool's command fixed with its arguments named,IMPL_PROJECT_FIXED,impl,[CREQ_PROJECT_READS_FIXED_COMMAND, CREQ_PROJECT_REFUSES_FIXED_COMMAND],[DEC_RUN_COMMAND_FIXED_BY_THE_MANIFEST, DEC_ARGUMENTS_NAMED_IN_ORDER]
fn fixed(written: &WrittenTool, action: Action) -> Result<Option<Fixed>, ProjectFault> {
    match (&written.command, &written.arguments) {
        (Some((_, place)), _) if action != Action::Run => Err(ProjectFault::CommandNotRun {
            place: place.clone(),
            node_type: written.node_type.clone(),
            action,
        }),
        (Some((command, _)), arguments) => Ok(Some(Fixed {
            command: command.clone(),
            arguments: arguments
                .as_ref()
                .map(|(names, _)| names.clone())
                .unwrap_or_default(),
        })),
        (None, Some((_, place))) => Err(ProjectFault::ArgumentsWithoutCommand {
            place: place.clone(),
            node_type: written.node_type.clone(),
        }),
        (None, None) => Ok(None),
    }
}

/// Nothing, or the first tool whose environment the manifest names wrongly:
/// an image not pinned, a container name malformed, or a container another
/// tool gave another image, compared as written, or other views.
// @Each tool's image pinned and container well named and one image and one view to a container,IMPL_PROJECT_TOOL_ENVIRONMENT,impl,[CREQ_PROJECT_READS_TOOL_ENVIRONMENT, CREQ_PROJECT_REFUSES_ENVIRONMENT_FAULTS, CREQ_PROJECT_READS_TOOL_FOLDERS, CREQ_PROJECT_REFUSES_FOLDER_FAULTS],[DEC_TOOL_NAMES_ITS_ENVIRONMENT, DEC_ONE_CONTAINER_PER_NAME, DEC_IMAGE_BY_DIGEST_NEVER_PULLED, DEC_TOOL_NAMES_ITS_FOLDERS]
fn environments(manifest: &Manifest, tools: &[Tool]) -> Result<(), ProjectFault> {
    let mut containers: Vec<&Tool> = Vec::new();
    for (written, tool) in manifest.tools.iter().zip(tools) {
        if let Some((image, place)) = &written.image
            && !pinned(image)
        {
            return Err(ProjectFault::Image {
                place: place.clone(),
                node_type: tool.node_type.clone(),
                image: image.clone(),
            });
        }
        if let Some((container, place)) = &written.container
            && !well_named(container)
        {
            return Err(ProjectFault::Container {
                place: place.clone(),
                node_type: tool.node_type.clone(),
                container: container.clone(),
            });
        }
        match containers
            .iter()
            .find(|first| first.container == tool.container)
        {
            Some(first) if first.image != tool.image => {
                return Err(ProjectFault::TwoImages {
                    place: written.named.clone(),
                    node_type: tool.node_type.clone(),
                    first: first.node_type.clone(),
                    container: tool.container.clone(),
                });
            }
            Some(first) if first.folders != tool.folders => {
                return Err(ProjectFault::TwoViews {
                    place: written.named.clone(),
                    node_type: tool.node_type.clone(),
                    first: first.node_type.clone(),
                    container: tool.container.clone(),
                });
            }
            // @Tools of one container asking for the same secrets and network,IMPL_PROJECT_CONTAINER_REACH,impl,[CREQ_PROJECT_REFUSES_CONTAINER_DISAGREEING],[DEC_TOOL_SECRET_GRANTED_AND_NAMED, DEC_NETWORK_ASKED_BY_THE_TOOL]
            Some(first) if first.secrets != tool.secrets || first.network != tool.network => {
                return Err(ProjectFault::TwoReaches {
                    place: written.named.clone(),
                    node_type: tool.node_type.clone(),
                    first: first.node_type.clone(),
                    container: tool.container.clone(),
                    differing: if first.secrets != tool.secrets {
                        Differing::Secrets
                    } else {
                        Differing::Network
                    },
                });
            }
            // @Tools of one container asking alike for a Docker engine,IMPL_PROJECT_CONTAINER_ENGINE,impl,[CREQ_PROJECT_REFUSES_ENGINE_DIFFERING],[DEC_ENGINE_ASKED_BY_THE_TOOL]
            Some(first) if first.docker != tool.docker => {
                return Err(ProjectFault::TwoReaches {
                    place: written.named.clone(),
                    node_type: tool.node_type.clone(),
                    first: first.node_type.clone(),
                    container: tool.container.clone(),
                    differing: Differing::Docker,
                });
            }
            Some(_) => {}
            None => containers.push(tool),
        }
    }
    Ok(())
}

/// Whether `container` is lower-case letters, digits, `_`, `.` and `-`,
/// beginning with a letter or a digit.
fn well_named(container: &str) -> bool {
    let mut characters = container.chars();
    characters
        .next()
        .is_some_and(|first| first.is_ascii_lowercase() || first.is_ascii_digit())
        && characters
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, '_' | '.' | '-'))
}

/// A tool as a manifest writes it: its node type and where it is named, its
/// action, the image and container it names with where each is named, and
/// each folder it names with its view and where that is named.
struct WrittenTool {
    node_type: String,
    named: Place,
    action: String,
    command: Option<(String, Place)>,
    arguments: Option<(Vec<String>, Place)>,
    image: Option<(String, Place)>,
    container: Option<(String, Place)>,
    folders: Vec<(String, String, Place)>,
    secrets: Vec<String>,
    network: bool,
    docker: bool,
    settings: Vec<String>,
    when: Option<String>,
    must_succeed: Option<(bool, Place)>,
    list: Option<(String, Place)>,
}

/// One entry of the workflows table as the manifest writes it: the node type, the manifest of the
/// workflow performing it, where it is named, and what it says each parameter fills, with where.
struct WrittenWorkflow {
    node_type: String,
    manifest: String,
    named: Place,
    said: Vec<(String, String, Place)>,
}

/// A manifest's values, with its paths as it writes them, and where it names
/// each node type a script, a person or a tool performs.
struct Manifest {
    workflow: String,
    types: Vec<String>,
    budget: Option<usize>,
    scripts: Vec<(String, String)>,
    modules: Vec<(String, String)>,
    persons: Vec<String>,
    named_scripts: Vec<(String, Place)>,
    named_persons: Vec<(String, Place)>,
    tools: Vec<WrittenTool>,
    workflows: Vec<WrittenWorkflow>,
    limits: Limits,
}

impl Manifest {
    /// The manifest `text`, named `file` in its faults.
    // @A manifest's keys read and every other refused,IMPL_PROJECT_MANIFEST,impl,[CREQ_PROJECT_REFUSES_UNKNOWN_KEYS, CREQ_PROJECT_REFUSES_MISSING_KEYS],[DEC_UNKNOWN_KEYS_REFUSED]
    fn read(file: &str, text: &str) -> Result<Self, (Place, KeyFault)> {
        let toml = Toml::parse(file, text)?;
        let root = toml.root();
        let top: &[String] = &[];
        toml.only(
            root,
            top,
            &[
                "workflow",
                "types",
                "budget",
                "persons",
                "scripts",
                "modules",
                "tools",
                "workflows",
                "limits",
            ],
        )?;

        let key = |name: &str| path(top, name);
        let workflow = toml
            .string(toml.needed(root, top, "workflow")?, &key("workflow"))?
            .to_owned();
        let budget = root
            .get("budget")
            .map(|item| toml.whole(item, &key("budget"), usize::MAX as u64))
            .transpose()?;
        let types = match root.get("types") {
            Some(item) => toml.strings(item, &key("types"))?,
            None => Vec::new(),
        };
        let (persons, named_persons) = match root.get("persons") {
            Some(item) => {
                let persons = toml.strings(item, &key("persons"))?;
                let places = item
                    .as_array()
                    .into_iter()
                    .flatten()
                    .map(|value| toml.place(value.span()));
                let named = persons.iter().cloned().zip(places).collect();
                (persons, named)
            }
            None => (Vec::new(), Vec::new()),
        };

        let mut scripts = Vec::new();
        let mut named_scripts = Vec::new();
        if let Some(item) = root.get("scripts") {
            let table = toml.table(item, &key("scripts"))?;
            for (node_type, item) in table.iter() {
                let file = toml.string(item, &path(&key("scripts"), node_type))?;
                scripts.push((node_type.to_owned(), file.to_owned()));
                named_scripts.push((node_type.to_owned(), key_place(&toml, table, node_type)));
            }
        }

        let mut modules = Vec::new();
        if let Some(item) = root.get("modules") {
            let table = toml.table(item, &key("modules"))?;
            for (name, item) in table.iter() {
                let file = toml.string(item, &path(&key("modules"), name))?;
                modules.push((name.to_owned(), file.to_owned()));
            }
        }

        let mut tools = Vec::new();
        if let Some(item) = root.get("tools") {
            let table = toml.table(item, &key("tools"))?;
            for (node_type, item) in table.iter() {
                tools.push(written_tool(&toml, table, node_type, item)?);
            }
        }

        let mut workflows = Vec::new();
        if let Some(item) = root.get("workflows") {
            let table = toml.table(item, &key("workflows"))?;
            for (node_type, item) in table.iter() {
                workflows.push(written_workflow(&toml, table, node_type, item)?);
            }
        }

        let mut limits = Limits::default();
        if let Some(item) = root.get("limits") {
            let under = key("limits");
            let table = toml.table(item, &under)?;
            toml.only(table, &under, &["instructions", "memory", "model_calls"])?;
            if let Some(item) = table.get("instructions") {
                limits.instructions = toml.whole(item, &path(&under, "instructions"), u64::MAX)?;
            }
            if let Some(item) = table.get("memory") {
                limits.memory =
                    toml.whole(item, &path(&under, "memory"), usize::MAX as u64)? as usize;
            }
            if let Some(item) = table.get("model_calls") {
                limits.model_calls =
                    toml.whole(item, &path(&under, "model_calls"), u32::MAX.into())? as u32;
            }
        }

        Ok(Self {
            workflow,
            types,
            budget: budget.map(|budget| budget as usize),
            scripts,
            modules,
            persons,
            named_scripts,
            named_persons,
            tools,
            workflows,
            limits,
        })
    }
}

/// The entry `node_type` of the workflows table `table`, `item`: the path of a manifest, or a table
/// of `manifest` and any `fills`, itself a table of texts by parameter - or its first fault.
// @What a workflows entry says its parameters fill read from fills,IMPL_PROJECT_READS_FILLS,impl,[CREQ_PROJECT_READS_FILLS],[DEC_FILLS_SAID_WHERE_NAMES_DO_NOT]
fn written_workflow(
    toml: &Toml<'_>,
    table: &dyn toml_edit::TableLike,
    node_type: &str,
    item: &toml_edit::Item,
) -> Result<WrittenWorkflow, (Place, KeyFault)> {
    let key = path(&path(&[], "workflows"), node_type);
    let named = key_place(toml, table, node_type);
    if let Some(manifest) = item.as_str() {
        return Ok(WrittenWorkflow {
            node_type: node_type.to_owned(),
            manifest: manifest.to_owned(),
            named,
            said: Vec::new(),
        });
    }
    let entry = toml.table(item, &key).map_err(|(place, _)| {
        (
            place,
            KeyFault::WrongKind {
                key: key.clone(),
                expected: "a manifest's path or a table",
                found: crate::text::article(item.type_name()),
            },
        )
    })?;
    toml.only(entry, &key, &["manifest", "fills"])?;
    let manifest = toml
        .string(
            toml.needed(entry, &key, "manifest")?,
            &path(&key, "manifest"),
        )?
        .to_owned();
    let mut said = Vec::new();
    if let Some(item) = entry.get("fills") {
        let under = path(&key, "fills");
        for (parameter, item) in toml.table(item, &under)?.iter() {
            let filled = toml.string(item, &path(&under, parameter))?;
            said.push((
                parameter.to_owned(),
                filled.to_owned(),
                toml.place(item.span()),
            ));
        }
    }
    Ok(WrittenWorkflow {
        node_type: node_type.to_owned(),
        manifest,
        named,
        said,
    })
}

/// The tool `node_type`, whose entry of `table` is `item`: its action as a
/// string, or a table of its action, command, arguments, image, container and
/// folders.
fn written_tool(
    toml: &Toml<'_>,
    table: &dyn toml_edit::TableLike,
    node_type: &str,
    item: &toml_edit::Item,
) -> Result<WrittenTool, (Place, KeyFault)> {
    let key = path(&["tools".to_owned()], node_type);
    let named = key_place(toml, table, node_type);
    if let Some(action) = item.as_str() {
        return Ok(WrittenTool {
            node_type: node_type.to_owned(),
            named,
            action: action.to_owned(),
            command: None,
            arguments: None,
            image: None,
            container: None,
            folders: Vec::new(),
            secrets: Vec::new(),
            network: false,
            docker: false,
            settings: Vec::new(),
            when: None,
            must_succeed: None,
            list: None,
        });
    }
    let entry = toml.table(item, &key).map_err(|(place, _)| {
        (
            place,
            KeyFault::WrongKind {
                key: key.clone(),
                expected: "an action or a table",
                found: crate::text::article(item.type_name()),
            },
        )
    })?;
    toml.only(
        entry,
        &key,
        &[
            "action",
            "command",
            "arguments",
            "image",
            "container",
            "folders",
            "secrets",
            "network",
            "docker",
            "settings",
            "when",
            "must_succeed",
            "list",
        ],
    )?;
    let action = toml
        .string(toml.needed(entry, &key, "action")?, &path(&key, "action"))?
        .to_owned();
    let arguments = entry
        .get("arguments")
        .map(|item| {
            let names = toml.strings(item, &path(&key, "arguments"))?;
            Ok((names, toml.place(item.span())))
        })
        .transpose()?;
    let mut folders = Vec::new();
    if let Some(item) = entry.get("folders") {
        let under = path(&key, "folders");
        let views = toml.table(item, &under)?;
        for (folder, item) in views.iter() {
            let view = toml.string(item, &path(&under, folder))?;
            folders.push((folder.to_owned(), view.to_owned(), toml.place(item.span())));
        }
    }
    // @A tool's secrets and its asking for the network read from its entry,IMPL_PROJECT_TOOL_REACH,impl,[CREQ_PROJECT_READS_TOOL_SECRETS_AND_NETWORK],[DEC_TOOL_SECRET_GRANTED_AND_NAMED, DEC_NETWORK_ASKED_BY_THE_TOOL]
    let secrets = match entry.get("secrets") {
        Some(item) => toml.strings(item, &path(&key, "secrets"))?,
        None => Vec::new(),
    };
    let network = match entry.get("network") {
        Some(item) => toml.boolean(item, &path(&key, "network"))?,
        None => false,
    };
    // @A tool's asking for a Docker engine read from its entry,IMPL_PROJECT_TOOL_ENGINE,impl,[CREQ_PROJECT_READS_TOOL_ENGINE],[DEC_ENGINE_ASKED_BY_THE_TOOL]
    let docker = match entry.get("docker") {
        Some(item) => toml.boolean(item, &path(&key, "docker"))?,
        None => false,
    };
    // @A tool's settings and the one it is offered only with read from its entry,IMPL_PROJECT_TOOL_SETTINGS,impl,[CREQ_PROJECT_READS_TOOL_SETTINGS],[DEC_TOOL_SETTINGS_IN_THE_GRANTS, DEC_TOOL_PROVIDED_WHEN_ITS_SETTING_IS_SET]
    let settings = match entry.get("settings") {
        Some(item) => toml.strings(item, &path(&key, "settings"))?,
        None => Vec::new(),
    };
    let when = match entry.get("when") {
        Some(item) => Some(toml.string(item, &path(&key, "when"))?.to_owned()),
        None => None,
    };
    // @Whether a tool's command has to succeed read from its entry,IMPL_PROJECT_TOOL_MUST_SUCCEED,impl,[CREQ_PROJECT_READS_TOOL_RESULT],[DEC_TOOL_MUST_SUCCEED]
    let must_succeed = entry
        .get("must_succeed")
        .map(|item| {
            let must = toml.boolean(item, &path(&key, "must_succeed"))?;
            Ok((must, toml.place(item.span())))
        })
        .transpose()?;
    // @What separates the items of the list a tool prints read from its entry,IMPL_PROJECT_TOOL_LIST,impl,[CREQ_PROJECT_READS_TOOL_LIST],[DEC_TOOL_PRINTS_A_LIST]
    let list = match entry.get("list") {
        None => None,
        Some(item) => {
            let at = path(&key, "list");
            let separator = toml.string(item, &at)?.to_owned();
            let place = toml.place(item.span());
            if separator.is_empty() {
                let empty = KeyFault::WrongKind {
                    key: at,
                    expected: "what separates the items of a list",
                    found: "an empty string".to_owned(),
                };
                return Err((place, empty));
            }
            Some((separator, place))
        }
    };
    let optional = |name: &str| -> Result<Option<(String, Place)>, (Place, KeyFault)> {
        entry
            .get(name)
            .map(|item| {
                let text = toml.string(item, &path(&key, name))?;
                Ok((text.to_owned(), toml.place(item.span())))
            })
            .transpose()
    };
    Ok(WrittenTool {
        node_type: node_type.to_owned(),
        named,
        action,
        command: optional("command")?,
        arguments,
        image: optional("image")?,
        container: optional("container")?,
        folders,
        secrets,
        network,
        docker,
        settings,
        when,
        must_succeed,
        list,
    })
}

/// Where the key `name` of `table` is written.
fn key_place(toml: &Toml<'_>, table: &dyn toml_edit::TableLike, name: &str) -> Place {
    toml.place(table.get_key_value(name).and_then(|(key, _)| key.span()))
}

// --- tests -------------------------------------------------------------------
// Bare functions named after their test cases.

#[cfg(test)]
use crate::testing::Scratch;
#[cfg(test)]
use proptest::prelude::*;

/// Two node types a script performs, and one a person performs between them.
#[cfg(test)]
const TYPES: &str = "[types.draft]\nrequired = { brief = \"note\" }\noutput = \"note\"\n\n[types.review]\nrequired = { draft = \"note\" }\noutput = \"verdict\"\n";

/// The third node type, and one no instance names.
#[cfg(test)]
const MORE_TYPES: &str = "[types.polish]\nrequired = { text = \"verdict\" }\noutput = \"note\"\n\n[types.spare]\noutput = \"note\"\n";

/// A chain of the three, named `name`.
#[cfg(test)]
fn flow(name: &str) -> String {
    format!(
        "name = \"{name}\"\noutput = \"polished\"\n\n[instances.drafted]\nnode_type = \"draft\"\n\n[instances.reviewed]\nnode_type = \"review\"\nbindings = {{ draft = \"drafted\" }}\n\n[instances.polished]\nnode_type = \"polish\"\nbindings = {{ text = \"reviewed\" }}\n"
    )
}

/// A manifest naming `flow.toml`, both node type documents and the scripts for
/// `draft` and `polish`, with `extra` before its scripts; the files it names
/// written beside it.
#[cfg(test)]
fn written(scratch: &Scratch, extra: &str) -> std::path::PathBuf {
    scratch.write("types.toml", TYPES);
    scratch.write("more/types.toml", MORE_TYPES);
    scratch.write("flow.toml", flow("chain"));
    scratch.write(
        "draft.lua",
        "local given, host = ...\nreturn host.text(host.output, 'd')\n",
    );
    scratch.write(
        "polish.lua",
        "local given, host = ...\nreturn host.text(host.output, 'p')\n",
    );
    scratch.write(
        "manifest.toml",
        format!(
            "workflow = \"flow.toml\"\ntypes = [\"types.toml\", \"more/types.toml\"]\nbudget = 7\npersons = [\"review\"]\n{extra}\n[scripts]\ndraft = \"draft.lua\"\npolish = \"polish.lua\"\n"
        ),
    )
}

/// The manifest `text`, with every other file `written` writes beside it.
#[cfg(test)]
fn read_manifest(scratch: &Scratch, text: &str) -> Result<Project, ProjectFault> {
    written(scratch, "");
    read_project(&scratch.write("manifest.toml", text))
}

/// The fault a manifest was refused for, or a panic naming what came instead.
#[cfg(test)]
fn manifest_fault(read: Result<Project, ProjectFault>) -> (Place, KeyFault) {
    match read {
        Err(ProjectFault::Manifest { place, fault }) => (place, fault),
        other => panic!("expected a manifest fault, got {other:?}"),
    }
}

#[cfg(test)]
#[test]
fn reads_what_it_names() {
    let scratch = Scratch::new("reads_what_it_names");
    written(&scratch, "");
    scratch.write("spare.lua", "error('never run')");
    let manifest = scratch.write(
        "manifest.toml",
        "workflow = \"flow.toml\"\ntypes = [\"types.toml\", \"more/types.toml\"]\nbudget = 7\npersons = [\"review\"]\n\n[scripts]\ndraft = \"draft.lua\"\npolish = \"polish.lua\"\nspare = \"spare.lua\"\n\n[limits]\ninstructions = 1000\nmemory = 2048\nmodel_calls = 3\n",
    );

    let project = read_project(&manifest).expect("the project reads");

    let definition = project.definition();
    assert_eq!(definition.name, "chain");
    let instances: Vec<_> = definition
        .instances
        .iter()
        .map(|i| i.name.as_str())
        .collect();
    assert_eq!(instances, ["drafted", "reviewed", "polished"]);
    let node_types: Vec<_> = definition
        .node_types
        .iter()
        .map(|t| t.name.as_str())
        .collect();
    assert_eq!(node_types, ["draft", "review", "polish", "spare"]);
    let script = |node_type: &str, file: &str, text: &str| Script {
        node_type: node_type.to_owned(),
        file: file.to_owned(),
        text: text.to_owned(),
    };
    assert_eq!(
        project.scripts(),
        [
            script(
                "draft",
                "draft.lua",
                "local given, host = ...\nreturn host.text(host.output, 'd')\n"
            ),
            script(
                "polish",
                "polish.lua",
                "local given, host = ...\nreturn host.text(host.output, 'p')\n"
            ),
            script("spare", "spare.lua", "error('never run')"),
        ]
    );
    assert_eq!(project.persons(), ["review"]);
    assert_eq!(project.budget(), Some(7));
    assert_eq!(
        project.limits(),
        Limits {
            instructions: 1000,
            memory: 2048,
            model_calls: 3,
        }
    );
    // The person's type has no script and needs none; the others have one each.
    assert_eq!(project.behaviours().faults(definition), []);
}

#[cfg(test)]
#[test]
fn reads_modules() {
    let scratch = Scratch::new("reads_modules");
    let manifest = written(
        &scratch,
        "\n[modules]\nhelp = \"help.lua\"\n\"lib.fmt\" = \"lib/fmt.lua\"\n",
    );
    // Neither compiles, so the behaviours' check names each as it carries it.
    scratch.write("help.lua", "\u{feff}return (\r\n");
    scratch.write("lib/fmt.lua", "return {");

    let project = read_project(&manifest).expect("the project reads");
    let module = |name: &str, file: &str, text: &str| Module {
        name: name.to_owned(),
        file: file.to_owned(),
        text: text.to_owned(),
    };
    assert_eq!(
        project.modules(),
        [
            module("help", "help.lua", "\u{feff}return (\r\n"),
            module("lib.fmt", "lib/fmt.lua", "return {"),
        ]
    );
    let faults = project.behaviours().faults(project.definition());
    let named: Vec<(&str, &str)> = faults
        .iter()
        .map(|fault| match fault {
            agconflo_lua::BehaviourFault::ModuleDoesNotCompile { name, document, .. } => {
                (name.as_str(), document.as_str())
            }
            other => panic!("expected only module faults, got {other:?}"),
        })
        .collect();
    assert_eq!(named, [("help", "help.lua"), ("lib.fmt", "lib/fmt.lua")]);

    // A manifest naming none gives none.
    let project = read_manifest(
        &scratch,
        "workflow = \"flow.toml\"\ntypes = [\"types.toml\", \"more/types.toml\"]\nbudget = 7\npersons = [\"review\"]\n\n[scripts]\ndraft = \"draft.lua\"\npolish = \"polish.lua\"\n",
    )
    .expect("the project reads");
    assert_eq!(project.modules(), []);
}

#[cfg(test)]
#[test]
fn module_unreadable() {
    let scratch = Scratch::new("module_unreadable");
    written(&scratch, "\n[modules]\nhelp = \"lib/missing.lua\"\n");
    match read_project(&scratch.path("manifest.toml")) {
        Err(ProjectFault::File(FileFault::Unreadable { file, .. })) => {
            assert_eq!(file, "lib/missing.lua");
        }
        other => panic!("expected the module's file refused, got {other:?}"),
    }

    written(&scratch, "\n[modules]\nhelp = 3\n");
    let (place, fault) = manifest_fault(read_project(&scratch.path("manifest.toml")));
    assert!(
        fault.to_string().contains("modules.help"),
        "the fault names the key: {fault}"
    );
    assert_eq!(place.line, 7, "the line the module is named on: {place:?}");
}

#[cfg(test)]
#[test]
fn paths_from_the_manifest() {
    let scratch = Scratch::new("paths_from_the_manifest");
    scratch.write("shared/types.toml", format!("{TYPES}\n{MORE_TYPES}"));
    for (directory, name) in [("a/b", "first"), ("c", "second")] {
        scratch.write(&format!("{directory}/flow.toml"), flow(name));
        scratch.write(&format!("{directory}/draft.lua"), name);
    }
    scratch.write(
        "a/b/manifest.toml",
        "workflow = \"flow.toml\"\ntypes = [\"../../shared/types.toml\"]\nbudget = 1\n[scripts]\ndraft = \"draft.lua\"\n",
    );
    scratch.write(
        "c/manifest.toml",
        "workflow = \"flow.toml\"\ntypes = [\"../shared/types.toml\"]\nbudget = 1\n[scripts]\ndraft = \"draft.lua\"\n",
    );

    for (manifest, name) in [
        ("a/b/manifest.toml", "first"),
        ("c/manifest.toml", "second"),
    ] {
        let project = read_project(&scratch.path(manifest)).expect("the project reads");
        assert_eq!(project.definition().name, name);
        assert_eq!(project.scripts()[0].text, name);
        assert_eq!(project.definition().node_types.len(), 4);
    }
}

/// Text of ASCII and wider characters with every kind of line ending, and a
/// byte-order mark or none.
#[cfg(test)]
fn any_script() -> impl Strategy<Value = String> {
    let piece = prop_oneof![
        Just("\n".to_owned()),
        Just("\r\n".to_owned()),
        Just("\r".to_owned()),
        Just("é".to_owned()),
        Just("😀".to_owned()),
        "[ -~]{0,6}",
    ];
    (any::<bool>(), prop::collection::vec(piece, 0..24)).prop_map(|(mark, pieces)| {
        let text = pieces.concat();
        if mark {
            format!("\u{feff}{text}")
        } else {
            text
        }
    })
}

#[cfg(test)]
proptest! {
    #[test]
    fn scripts_kept_exactly(text in any_script()) {
        let scratch = Scratch::new("scripts_kept_exactly");
        written(&scratch, "");
        scratch.write("draft.lua", &text);

        let project = read_project(&scratch.path("manifest.toml")).expect("the project reads");

        prop_assert_eq!(&project.scripts()[0].text, &text);
    }
}

#[cfg(test)]
#[test]
fn limits_default_when_absent() {
    let scratch = Scratch::new("limits_default_when_absent");
    let project = read_project(&written(&scratch, "")).expect("the project reads");
    assert_eq!(project.limits(), Limits::default());

    let project =
        read_project(&written(&scratch, "[limits]\nmodel_calls = 5\n")).expect("the project reads");
    assert_eq!(
        project.limits(),
        Limits {
            model_calls: 5,
            ..Limits::default()
        }
    );
}

#[cfg(test)]
#[test]
fn missing_file_named() {
    let scratch = Scratch::new("missing_file_named");
    let absent = scratch.path("absent.toml");
    match read_project(&absent) {
        Err(ProjectFault::File(FileFault::Unreadable { file, message })) => {
            assert_eq!(file, absent.display().to_string());
            assert!(!message.is_empty());
        }
        other => panic!("expected the manifest unreadable, got {other:?}"),
    }

    let manifest = written(&scratch, "");
    let text = std::fs::read_to_string(&manifest).expect("the manifest");
    for (from, to) in [
        (
            "workflow = \"flow.toml\"",
            "workflow = \"nowhere/flow.toml\"",
        ),
        ("\"more/types.toml\"", "\"missing-types.toml\""),
        ("polish = \"polish.lua\"", "polish = \"missing.lua\""),
    ] {
        let named = to.split('"').nth(1).expect("the path");
        match read_manifest(&scratch, &text.replace(from, to)) {
            Err(ProjectFault::File(FileFault::Unreadable { file, .. })) => assert_eq!(file, named),
            other => panic!("expected {named} unreadable, got {other:?}"),
        }
    }
}

#[cfg(test)]
#[test]
fn faults_carry_their_place() {
    let scratch = Scratch::new("faults_carry_their_place");
    let (place, fault) = manifest_fault(read_manifest(
        &scratch,
        "workflow = \"flow.toml\"\nbudget = 2\n    = 1\n",
    ));
    assert_eq!((place.line, place.column), (3, 5), "{fault}");
    assert!(matches!(fault, KeyFault::Syntax { .. }), "{fault:?}");
    assert_eq!(
        place.file,
        scratch.path("manifest.toml").display().to_string()
    );

    written(&scratch, "");
    scratch.write("flow.toml", "name = \"chain\"\noutput = \n");
    match read_project(&scratch.path("manifest.toml")) {
        Err(ProjectFault::Document(fault)) => {
            assert_eq!(fault.document(), "flow.toml");
            assert_eq!(fault.line(), 2);
        }
        other => panic!("expected the workflow document refused, got {other:?}"),
    }

    written(&scratch, "");
    scratch.write("more/types.toml", "[types.polish]\noutput = \"\"\n");
    match read_project(&scratch.path("manifest.toml")) {
        Err(ProjectFault::Document(fault)) => {
            assert_eq!(fault.document(), "more/types.toml");
            assert_eq!((fault.line(), fault.column()), (2, 10));
            assert!(
                matches!(
                    fault.kind(),
                    agconflo_core::FaultKind::InvalidContextType { .. }
                ),
                "{fault:?}"
            );
        }
        other => panic!("expected the node type document refused, got {other:?}"),
    }
}

#[cfg(test)]
#[test]
fn undecodable_file_refused() {
    let scratch = Scratch::new("undecodable_file_refused");
    let manifest = scratch.write("manifest.toml", b"workflow = \"\xff\"\n");
    assert_eq!(
        read_project(&manifest).map(|_| ()),
        Err(ProjectFault::File(FileFault::NotText {
            file: manifest.display().to_string()
        }))
    );

    for file in ["flow.toml", "polish.lua"] {
        let manifest = written(&scratch, "");
        scratch.write(file, b"name = \"\xff\"\n");
        assert_eq!(
            read_project(&manifest).map(|_| ()),
            Err(ProjectFault::File(FileFault::NotText {
                file: file.to_owned()
            }))
        );
    }
}

#[cfg(test)]
#[test]
fn unknown_key_refused() {
    let scratch = Scratch::new("unknown_key_refused");
    let (place, fault) = manifest_fault(read_manifest(
        &scratch,
        "workflow = \"flow.toml\"\nbudget = 2\npersns = [\"review\"]\n",
    ));
    assert_eq!((place.line, place.column), (3, 1));
    assert_eq!(
        fault,
        KeyFault::Unexpected {
            key: vec!["persns".to_owned()]
        }
    );

    let (place, fault) = manifest_fault(read_manifest(
        &scratch,
        "workflow = \"flow.toml\"\nbudget = 2\n[limits]\nmemory = 1\ninstruction = 5\n",
    ));
    assert_eq!((place.line, place.column), (5, 1));
    assert_eq!(
        fault,
        KeyFault::Unexpected {
            key: vec!["limits".to_owned(), "instruction".to_owned()]
        }
    );

    let project = read_manifest(
        &scratch,
        "workflow = \"flow.toml\"\nbudget = 2\n[scripts]\n\"a/b\" = \"draft.lua\"\n\"c:d\" = \"draft.lua\"\n\"e f\" = \"draft.lua\"\n",
    )
    .expect("the project reads");
    let node_types: Vec<_> = project
        .scripts()
        .iter()
        .map(|s| s.node_type.as_str())
        .collect();
    assert_eq!(node_types, ["a/b", "c:d", "e f"]);
}

#[cfg(test)]
#[test]
fn missing_or_mistyped_key_refused() {
    let scratch = Scratch::new("missing_or_mistyped_key_refused");
    let key = |names: &[&str]| names.iter().map(|n| (*n).to_owned()).collect::<Vec<_>>();

    let (place, fault) = manifest_fault(read_manifest(&scratch, "budget = 2\n"));
    assert_eq!((place.line, place.column), (1, 1));
    assert_eq!(
        fault,
        KeyFault::Missing {
            key: key(&["workflow"])
        }
    );

    // A budget is the manifest's to give or not.
    let unbudgeted = read_manifest(&scratch, "workflow = \"flow.toml\"\n").expect("reads");
    assert_eq!(unbudgeted.budget(), None);

    for (extra, at, found, line, column) in [
        ("budget = \"5\"\n", &["budget"][..], "a string", 2, 10),
        ("budget = -1\n", &["budget"][..], "-1", 2, 10),
        (
            "budget = 3\ntypes = \"types.toml\"\n",
            &["types"][..],
            "a string",
            3,
            9,
        ),
        (
            "budget = 3\n[scripts]\ndraft = 3\n",
            &["scripts", "draft"][..],
            "an integer",
            4,
            9,
        ),
    ] {
        let (place, fault) = manifest_fault(read_manifest(
            &scratch,
            &format!("workflow = \"flow.toml\"\n{extra}"),
        ));
        assert_eq!((place.line, place.column), (line, column), "{fault}");
        match fault {
            KeyFault::WrongKind {
                key: k, found: f, ..
            } => {
                assert_eq!(k, key(at));
                assert_eq!(f, found);
            }
            other => panic!("expected a value of the wrong kind, got {other:?}"),
        }
    }
}

/// Three node types a tool performs: one taking a path, one a path and a text,
/// one a command.
#[cfg(test)]
const TOOL_TYPES: &str = "[types.fetch]\nrequired = { path = \"note\" }\noutput = \"note\"\n\n[types.save]\nrequired = { path = \"note\", text = \"note\" }\noutput = \"note\"\n\n[types.exec]\nrequired = { command = \"note\" }\noutput = \"note\"\n";

/// A manifest naming a workflow in which each tool's node type has an
/// instance, between the script's first step and the person's review, with
/// `tools` as its tools table and `extra` after its scripts. Every file it
/// names written beside it.
#[cfg(test)]
fn with_tools(scratch: &Scratch, tools: &str, extra: &str) -> std::path::PathBuf {
    written(scratch, "");
    scratch.write("tools.toml", TOOL_TYPES);
    scratch.write(
        "tool-flow.toml",
        "name = \"tooled\"\noutput = \"polished\"\n\n[instances.drafted]\nnode_type = \"draft\"\n\n[instances.fetched]\nnode_type = \"fetch\"\nbindings = { path = \"drafted\" }\n\n[instances.saved]\nnode_type = \"save\"\nbindings = { path = \"drafted\", text = \"fetched\" }\n\n[instances.executed]\nnode_type = \"exec\"\nbindings = { command = \"saved\" }\n\n[instances.reviewed]\nnode_type = \"review\"\nbindings = { draft = \"executed\" }\n\n[instances.polished]\nnode_type = \"polish\"\nbindings = { text = \"reviewed\" }\n",
    );
    scratch.write(
        "manifest.toml",
        format!(
            "workflow = \"tool-flow.toml\"\ntypes = [\"types.toml\", \"more/types.toml\", \"tools.toml\"]\nbudget = 9\npersons = [\"review\"]\n\n[scripts]\ndraft = \"draft.lua\"\npolish = \"polish.lua\"\n{extra}\n[tools]\n{tools}"
        ),
    )
}

#[cfg(test)]
#[test]
fn reads_tools() {
    let scratch = Scratch::new("reads_tools");
    let manifest = with_tools(
        &scratch,
        "fetch = \"read\"\nsave = \"write\"\nexec = \"run\"\n",
        "",
    );

    let project = read_project(&manifest).expect("the project reads");

    let tool = |node_type: &str, action| Tool {
        node_type: node_type.to_owned(),
        action,
        fixed: None,
        image: None,
        container: SHARED_CONTAINER.to_owned(),
        folders: BTreeMap::new(),
        secrets: Vec::new(),
        network: false,
        docker: false,
        settings: Vec::new(),
        when: None,
        must_succeed: false,
        list: None,
    };
    assert_eq!(
        project.tools(),
        [
            tool("fetch", Action::Read),
            tool("save", Action::Write),
            tool("exec", Action::Run),
        ]
    );
    assert_eq!(
        project.tool("save").map(|tool| tool.action),
        Some(Action::Write)
    );
    assert_eq!(project.tool("draft"), None);
    assert_eq!(project.persons(), ["review"]);
    // Every instance's type has a person or one script and not both: each
    // tool's type is a person's, and none of them has a script.
    assert_eq!(project.behaviours().faults(project.definition()), []);
}

#[cfg(test)]
#[test]
fn tool_faults_refused() {
    let scratch = Scratch::new("tool_faults_refused");
    let tools = "fetch = \"read\"\nsave = \"write\"\nexec = \"run\"\n";
    let manifest_line = |manifest: &std::path::Path, text: &str| {
        let written = std::fs::read_to_string(manifest).expect("the manifest");
        let line = written
            .lines()
            .position(|line| line.starts_with(text))
            .expect("the line");
        line + 1
    };

    let manifest = with_tools(
        &scratch,
        "fetch = \"read\"\nsave = \"write\"\nexec = \"rum\"\n",
        "",
    );
    match read_project(&manifest) {
        Err(ProjectFault::Action {
            place,
            node_type,
            action,
        }) => {
            assert_eq!((node_type.as_str(), action.as_str()), ("exec", "rum"));
            assert_eq!(
                (place.line, place.column),
                (manifest_line(&manifest, "exec ="), 1)
            );
        }
        other => panic!("expected the action refused, got {other:?}"),
    }

    for (tools, extra, node_type, first, second, at) in [
        (
            format!("{tools}draft = \"read\"\n"),
            "",
            "draft",
            "a script",
            "a tool",
            "draft = \"read\"",
        ),
        (
            format!("{tools}review = \"run\"\n"),
            "",
            "review",
            "a person",
            "a tool",
            "review =",
        ),
        (
            tools.to_owned(),
            "review = \"polish.lua\"\n",
            "review",
            "a script",
            "a person",
            "persons =",
        ),
    ] {
        let manifest = with_tools(&scratch, &tools, extra);
        match read_project(&manifest) {
            Err(ProjectFault::PerformedTwice {
                place,
                node_type: named,
                first: was,
                second: also,
            }) => {
                assert_eq!((named.as_str(), was, also), (node_type, first, second));
                assert_eq!(place.line, manifest_line(&manifest, at));
            }
            other => panic!("expected {node_type} refused as {first} and {second}, got {other:?}"),
        }
    }

    // Each fault removed, the same manifest reads.
    read_project(&with_tools(&scratch, tools, "")).expect("the project reads");
}

#[cfg(test)]
#[test]
fn reads_fixed_command() {
    let scratch = Scratch::new("reads_fixed_command");
    let manifest = with_tools(
        &scratch,
        "fetch = \"read\"\nsave = { action = \"run\", command = ' true ' }\nexec = { action = \"run\", command = 'rg -e \"$2\" -- \"$1\"', arguments = [\"path\", \"command\"] }\n",
        "",
    );

    let project = read_project(&manifest).expect("the project reads");

    let fixed = |node_type: &str| project.tool(node_type).and_then(|tool| tool.fixed.clone());
    assert_eq!(fixed("fetch"), None);
    // The command as written, its spaces kept.
    assert_eq!(
        fixed("save"),
        Some(Fixed {
            command: " true ".to_owned(),
            arguments: Vec::new(),
        })
    );
    // The arguments as the entry orders them, not sorted.
    assert_eq!(
        fixed("exec"),
        Some(Fixed {
            command: "rg -e \"$2\" -- \"$1\"".to_owned(),
            arguments: vec!["path".to_owned(), "command".to_owned()],
        })
    );
    assert_eq!(
        project.tool("exec").map(|tool| tool.action),
        Some(Action::Run)
    );
}

#[cfg(test)]
#[test]
fn fixed_command_faults_refused() {
    let scratch = Scratch::new("fixed_command_faults_refused");
    let at = |manifest: &std::path::Path, place: &Place, text: &str| {
        let written = std::fs::read_to_string(manifest).expect("the manifest");
        let line = written
            .lines()
            .position(|line| line.starts_with(text))
            .expect("the line");
        assert_eq!(place.line, line + 1, "{place:?}");
        let column = written
            .lines()
            .nth(line)
            .expect("the line")
            .find("command")
            .or_else(|| {
                written
                    .lines()
                    .nth(line)
                    .and_then(|line| line.find("arguments"))
            });
        column.expect("a key")
    };

    for (entry, action) in [
        (
            "fetch = { action = \"read\", command = 'cat -- \"$1\"', arguments = [\"path\"] }",
            Action::Read,
        ),
        (
            "fetch = { action = \"write\", command = 'true' }",
            Action::Write,
        ),
    ] {
        let manifest = with_tools(
            &scratch,
            &format!("{entry}\nsave = \"write\"\nexec = \"run\"\n"),
            "",
        );
        match read_project(&manifest) {
            Err(ProjectFault::CommandNotRun {
                place,
                node_type,
                action: named,
            }) => {
                assert_eq!((node_type.as_str(), named), ("fetch", action));
                let key = at(&manifest, &place, "fetch =");
                assert!(
                    place.column > key + 1,
                    "the place is the command's value: {place:?}"
                );
                assert_eq!(
                    ProjectFault::CommandNotRun {
                        place: place.clone(),
                        node_type,
                        action
                    }
                    .to_string(),
                    format!(
                        "{place}: the tool fetch fixes a command but would {action}; only a run tool runs a command"
                    )
                );
            }
            other => panic!("expected the command refused on a {action} tool, got {other:?}"),
        }
    }

    let manifest = with_tools(
        &scratch,
        "fetch = \"read\"\nsave = \"write\"\nexec = { action = \"run\", arguments = [\"command\"] }\n",
        "",
    );
    match read_project(&manifest) {
        Err(ProjectFault::ArgumentsWithoutCommand { place, node_type }) => {
            assert_eq!(node_type, "exec");
            at(&manifest, &place, "exec =");
            assert_eq!(
                ProjectFault::ArgumentsWithoutCommand {
                    place: place.clone(),
                    node_type
                }
                .to_string(),
                format!(
                    "{place}: the tool exec names arguments but fixes no command to hand them to"
                )
            );
        }
        other => panic!("expected the arguments refused, got {other:?}"),
    }

    for entry in [
        "exec = { action = \"run\", command = 'true', arguments = \"command\" }",
        "exec = { action = \"run\", command = 3 }",
        "exec = { action = \"run\", command = 'true', argument = [\"command\"] }",
    ] {
        let manifest = with_tools(
            &scratch,
            &format!("fetch = \"read\"\nsave = \"write\"\n{entry}\n"),
            "",
        );
        assert!(
            matches!(read_project(&manifest), Err(ProjectFault::Manifest { .. })),
            "{entry}"
        );
    }

    // Each fault removed, the same manifest reads.
    read_project(&with_tools(
        &scratch,
        "fetch = \"read\"\nsave = \"write\"\nexec = { action = \"run\", command = 'true', arguments = [\"command\"] }\n",
        "",
    ))
    .expect("the project reads");
}

#[cfg(test)]
#[test]
fn reads_tool_environment() {
    let scratch = Scratch::new("reads_tool_environment");
    let python = format!("python@sha256:{}", "a".repeat(64));
    let manifest = with_tools(
        &scratch,
        &format!(
            "fetch = \"read\"\nsave = {{ action = \"write\" }}\nexec = {{ action = \"run\", image = \"{python}\", container = \"py\" }}\nbuild = {{ action = \"run\", container = \"build\" }}\ntest = {{ action = \"read\", container = \"build\" }}\n"
        ),
        "",
    );
    scratch.write(
        "tools.toml",
        format!("{TOOL_TYPES}\n[types.build]\nrequired = {{ command = \"note\" }}\noutput = \"note\"\n\n[types.test]\nrequired = {{ path = \"note\" }}\noutput = \"note\"\n"),
    );

    let project = read_project(&manifest).expect("the project reads");

    let environment: Vec<_> = project
        .tools()
        .iter()
        .map(|tool| {
            (
                tool.node_type.as_str(),
                tool.image.as_deref(),
                tool.container.as_str(),
            )
        })
        .collect();
    assert_eq!(
        environment,
        [
            ("fetch", None, "tools"),
            ("save", None, "tools"),
            ("exec", Some(python.as_str()), "py"),
            ("build", None, "build"),
            ("test", None, "build"),
        ]
    );
    assert_eq!(
        project.tool("save").map(|tool| tool.action),
        Some(Action::Write)
    );
}

#[cfg(test)]
#[test]
fn environment_faults_refused() {
    let scratch = Scratch::new("environment_faults_refused");
    let python = format!("python@sha256:{}", "a".repeat(64));
    let other = format!("python@sha256:{}", "b".repeat(64));
    let base = "fetch = \"read\"\nsave = \"write\"\n";
    let refused = |exec: &str| {
        let manifest = with_tools(&scratch, &format!("{base}exec = {exec}\n"), "");
        read_project(&manifest)
    };

    match refused("{ action = \"run\", image = \"python:3\" }") {
        Err(ProjectFault::Image {
            node_type, image, ..
        }) => {
            assert_eq!((node_type.as_str(), image.as_str()), ("exec", "python:3"));
        }
        other => panic!("expected the tagged image refused, got {other:?}"),
    }
    for name in ["Build", "a b", "-x", ".x", "a/b", ""] {
        match refused(&format!("{{ action = \"run\", container = \"{name}\" }}")) {
            Err(ProjectFault::Container {
                node_type,
                container,
                ..
            }) => {
                assert_eq!((node_type.as_str(), container.as_str()), ("exec", name));
            }
            other => panic!("expected the container {name:?} refused, got {other:?}"),
        }
    }

    let shared = |fetch: &str, exec: &str| {
        let manifest = with_tools(
            &scratch,
            &format!("fetch = {fetch}\nsave = \"write\"\nexec = {exec}\n"),
            "",
        );
        read_project(&manifest)
    };
    for (fetch, exec, shared_by) in [
        // An image and no container, beside a tool naming neither: both in
        // the shared container.
        (
            "\"read\"".to_owned(),
            format!("{{ action = \"run\", image = \"{python}\" }}"),
            SHARED_CONTAINER,
        ),
        (
            format!("{{ action = \"read\", container = \"build\", image = \"{python}\" }}"),
            format!("{{ action = \"run\", container = \"build\", image = \"{other}\" }}"),
            "build",
        ),
        (
            format!("{{ action = \"read\", container = \"build\", image = \"{python}\" }}"),
            "{ action = \"run\", container = \"build\" }".to_owned(),
            "build",
        ),
    ] {
        match shared(&fetch, &exec) {
            Err(ProjectFault::TwoImages {
                node_type,
                first,
                container,
                place,
            }) => {
                assert_eq!(
                    (node_type.as_str(), first.as_str(), container.as_str()),
                    ("exec", "fetch", shared_by)
                );
                let line = std::fs::read_to_string(scratch.path("manifest.toml"))
                    .expect("the manifest")
                    .lines()
                    .position(|line| line.starts_with("exec ="))
                    .expect("the line");
                assert_eq!(place.line, line + 1);
            }
            other => panic!("expected two images in one container refused, got {other:?}"),
        }
    }

    // The controls: a well-formed name, and two tools of one image in one
    // container.
    refused("{ action = \"run\", container = \"b.u_i-l0\" }").expect("the name is read");
    shared(
        &format!("{{ action = \"read\", container = \"build\", image = \"{python}\" }}"),
        &format!("{{ action = \"run\", container = \"build\", image = \"{python}\" }}"),
    )
    .expect("one image in one container is read");
}

#[cfg(test)]
#[test]
fn reads_tool_folders() {
    let scratch = Scratch::new("reads_tool_folders");
    let manifest = with_tools(
        &scratch,
        "fetch = { action = \"read\", container = \"look\", folders = { project = \"read-only\", notes = \"read-only\" } }\nsave = \"write\"\nexec = { action = \"run\", folders = {} }\n",
        "",
    );

    let project = read_project(&manifest).expect("the project reads");

    let views = |node_type: &str| project.tool(node_type).map(|tool| tool.folders.clone());
    assert_eq!(
        views("fetch"),
        Some(BTreeMap::from([
            ("notes".to_owned(), View::ReadOnly),
            ("project".to_owned(), View::ReadOnly),
        ]))
    );
    assert_eq!(views("save"), Some(BTreeMap::new()));
    assert_eq!(views("exec"), Some(BTreeMap::new()));

    let manifest = with_tools(
        &scratch,
        "fetch = \"read\"\nsave = \"write\"\nexec = { action = \"run\", container = \"try\", folders = { project = \"copy\", notes = \"read-only\" } }\n",
        "",
    );
    let project = read_project(&manifest).expect("the project reads");
    assert_eq!(
        project.tool("exec").map(|tool| tool.folders.clone()),
        Some(BTreeMap::from([
            ("notes".to_owned(), View::ReadOnly),
            ("project".to_owned(), View::Copy),
        ]))
    );
}

#[cfg(test)]
#[test]
fn tool_folder_faults_refused() {
    let scratch = Scratch::new("tool_folder_faults_refused");
    let line = |text: &str| {
        std::fs::read_to_string(scratch.path("manifest.toml"))
            .expect("the manifest")
            .lines()
            .position(|line| line.starts_with(text))
            .expect("the line")
            + 1
    };
    let read = |fetch: &str, exec: &str| {
        let manifest = with_tools(
            &scratch,
            &format!("fetch = {fetch}\nsave = \"write\"\nexec = {exec}\n"),
            "",
        );
        read_project(&manifest)
    };

    for view in ["read_only", "rw", "write", "READ-ONLY", ""] {
        match read(
            "\"read\"",
            &format!(
                "{{ action = \"run\", container = \"x\", folders = {{ project = \"{view}\" }} }}"
            ),
        ) {
            Err(ProjectFault::View {
                place,
                node_type,
                folder,
                view: named,
            }) => {
                assert_eq!(
                    (node_type.as_str(), folder.as_str(), named.as_str()),
                    ("exec", "project", view)
                );
                assert_eq!(place.line, line("exec ="));
            }
            other => panic!("expected the view {view:?} refused, got {other:?}"),
        }
    }
    for folders in [
        "1",
        "\"read-only\"",
        "{ project = 1 }",
        "{ project = [\"read-only\"] }",
    ] {
        match read(
            "\"read\"",
            &format!("{{ action = \"run\", container = \"x\", folders = {folders} }}"),
        ) {
            Err(ProjectFault::Manifest {
                place,
                fault: KeyFault::WrongKind { key, .. },
            }) => {
                assert_eq!(key[..3], ["tools", "exec", "folders"], "{folders}");
                assert_eq!(place.line, line("exec ="));
            }
            other => panic!("expected the folders {folders} refused, got {other:?}"),
        }
    }
    for (fetch, exec, second) in [
        (
            "{ action = \"read\", container = \"build\" }",
            "{ action = \"run\", container = \"build\", folders = { project = \"read-only\" } }",
            "exec",
        ),
        // A view and no container, beside save naming neither: both in the
        // shared container.
        (
            "{ action = \"read\", folders = { project = \"read-only\" } }",
            "{ action = \"run\", container = \"x\" }",
            "save",
        ),
        (
            "{ action = \"read\", container = \"build\", folders = { project = \"read-only\" } }",
            "{ action = \"run\", container = \"build\", folders = { notes = \"read-only\" } }",
            "exec",
        ),
    ] {
        match read(fetch, exec) {
            Err(ProjectFault::TwoViews {
                place,
                node_type,
                first,
                ..
            }) => {
                assert_eq!((node_type.as_str(), first.as_str()), (second, "fetch"));
                assert_eq!(place.line, line(&format!("{second} =")));
            }
            other => panic!("expected {fetch} and {exec} refused, got {other:?}"),
        }
    }

    // The control: two tools of one container giving one view.
    read(
        "{ action = \"read\", container = \"build\", folders = { project = \"read-only\" } }",
        "{ action = \"run\", container = \"build\", folders = { project = \"read-only\" } }",
    )
    .expect("one view in one container is read");
}

#[cfg(test)]
#[test]
fn reads_tool_secrets_and_network() {
    let scratch = Scratch::new("reads_tool_secrets_and_network");
    let manifest = with_tools(
        &scratch,
        "fetch = { action = \"read\", container = \"look\" }\nsave = \"write\"\nexec = { action = \"run\", container = \"gh\", secrets = [\"search\", \"github\", \"github\"], network = true }\n",
        "",
    );

    let project = read_project(&manifest).expect("the project reads");

    let reach = |node_type: &str| {
        project
            .tool(node_type)
            .map(|tool| (tool.secrets.clone(), tool.network))
    };
    assert_eq!(
        reach("exec"),
        Some((vec!["github".to_owned(), "search".to_owned()], true))
    );
    assert_eq!(reach("fetch"), Some((Vec::new(), false)));
    assert_eq!(reach("save"), Some((Vec::new(), false)));
}

#[cfg(test)]
#[test]
fn reads_tool_engine() {
    let scratch = Scratch::new("reads_tool_engine");
    let read = |fetch: &str, exec: &str| {
        let manifest = with_tools(
            &scratch,
            &format!("fetch = {fetch}\nsave = \"write\"\nexec = {exec}\n"),
            "",
        );
        read_project(&manifest)
    };
    let project = read(
        "{ action = \"read\", container = \"look\" }",
        "{ action = \"run\", container = \"gate\", docker = true }",
    )
    .expect("the project reads");
    let asks = |node_type: &str| project.tool(node_type).map(|tool| tool.docker);
    assert_eq!(
        (asks("exec"), asks("fetch"), asks("save")),
        (Some(true), Some(false), Some(false))
    );
    match read(
        "\"read\"",
        "{ action = \"run\", container = \"gate\", docker = \"yes\" }",
    ) {
        Err(ProjectFault::Manifest {
            fault: KeyFault::WrongKind { key, .. },
            ..
        }) => assert_eq!(key, ["tools", "exec", "docker"]),
        other => panic!("expected a text for docker refused, got {other:?}"),
    }
}

#[cfg(test)]
#[test]
fn tool_engine_differing_refused() {
    let scratch = Scratch::new("tool_engine_differing_refused");
    let read = |exec: &str| {
        let manifest = with_tools(
            &scratch,
            &format!(
                "fetch = {{ action = \"read\", container = \"gate\", docker = true }}\nsave = \"write\"\nexec = {{ action = \"run\", container = \"gate\"{exec} }}\n"
            ),
            "",
        );
        read_project(&manifest)
    };
    let fault = read("").expect_err("refused");
    let ProjectFault::TwoReaches {
        node_type,
        first,
        container,
        differing,
        ..
    } = &fault
    else {
        panic!("expected the second tool refused, got {fault:?}");
    };
    assert_eq!(
        (node_type.as_str(), first.as_str(), container.as_str()),
        ("exec", "fetch", "gate")
    );
    assert_eq!(*differing, Differing::Docker);
    let shown = fault.to_string();
    assert!(
        shown.contains(
            "the tool exec runs in the container gate asking for a Docker engine otherwise than the tool fetch"
        ),
        "{shown}"
    );

    // The control: both asking.
    read(", docker = true").expect("one container asking alike is read");
}

#[cfg(test)]
#[test]
fn reads_tool_settings_and_when() {
    let scratch = Scratch::new("reads_tool_settings_and_when");
    let manifest = with_tools(
        &scratch,
        "fetch = { action = \"read\", settings = [\"graph_files\"] }\nsave = \"write\"\nexec = { action = \"run\", settings = [\"graph_files\", \"graph\", \"graph\"], when = \"graph\" }\n",
        "",
    );

    let project = read_project(&manifest).expect("the project reads");

    let given = |node_type: &str| {
        project
            .tool(node_type)
            .map(|tool| (tool.settings.clone(), tool.when.clone()))
    };
    assert_eq!(
        given("exec"),
        Some((
            vec!["graph".to_owned(), "graph_files".to_owned()],
            Some("graph".to_owned())
        ))
    );
    assert_eq!(given("fetch"), Some((vec!["graph_files".to_owned()], None)));
    assert_eq!(given("save"), Some((Vec::new(), None)));

    for (entry, key) in [
        (
            "exec = { action = \"run\", settings = \"graph\" }\n",
            "settings",
        ),
        ("exec = { action = \"run\", when = [\"graph\"] }\n", "when"),
    ] {
        let manifest = with_tools(&scratch, entry, "");
        match read_project(&manifest) {
            Err(ProjectFault::Manifest {
                fault: KeyFault::WrongKind { key: found, .. },
                ..
            }) => assert_eq!(found, ["tools", "exec", key]),
            other => panic!("expected {key} refused as the wrong kind, got {other:?}"),
        }
    }
}

#[cfg(test)]
#[test]
fn tool_secrets_and_network_differing_refused() {
    let scratch = Scratch::new("tool_secrets_and_network_differing_refused");
    let read = |fetch: &str, exec: &str| {
        let manifest = with_tools(
            &scratch,
            &format!("fetch = {fetch}\nsave = \"write\"\nexec = {exec}\n"),
            "",
        );
        read_project(&manifest)
    };
    for (fetch, exec, what, second) in [
        (
            "{ action = \"read\", container = \"gh\", secrets = [\"github\"] }",
            "{ action = \"run\", container = \"gh\" }",
            "secrets",
            "exec",
        ),
        (
            "{ action = \"read\", container = \"gh\", secrets = [\"github\"] }",
            "{ action = \"run\", container = \"gh\", secrets = [\"search\"] }",
            "secrets",
            "exec",
        ),
        (
            "{ action = \"read\", container = \"web\", network = true }",
            "{ action = \"run\", container = \"web\", network = false }",
            "the network",
            "exec",
        ),
        // Naming no container, fetch shares the one save runs in.
        (
            "{ action = \"read\", network = true }",
            "\"run\"",
            "the network",
            "save",
        ),
    ] {
        match read(fetch, exec) {
            Err(ProjectFault::TwoReaches {
                node_type,
                first,
                differing,
                ..
            }) => {
                let of = match what {
                    "secrets" => Differing::Secrets,
                    _ => Differing::Network,
                };
                assert_eq!(
                    (node_type.as_str(), first.as_str(), differing),
                    (second, "fetch", of)
                );
            }
            other => panic!("expected {fetch} and {exec} refused, got {other:?}"),
        }
    }
    for (key, value) in [
        ("secrets", "\"github\""),
        ("secrets", "[1]"),
        ("network", "\"yes\""),
    ] {
        match read(
            "\"read\"",
            &format!("{{ action = \"run\", container = \"x\", {key} = {value} }}"),
        ) {
            Err(ProjectFault::Manifest {
                fault: KeyFault::WrongKind { key: named, .. },
                ..
            }) => assert_eq!(named[..3], ["tools", "exec", key]),
            other => panic!("expected {key} = {value} refused, got {other:?}"),
        }
    }
    let shown = read(
        "{ action = \"read\", container = \"gh\", secrets = [\"github\"] }",
        "{ action = \"run\", container = \"gh\" }",
    )
    .expect_err("refused")
    .to_string();
    assert!(
        shown.contains(
            "the tool exec runs in the container gh naming other secrets than the tool fetch"
        ),
        "{shown}"
    );
    let shown = read(
        "{ action = \"read\", container = \"web\", network = true }",
        "{ action = \"run\", container = \"web\" }",
    )
    .expect_err("refused")
    .to_string();
    assert!(
        shown.contains("the tool exec runs in the container web asking for the network otherwise than the tool fetch"),
        "{shown}"
    );

    // The control: two tools of one container asking alike.
    read(
        "{ action = \"read\", container = \"gh\", secrets = [\"github\"], network = true }",
        "{ action = \"run\", container = \"gh\", secrets = [\"github\"], network = true }",
    )
    .expect("one container asking alike is read");
}

// --- workflows performing node types -------------------------------------------

/// A script giving back its `text` input.
#[cfg(test)]
const GIVEN: &str = "local given, host = ...\nreturn host.text(host.output, given.text:render())\n";

/// The workflow invoked below the first: `claim` given its text by its
/// invoker, `echo` bound to it and designated, and `extra` written into its
/// workflow document as given.
#[cfg(test)]
fn below(scratch: &Scratch, types: &str, extra: &str) {
    scratch.write(
        "sub/types.toml",
        format!(
            "[types.given]\nrequired = {{ text = \"note\" }}\noutput = \"note\"\n\n[types.up]\nrequired = {{ start = \"note\" }}\noutput = \"note\"\n{types}"
        ),
    );
    scratch.write(
        "sub/flow.toml",
        format!(
            "name = \"below\"\noutput = \"echo\"\n\n[instances.claim]\nnode_type = \"given\"\n\n[instances.echo]\nnode_type = \"given\"\nbindings = {{ text = \"claim\" }}\n{extra}"
        ),
    );
    scratch.write("sub/given.lua", GIVEN);
    scratch.write(
        "sub/manifest.toml",
        "workflow = \"flow.toml\"\ntypes = [\"types.toml\"]\nbudget = 5\n\n[scripts]\ngiven = \"given.lua\"\n\n[workflows]\nup = \"../manifest.toml\"\n",
    );
}

/// The first workflow: `start` given its text by the run, `done` bound to it
/// and designated; `again` performed by this workflow itself and `below` by
/// the one in `sub/`, declared as `below_type` declares it, with `extra` in the
/// manifest's top. The workflow below it written as [`below`] writes it.
#[cfg(test)]
fn invoking(scratch: &Scratch, below_type: &str, extra: &str) -> std::path::PathBuf {
    below(scratch, "", "");
    scratch.write(
        "types.toml",
        format!(
            "[types.given]\nrequired = {{ text = \"note\" }}\noutput = \"note\"\n\n[types.again]\nrequired = {{ start = \"note\" }}\noutput = \"note\"\n\n{below_type}"
        ),
    );
    scratch.write(
        "flow.toml",
        "name = \"first\"\noutput = \"done\"\n\n[instances.start]\nnode_type = \"given\"\n\n[instances.done]\nnode_type = \"given\"\nbindings = { text = \"start\" }\n",
    );
    scratch.write("given.lua", GIVEN);
    scratch.write(
        "manifest.toml",
        format!(
            "workflow = \"flow.toml\"\ntypes = [\"types.toml\"]\nbudget = 9\n{extra}\n[scripts]\ngiven = \"given.lua\"\n\n[workflows]\nagain = \"manifest.toml\"\nbelow = \"sub/manifest.toml\"\n"
        ),
    )
}

/// The node type the first workflow's `below` matches the workflow below with.
#[cfg(test)]
const BELOW: &str = "[types.below]\nrequired = { claim = \"note\" }\noutput = \"note\"\n";

#[cfg(test)]
#[test]
fn reads_workflows() {
    let scratch = Scratch::new("reads_workflows");
    let manifest = invoking(&scratch, BELOW, "");
    // Read by its full path from the crate's directory, where neither
    // `sub/manifest.toml` nor `manifest.toml` names these files.
    assert!(manifest.is_absolute());
    let projects = read_projects(&manifest).expect("the workflows are read");

    let root = projects.root();
    let named: Vec<(&str, &str)> = root
        .invoked()
        .iter()
        .map(|invoked| (invoked.node_type.as_str(), invoked.manifest.as_str()))
        .collect();
    assert_eq!(
        named,
        [("again", "manifest.toml"), ("below", "sub/manifest.toml")]
    );
    let again = root.invoking("again").expect("again is invoked");
    assert!(
        std::ptr::eq(projects.of(again), projects.root()),
        "a workflow invoking itself is the one project"
    );
    let under = projects.of(root.invoking("below").expect("below is invoked"));
    assert_eq!(under.definition().name, "below");
    assert_eq!(
        under.manifest(),
        scratch
            .root()
            .join("sub/manifest.toml")
            .display()
            .to_string()
    );
    let up = under.invoking("up").expect("up is invoked");
    assert!(
        std::ptr::eq(projects.of(up), projects.root()),
        "a path going up names the first manifest, read once"
    );
    assert_eq!(projects.each().count(), 2, "each manifest read once");

    let fills = |invoked: &Invoked| -> Vec<(String, String, String)> { invoked.fills().to_vec() };
    let one = |parameter: &str, instance: &str, filled: &str| {
        vec![(parameter.to_owned(), instance.to_owned(), filled.to_owned())]
    };
    assert_eq!(fills(again), one("start", "start", "text"));
    assert_eq!(
        fills(root.invoking("below").expect("below")),
        one("claim", "claim", "text")
    );
    assert_eq!(fills(up), one("start", "start", "text"));

    // `read_project` gives the first alone, having read them all.
    let alone = read_project(&manifest).expect("read");
    assert_eq!(alone.definition().name, "first");
    assert_eq!(alone.invoked().len(), 2);

    // A manifest reached through a link reads what it names beside the link,
    // as a manifest always did; only its identity is the file it resolves to.
    #[cfg(unix)]
    {
        let real = scratch.write("real/manifest.toml", "not read for its files");
        std::fs::write(
            &real,
            std::fs::read(scratch.path("sub/manifest.toml")).expect("below"),
        )
        .expect("the real manifest");
        for file in ["flow.toml", "types.toml", "given.lua"] {
            let text = std::fs::read(scratch.path(&format!("sub/{file}"))).expect("a file");
            scratch.write(&format!("link/{file}"), text);
        }
        std::os::unix::fs::symlink(&real, scratch.path("link/manifest.toml")).expect("a link");
        let linked = read_projects(&scratch.path("link/manifest.toml"))
            .expect("the files beside the link are read");
        assert_eq!(linked.root().definition().name, "below");
    }
}

#[cfg(test)]
#[test]
fn invoked_unreadable_refused() {
    let scratch = Scratch::new("invoked_unreadable_refused");
    let manifest = invoking(&scratch, BELOW, "");
    let text = std::fs::read_to_string(&manifest).expect("the manifest");

    // A manifest that is not there, named as the naming manifest writes it.
    let missing = scratch.write(
        "manifest.toml",
        text.replace("\"sub/manifest.toml\"", "\"nowhere/manifest.toml\""),
    );
    match read_projects(&missing) {
        Err(ProjectFault::File(FileFault::Unreadable { file, .. })) => {
            assert_eq!(file, "nowhere/manifest.toml");
        }
        other => panic!("expected the missing manifest named, got {other:?}"),
    }

    // A misspelt key in the one below: refused at that key, in that file.
    scratch.write("manifest.toml", &text);
    let below_text = std::fs::read_to_string(scratch.path("sub/manifest.toml")).expect("below");
    scratch.write(
        "sub/manifest.toml",
        below_text.replace("budget = 5", "budgett = 5"),
    );
    match read_projects(&manifest) {
        Err(ProjectFault::Invoked {
            manifest: named,
            fault,
        }) => {
            assert_eq!(
                named,
                scratch
                    .root()
                    .join("sub/manifest.toml")
                    .display()
                    .to_string()
            );
            match *fault {
                ProjectFault::Manifest {
                    place,
                    fault: KeyFault::Unexpected { .. },
                } => {
                    assert_eq!(place.file, named);
                    assert_eq!(place.line, 3);
                }
                other => panic!("expected the misspelt key, got {other:?}"),
            }
        }
        other => panic!("expected the workflow below refused, got {other:?}"),
    }
}

#[cfg(test)]
#[test]
fn mismatched_invocation_refused() {
    let scratch = Scratch::new("mismatched_invocation_refused");
    let mismatches = |below_type: &str, extra: &str| -> Vec<(String, String, Mismatch)> {
        match read_projects(&invoking(&scratch, below_type, extra)) {
            Err(ProjectFault::Mismatched(mismatched)) => mismatched
                .into_iter()
                .map(|m| (m.node_type, m.manifest, m.mismatch))
                .collect(),
            other => panic!("expected a mismatch for {below_type:?}, got {other:?}"),
        }
    };
    let below = |mismatch: Mismatch| ("below".to_owned(), "sub/manifest.toml".to_owned(), mismatch);
    let unfilled = Mismatch::Unfilled {
        instance: "claim".to_owned(),
        parameter: "text".to_owned(),
    };

    assert_eq!(mismatches("", ""), [below(Mismatch::Undeclared)]);
    assert_eq!(
        mismatches(
            "[types.below]\nrequired = { nothing = \"note\" }\noutput = \"note\"\n",
            ""
        ),
        [
            below(Mismatch::NoInstance {
                parameter: "nothing".to_owned()
            }),
            below(unfilled.clone()),
        ],
        "two mismatches of one node type, both named"
    );
    assert_eq!(
        mismatches(
            "[types.below]\nrequired = { claim = \"Note\" }\noutput = \"note\"\n",
            ""
        ),
        [below(Mismatch::ParameterType {
            parameter: "claim".to_owned(),
            declared: "Note".to_owned(),
            invoked: "note".to_owned(),
        })]
    );
    assert_eq!(
        mismatches("[types.below]\noutput = \"note\"\n", ""),
        [below(unfilled)]
    );
    assert_eq!(
        mismatches(
            "[types.below]\nrequired = { claim = \"note\" }\noutput = \"verdict\"\n",
            ""
        ),
        [below(Mismatch::Output {
            declared: Some("verdict".to_owned()),
            invoked: "note".to_owned(),
        })]
    );

    // Endings declared where the workflow names none, said as a sentence.
    let endings = mismatches(
        "[types.below]\nrequired = { claim = \"note\" }\noutput = \"note\"\nendings = [\"a\", \"b\"]\n",
        "",
    );
    assert_eq!(
        endings,
        [below(Mismatch::Endings {
            declared: vec!["a".to_owned(), "b".to_owned()],
            invoked: Vec::new(),
        })]
    );
    assert_eq!(
        endings[0].2.to_string(),
        "it declares the endings 'a', 'b', and the workflow names none"
    );

    // An instance with two parameters nothing binds.
    invoking(&scratch, BELOW, "");
    below_two(&scratch);
    match read_projects(&scratch.path("manifest.toml")) {
        Err(ProjectFault::Mismatched(mismatched)) => {
            let found: Vec<&Mismatch> = mismatched.iter().map(|m| &m.mismatch).collect();
            assert_eq!(
                found,
                [&Mismatch::NotOneUnbound {
                    parameter: "pair".to_owned(),
                    unbound: vec!["a".to_owned(), "b".to_owned()],
                }]
            );
        }
        other => panic!("expected two unbound parameters refused, got {other:?}"),
    }

    // Named both as a script's and a workflow's.
    let manifest = invoking(&scratch, BELOW, "");
    let text = std::fs::read_to_string(&manifest).expect("the manifest");
    let twice = "given = \"given.lua\"\nbelow = \"given.lua\"\n";
    scratch.write(
        "manifest.toml",
        text.replace("given = \"given.lua\"\n", twice),
    );
    match read_projects(&manifest) {
        Err(ProjectFault::PerformedTwice {
            node_type,
            first,
            second,
            ..
        }) => assert_eq!(
            (node_type.as_str(), first, second),
            ("below", "a script", "a workflow")
        ),
        other => panic!("expected a node type performed two ways refused, got {other:?}"),
    }

    // The control: matching in every respect.
    read_projects(&invoking(&scratch, BELOW, "")).expect("a matching invocation is read");
}

#[cfg(test)]
#[test]
fn person_with_endings_refused() {
    // A node type a person performs declaring endings is refused where the person is named; the
    // same without endings is read.
    let scratch = Scratch::new("person_with_endings_refused");
    let asked = |endings: &str| {
        let manifest = invoking(
            &scratch,
            &format!(
                "{BELOW}\n[types.asked]\nrequired = {{ text = \"note\" }}\noutput = \"note\"\n{endings}"
            ),
            "persons = [\"asked\"]\n",
        );
        let flow = std::fs::read_to_string(scratch.path("flow.toml")).expect("the flow");
        scratch.write(
            "flow.toml",
            format!("{flow}\n[instances.ask]\nnode_type = \"asked\"\nbindings = {{ text = \"start\" }}\n"),
        );
        read_projects(&manifest)
    };
    match asked("endings = [\"yes\", \"no\"]\n") {
        Err(fault @ ProjectFault::PersonWithEndings { .. }) => {
            let ProjectFault::PersonWithEndings { place, node_type } = &fault else {
                unreachable!("matched above")
            };
            assert_eq!((node_type.as_str(), place.line), ("asked", 4));
            assert!(
                fault.to_string().ends_with(
                    "asked is named as performed by a person and declares endings, and a person's answer names no ending"
                ),
                "{fault}"
            );
        }
        other => panic!("expected the person's endings refused, got {other:?}"),
    }
    asked("").expect("a person's step without endings is read");
}

/// The workflow below given an instance `pair` with two parameters nothing
/// binds, which `below` fills by name.
#[cfg(test)]
fn below_two(scratch: &Scratch) {
    below(
        scratch,
        "\n[types.two]\nrequired = { a = \"note\", b = \"note\" }\noutput = \"note\"\n",
        "\n[instances.pair]\nnode_type = \"two\"\n",
    );
    let manifest = std::fs::read_to_string(scratch.path("sub/manifest.toml")).expect("below");
    scratch.write(
        "sub/manifest.toml",
        manifest.replace(
            "given = \"given.lua\"\n",
            "given = \"given.lua\"\ntwo = \"given.lua\"\n",
        ),
    );
    scratch.write(
        "types.toml",
        "[types.given]\nrequired = { text = \"note\" }\noutput = \"note\"\n\n[types.again]\nrequired = { start = \"note\" }\noutput = \"note\"\n\n[types.below]\nrequired = { claim = \"note\", pair = \"note\" }\noutput = \"note\"\n",
    );
}

// --- globals handed on ---------------------------------------------------------

/// Three workflows in `scratch`, invoking one another as `mid` and `low`, and the first itself as
/// `again`: `again_lists` and `mid_lists` are added to those two node types, and `claim` names the
/// instance the lowest takes its text at. Returns the first's manifest.
#[cfg(test)]
fn handing(scratch: &Scratch, again_lists: &str, mid_lists: &str, claim: &str) -> PathBuf {
    let given = "[types.given]\nrequired = { text = \"note\" }\noutput = \"note\"\n";
    let manifest = |scripts: &str, workflows: &str| {
        let scripts: Vec<String> = scripts
            .split(' ')
            .map(|name| format!("{name} = \"given.lua\"\n"))
            .collect();
        format!(
            "workflow = \"flow.toml\"\ntypes = [\"types.toml\"]\n\n[scripts]\n{}{workflows}",
            scripts.concat()
        )
    };
    for folder in ["", "mid/", "low/"] {
        scratch.write(&format!("{folder}given.lua"), GIVEN);
    }
    scratch.write(
        "low/types.toml",
        format!(
            "{given}\n[types.ruled]\nrequired = {{ text = \"note\" }}\nglobals = [\"rules\", \"issue\"]\noutput = \"note\"\n\n[types.noted]\nrequired = {{ text = \"note\" }}\nglobals = [\"note\"]\noutput = \"note\"\n"
        ),
    );
    scratch.write(
        "low/flow.toml",
        format!(
            "name = \"low\"\noutput = \"last\"\n\n[globals]\nnote = \"{claim}\"\n\n[instances.last]\nnode_type = \"noted\"\nbindings = {{ text = \"seen\" }}\n\n[instances.seen]\nnode_type = \"ruled\"\nbindings = {{ text = \"{claim}\" }}\n\n[instances.{claim}]\nnode_type = \"given\"\n"
        ),
    );
    scratch.write("low/manifest.toml", manifest("given ruled noted", ""));
    scratch.write(
        "mid/types.toml",
        format!(
            "{given}\n[types.read]\nrequired = {{ text = \"note\" }}\noutput = \"issue\"\n\n[types.low]\nrequired = {{ {claim} = \"note\" }}\noutput = \"note\"\n"
        ),
    );
    scratch.write(
        "mid/flow.toml",
        format!(
            "name = \"mid\"\noutput = \"under\"\n\n[globals]\nissue = \"reading\"\n\n[instances.claim]\nnode_type = \"given\"\n\n[instances.under]\nnode_type = \"low\"\nbindings = {{ {claim} = \"claim\" }}\n\n[instances.reading]\nnode_type = \"read\"\nbindings = {{ text = \"claim\" }}\n"
        ),
    );
    scratch.write(
        "mid/manifest.toml",
        manifest(
            "given read",
            "\n[workflows]\nlow = \"../low/manifest.toml\"\n",
        ),
    );
    scratch.write(
        "types.toml",
        format!(
            "{given}\n[types.planned]\nrequired = {{ text = \"note\" }}\nglobals = [\"plan\"]\noutput = \"note\"\n\n[types.mid]\nrequired = {{ claim = \"note\" }}\noutput = \"note\"\n{mid_lists}\n[types.again]\nrequired = {{ start = \"note\" }}\noutput = \"note\"\n{again_lists}"
        ),
    );
    scratch.write(
        "flow.toml",
        "name = \"top\"\noutput = \"over\"\n\n[instances.start]\nnode_type = \"given\"\n\n[instances.under]\nnode_type = \"mid\"\nbindings = { claim = \"start\" }\n\n[instances.planning]\nnode_type = \"planned\"\nbindings = { text = \"under\" }\n\n[instances.over]\nnode_type = \"again\"\nbindings = { start = \"planning\" }\n",
    );
    scratch.write(
        "manifest.toml",
        manifest(
            "given planned",
            "\n[workflows]\nagain = \"manifest.toml\"\nmid = \"mid/manifest.toml\"\n",
        ),
    )
}

/// The globals `node_type` of `project` reads, by name.
#[cfg(test)]
fn reads<'p>(project: &'p Project, node_type: &str) -> Vec<&'p str> {
    let mut declared = project.definition().node_types.iter();
    let declared = declared.find(|declared| declared.name == node_type);
    let declared = declared.expect("the node type is declared");
    declared.globals.iter().map(ContextType::as_str).collect()
}

#[cfg(test)]
#[test]
fn invoking_type_reads_what_is_needed() {
    let scratch = Scratch::new("invoking_type_reads_what_is_needed");
    let projects = read_projects(&handing(&scratch, "", "", "claim")).expect("read");
    let top = projects.root();
    let mid = projects.of(top.invoking("mid").expect("mid is invoked"));
    let low = projects.of(mid.invoking("low").expect("low is invoked"));

    // By name and not in the order the lowest reads them; the note it supplies is none of them,
    // nor is the issue the middle one supplies for the first.
    assert_eq!(reads(low, "ruled"), ["rules", "issue"]);
    assert_eq!(reads(mid, "low"), ["issue", "rules"]);
    assert_eq!(reads(top, "mid"), ["rules"]);
    // The first invoking itself needs all it needs, once more.
    assert_eq!(reads(top, "again"), ["plan", "rules"]);
    let needed: Vec<(String, Vec<String>)> = top
        .definition()
        .globals_needed()
        .into_iter()
        .map(|read| (read.context_type.as_str().to_owned(), read.readers))
        .collect();
    let readers = |names: [&str; 2]| names.map(str::to_owned).to_vec();
    assert_eq!(
        needed,
        [
            ("rules".to_owned(), readers(["under", "over"])),
            ("plan".to_owned(), readers(["planning", "over"])),
        ]
    );
    for project in projects.each() {
        let defects = agconflo_core::validate_wiring(project.definition());
        assert_eq!(defects, [], "{}", project.manifest());
    }

    // One the document lists as well is read once, in the document's place.
    let listed = handing(&scratch, "globals = [\"rules\"]\n", "", "claim");
    let projects = read_projects(&listed).expect("read");
    assert_eq!(reads(projects.root(), "again"), ["rules", "plan"]);
}

#[cfg(test)]
#[test]
fn mismatched_globals_refused() {
    let scratch = Scratch::new("mismatched_globals_refused");
    let refused = |manifest: &Path| match read_projects(manifest) {
        Err(fault) => {
            let told = fault.to_string();
            let within = scratch.root().display().to_string();
            told.replace(&within, "")
        }
        Ok(_) => panic!("expected the manifest refused"),
    };

    // One the workflow supplies itself, one it reads nowhere, and one only the invoking node
    // type's own listing would make it read.
    let own = handing(&scratch, "", "globals = [\"issue\", \"lore\"]\n", "claim");
    assert_eq!(
        refused(&own),
        "/manifest.toml:10:1: mid, performed by the workflow mid/manifest.toml: it lists the global issue, which the workflow takes from no run invoking it; /manifest.toml:10:1: mid, performed by the workflow mid/manifest.toml: it lists the global lore, which the workflow takes from no run invoking it"
    );
    let itself = handing(&scratch, "globals = [\"lore\"]\n", "", "claim");
    assert_eq!(
        refused(&itself),
        "/manifest.toml:9:1: again, performed by the workflow manifest.toml: it lists the global lore, which the workflow takes from no run invoking it"
    );

    // A parameter names the invoked workflow's instance, which is named as a global it needs.
    let named = handing(&scratch, "", "", "rules");
    assert_eq!(
        refused(&named),
        "in the workflow /mid/manifest.toml: /mid/manifest.toml:9:1: low, performed by the workflow ../low/manifest.toml: its parameter rules is named as the global rules the workflow needs, and a step is given each input under its name; give the parameter another name and say under fills what it fills"
    );

    read_projects(&handing(&scratch, "", "", "claim")).expect("a matching project is read");
}

#[cfg(test)]
#[test]
fn supplier_invoking_a_reader_reported() {
    let scratch = Scratch::new("supplier_invoking_a_reader_reported");
    let manifest = handing(&scratch, "", "", "claim");
    // The lowest no longer supplies the note it reads, and the middle one takes it from the step
    // invoking the lowest, which waits for it.
    for (file, was, now) in [
        ("low/flow.toml", "[globals]\nnote = \"claim\"\n", ""),
        (
            "mid/flow.toml",
            "issue = \"reading\"\n",
            "issue = \"reading\"\nnote = \"under\"\n",
        ),
    ] {
        let text = std::fs::read_to_string(scratch.path(file)).expect("the workflow");
        assert!(text.contains(was), "{text}");
        scratch.write(file, text.replace(was, now));
    }
    let projects = read_projects(&manifest).expect("read");
    let mid = projects.of(projects.root().invoking("mid").expect("mid is invoked"));
    let told: Vec<String> = agconflo_core::validate_wiring(mid.definition())
        .iter()
        .map(ToString::to_string)
        .collect();
    assert_eq!(
        told,
        ["the node 'under' supplies the global 'note' and reads it, so it can never run"]
    );
}

#[cfg(test)]
#[test]
fn an_ending_on_a_branch_gives_back_its_input() {
    // The invoked workflow ends on a branch of `ask`, giving back its input: held to the invoking
    // node type's output by that input's type.
    let scratch = Scratch::new("an_ending_on_a_branch_gives_back_its_input");
    scratch.write(
        "below/types.toml",
        "[types.ask]\nrequired = { q = \"note\" }\nroutes = true\n",
    );
    scratch.write(
        "below/flow.toml",
        "name = \"below\"\nendings = { stop = { from = \"ask\", branch = \"stop\", input = \"q\" } }\n\n[instances.ask]\nnode_type = \"ask\"\nbranches = { stop = [] }\n",
    );
    scratch.write(
        "below/manifest.toml",
        "workflow = \"flow.toml\"\ntypes = [\"types.toml\"]\npersons = [\"ask\"]\n",
    );
    scratch.write(
        "flow.toml",
        "name = \"top\"\nendings = { stop = { from = \"b\", ending = \"stop\" } }\n\n[instances.b]\nnode_type = \"below\"\n",
    );
    scratch.write(
        "manifest.toml",
        "workflow = \"flow.toml\"\ntypes = [\"types.toml\"]\n\n[workflows]\nbelow = \"below/manifest.toml\"\n",
    );
    let read = |output: &str| {
        scratch.write(
            "types.toml",
            format!(
                "[types.below]\nrequired = {{ ask = \"note\" }}\noutput = \"{output}\"\nendings = [\"stop\"]\n"
            ),
        );
        read_projects(&scratch.path("manifest.toml"))
    };
    read("note").expect("the input's type given back");
    match read("verdict") {
        Err(ProjectFault::Mismatched(mismatched)) => assert_eq!(
            mismatched[0].mismatch,
            Mismatch::Output {
                declared: Some("verdict".to_owned()),
                invoked: "note".to_owned(),
            }
        ),
        other => panic!("expected the output refused, got {other:?}"),
    }
}

#[cfg(test)]
#[test]
fn tool_results_read() {
    let scratch = Scratch::new("project_tool_results_read");
    let manifest = with_tools(
        &scratch,
        "fetch = \"read\"\nsave = { action = \"run\", command = 'true', must_succeed = false }\nexec = { action = \"run\", command = 'true', must_succeed = true }\n",
        "",
    );
    let project = read_project(&manifest).expect("the project reads");
    let must = |node_type: &str| project.tool(node_type).map(|tool| tool.must_succeed);
    assert_eq!(
        (must("fetch"), must("save"), must("exec")),
        (Some(false), Some(false), Some(true))
    );

    let manifest = with_tools(
        &scratch,
        "fetch = \"read\"\nsave = \"write\"\nexec = { action = \"run\", command = 'true', must_succeed = \"yes\" }\n",
        "",
    );
    let (_, fault) = manifest_fault(read_project(&manifest));
    assert_eq!(
        fault.to_string(),
        "tools.exec.must_succeed holds a string, not true or false"
    );
}

/// The place and the fault the manifest with `exec` as its entry is refused with, its node type
/// declaring `endings`; `None` where the project reads.
#[cfg(test)]
fn tool_result(scratch: &Scratch, exec: &str, endings: &str) -> Option<(Place, String)> {
    let manifest = with_tools(
        scratch,
        &format!("fetch = \"read\"\nsave = \"write\"\nexec = {exec}\n"),
        "",
    );
    let types = std::fs::read_to_string(scratch.path("tools.toml")).expect("the tools' types");
    let declared = format!("[types.exec]\nendings = [{endings}]\n");
    assert!(types.contains("[types.exec]\n"), "{types}");
    scratch.write("tools.toml", types.replace("[types.exec]\n", &declared));
    match read_project(&manifest) {
        Ok(_) => None,
        Err(refused @ ProjectFault::ToolResult { .. }) => {
            let ProjectFault::ToolResult { place, .. } = refused.clone() else {
                unreachable!("matched as one")
            };
            Some((place, refused.to_string()))
        }
        Err(other) => panic!("expected a tool's result refused, got {other}"),
    }
}

#[cfg(test)]
#[test]
fn tool_result_faults_refused() {
    let scratch = Scratch::new("project_tool_result_faults_refused");
    let fixed = "{ action = \"run\", command = 'true' }";
    let must = "{ action = \"run\", command = 'true', must_succeed = true }";
    let two = "\"passed\", \"failed\"";
    for (exec, endings) in [
        (fixed, ""),
        (fixed, two),
        (must, ""),
        ("\"run\"", ""),
        (
            "{ action = \"run\", command = 'true', must_succeed = false }",
            two,
        ),
        ("{ action = \"run\", must_succeed = false }", ""),
    ] {
        assert_eq!(tool_result(&scratch, exec, endings), None, "{exec}");
    }

    for (exec, endings, said) in [
        (
            "{ action = \"run\", must_succeed = true }",
            "",
            "the tool exec has to succeed and fixes no command; what an exit status means is known only of a command the manifest fixes",
        ),
        (
            "{ action = \"read\", must_succeed = true }",
            "",
            "the tool exec has to succeed and fixes no command; what an exit status means is known only of a command the manifest fixes",
        ),
        (
            must,
            two,
            "the tool exec has to succeed, and its node type declares endings, of which it could then reach the first alone; leave out one of the two",
        ),
        (
            "\"run\"",
            two,
            "the tool exec reaches none of the endings its node type declares; only a run tool whose command the manifest fixes ends by its exit status",
        ),
        (
            "\"read\"",
            two,
            "the tool exec reaches none of the endings its node type declares; only a run tool whose command the manifest fixes ends by its exit status",
        ),
        (
            fixed,
            "\"passed\"",
            "the tool exec ends by its command's exit status, at one ending for 0 and at another for any other, and its node type declares 1; declare two",
        ),
        (
            fixed,
            "\"passed\", \"failed\", \"broken\"",
            "the tool exec ends by its command's exit status, at one ending for 0 and at another for any other, and its node type declares 3; declare two",
        ),
    ] {
        let (place, told) = tool_result(&scratch, exec, endings).expect("refused");
        assert_eq!(told, format!("{place}: {said}"));
        let written = std::fs::read_to_string(scratch.path("manifest.toml")).expect("the manifest");
        let line = written.lines().nth(place.line - 1).expect("the line");
        assert!(line.starts_with("exec = "), "{line}");
        let at = if exec.contains("must_succeed") {
            line.find("true }").expect("the value")
        } else {
            0
        };
        assert_eq!(place.column, at + 1, "{line}");
    }
}

#[cfg(test)]
#[test]
fn tool_list_read() {
    let scratch = Scratch::new("project_tool_list_read");
    let manifest = with_tools(
        &scratch,
        "fetch = \"read\"\nsave = { action = \"run\", command = 'true', list = \"\\n\" }\nexec = { action = \"run\", command = 'true', list = \"\\n---\\n\", must_succeed = true }\n",
        "",
    );
    let project = read_project(&manifest).expect("the project reads");
    let said = |node_type: &str| {
        let tool = project.tool(node_type).expect("the tool");
        (tool.list.as_deref(), tool.must_succeed)
    };
    assert_eq!(said("fetch"), (None, false));
    assert_eq!(said("save"), (Some("\n"), true), "it implies a success");
    assert_eq!(said("exec"), (Some("\n---\n"), true));

    for (list, told) in [
        (
            "\"\"",
            "tools.exec.list holds an empty string, not what separates the items of a list",
        ),
        ("true", "tools.exec.list holds a boolean, not a string"),
    ] {
        let manifest = with_tools(
            &scratch,
            &format!(
                "fetch = \"read\"\nsave = \"write\"\nexec = {{ action = \"run\", command = 'true', list = {list} }}\n"
            ),
            "",
        );
        let (place, fault) = manifest_fault(read_project(&manifest));
        assert_eq!(fault.to_string(), told);
        let written = std::fs::read_to_string(&manifest).expect("the manifest");
        let line = written.lines().nth(place.line - 1).expect("the line");
        assert_eq!(line.find(&format!("{list} }}")), Some(place.column - 1));
    }
}

#[cfg(test)]
#[test]
fn tool_list_faults_refused() {
    let scratch = Scratch::new("project_tool_list_faults_refused");
    for (exec, endings, said) in [
        (
            "{ action = \"run\", list = \"\\n\" }",
            "",
            "the tool exec prints a list and fixes no command; what a command prints is known only of one the manifest fixes",
        ),
        (
            "{ action = \"run\", command = 'true', list = \"\\n\" }",
            "\"passed\", \"failed\"",
            "the tool exec prints a list, and its node type declares endings, of which it could reach the first alone, as a list is there only where its command succeeds; leave out one of the two",
        ),
        (
            "{ action = \"run\", command = 'true', must_succeed = false, list = \"\\n\" }",
            "",
            "the tool exec prints a list, which is there only where its command succeeds, and its entry says must_succeed = false; leave that out",
        ),
    ] {
        let (place, told) = tool_result(&scratch, exec, endings).expect("refused");
        assert_eq!(told, format!("{place}: {said}"));
        let written = std::fs::read_to_string(scratch.path("manifest.toml")).expect("the manifest");
        let line = written.lines().nth(place.line - 1).expect("the line");
        assert_eq!(line.find("\"\\n\" }"), Some(place.column - 1), "{line}");
    }
}

#[cfg(test)]
#[test]
fn person_used_by_a_script_refused() {
    let scratch = Scratch::new("project_person_used_by_a_script_refused");
    let manifest = with_tools(
        &scratch,
        "fetch = \"read\"\nsave = \"write\"\nexec = \"run\"\n",
        "",
    );
    let flow = std::fs::read_to_string(scratch.path("tool-flow.toml")).expect("the workflow");
    let using = |uses: &str| {
        scratch.write(
            "tool-flow.toml",
            flow.replace(
                "[instances.polished]\n",
                &format!("[instances.polished]\nuses = [{uses}]\n"),
            ),
        );
        read_project(&manifest)
    };

    // A tool, a scripted type and one nothing declares are no person's.
    let project = using("\"exec\", \"draft\", \"ghost\"").expect("the project reads");
    let polished = project
        .definition()
        .instances
        .iter()
        .find(|instance| instance.name == "polished")
        .expect("the instance");
    assert_eq!(polished.uses, ["exec", "draft", "ghost"]);

    match using("\"exec\", \"review\"") {
        Err(refused @ ProjectFault::PersonUsed { .. }) => {
            let ProjectFault::PersonUsed { place, .. } = &refused else {
                unreachable!("matched as one")
            };
            assert_eq!(
                refused.to_string(),
                format!(
                    "{place}: review is named as performed by a person, and the script of polished uses it; a script waits for no person, so give the person a step of the workflow's own"
                )
            );
            let written = std::fs::read_to_string(&manifest).expect("the manifest");
            let line = written.lines().nth(place.line - 1).expect("the line");
            assert_eq!(line.find("\"review\""), Some(place.column - 1), "{line}");
        }
        other => panic!("expected the person refused, got {other:?}"),
    }
}

// --- what an entry's fills say ---------------------------------------------------

/// A project in `scratch` whose node type `edit`, requiring `required`, the workflow in `edit/`
/// performs by the entry `entry`. That one's `edit` takes `item`, `approach` and a `hint` it is
/// bound to be given by `more`, which takes `text`; `a.b` and `a` have two parameters written alike.
#[cfg(test)]
fn filling(scratch: &Scratch, required: &str, entry: &str, twins: bool) -> PathBuf {
    let types = "[types.given]\nrequired = { text = \"note\" }\noutput = \"note\"\n\n[types.edit]\nrequired = { item = \"note\", approach = \"plan\", hint = \"note\" }\noutput = \"note\"\n\n[types.c]\nrequired = { c = \"note\" }\noutput = \"note\"\n\n[types.bc]\nrequired = { \"b.c\" = \"note\" }\noutput = \"note\"\n";
    let alike = if twins {
        "\n[instances.\"a.b\"]\nnode_type = \"c\"\n\n[instances.a]\nnode_type = \"bc\"\n"
    } else {
        ""
    };
    let scripts = "[scripts]\ngiven = \"given.lua\"\nc = \"given.lua\"\nbc = \"given.lua\"\n";
    scratch.write("edit/given.lua", GIVEN);
    scratch.write("edit/types.toml", types);
    scratch.write(
        "edit/flow.toml",
        format!(
            "name = \"edit\"\noutput = \"edit\"\n\n[instances.edit]\nnode_type = \"edit\"\nbindings = {{ hint = \"more\" }}\n\n[instances.more]\nnode_type = \"given\"\n{alike}"
        ),
    );
    scratch.write(
        "edit/manifest.toml",
        format!(
            "workflow = \"flow.toml\"\ntypes = [\"types.toml\"]\n\n{scripts}edit = \"given.lua\"\n"
        ),
    );
    scratch.write("given.lua", GIVEN);
    scratch.write(
        "types.toml",
        format!(
            "[types.given]\nrequired = {{ text = \"note\" }}\noutput = \"note\"\n\n[types.edit]\nrequired = {{ {required} }}\noutput = \"note\"\n"
        ),
    );
    scratch.write(
        "flow.toml",
        "name = \"top\"\noutput = \"start\"\n\n[instances.start]\nnode_type = \"given\"\n",
    );
    scratch.write(
        "manifest.toml",
        format!(
            "workflow = \"flow.toml\"\ntypes = [\"types.toml\"]\n\n[scripts]\ngiven = \"given.lua\"\n\n[workflows]\nedit = {entry}\n"
        ),
    )
}

#[cfg(test)]
#[test]
fn fills_read_and_matched() {
    let scratch = Scratch::new("project_fills_read_and_matched");
    let filled = |required: &str, entry: &str| -> Vec<String> {
        let projects =
            read_projects(&filling(&scratch, required, entry, false)).expect("the entry is read");
        let invoked = projects.root().invoking("edit").expect("invoked");
        assert_eq!(invoked.manifest, "edit/manifest.toml");
        let every = invoked.fills().iter();
        every
            .map(|(parameter, instance, its)| format!("{parameter}>{instance}>{its}"))
            .collect()
    };
    // All said, in the order the node type declares them and not the entry's.
    let of_two = "item = \"note\", approach = \"plan\", more = \"note\"";
    assert_eq!(
        filled(
            of_two,
            "{ manifest = \"edit/manifest.toml\", fills = { more = \"more.text\", approach = \"edit.approach\", item = \"edit.item\" } }"
        ),
        ["item>edit>item", "approach>edit>approach", "more>more>text"]
    );
    // The short form beside it: `more` by its own name, and `edit` what is left on that instance.
    assert_eq!(
        filled(
            "edit = \"note\", how = \"plan\", more = \"note\"",
            "{ manifest = \"edit/manifest.toml\", fills = { how = \"edit.approach\" } }"
        ),
        ["edit>edit>item", "how>edit>approach", "more>more>text"]
    );
    // A parameter named as an instance may be said to fill another.
    assert_eq!(
        filled(
            "more = \"note\", how = \"plan\", edit = \"note\"",
            "{ manifest = \"edit/manifest.toml\", fills = { more = \"edit.item\", how = \"edit.approach\", edit = \"more.text\" } }"
        ),
        ["more>edit>item", "how>edit>approach", "edit>more>text"]
    );

    // An entry of the wrong kind, and a table with a key it does not take, without its manifest,
    // or whose fills are no texts, each refused where it is written.
    for (entry, at, told) in [
        (
            "7",
            "7",
            "workflows.edit holds an integer, not a manifest's path or a table",
        ),
        (
            "{ manifest = \"edit/manifest.toml\", fill = {} }",
            "fill = ",
            "workflows.edit.fill is not a key",
        ),
        (
            "{ fills = {} }",
            "workflow = ",
            "workflows.edit.manifest is missing",
        ),
        (
            "{ manifest = 7 }",
            "7",
            "workflows.edit.manifest holds an integer, not a string",
        ),
        (
            "{ manifest = \"edit/manifest.toml\", fills = \"edit.item\" }",
            "\"edit.item\"",
            "workflows.edit.fills holds a string, not a table",
        ),
        (
            "{ manifest = \"edit/manifest.toml\", fills = { item = [\"edit\", \"item\"] } }",
            "[\"edit\"",
            "workflows.edit.fills.item holds an array, not a string",
        ),
    ] {
        let manifest = filling(&scratch, of_two, entry, false);
        let (place, fault) = manifest_fault(read_project(&manifest));
        assert!(fault.to_string().starts_with(told), "{entry}: {fault}");
        let written = std::fs::read_to_string(&manifest).expect("the manifest");
        let line = written.lines().nth(place.line - 1).expect("the line");
        assert_eq!(line.find(at), Some(place.column - 1), "{line}");
    }
}

#[cfg(test)]
#[test]
fn fills_amiss_refused() {
    let scratch = Scratch::new("project_fills_amiss_refused");
    // What each mismatch says, and the text of the manifest it is placed at.
    let told = |required: &str, fills: &str, twins: bool| -> Vec<(String, String)> {
        let entry = format!("{{ manifest = \"edit/manifest.toml\", fills = {{ {fills} }} }}");
        let manifest = filling(&scratch, required, &entry, twins);
        let written = std::fs::read_to_string(&manifest).expect("the manifest");
        match read_projects(&manifest) {
            Err(ProjectFault::Mismatched(mismatched)) => mismatched
                .iter()
                .map(|found| {
                    let line = written.lines().nth(found.place.line - 1).expect("a line");
                    let at = &line[found.place.column - 1..];
                    let at = at.split([',', ' ']).next().expect("a word");
                    (found.mismatch.to_string(), at.to_owned())
                })
                .collect(),
            other => panic!("expected a mismatch for {fills}, got {other:?}"),
        }
    };
    let said = |found: &[(&str, &str)]| -> Vec<(String, String)> {
        let every = found.iter();
        every
            .map(|(told, at)| ((*told).to_owned(), (*at).to_owned()))
            .collect()
    };
    let three = "item = \"note\", approach = \"plan\", more = \"note\"";
    let item_and_approach = "item = \"edit.item\", approach = \"edit.approach\"";

    // On the node type's side.
    assert_eq!(
        told(
            three,
            &format!("{item_and_approach}, itme = \"edit.item\""),
            false
        ),
        said(&[(
            "fills says what its parameter itme fills, and it declares none of that name",
            "\"edit.item\""
        )])
    );
    // On the workflow's: no such parameter, one bound inside, and what is then left unfilled.
    assert_eq!(
        told(
            three,
            "item = \"edit.itme\", approach = \"edit.hint\"",
            false
        ),
        said(&[
            (
                "its parameter item is said to fill edit.itme, which is no parameter of the workflow; one is written as its instance, a dot and its name",
                "\"edit.itme\""
            ),
            (
                "its parameter approach is said to fill edit.hint, which a binding of the workflow fills",
                "\"edit.hint\""
            ),
            (
                "no parameter of it fills edit's parameter item, which nothing in the workflow binds",
                "edit"
            ),
            (
                "no parameter of it fills edit's parameter approach, which nothing in the workflow binds",
                "edit"
            ),
        ])
    );
    // Said to fill another's, one named as an instance does not fill that one too.
    assert_eq!(
        told(
            "more = \"note\", how = \"plan\"",
            "more = \"edit.item\", how = \"edit.approach\"",
            false
        ),
        said(&[(
            "no parameter of it fills more's parameter text, which nothing in the workflow binds",
            "edit"
        )])
    );
    // One filled twice, said once and where the second says so.
    assert_eq!(
        told(
            "item = \"note\", approach = \"plan\", more = \"note\", again = \"note\"",
            &format!("{item_and_approach}, again = \"edit.item\""),
            false
        ),
        said(&[(
            "its parameters item and again are said to fill edit's parameter item, which takes one",
            "\"edit.item\""
        )])
    );
    // By the short form beside it: an instance with nothing left, and one with two.
    assert_eq!(
        told(
            "item = \"note\", approach = \"plan\", more = \"note\", edit = \"note\"",
            item_and_approach,
            false
        ),
        said(&[(
            "its parameter edit fills nothing: fills has others fill what the instance edit takes",
            "edit"
        )])
    );
    assert_eq!(
        told(
            "edit = \"note\", more = \"note\"",
            "more = \"more.text\"",
            false
        ),
        said(&[(
            "its parameter edit names an instance with 2 parameters nothing binds (item, approach), where it fills one; say which under fills, as fills = { edit = \"edit.item\" }",
            "edit"
        )])
    );
    // Of another type than what it fills, and written as two parameters are.
    assert_eq!(
        told(
            three,
            "item = \"edit.approach\", approach = \"edit.item\"",
            false
        ),
        said(&[
            (
                "its parameter item is of the type note, and the parameter it fills of plan",
                "\"edit.approach\""
            ),
            (
                "its parameter approach is of the type plan, and the parameter it fills of note",
                "\"edit.item\""
            ),
        ])
    );
    let twice = told(
        "item = \"note\", approach = \"plan\", more = \"note\", c = \"note\"",
        &format!("{item_and_approach}, c = \"a.b.c\""),
        true,
    );
    assert_eq!(
        twice[0],
        (
            "its parameter c is said to fill a.b.c, which two parameters of the workflow are written as; name one of their instances otherwise".to_owned(),
            "\"a.b.c\"".to_owned()
        )
    );
    assert_eq!(twice.len(), 3, "and both are left unfilled: {twice:?}");
}

#[cfg(test)]
#[test]
fn an_ending_gives_back_an_input() {
    // The invoked workflow ends with an input of `ask`, a step making a verdict: held to the
    // invoking node type's output by that input's type, not by what the step makes.
    let scratch = Scratch::new("an_ending_gives_back_an_input");
    scratch.write(
        "below/types.toml",
        "[types.ask]\nrequired = { q = \"note\" }\noutput = \"verdict\"\n",
    );
    scratch.write(
        "below/flow.toml",
        "name = \"below\"\nendings = { stop = { from = \"ask\", input = \"q\" } }\n\n[instances.ask]\nnode_type = \"ask\"\n",
    );
    scratch.write(
        "below/manifest.toml",
        "workflow = \"flow.toml\"\ntypes = [\"types.toml\"]\npersons = [\"ask\"]\n",
    );
    scratch.write(
        "flow.toml",
        "name = \"top\"\nendings = { stop = { from = \"b\", ending = \"stop\" } }\n\n[instances.b]\nnode_type = \"below\"\n",
    );
    scratch.write(
        "manifest.toml",
        "workflow = \"flow.toml\"\ntypes = [\"types.toml\"]\n\n[workflows]\nbelow = \"below/manifest.toml\"\n",
    );
    let read = |output: &str| {
        scratch.write(
            "types.toml",
            format!(
                "[types.below]\nrequired = {{ ask = \"note\" }}\noutput = \"{output}\"\nendings = [\"stop\"]\n"
            ),
        );
        read_projects(&scratch.path("manifest.toml"))
    };
    read("note").expect("the input's type given back");
    match read("verdict") {
        Err(ProjectFault::Mismatched(mismatched)) => assert_eq!(
            mismatched[0].mismatch,
            Mismatch::Output {
                declared: Some("verdict".to_owned()),
                invoked: "note".to_owned(),
            }
        ),
        other => panic!("expected the output refused, got {other:?}"),
    }
}
