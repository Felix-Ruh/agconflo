//! The engine core of Agconflo: contexts, their identity and their lineage,
//! whether a workflow's wiring is sound before any of it runs, workflows read
//! from TOML documents and written back into them, and a run over one - driven
//! by its caller, which performs each activation and reports what came of it.
//!
//! Everything public is re-exported here from private modules.
//!
//! A comment starting with `// @` is a code marker, read into the requirements
//! graph by `docs/code/agconflo-core.rst`, which gives its shapes.

mod catalogue;
mod clock;
mod context;
mod defect;
mod id;
mod lineage;
#[cfg(test)]
mod passes;
mod reader;
mod record;
mod routes;
mod run;
mod scheduler;
mod sections;
mod wiring;
mod workflow;
mod writer;

#[cfg(test)]
mod compile_fail;

pub use catalogue::{RepeatedType, RepeatedTypes, TypeCatalogue};
pub use clock::{AlternativesFault, OtherwiseFault, OtherwiseUnfit, Unpaired, UnsoundAlternatives};
pub use context::{Context, ContextType, InvalidTypeName};
pub use defect::{
    BranchEndingFault, GoesOnFault, InputFault, PassFailureFault, SupplierFault, WiringDefect,
};
pub use id::{ContextId, IdSource, SourceExhausted};
pub use reader::{
    FaultKind, NodeTypeDocument, ReadFault, WorkflowDocument, read_node_types, read_sections,
    read_workflow,
};
pub use record::{
    Divergence, RecordFault, RecordFaultKind, ResumeRefusal, ShortList, budget_in, short_lists_in,
    spent_in, tokens_in,
};
pub use run::{
    Arguments, Call, CallFault, CallRefusal, Exchange, ExchangeRefusal, GatherRefusal, ItemRefusal,
    NothingOutstanding, OutputRefusal, RefusedCall, Run, RunEnding, SignatureFault, StartRefusal,
    Step, Tokens, Used,
};
pub use scheduler::Activation;
pub use sections::{Section, SectionDefect, Sections, section_defects};
pub use wiring::validate_wiring;
pub use workflow::{
    After, Binding, Branch, Ending, EndingBranch, GlobalRead, GlobalSource, NodeInstance, NodeType,
    Parameter, Produces, Source, WorkflowDefinition,
};
pub use writer::{UnwritableDefinition, UnwritableShape, write_workflow};
