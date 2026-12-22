//! Runs an Agconflo workflow from the documents that describe it.
//!
//! A manifest names a workflow document, its node type documents, a script
//! for each node type a script performs, the node types a person performs,
//! the node types a tool performs, the node types another workflow performs,
//! and the run's budget and limits. The project reader reads all of it, and
//! every manifest it reaches, into
//! what a scripted run is started with. A model mapping names the model each
//! role is played by, and the model map reads it into the roster models are
//! called through. A grants file names what a run's tools may do, and the
//! grants reader reads it. The sandbox is the container a run's tool steps are
//! performed in, and the tool performer performs one step's action in it. The record keeper holds a run's record file for one run at
//! a time and replaces it with each record the run hands over. The runner
//! starts, resumes, answers and checks a run from all of them, performing its
//! tool steps as they come, and the steps another workflow performs by running
//! that workflow, its record kept beside the run's.

mod answers;
mod grants;
mod keeper;
mod model_map;
mod performer;
mod project;
mod runner;
mod sandbox;
mod text;

#[cfg(test)]
mod testing;

pub use grants::{
    Action, CommandLimits, Docker, DockerFault, Folder, FolderFault, Grants, GrantsFault,
    ReachFault, Secret, SecretFault, Setting, View, read_grants,
};
pub use keeper::{KeeperRefusal, PauseRefusal, RecordKeeper, Unkept, ask_to_pause};
pub use model_map::{ModelMap, ModelsFault, read_models};
pub use performer::{Container, Ran, parameters, perform, run_fixed};
pub use project::{
    Fixed, Invoked, Mismatch, Mismatched, Module, Project, ProjectFault, Projects, ResultFault,
    Script, Tool, read_project, read_projects,
};
pub use runner::{
    Argument, DefaultFault, Finding, Live, NoBudget, Refusal, Sources, Stopped, ToolFault, answer,
    answer_live, check, from_folder, resume, resume_anew, resume_anew_live, resume_live, start,
    start_live,
};
pub use sandbox::{Done, EngineFailure, Environment, NotReady, SHARED, Sandbox};
pub use text::{FileFault, KeyFault, Place};
