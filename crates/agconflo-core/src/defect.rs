//! What one wiring defect says about itself: what is wrong, and where.

use std::fmt;

use crate::ContextType;
use crate::clock::{OtherwiseUnfit, Unpaired, UnsoundAlternatives};

/// One thing wrong with one workflow definition, carrying the place it
/// concerns as values - a node instance and a parameter, an instance alone, or
/// the definition itself - and saying the same through [`fmt::Display`]. A name
/// that resolved to nothing is carried as it was written.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
// @A place carried as a value,IMPL_DEFECT_PLACE,impl,[CREQ_DEFECT_NAMES_PLACE],[DEC_FAILURES_NON_EXHAUSTIVE]
pub enum WiringDefect {
    /// A binding names an instance the definition does not carry.
    UnresolvedInstance {
        /// The instance consuming the binding.
        instance: String,
        /// The parameter it fills.
        parameter: String,
        /// The instance name that resolved to nothing, as it was written.
        unresolved: String,
    },
    /// An instance names a node type the definition does not carry; it carries no
    /// parameter.
    UnresolvedNodeType {
        /// The instance whose declaration is missing.
        instance: String,
        /// The node type name that resolved to nothing, as it was written.
        unresolved: String,
    },
    /// A binding names a parameter that the node type of its instance does not
    /// declare.
    UndeclaredParameter {
        /// The instance carrying the binding.
        instance: String,
        /// The parameter it names, as it was written.
        parameter: String,
    },
    /// More than one instance carries one name, reported once for the name.
    RepeatedInstance {
        /// The name the instances share.
        instance: String,
    },
    /// An instance binds one parameter more than once, reported once for the
    /// parameter.
    RepeatedBinding {
        /// The instance carrying the bindings.
        instance: String,
        /// The parameter bound more than once.
        parameter: String,
    },
    /// A binding joins an output to a parameter declared for another context type,
    /// carrying both type names.
    ContextTypeDisagreement {
        /// The instance consuming the binding.
        instance: String,
        /// The parameter it fills.
        parameter: String,
        /// The context type that parameter is declared for.
        expected: ContextType,
        /// The context type the wired output is declared to produce.
        produced: ContextType,
    },
    /// The definition designates no output, or more than one; it carries no
    /// instance and no parameter.
    SignatureOutputs {
        /// The definition whose signature is malformed.
        definition: String,
        /// How many outputs it designates, where exactly one is required.
        designated: usize,
    },
    /// The one output the definition designates names no instance of it: a
    /// signature defect, carrying no instance though it names one.
    UnresolvedOutput {
        /// The definition whose output names nothing.
        definition: String,
        /// The instance name that resolved to nothing, as it was written.
        unresolved: String,
    },
    /// The definition designates an output beside the endings it names in its place.
    // @An output beside endings as a defect,TRACE_DEFECT_ENDINGS_BESIDE_OUTPUT,trace,[],[DEC_ENDINGS_DECLARED_BY_THE_WORKFLOW]
    EndingsBesideOutput {
        /// The definition.
        definition: String,
    },
    /// An ending of the definition names no instance of it.
    // @An ending naming nothing as a defect,TRACE_DEFECT_UNRESOLVED_ENDING,trace,[],[DEC_ENDINGS_DECLARED_BY_THE_WORKFLOW]
    UnresolvedEnding {
        /// The definition.
        definition: String,
        /// The ending.
        ending: String,
        /// The instance name that resolved to nothing, as it was written.
        unresolved: String,
    },
    /// An ending of the definition names a router, which makes no output to end a run with.
    // @An ending on a router as a defect,TRACE_DEFECT_ROUTER_ENDING,trace,[],[DEC_ENDINGS_DECLARED_BY_THE_WORKFLOW, DEC_ROUTER_PASSES_ON_ITS_INPUTS]
    RouterEnding {
        /// The definition.
        definition: String,
        /// The ending.
        ending: String,
        /// The router it names.
        router: String,
    },
    /// A binding takes the output of an instance whose node type declares endings without naming
    /// the one it takes, or names one that node type does not declare.
    // @A binding's ending unnamed or undeclared as a defect,TRACE_DEFECT_ENDING_UNFIT,trace,[],[DEC_ENDING_A_BRANCH_OF_ITS_INSTANCE]
    EndingUnfit {
        /// The instance consuming the binding.
        instance: String,
        /// The parameter it fills.
        parameter: String,
        /// The instance whose output it takes.
        source: String,
        /// The ending it names, if it names one.
        named: Option<String>,
    },
    /// An ending of the definition passes on an invoked instance's output without naming which of
    /// its node type's endings, or names one it does not declare.
    // @A workflow's ending passed on unnamed or undeclared as a defect,TRACE_DEFECT_PASSED_ENDING_UNFIT,trace,[],[DEC_ENDINGS_DECLARED_BY_THE_WORKFLOW]
    PassedEndingUnfit {
        /// The definition.
        definition: String,
        /// The workflow's ending.
        ending: String,
        /// The instance whose output it passes on.
        instance: String,
        /// The ending of that instance it names, if it names one.
        named: Option<String>,
    },
    /// The definition designates as its output an instance whose node type declares endings, so
    /// a run would end at each without saying which.
    // @An output ending in several ways as a defect,TRACE_DEFECT_OUTPUT_WITH_ENDINGS,trace,[],[DEC_ENDING_A_BRANCH_OF_ITS_INSTANCE]
    OutputWithEndings {
        /// The definition.
        definition: String,
        /// The instance it designates.
        instance: String,
    },
    /// An ending a node type declares, reached by an instance of it, that no binding takes and
    /// no ending of the workflow passes on.
    // @An ending nothing takes as a defect,TRACE_DEFECT_ENDING_UNTAKEN,trace,[],[DEC_ENDING_A_BRANCH_OF_ITS_INSTANCE]
    EndingUntaken {
        /// The instance reaching it.
        instance: String,
        /// The ending.
        ending: String,
    },
    /// More than one ending of the definition names one instance, whose output would end a run
    /// at either.
    // @Endings on one instance as a defect,TRACE_DEFECT_ENDINGS_ON_ONE_INSTANCE,trace,[],[DEC_ENDINGS_DECLARED_BY_THE_WORKFLOW]
    EndingsOnOneInstance {
        /// The instance.
        instance: String,
        /// The endings naming it, in the order the definition names them.
        endings: Vec<String>,
    },
    /// An instance declares a call to a node type the definition does not carry;
    /// it carries no parameter.
    UnresolvedCall {
        /// The instance declaring the call.
        instance: String,
        /// The node type name that resolved to nothing, as it was written.
        unresolved: String,
    },
    /// An instance's script is declared to call a node type the definition does not carry.
    // @What a script calls resolving to nothing as a defect,TRACE_DEFECT_UNRESOLVED_USE,trace,[],[DEC_USES_APART_FROM_CALLS]
    UnresolvedUse {
        /// The instance.
        instance: String,
        /// The node type name that resolved to nothing, as it was written.
        unresolved: String,
    },
    /// An instance's script is declared to call a router's node type, which gives nothing back.
    RouterUsed {
        /// The instance.
        instance: String,
        /// The router's node type.
        router: String,
    },
    /// An instance declares a call to a node type whose name is not one both
    /// providers accept as a tool's, whether or not the node type resolves.
    UnportableCallName {
        /// The instance declaring the call.
        instance: String,
        /// The name as it was written.
        name: String,
    },
    /// A binding takes an input of an instance that it could not be given.
    // @An input no run could hand on as a defect,TRACE_DEFECT_INPUT_UNFIT,trace,[],[DEC_INPUT_OF_ANY_STEP, DEC_INPUT_TAKEN_BY_PARTS_IS_ITS_LIST]
    InputUnfit {
        /// The instance consuming the binding.
        instance: String,
        /// The parameter it fills.
        parameter: String,
        /// The instance whose input it takes.
        source: String,
        /// The input it takes, as it was written.
        input: String,
        /// What is wrong with it.
        fault: InputFault,
    },
    /// An ending names an input of its instance that a run could not end with.
    // @An ending with an input no run could end with as a defect,TRACE_DEFECT_ENDING_INPUT_UNFIT,trace,[],[DEC_ENDING_GIVES_AN_INPUT]
    EndingInputUnfit {
        /// The definition's name.
        definition: String,
        /// The ending.
        ending: String,
        /// The instance it names.
        instance: String,
        /// The input it names, as it was written.
        input: String,
        /// What is wrong with it.
        fault: InputFault,
    },
    /// An instance declares branches, and its node type does not route.
    BranchesNotRouted {
        /// The instance declaring them.
        instance: String,
    },
    /// An edge out of a router enters an instance that none of the branches
    /// its instance declares names.
    InstanceInNoBranch {
        /// The router.
        instance: String,
        /// The instance its edge enters.
        entered: String,
    },
    /// A branch a router declares names an instance no edge out of it enters.
    BranchNamesUnentered {
        /// The router.
        instance: String,
        /// The branch, as it was written.
        branch: String,
        /// The instance it names, as it was written.
        named: String,
    },
    /// Two branches a router declares name the same instances.
    RepeatedBranch {
        /// The router.
        instance: String,
        /// The branch declared first.
        first: String,
        /// The branch naming the same instances.
        repeated: String,
    },
    /// Instances reaching one another through bindings none of which declares
    /// its first context, so none of them can ever run: a cycle nothing
    /// starts, reported once.
    // @A cycle nothing starts as a defect,TRACE_DEFECT_CYCLE_UNSTARTED,trace,[],[DEC_CYCLE_STARTED_BY_A_FIRST]
    CycleUnstarted {
        /// The cycle's instances, in the definition's order.
        instances: Vec<String>,
    },
    /// An instance whose inputs go round in two loops or are made on routes no pass takes
    /// together, with each input's passes.
    // @Inputs that share no pass as a defect,TRACE_DEFECT_UNPAIRED,trace,[],[DEC_NEVER_TOGETHER_IS_WIRING]
    Unpaired(Unpaired),
    /// A binding naming several sources that could be made two on one pass,
    /// or none on a branch leading the run to no end, with each source's passes.
    // @Sources that are not alternatives as a defect,TRACE_DEFECT_UNSOUND_ALTERNATIVES,trace,[],[DEC_ALTERNATIVES_WHERE_THE_RUN_GOES_ON]
    UnsoundAlternatives(UnsoundAlternatives),
    /// A binding saying what is read otherwise whose source is made on passes its instance does not
    /// read or on none it runs on, with the passes of each.
    // @A binding read otherwise on the wrong passes as a defect,TRACE_DEFECT_OTHERWISE_UNFIT,trace,[],[DEC_OTHERWISE_DECLARED_ON_THE_BINDING]
    OtherwiseUnfit(OtherwiseUnfit),
    /// A binding takes the output of a router, which makes none.
    // @Taking from a router what it does not make as defects,TRACE_DEFECT_ROUTER_OUTPUT,trace,[],[DEC_ROUTER_PASSES_ON_ITS_INPUTS]
    RouterOutputTaken {
        /// The instance consuming the binding.
        instance: String,
        /// The parameter it fills.
        parameter: String,
        /// The router whose output it takes.
        router: String,
    },
    /// The definition designates a router as its output, which makes none.
    RouterDesignated {
        /// The definition's name.
        definition: String,
        /// The router it designates.
        router: String,
    },
    /// An instance declares a call to a node type that routes, which makes
    /// nothing to give back.
    RouterCalled {
        /// The instance declaring the call.
        instance: String,
        /// The node type called, as it was written.
        router: String,
    },
    /// An instance takes more than one input part by part.
    // @Two inputs taken part by part as a defect,TRACE_DEFECT_EACH_TWICE,trace,[],[DEC_EACH_OF_AN_OUTPUT_OR_AN_ARGUMENT]
    EachTwice {
        /// The instance.
        instance: String,
        /// The parameters it takes part by part, in the order it binds them.
        parameters: Vec<String>,
    },
    /// A binding takes part by part another instance's input or what declares a first
    /// context or a text read otherwise, or its instance is a router's.
    // @An input taken part by part where it cannot be as a defect,TRACE_DEFECT_EACH_UNFIT,trace,[],[DEC_EACH_OF_AN_OUTPUT_OR_AN_ARGUMENT]
    EachUnfit {
        /// The instance consuming the binding.
        instance: String,
        /// The parameter it fills.
        parameter: String,
    },
    /// A binding says what a failed part is where it takes nothing part by part, or names the
    /// type its instance's node type gives back, which a failed part cannot be told apart from.
    // @A failed part declared where it cannot be as a defect,TRACE_DEFECT_FAILED_UNFIT,trace,[],[DEC_FAILED_ITEM_A_PART_OF_ITS_TYPE]
    FailedUnfit {
        /// The instance consuming the binding.
        instance: String,
        /// The parameter it fills.
        parameter: String,
    },
    /// A binding takes part by part what an instance gives back whose own binding takes its failed
    /// parts, whose parts are then not all of one type.
    // @A list whose items may have failed taken part by part as a defect,TRACE_DEFECT_EACH_OF_FAILED,trace,[],[DEC_FAILED_ITEM_A_PART_OF_ITS_TYPE]
    EachOfFailed {
        /// The instance consuming the binding.
        instance: String,
        /// The parameter it fills.
        parameter: String,
        /// The instance whose list it takes.
        source: String,
    },
    /// An instance says what its failure is where its failure cannot be its pass's result.
    // @An instance's failure declared where it cannot be its pass's result as a defect,TRACE_DEFECT_PASS_FAILURE_UNFIT,trace,[],[DEC_PASS_FAILURE_DECLARED_ON_THE_INSTANCE]
    PassFailureUnfit {
        /// The instance.
        instance: String,
        /// Why it cannot be.
        fault: PassFailureFault,
    },
    /// An instance's failure is its pass's result, and no binding takes it.
    // @An instance's failure that no binding takes as a defect,TRACE_DEFECT_PASS_FAILURE_UNTAKEN,trace,[],[DEC_PASS_FAILURE_DECLARED_ON_THE_INSTANCE]
    PassFailureUntaken {
        /// The instance.
        instance: String,
    },
    /// A binding takes the failure of an instance that does not say what its failure is.
    // @A failure taken from an instance declaring none as a defect,TRACE_DEFECT_FAILURE_UNDECLARED,trace,[],[DEC_PASS_FAILURE_DECLARED_ON_THE_INSTANCE]
    FailureUndeclared {
        /// The instance consuming the binding.
        instance: String,
        /// The parameter it fills.
        parameter: String,
        /// The instance whose failure it takes.
        source: String,
    },
    /// An instance comes after an instance the definition does not carry.
    // @An order naming nothing as a defect,TRACE_DEFECT_UNRESOLVED_ORDER,trace,[],[DEC_ORDER_WAITS_AS_A_BINDING]
    UnresolvedOrder {
        /// The instance coming after it.
        instance: String,
        /// The name that resolved to nothing, as it was written.
        unresolved: String,
    },
    /// An instance names one instance more than once among those it comes after, reported once
    /// for the name.
    // @An order written twice as a defect,TRACE_DEFECT_REPEATED_ORDER,trace,[],[DEC_ORDER_WRITTEN_AS_AFTER]
    RepeatedOrder {
        /// The instance coming after it.
        instance: String,
        /// The instance named more than once.
        repeated: String,
    },
    /// An instance comes after itself, so it can never run.
    // @An instance ordered after itself as a defect,TRACE_DEFECT_ORDERED_AFTER_ITSELF,trace,[],[DEC_ORDER_WAITS_AS_A_BINDING]
    OrderedAfterItself {
        /// The instance.
        instance: String,
    },
    /// A binding names an ending its list goes on at that names nothing for it.
    // @An ending a list cannot be said to go on at as a defect,TRACE_DEFECT_GOES_ON_UNFIT,trace,[],[DEC_LIST_GOES_ON_AT_NAMED_ENDINGS]
    GoesOnUnfit {
        /// The instance consuming the binding.
        instance: String,
        /// The parameter it fills.
        parameter: String,
        /// The ending named, as it was written.
        ending: String,
        /// What is wrong with it.
        fault: GoesOnFault,
    },
    /// More than one ending of the workflow passes on an ending made once a list is gone through.
    // @Endings all made once a list is gone through as a defect,TRACE_DEFECT_ENDINGS_MADE_TOGETHER,trace,[],[DEC_LIST_GONE_THROUGH_ENDS_TOGETHER]
    EndingsMadeTogether {
        /// The instance taking the list.
        instance: String,
        /// The workflow's endings, in the order the definition names them.
        endings: Vec<String>,
    },
    /// An ending names a branch no run could end on, or an input the run could not end with.
    // @An ending on a branch no run could end on as a defect,TRACE_DEFECT_BRANCH_ENDING_UNFIT,trace,[],[DEC_WORKFLOW_ENDS_ON_A_BRANCH, DEC_ENDING_BRANCH_NAMES_NO_INSTANCE]
    BranchEndingUnfit {
        /// The definition's name.
        definition: String,
        /// The ending.
        ending: String,
        /// The instance it names as the router.
        router: String,
        /// What is wrong with it.
        fault: BranchEndingFault,
    },
    /// More than one ending names one branch of one router.
    // @Endings on one branch as a defect,TRACE_DEFECT_ENDINGS_ON_ONE_BRANCH,trace,[],[DEC_WORKFLOW_ENDS_ON_A_BRANCH]
    EndingsOnOneBranch {
        /// The router.
        instance: String,
        /// The branch.
        branch: String,
        /// The endings naming it, in the order the definition names them.
        endings: Vec<String>,
    },
    /// A branch naming no instance, of a router the workflow ends on, is called as an instance
    /// another branch of that router names.
    // @A branch an answer could not name apart from an instance as a defect,TRACE_DEFECT_BRANCH_CALLED_AS_AN_INSTANCE,trace,[],[DEC_BRANCH_TAKEN_BY_ITS_NAME]
    BranchCalledAsAnInstance {
        /// The router.
        instance: String,
        /// The branch.
        branch: String,
    },
    /// An order names an ending the node type of the instance it comes after does not declare.
    // @An order after an ending not declared as a defect,TRACE_DEFECT_ORDER_ENDING_UNFIT,trace,[],[DEC_ORDER_AFTER_AN_ENDING]
    OrderEndingUnfit {
        /// The instance coming after it.
        instance: String,
        /// The instance it comes after.
        after: String,
        /// The ending named, as it was written.
        named: String,
    },
    /// A binding takes its list in rounds, and its instance and that list's source are on no one
    /// cycle a first context starts, with no router on it.
    // @Rounds off a cycle as a defect,TRACE_DEFECT_ROUNDS_OFF_A_CYCLE,trace,[],[DEC_ROUNDS_DECLARED_ON_THE_EACH_BINDING]
    RoundsOffACycle {
        /// The instance consuming the binding.
        instance: String,
        /// The parameter it fills.
        parameter: String,
    },
    /// More than one binding takes its list in rounds on one cycle.
    // @Two lists taken in rounds on one cycle as a defect,TRACE_DEFECT_ROUNDS_TWICE_ON_A_CYCLE,trace,[],[DEC_ROUNDS_DECLARED_ON_THE_EACH_BINDING]
    RoundsTwiceOnACycle {
        /// Each binding as its instance and the parameter it fills, in the definition's order.
        bindings: Vec<(String, String)>,
    },
    /// A node type reads a global under the name of one of its parameters, or lists it twice, so
    /// two of its inputs would share a name.
    // @Two inputs of one name as a defect,TRACE_DEFECT_INPUT_NAMED_TWICE,trace,[],[DEC_GLOBAL_GIVEN_AS_AN_INPUT]
    InputNamedTwice {
        /// The node type.
        node_type: String,
        /// The global, whose name both inputs have.
        global: ContextType,
    },
    /// The definition names an instance it does not carry to supply a global.
    // @A global supplied by nothing as a defect,TRACE_DEFECT_GLOBAL_UNRESOLVED,trace,[],[DEC_GLOBAL_FROM_AN_INSTANCE_OR_AN_ARGUMENT]
    GlobalUnresolved {
        /// The definition.
        definition: String,
        /// The global.
        global: ContextType,
        /// The instance name that resolved to nothing, as it was written.
        unresolved: String,
    },
    /// The definition names more than one instance to supply one global, reported once for it.
    // @A global supplied twice as a defect,TRACE_DEFECT_GLOBAL_SUPPLIED_TWICE,trace,[],[DEC_GLOBAL_ONE_CONTEXT_A_RUN]
    GlobalSuppliedTwice {
        /// The definition.
        definition: String,
        /// The global.
        global: ContextType,
    },
    /// The definition supplies a global none of its instances reads.
    // @A global supplied and read by nothing as a defect,TRACE_DEFECT_GLOBAL_UNREAD,trace,[],[DEC_GLOBAL_FROM_AN_INSTANCE_OR_AN_ARGUMENT]
    GlobalUnread {
        /// The definition.
        definition: String,
        /// The global.
        global: ContextType,
        /// The instance named to supply it.
        instance: String,
    },
    /// An instance named to supply a global cannot make its one context.
    // @An instance that cannot supply a global as a defect,TRACE_DEFECT_SUPPLIER_UNFIT,trace,[],[DEC_GLOBAL_ONE_CONTEXT_A_RUN]
    SupplierUnfit {
        /// The instance.
        instance: String,
        /// The global.
        global: ContextType,
        /// Why it cannot.
        fault: SupplierFault,
    },
    /// An instance named to supply a global waits, itself or through others, on one reading it.
    // @A supplier waiting on a reader of its global as a defect,TRACE_DEFECT_SUPPLIER_WAITS,trace,[],[DEC_GLOBAL_WAITED_FOR]
    SupplierWaitsOnReader {
        /// The instance supplying it.
        instance: String,
        /// The global.
        global: ContextType,
        /// The instance reading it, which is the supplier itself where that one reads it.
        reader: String,
    },
}

/// Why an instance cannot supply a global.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum SupplierFault {
    /// Its node type makes another context type.
    Produces(ContextType),
    /// It is a router, which makes no output.
    Router,
    /// Its failure is its pass's result, so it may make no output.
    Failure,
    /// Its node type declares endings, so a reader would not say which it takes.
    Endings,
    /// It runs on other passes than the run's one, said in words.
    Passes(String),
}

/// Why a list cannot be said to go on at an ending its binding names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum GoesOnFault {
    /// The binding takes nothing part by part, so there is no list.
    WithoutEach,
    /// The instance's node type does not declare the ending.
    NotDeclared,
    /// The node type declares it first, where every list goes on.
    First,
}

/// Why an input of an instance could not be handed on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum InputFault {
    /// The instance's node type declares no such parameter.
    NotDeclared,
    /// The instance takes that input as a list in rounds.
    InRounds,
}

impl fmt::Display for InputFault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::NotDeclared => "which is no parameter its node type declares",
            Self::InRounds => {
                "a list it takes in rounds: what it gives back holds the parts of every round so far, and one round's list beside them would pair the wrong ones"
            }
        })
    }
}

/// Why a run could not end on the branch an ending names.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum BranchEndingFault {
    /// The instance is no router, and takes no branch.
    NotARouter {
        /// The branch named.
        branch: String,
    },
    /// The router's instance declares no such branch.
    NoSuchBranch {
        /// The branch named.
        branch: String,
    },
    /// The branch names instances, which could never run.
    NamesInstances {
        /// The branch named.
        branch: String,
        /// The instances it names.
        instances: Vec<String>,
    },
    /// The router's node type declares no such input.
    NoSuchInput {
        /// The input named.
        input: String,
    },
}

/// Why an instance's failure cannot be its pass's result.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum PassFailureFault {
    /// Its failure is of the type its node gives back, and could not be told apart.
    LikeItsOutput,
    /// It is a router, which makes nothing a failure could stand in for.
    Router,
    /// It takes a list part by part, whose binding says what an item's failure is.
    PartByPart,
    /// It is the workflow's output, whose failure fails the run.
    Output,
    /// Its node type declares endings, whose branches its output takes.
    Endings,
}

impl WiringDefect {
    /// The node instance this defect concerns, or `None` for one that concerns
    /// the definition itself.
    pub fn instance(&self) -> Option<&str> {
        match self {
            Self::UnresolvedInstance { instance, .. }
            | Self::UnresolvedNodeType { instance, .. }
            | Self::UndeclaredParameter { instance, .. }
            | Self::RepeatedInstance { instance }
            | Self::RepeatedBinding { instance, .. }
            | Self::ContextTypeDisagreement { instance, .. }
            | Self::UnresolvedCall { instance, .. }
            | Self::UnresolvedUse { instance, .. }
            | Self::RouterUsed { instance, .. }
            | Self::UnportableCallName { instance, .. }
            | Self::InputUnfit { instance, .. }
            | Self::BranchesNotRouted { instance }
            | Self::InstanceInNoBranch { instance, .. }
            | Self::BranchNamesUnentered { instance, .. }
            | Self::RepeatedBranch { instance, .. }
            | Self::RouterOutputTaken { instance, .. }
            | Self::RouterCalled { instance, .. }
            | Self::EachTwice { instance, .. }
            | Self::EachUnfit { instance, .. }
            | Self::FailedUnfit { instance, .. }
            | Self::EachOfFailed { instance, .. }
            | Self::PassFailureUnfit { instance, .. }
            | Self::PassFailureUntaken { instance }
            | Self::FailureUndeclared { instance, .. }
            | Self::UnresolvedOrder { instance, .. }
            | Self::RepeatedOrder { instance, .. }
            | Self::OrderedAfterItself { instance }
            | Self::OrderEndingUnfit { instance, .. }
            | Self::EndingsOnOneBranch { instance, .. }
            | Self::BranchCalledAsAnInstance { instance, .. }
            | Self::GoesOnUnfit { instance, .. }
            | Self::EndingsMadeTogether { instance, .. }
            | Self::RoundsOffACycle { instance, .. }
            | Self::EndingsOnOneInstance { instance, .. }
            | Self::EndingUnfit { instance, .. }
            | Self::EndingUntaken { instance, .. }
            | Self::SupplierUnfit { instance, .. }
            | Self::SupplierWaitsOnReader { instance, .. } => Some(instance),
            Self::CycleUnstarted { instances } => instances.first().map(String::as_str),
            Self::RoundsTwiceOnACycle { bindings } => {
                bindings.first().map(|(instance, _)| instance.as_str())
            }
            Self::Unpaired(unpaired) => Some(&unpaired.instance),
            Self::UnsoundAlternatives(unsound) => Some(&unsound.instance),
            Self::OtherwiseUnfit(unfit) => Some(&unfit.instance),
            Self::SignatureOutputs { .. }
            | Self::UnresolvedOutput { .. }
            | Self::RouterDesignated { .. }
            | Self::EndingsBesideOutput { .. }
            | Self::UnresolvedEnding { .. }
            | Self::RouterEnding { .. }
            | Self::BranchEndingUnfit { .. }
            | Self::EndingInputUnfit { .. }
            | Self::PassedEndingUnfit { .. }
            | Self::OutputWithEndings { .. }
            | Self::InputNamedTwice { .. }
            | Self::GlobalUnresolved { .. }
            | Self::GlobalSuppliedTwice { .. }
            | Self::GlobalUnread { .. } => None,
        }
    }

    /// The parameter this defect concerns, or `None` for one that concerns no
    /// single parameter.
    pub fn parameter(&self) -> Option<&str> {
        match self {
            Self::UnresolvedInstance { parameter, .. }
            | Self::UndeclaredParameter { parameter, .. }
            | Self::RepeatedBinding { parameter, .. }
            | Self::ContextTypeDisagreement { parameter, .. }
            | Self::InputUnfit { parameter, .. }
            | Self::RouterOutputTaken { parameter, .. }
            | Self::EachUnfit { parameter, .. }
            | Self::FailedUnfit { parameter, .. }
            | Self::EachOfFailed { parameter, .. }
            | Self::FailureUndeclared { parameter, .. }
            | Self::RoundsOffACycle { parameter, .. }
            | Self::GoesOnUnfit { parameter, .. }
            | Self::EndingUnfit { parameter, .. } => Some(parameter),
            Self::UnsoundAlternatives(unsound) => Some(&unsound.parameter),
            Self::OtherwiseUnfit(unfit) => Some(&unfit.parameter),
            Self::RouterDesignated { .. }
            | Self::RouterCalled { .. }
            | Self::EachTwice { .. }
            | Self::RoundsTwiceOnACycle { .. } => None,
            Self::UnresolvedNodeType { .. }
            | Self::RepeatedInstance { .. }
            | Self::SignatureOutputs { .. }
            | Self::UnresolvedOutput { .. }
            | Self::UnresolvedCall { .. }
            | Self::UnresolvedUse { .. }
            | Self::RouterUsed { .. }
            | Self::UnportableCallName { .. }
            | Self::BranchesNotRouted { .. }
            | Self::InstanceInNoBranch { .. }
            | Self::BranchNamesUnentered { .. }
            | Self::RepeatedBranch { .. }
            | Self::CycleUnstarted { .. }
            | Self::PassFailureUnfit { .. }
            | Self::PassFailureUntaken { .. }
            | Self::Unpaired(_)
            | Self::UnresolvedOrder { .. }
            | Self::RepeatedOrder { .. }
            | Self::OrderedAfterItself { .. }
            | Self::OrderEndingUnfit { .. }
            | Self::BranchEndingUnfit { .. }
            | Self::EndingInputUnfit { .. }
            | Self::EndingsOnOneBranch { .. }
            | Self::BranchCalledAsAnInstance { .. }
            | Self::EndingsMadeTogether { .. }
            | Self::EndingsBesideOutput { .. }
            | Self::UnresolvedEnding { .. }
            | Self::RouterEnding { .. }
            | Self::EndingsOnOneInstance { .. }
            | Self::PassedEndingUnfit { .. }
            | Self::OutputWithEndings { .. }
            | Self::EndingUntaken { .. }
            | Self::InputNamedTwice { .. }
            | Self::GlobalUnresolved { .. }
            | Self::GlobalSuppliedTwice { .. }
            | Self::GlobalUnread { .. }
            | Self::SupplierUnfit { .. }
            | Self::SupplierWaitsOnReader { .. } => None,
        }
    }

    /// The call this defect concerns, as the node type name its instance lists,
    /// or `None` for one that concerns no call.
    ///
    /// Part of the place: an instance with two bad calls has two defects of one
    /// class, and the call is what tells them apart.
    pub fn call(&self) -> Option<&str> {
        match self {
            Self::UnresolvedCall { unresolved, .. } => Some(unresolved),
            Self::UnportableCallName { name, .. } => Some(name),
            Self::RouterCalled { router, .. } | Self::RouterUsed { router, .. } => Some(router),
            Self::UnresolvedUse { unresolved, .. } => Some(unresolved),
            _ => None,
        }
    }
}

impl fmt::Display for WiringDefect {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnresolvedInstance {
                instance,
                parameter,
                unresolved,
            } => write!(
                f,
                "'{parameter}' of the node '{instance}' is bound to '{unresolved}', which this workflow does not carry"
            ),
            Self::UnresolvedNodeType {
                instance,
                unresolved,
            } => write!(
                f,
                "the node '{instance}' is of the type '{unresolved}', which this workflow does not carry"
            ),
            Self::UndeclaredParameter {
                instance,
                parameter,
            } => write!(
                f,
                "'{parameter}' is bound on the node '{instance}', and its type declares no such parameter"
            ),
            Self::RepeatedInstance { instance } => {
                write!(f, "the name '{instance}' is given to more than one node")
            }
            Self::RepeatedBinding {
                instance,
                parameter,
            } => write!(
                f,
                "'{parameter}' of the node '{instance}' is bound more than once, where one binding is allowed"
            ),
            Self::ContextTypeDisagreement {
                instance,
                parameter,
                expected,
                produced,
            } => write!(
                f,
                "'{parameter}' of the node '{instance}' is declared for '{}', and what is wired to it produces '{}'",
                expected.as_str(),
                produced.as_str()
            ),
            Self::SignatureOutputs {
                definition,
                designated: 0,
            } => write!(
                f,
                "the workflow '{definition}' designates no output and names no endings, where it needs one output or its endings"
            ),
            Self::SignatureOutputs {
                definition,
                designated,
            } => write!(
                f,
                "the workflow '{definition}' designates {designated} outputs, where exactly one is required"
            ),
            Self::UnresolvedOutput {
                definition,
                unresolved,
            } => write!(
                f,
                "the workflow '{definition}' designates '{unresolved}' as its output, which this workflow does not carry"
            ),
            Self::EndingsBesideOutput { definition } => write!(
                f,
                "the workflow '{definition}' designates an output beside the endings it names in its place"
            ),
            Self::UnresolvedEnding {
                definition,
                ending,
                unresolved,
            } => write!(
                f,
                "the workflow '{definition}' ends at '{ending}' with the output of '{unresolved}', which this workflow does not carry"
            ),
            Self::RouterEnding {
                definition,
                ending,
                router,
            } => write!(
                f,
                "the workflow '{definition}' ends at '{ending}' with the router '{router}', which makes no output and ends in no named way; name the branch it ends on and the input it ends with"
            ),
            Self::GoesOnUnfit {
                instance,
                parameter,
                ending,
                fault,
            } => {
                let why = match fault {
                    GoesOnFault::WithoutEach => {
                        "where it takes no list: only a binding taken part by part does"
                    }
                    GoesOnFault::NotDeclared => "which its node type does not declare",
                    GoesOnFault::First => {
                        "which its node type declares first, where a list always goes on; name the others alone"
                    }
                };
                write!(
                    f,
                    "'{parameter}' of the node '{instance}' names the ending '{ending}' its list goes on at, {why}"
                )
            }
            Self::EndingsMadeTogether { instance, endings } => write!(
                f,
                "the endings '{}' are all made at once when the node '{instance}' has gone through its list, so a run could not tell which it reached",
                endings.join("' and '")
            ),
            Self::BranchEndingUnfit {
                definition,
                ending,
                router,
                fault,
            } => {
                write!(f, "the workflow '{definition}' ends at '{ending}' ")?;
                match fault {
                    BranchEndingFault::NotARouter { branch } => write!(
                        f,
                        "on the branch '{branch}' of '{router}', which is no router and takes no branch"
                    ),
                    BranchEndingFault::NoSuchBranch { branch } => write!(
                        f,
                        "on the branch '{branch}' of '{router}', which declares no such branch"
                    ),
                    BranchEndingFault::NamesInstances { branch, instances } => write!(
                        f,
                        "on the branch '{branch}' of '{router}', which names '{}', and a run ended there would run nothing more: end the workflow with what runs last on that branch, or leave the branch naming no instance",
                        instances.join("', '")
                    ),
                    BranchEndingFault::NoSuchInput { input } => write!(
                        f,
                        "with the input '{input}' of '{router}', which its node type does not declare"
                    ),
                }
            }
            Self::EndingsOnOneBranch {
                instance,
                branch,
                endings,
            } => write!(
                f,
                "the endings '{}' are all on the branch '{branch}' of the router '{instance}', so a run taking it could not tell which",
                endings.join("' and '")
            ),
            Self::BranchCalledAsAnInstance { instance, branch } => write!(
                f,
                "the branch '{branch}' of the router '{instance}' names no instance and is called as the node '{branch}', which another of its branches names, so an answer naming it could mean either; call it otherwise"
            ),
            Self::EndingUnfit {
                instance,
                parameter,
                source,
                named,
            } => match named {
                None => write!(
                    f,
                    "'{parameter}' of the node '{instance}' takes the output of '{source}', which ends in several ways, without naming the one it takes"
                ),
                Some(named) => write!(
                    f,
                    "'{parameter}' of the node '{instance}' reads '{source}' where it ends at '{named}', an ending its node type does not declare"
                ),
            },
            Self::PassedEndingUnfit {
                definition,
                ending,
                instance,
                named,
            } => match named {
                None => write!(
                    f,
                    "the workflow '{definition}' ends at '{ending}' with the output of '{instance}', which ends in several ways, without naming the one it passes on"
                ),
                Some(named) => write!(
                    f,
                    "the workflow '{definition}' ends at '{ending}' when '{instance}' ends at '{named}', which its node type does not declare"
                ),
            },
            Self::OutputWithEndings {
                definition,
                instance,
            } => write!(
                f,
                "the workflow '{definition}' designates '{instance}' its output, which ends in several ways; name the workflow's endings in place of its output"
            ),
            Self::EndingUntaken { instance, ending } => write!(
                f,
                "the node '{instance}' can end at '{ending}', and nothing takes what it makes there nor ends the workflow there"
            ),
            Self::EndingsOnOneInstance { instance, endings } => {
                let named: Vec<String> =
                    endings.iter().map(|ending| format!("'{ending}'")).collect();
                write!(
                    f,
                    "the endings {} all end with the output of the node '{instance}', so a run reaching it could not tell which",
                    named.join(" and ")
                )
            }
            Self::UnresolvedCall {
                instance,
                unresolved,
            } => write!(
                f,
                "the node '{instance}' may call '{unresolved}', which this workflow does not carry"
            ),
            Self::UnresolvedUse {
                instance,
                unresolved,
            } => write!(
                f,
                "the script of the node '{instance}' uses '{unresolved}', which this workflow does not carry"
            ),
            Self::RouterUsed { instance, router } => write!(
                f,
                "the script of the node '{instance}' uses '{router}', a router, which makes nothing to give back"
            ),
            Self::UnportableCallName { instance, name } => write!(
                f,
                "the node '{instance}' may call '{name}', which is not a tool name every provider accepts: 1 to 64 ASCII letters, digits, underscores or hyphens"
            ),
            Self::InputUnfit {
                instance,
                parameter,
                source,
                input,
                fault,
            } => write!(
                f,
                "'{parameter}' of the node '{instance}' takes the input '{input}' of '{source}', {fault}"
            ),
            Self::EndingInputUnfit {
                definition,
                ending,
                instance,
                input,
                fault,
            } => write!(
                f,
                "the workflow '{definition}' ends at '{ending}' with the input '{input}' of '{instance}', {fault}"
            ),
            Self::BranchesNotRouted { instance } => write!(
                f,
                "the node '{instance}' declares branches, and its type does not route"
            ),
            Self::InstanceInNoBranch { instance, entered } => write!(
                f,
                "the router '{instance}' has an edge into '{entered}', which none of its branches names"
            ),
            Self::BranchNamesUnentered {
                instance,
                branch,
                named,
            } => write!(
                f,
                "the branch '{branch}' of the router '{instance}' names '{named}', which no edge out of it enters"
            ),
            Self::RepeatedBranch {
                instance,
                first,
                repeated,
            } => write!(
                f,
                "the branches '{first}' and '{repeated}' of the router '{instance}' name the same instances"
            ),
            Self::CycleUnstarted { instances } => match instances.as_slice() {
                [only] => write!(
                    f,
                    "the node '{only}' reads its own output and its binding declares no first context, so it can never run"
                ),
                _ => {
                    let named: Vec<String> =
                        instances.iter().map(|name| format!("'{name}'")).collect();
                    write!(
                        f,
                        "the nodes {} form a cycle no binding on which declares a first context, so none of them can ever run",
                        named.join(", ")
                    )
                }
            },
            Self::Unpaired(unpaired) => unpaired.fmt(f),
            Self::UnsoundAlternatives(unsound) => unsound.fmt(f),
            Self::OtherwiseUnfit(unfit) => unfit.fmt(f),
            Self::RouterOutputTaken {
                instance,
                parameter,
                router,
            } => write!(
                f,
                "'{parameter}' of the node '{instance}' is bound to the router '{router}', which makes no output: bind one of its inputs, {{ from = \"{router}\", input = \"...\" }}"
            ),
            Self::RouterDesignated { definition, router } => write!(
                f,
                "the workflow '{definition}' designates the router '{router}' as its output, and a router makes none"
            ),
            Self::RouterCalled { instance, router } => write!(
                f,
                "the node '{instance}' may call '{router}', a router, which makes nothing to give back"
            ),
            Self::EachTwice {
                instance,
                parameters,
            } => {
                let named: Vec<String> = parameters
                    .iter()
                    .map(|parameter| format!("'{parameter}'"))
                    .collect();
                write!(
                    f,
                    "the node '{instance}' takes {} part by part, where at most one input of a node can be: the node runs once for each of its parts",
                    named.join(" and ")
                )
            }
            Self::EachUnfit {
                instance,
                parameter,
            } => write!(
                f,
                "'{parameter}' of the node '{instance}' is taken part by part, and only a node's output, bound with no input, no first context and nothing read otherwise, or the workflow's argument can be, by a node that does not route"
            ),
            Self::FailedUnfit {
                instance,
                parameter,
            } => write!(
                f,
                "'{parameter}' of the node '{instance}' says what a failed part is, and only a binding taken part by part can, naming a type other than the one its node gives back, so that a failed part is told apart from the others"
            ),
            Self::EachOfFailed {
                instance,
                parameter,
                source,
            } => write!(
                f,
                "'{parameter}' of the node '{instance}' takes part by part what '{source}' gives back, whose failed parts are of another type than its others, so its parts cannot be taken one at a time"
            ),
            Self::PassFailureUnfit { instance, fault } => {
                let why = match fault {
                    PassFailureFault::LikeItsOutput => {
                        "names the type it gives back, so that a failure could not be told apart from what it made"
                    }
                    PassFailureFault::Router => {
                        "is a router, which passes its inputs on and makes nothing a failure could stand in for"
                    }
                    PassFailureFault::PartByPart => {
                        "takes a list part by part, and an item's failure is said on the binding taking the parts, with failed beside each"
                    }
                    PassFailureFault::Endings => {
                        "ends in several named ways, each a branch its output is taken on"
                    }
                    PassFailureFault::Output => {
                        "is the workflow's output, and a run's result is what it made, so a failure there fails the run"
                    }
                };
                write!(
                    f,
                    "the node '{instance}' says what its failure is with failed, and {why}"
                )
            }
            Self::PassFailureUntaken { instance } => write!(
                f,
                "the node '{instance}' says its failure is the result of its pass, and no binding takes it with failure = \"{instance}\", so a failed pass would stop there unseen"
            ),
            Self::FailureUndeclared {
                instance,
                parameter,
                source,
            } => write!(
                f,
                "'{parameter}' of the node '{instance}' takes the failure of '{source}', which does not say what its failure is with failed = \"<type>\""
            ),
            Self::UnresolvedOrder {
                instance,
                unresolved,
            } => write!(
                f,
                "the node '{instance}' comes after '{unresolved}', which this workflow does not carry"
            ),
            Self::RepeatedOrder { instance, repeated } => write!(
                f,
                "the node '{instance}' names '{repeated}' more than once among the nodes it comes after"
            ),
            Self::OrderedAfterItself { instance } => write!(
                f,
                "the node '{instance}' comes after itself, so it can never run"
            ),
            Self::OrderEndingUnfit {
                instance,
                after,
                named,
            } => write!(
                f,
                "the node '{instance}' comes after '{after}' ending at '{named}', which its node type does not declare"
            ),
            Self::RoundsOffACycle {
                instance,
                parameter,
            } => write!(
                f,
                "'{parameter}' of the node '{instance}' takes its list in rounds, which go round a cycle through the node and the list's source that a first context starts and no router is on, and there is no such cycle"
            ),
            Self::RoundsTwiceOnACycle { bindings } => {
                let named: Vec<String> = bindings
                    .iter()
                    .map(|(instance, parameter)| format!("'{parameter}' of the node '{instance}'"))
                    .collect();
                write!(
                    f,
                    "{} take their lists in rounds on one cycle, which goes round in the rounds of one binding alone",
                    named.join(" and ")
                )
            }
            Self::InputNamedTwice { node_type, global } => write!(
                f,
                "the node type '{node_type}' reads the global '{0}' beside another input named '{0}', and a node is given each under its name",
                global.as_str()
            ),
            Self::GlobalUnresolved {
                definition,
                global,
                unresolved,
            } => write!(
                f,
                "the workflow '{definition}' takes the global '{}' from '{unresolved}', which this workflow does not carry",
                global.as_str()
            ),
            Self::GlobalSuppliedTwice { definition, global } => write!(
                f,
                "the workflow '{definition}' takes the global '{}' from more than one node, and a run has one context of it",
                global.as_str()
            ),
            Self::GlobalUnread {
                definition,
                global,
                instance,
            } => write!(
                f,
                "the workflow '{definition}' takes the global '{}' from the node '{instance}', and no node of it reads that global",
                global.as_str()
            ),
            Self::SupplierUnfit {
                instance,
                global,
                fault,
            } => {
                let global = global.as_str();
                write!(f, "the node '{instance}' supplies the global '{global}', ")?;
                match fault {
                    SupplierFault::Produces(produced) => {
                        write!(f, "and its type produces '{}'", produced.as_str())
                    }
                    SupplierFault::Router => write!(f, "and it is a router, which makes no output"),
                    SupplierFault::Failure => write!(
                        f,
                        "and says with failed what its failure is, so that a run could go on without the global"
                    ),
                    SupplierFault::Endings => write!(
                        f,
                        "and it ends in several ways, where nothing reading a global says which it takes"
                    ),
                    SupplierFault::Passes(passes) => write!(
                        f,
                        "which a run has one context of, and runs on {passes}, where only a node on the run's one pass runs exactly once"
                    ),
                }
            }
            Self::SupplierWaitsOnReader {
                instance,
                global,
                reader,
            } => {
                let global = global.as_str();
                if reader == instance {
                    return write!(
                        f,
                        "the node '{instance}' supplies the global '{global}' and reads it, so it can never run"
                    );
                }
                write!(
                    f,
                    "the node '{instance}' supplies the global '{global}' and can run only after '{reader}', which reads it, so neither can ever run"
                )
            }
        }
    }
}

// --- tests -------------------------------------------------------------------
// Bare functions named after their test cases.

#[cfg(test)]
use crate::validate_wiring;
#[cfg(test)]
use crate::wiring::any_definition;
#[cfg(test)]
use crate::workflow::{DEFINITION_NAME, definition, instance, node_type};
#[cfg(test)]
use proptest::prelude::*;

#[cfg(test)]
proptest! {
    /// Every defect that concerns a wire names its consumer and the parameter,
    /// read from the defect itself rather than from its rendering, and each names
    /// something the definition carries.
    #[test]
    fn names_instance_and_parameter(workflow in any_definition()) {
        for defect in validate_wiring(&workflow) {
            // Exhaustive, so that a class added later is filed as concerning a wire
            // or not.
            match defect {
                WiringDefect::UnresolvedInstance { .. }
                | WiringDefect::UndeclaredParameter { .. }
                | WiringDefect::RepeatedBinding { .. }
                | WiringDefect::ContextTypeDisagreement { .. }
                | WiringDefect::InputUnfit { .. }
                | WiringDefect::RouterOutputTaken { .. }
                | WiringDefect::EachUnfit { .. }
                | WiringDefect::FailedUnfit { .. }
                | WiringDefect::EachOfFailed { .. }
                | WiringDefect::FailureUndeclared { .. }
                | WiringDefect::RoundsOffACycle { .. }
                | WiringDefect::EndingUnfit { .. }
                | WiringDefect::GoesOnUnfit { .. }
                | WiringDefect::UnsoundAlternatives(_) => {}
                WiringDefect::RouterDesignated { .. }
                | WiringDefect::RouterCalled { .. }
                | WiringDefect::EachTwice { .. }
                | WiringDefect::RoundsTwiceOnACycle { .. } => continue,
                WiringDefect::UnresolvedNodeType { .. }
                | WiringDefect::RepeatedInstance { .. }
                | WiringDefect::SignatureOutputs { .. }
                | WiringDefect::UnresolvedOutput { .. }
                | WiringDefect::UnresolvedCall { .. }
                | WiringDefect::UnresolvedUse { .. }
                | WiringDefect::RouterUsed { .. }
                | WiringDefect::UnportableCallName { .. }
                | WiringDefect::BranchesNotRouted { .. }
                | WiringDefect::InstanceInNoBranch { .. }
                | WiringDefect::BranchNamesUnentered { .. }
                | WiringDefect::RepeatedBranch { .. }
                | WiringDefect::CycleUnstarted { .. }
                | WiringDefect::PassFailureUnfit { .. }
                | WiringDefect::PassFailureUntaken { .. }
                | WiringDefect::Unpaired(_)
                | WiringDefect::OtherwiseUnfit(_)
                | WiringDefect::UnresolvedOrder { .. }
                | WiringDefect::RepeatedOrder { .. }
                | WiringDefect::OrderedAfterItself { .. }
                | WiringDefect::EndingsBesideOutput { .. }
                | WiringDefect::UnresolvedEnding { .. }
                | WiringDefect::RouterEnding { .. }
                | WiringDefect::EndingsOnOneInstance { .. }
                | WiringDefect::PassedEndingUnfit { .. }
                | WiringDefect::OutputWithEndings { .. }
                | WiringDefect::EndingUntaken { .. }
                | WiringDefect::InputNamedTwice { .. }
                | WiringDefect::GlobalUnresolved { .. }
                | WiringDefect::GlobalSuppliedTwice { .. }
                | WiringDefect::GlobalUnread { .. }
                | WiringDefect::SupplierUnfit { .. }
                | WiringDefect::SupplierWaitsOnReader { .. }
                | WiringDefect::OrderEndingUnfit { .. }
                | WiringDefect::BranchEndingUnfit { .. }
                | WiringDefect::EndingInputUnfit { .. }
                | WiringDefect::EndingsOnOneBranch { .. }
                | WiringDefect::BranchCalledAsAnInstance { .. }
                | WiringDefect::EndingsMadeTogether { .. } => continue,
            }

            let (Some(named), Some(parameter)) = (defect.instance(), defect.parameter()) else {
                return Err(TestCaseError::fail(format!("{defect:?} names no place")));
            };
            let Some(instance) = workflow
                .instances
                .iter()
                .find(|instance| instance.name == named)
            else {
                return Err(TestCaseError::fail(format!("{named} is not in the workflow")));
            };

            let declared = workflow
                .node_types
                .iter()
                .find(|declared| declared.name == instance.node_type)
                .is_some_and(|declared| {
                    declared
                        .required
                        .iter()
                        .any(|declared| declared.name == parameter)
                });
            let wired = instance
                .bindings
                .iter()
                .any(|binding| binding.parameter == parameter);
            prop_assert!(
                declared || wired,
                "{:?} names a parameter {} does not carry",
                defect,
                named
            );
        }
    }
}

#[test]
fn signature_names_the_definition() {
    let report = validate_wiring(&definition(Vec::new(), Vec::new(), &[]));

    let [defect] = report.as_slice() else {
        panic!("a definition designating no output reports one defect: {report:?}");
    };
    // The absence is the assertion.
    assert_eq!(defect.instance(), None, "{defect:?}");
    assert_eq!(defect.parameter(), None, "{defect:?}");
    assert!(
        matches!(defect, WiringDefect::SignatureOutputs { definition, .. } if definition == DEFINITION_NAME),
        "it names the definition: {defect:?}"
    );

    // An output naming no instance names that missing instance and still
    // concerns the definition.
    let renamed = definition(
        vec![node_type("source", &[], "note")],
        vec![instance("a", "source", &[])],
        &["nowhere"],
    );
    let report = validate_wiring(&renamed);
    let [defect] = report.as_slice() else {
        panic!("an output naming no instance reports one defect: {report:?}");
    };
    assert_eq!(defect.instance(), None, "{defect:?}");
    assert_eq!(defect.parameter(), None, "{defect:?}");
    assert!(
        matches!(defect, WiringDefect::UnresolvedOutput { definition, .. } if definition == DEFINITION_NAME),
        "it names the definition: {defect:?}"
    );
}

#[test]
fn echoes_an_unresolved_name() {
    // The name resolves to nothing, which is exactly why it has to be echoed:
    // it is the only thing tying the defect to what the author typed.
    let broken_wire = definition(
        vec![node_type("sink", &[("input", "note")], "note")],
        vec![instance("b", "sink", &[("input", "deleted")])],
        &["b"],
    );
    let report = validate_wiring(&broken_wire);
    assert!(
        matches!(
            report.as_slice(),
            [WiringDefect::UnresolvedInstance { unresolved, .. }] if unresolved == "deleted"
        ),
        "the instance name as it was written: {report:?}"
    );

    let missing_type = definition(Vec::new(), vec![instance("b", "not-supplied", &[])], &["b"]);
    let report = validate_wiring(&missing_type);
    assert!(
        matches!(
            report.as_slice(),
            [WiringDefect::UnresolvedNodeType { unresolved, .. }] if unresolved == "not-supplied"
        ),
        "the type name as it was written: {report:?}"
    );

    let renamed_output = definition(
        vec![node_type("source", &[], "note")],
        vec![instance("a", "source", &[])],
        &["renamed"],
    );
    let report = validate_wiring(&renamed_output);
    assert!(
        matches!(
            report.as_slice(),
            [WiringDefect::UnresolvedOutput { unresolved, .. }] if unresolved == "renamed"
        ),
        "the output name as it was written: {report:?}"
    );
}
