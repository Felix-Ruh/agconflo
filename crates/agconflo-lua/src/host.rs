//! The script host: one activation, performed by running its node type's script
//! in a Lua state made for it alone, with nothing to reach but the activation,
//! the context API and the models its caller mapped, and under its limits.

use std::cell::{Cell, RefCell};
use std::fmt;
use std::rc::Rc;

use std::collections::HashMap;

use agconflo_core::{
    Activation, Call, CallRefusal, Context, ContextType, Exchange, ExchangeRefusal, IdSource,
    NodeType, OutputRefusal, Parameter, RefusedCall, SourceExhausted, Used,
};
use mlua::prelude::*;

use crate::behaviours::{Module, Script};
use crate::models::{
    Answered, Asked, Chosen, ModelFailure, Offered, Part, Price, Question, Roster, Step, chosen,
};

/// What one activation's script may spend: instructions executed, bytes
/// allocated and model calls made. Each activation has its own.
// @Limits counted in work and not in time,IMPL_HOST_LIMITS_TYPE,impl,[CREQ_HOST_INSTRUCTION_LIMIT, CREQ_HOST_MEMORY_LIMIT],[DEC_LIMITS_NOT_TIME]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limits {
    /// Instructions one activation's script may execute. Counted in steps of a
    /// thousand, so a script is stopped within a thousand instructions of it.
    pub instructions: u64,
    /// Bytes one activation's Lua state may hold, the state's own included.
    pub memory: usize,
    /// Model calls one activation's script may make.
    // @Model calls limited per activation,IMPL_HOST_MODEL_CALL_LIMIT_FIELD,impl,[CREQ_HOST_MODEL_CALL_LIMIT],[DEC_CALLS_BOUNDED_BY_PRICE_OR_COUNT]
    pub model_calls: u32,
}

impl Default for Limits {
    /// Ten million instructions, 64 MiB and one model call.
    // @The default limits,TRACE_HOST_DEFAULT_LIMITS,trace,[],[NOTE_HOST_DEFAULT_LIMITS, DEC_EVERY_TURN_COUNTED]
    fn default() -> Self {
        Self {
            instructions: 10_000_000,
            memory: 64 << 20,
            model_calls: 1,
        }
    }
}

/// How an activation's script failed, carried as the run's failure. A limit is
/// never reported as a script error, nor the other way round.
// @A script's failure as values,TRACE_HOST_SCRIPT_FAILURE,trace,[],[DEC_FAILURES_NON_EXHAUSTIVE, NOTE_HOST_FAILURE_ORDER]
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ScriptFailure {
    /// The script raised an error, or one was raised in something it called.
    Raised {
        /// The error as Lua reports it, with the document, the line and the
        /// traceback. An error raised with something other than a string has no
        /// message worth the name: a table renders as its address.
        message: String,
    },
    /// A router's script ended without naming the instances its run goes on
    /// to.
    NoRoute,
    /// The script returned something other than exactly one context.
    NotOneContext {
        /// What it returned: `nothing`, a Lua type's name, or how many values.
        found: String,
    },
    /// The script of a step whose node type declares endings returned something other than
    /// exactly one context and the name of the ending reached.
    NotContextAndEnding {
        /// What it returned: `nothing`, `one context`, Lua types' names, or how many values.
        found: String,
    },
    /// A router's script returned something, where a router makes no context
    /// and its script returns nothing.
    RouterReturned {
        /// What it returned: `a context`, a Lua type's name, or how many
        /// values.
        found: String,
    },
    /// The script executed more instructions than its limit.
    InstructionLimit,
    /// The script allocated more memory than its limit.
    MemoryLimit,
    /// The script asked for more model calls than its limit, and the call over
    /// it was not made.
    ModelCallLimit,
    /// The script asked for a priced model's call once the run had spent its
    /// spending limit, and the call was not made.
    SpendLimit,
    /// A priced model's provider reported no tokens for a call, so what it
    /// cost is not known.
    Unpriceable {
        /// The role the call was made for.
        role: String,
    },
    /// A model call failed, and this is how.
    ModelFailed(ModelFailure),
    /// The script returned a context the run refused, and this is the run's
    /// refusal.
    OutputRefused(OutputRefusal),
    /// A person answered a step and the identifier source had nothing left to
    /// issue the answer's context under. A
    /// script meeting the same source raises an error from the function it
    /// called, which is carried as [`ScriptFailure::Raised`].
    SourceExhausted(SourceExhausted),
    /// The run refused an exchange the model made, and this is the run's
    /// refusal. Every context of an exchange is issued by the run's own source
    /// or read from its record, so nothing here is expected to produce one.
    ExchangeRefused(ExchangeRefusal),
    /// An activation resumed from its record sent a window or an offer other
    /// than the one its record holds at that point, and nothing was sent.
    Diverged {
        /// Which of the activation's recorded exchanges it differs from, the
        /// first being 0.
        exchange: usize,
        /// Whether what differs is the offer rather than the window.
        offer: bool,
    },
    /// An activation resumed from its record made another call of its script than the one its
    /// record holds at that point, and nothing was performed.
    CallDiverged {
        /// Which of the script's calls it is, the first being 1.
        call: usize,
    },
    /// The caller performed the step elsewhere, and reported that it failed,
    /// for this reason.
    Reported {
        /// The reason, exactly as the caller gave it.
        reason: String,
    },
    /// The caller performed the step elsewhere, and reported that it failed for a reason that is
    /// the whole run's and not the step's alone, such as its spending limit.
    ReportedForTheRun {
        /// The reason, exactly as the caller gave it.
        reason: String,
    },
}

impl ScriptFailure {
    /// Whether the failure is the whole run's rather than the activation's own: its spending
    /// limit, a call whose cost is not known, identifiers run out, an exchange or a resume the
    /// run's record cannot hold, or one the caller reported as the run's.
    // @The failures that are the run's and not an item's or a pass's,IMPL_HOST_RUNS_FAILURES,impl,[CREQ_HOST_TAKES_ITEM_FAILURE, CREQ_HOST_TAKES_PASS_FAILURE],[DEC_ITEM_FAILURE_IS_ITS_OWN, DEC_PASS_FAILURE_IS_ITS_OWN]
    pub fn is_the_runs(&self) -> bool {
        matches!(
            self,
            Self::SpendLimit
                | Self::Unpriceable { .. }
                | Self::SourceExhausted(_)
                | Self::ExchangeRefused(_)
                | Self::Diverged { .. }
                | Self::CallDiverged { .. }
                | Self::ReportedForTheRun { .. }
        )
    }

    /// Whether other answers of its model may help the step: it failed on what it was answered or
    /// on what it sent for it, not for a request that brought no answer nor for the whole run.
    // @The failures another answer of the model may help,IMPL_HOST_ANSWERS_FAILURES,impl,[CREQ_HOST_TELLS_WHAT_ANSWERS_HELP],[DEC_ANEW_ONLY_WHERE_ANSWERS_HELP]
    pub fn other_answers_may_help(&self) -> bool {
        match self {
            Self::ModelFailed(failure) => matches!(
                failure,
                ModelFailure::TooLong { .. } | ModelFailure::Outgrown { .. }
            ),
            Self::Diverged { .. } | Self::CallDiverged { .. } => true,
            _ => !self.is_the_runs(),
        }
    }
}

/// What is wrong with a call a model made.
// @The five faults of a call,TRACE_HOST_CALL_FAULT,trace,[],[DEC_REFUSED_CALL_ANSWERED, DEC_FAILURES_NON_EXHAUSTIVE]
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ModelCallFault {
    /// The name is not one of the node types offered.
    NotOffered,
    /// The arguments are not a JSON object.
    NotAnObject,
    /// An argument names a parameter the node type does not declare.
    UndeclaredParameter {
        /// The parameter as the model named it.
        parameter: String,
    },
    /// A required parameter has no argument.
    RequiredMissing {
        /// The parameter.
        parameter: String,
    },
    /// An argument is not a string, so there is no text to make its context of.
    NotAString {
        /// The parameter.
        parameter: String,
    },
}

impl fmt::Display for ModelCallFault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotOffered => f.write_str("it was not offered"),
            Self::NotAnObject => f.write_str("its arguments are not an object"),
            Self::UndeclaredParameter { parameter } => {
                write!(f, "it declares no parameter {parameter}")
            }
            Self::RequiredMissing { parameter } => write!(f, "{parameter} is required"),
            Self::NotAString { parameter } => write!(f, "{parameter} is not a string"),
        }
    }
}

impl fmt::Display for ScriptFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Raised { message } => write!(f, "the script raised an error: {message}"),
            Self::NoRoute => f.write_str(
                "the script of a router ended without naming, through host.route, where its run goes on to",
            ),
            Self::NotOneContext { found } => {
                write!(f, "the script returned {found} rather than one context")
            }
            Self::NotContextAndEnding { found } => write!(
                f,
                "the script returned {found} rather than one context and the name of the ending it reached"
            ),
            Self::RouterReturned { found } => write!(
                f,
                "the script of a router returned {found}: a router makes no context, so its script returns nothing and names where its run goes on to through host.route"
            ),
            Self::InstructionLimit => f.write_str("the script exceeded its instruction limit"),
            Self::MemoryLimit => f.write_str("the script exceeded its memory limit"),
            Self::ModelCallLimit => f.write_str("the script exceeded its model call limit"),
            Self::SpendLimit => f.write_str(
                "the run has spent its spending limit, so no further call of a priced model is made",
            ),
            Self::Unpriceable { role } => write!(
                f,
                "the provider of the model {role} is played by reported no tokens for a call, so what it cost is not known"
            ),
            Self::ModelFailed(failure) => write!(f, "a model call failed: {failure}"),
            Self::OutputRefused(refusal) => write!(f, "the run refused the output: {refusal}"),
            Self::SourceExhausted(exhausted) => {
                write!(f, "the person's answer could not be kept: {exhausted}")
            }
            Self::ExchangeRefused(refusal) => {
                write!(f, "the run refused an exchange: {refusal}")
            }
            Self::Diverged { exchange, offer } => write!(
                f,
                "resumed, the script sent another {} than its record holds for exchange {exchange}",
                if *offer { "offer" } else { "window" }
            ),
            Self::CallDiverged { call } => write!(
                f,
                "resumed, the script's call {call} is another than the one its record holds"
            ),
            Self::Reported { reason } | Self::ReportedForTheRun { reason } => f.write_str(reason),
        }
    }
}

impl std::error::Error for ScriptFailure {}

/// The globals every state has that a script is not given: those that read a
/// file or compile text, those that catch an error, `collectgarbage` and `print`.
/// The `require` a script has is not Lua's but the host's, set by [`perform`].
// @The globals left out of every state,TRACE_HOST_LEFT_OUT,trace,[],[DEC_ENVIRONMENT_BY_NAME, DEC_NO_PRINT_OR_COLLECTOR]
const LEFT_OUT: [&str; 8] = [
    "dofile",
    "loadfile",
    "load",
    "require",
    "pcall",
    "xpcall",
    "collectgarbage",
    "print",
];

/// A Lua state holding the environment a script runs in, and nothing else:
/// `string`, `table`, `math` and `utf8`, without the globals in `LEFT_OUT` and
/// without `math`'s random source.
// @An environment built from named parts,IMPL_HOST_SANDBOX,impl,[CREQ_HOST_NOTHING_OUTSIDE, CREQ_HOST_NO_CATCHING],[DEC_ENVIRONMENT_BY_NAME]
pub(crate) fn sandbox() -> LuaResult<Lua> {
    let lua = Lua::new_with(
        LuaStdLib::STRING | LuaStdLib::TABLE | LuaStdLib::MATH | LuaStdLib::UTF8,
        LuaOptions::default(),
    )?;
    let globals = lua.globals();
    for name in LEFT_OUT {
        globals.raw_set(name, LuaNil)?;
    }
    let math: LuaTable = globals.raw_get("math")?;
    math.raw_set("random", LuaNil)?;
    math.raw_set("randomseed", LuaNil)?;
    Ok(lua)
}

/// The name a script is compiled under: its document's, marked as a file name so
/// that Lua quotes it as written in every message rather than as a string.
pub(crate) fn chunk_name(document: &str) -> String {
    format!("@{document}")
}

/// A context as a script holds it: something to call methods on and nothing
/// else, whose metatable the script cannot reach.
// @A context held as closed userdata,TRACE_HOST_HANDED,trace,[],[DEC_HOST_FUNCTIONS_CONTEXT_API]
struct Handed(Context);

impl LuaUserData for Handed {
    fn add_methods<M: LuaUserDataMethods<Self>>(methods: &mut M) {
        methods.add_method("render", |_, this, ()| Ok(this.0.render().into_owned()));
        methods.add_method("type", |_, this, ()| {
            Ok(this.0.declared_type().as_str().to_owned())
        });
        methods.add_method("parts", |_, this, ()| {
            Ok(this
                .0
                .parts()
                .iter()
                .cloned()
                .map(Handed)
                .collect::<Vec<_>>())
        });
    }
}

/// What one activation's model calls came to, kept outside the script.
// @Calls kept outside the script,TRACE_HOST_CALLS_KEPT,trace,[],[NOTE_HOST_FAILURE_ORDER]
#[derive(Default)]
struct Calls {
    /// Requests counted against the limit, answered from the record included.
    made: Cell<u32>,
    over_limit: Cell<bool>,
    over_spend: Cell<bool>,
    /// How many of the activation's recorded exchanges have been answered from.
    replayed: Cell<usize>,
    /// How many calls the script has made itself, answered from the record included.
    used: Cell<usize>,
    failed: RefCell<Option<ScriptFailure>>,
}

/// What the script host asks of the run while it performs an activation.
// @A model's call asked of the run,TRACE_HOST_ASKING,trace,[],[DEC_CALL_IS_AN_ACTIVATION]
pub(crate) enum Asking {
    /// Hold this exchange with the activation, and hand the caller a record.
    Exchange(Exchange),
    /// Perform this call as an activation of the run, and give back its output.
    Call(Call),
}

/// What the run gives back.
pub(crate) enum Given {
    /// The exchange is held.
    Held,
    /// The call's output, and the ending it reached where its node type declares endings.
    Output(Context, Option<String>),
    /// The run refused the call, and performed nothing for it.
    Refused(CallRefusal),
    /// The run stopped here - a refusal, a failure, a person's step, its budget
    /// - and the script is to end; its caller knows which.
    Stop,
}

/// Where the script host leaves what it asks of the run, and finds what the run
/// gave.
// @The host asks the run through a mailbox,TRACE_HOST_MAILBOX,trace,[],[NOTE_HOST_OWNED_HANDLES, DEC_RUN_IS_DRIVEN]
#[derive(Default)]
pub(crate) struct Mailbox {
    pub(crate) asking: RefCell<Option<Asking>>,
    pub(crate) given: RefCell<Option<Given>>,
}

/// Ask `asking` of the run and wait for what it gives.
///
/// Pending until the answer is in the mailbox. No waker is kept: whatever polls
/// the script sees the question, answers it, and polls again.
async fn ask(mailbox: &Rc<Mailbox>, asking: Asking) -> Given {
    *mailbox.asking.borrow_mut() = Some(asking);
    std::future::poll_fn(|_| match mailbox.given.borrow_mut().take() {
        Some(given) => std::task::Poll::Ready(given),
        None => std::task::Poll::Pending,
    })
    .await
}

/// What an activation resumed from its record is answered from: the exchanges
/// the record holds for it, in order, and the output of each of their calls the
/// record holds, by the provider's identifier.
// @A replay answered from the record,TRACE_HOST_REPLAY,trace,[],[DEC_SCRIPT_REPLAYED_FROM_ITS_RECORD]
#[derive(Clone, Debug, Default)]
pub(crate) struct Replay {
    pub(crate) exchanges: Vec<Exchange>,
    pub(crate) outputs: HashMap<String, Context>,
    /// The calls the record holds of the script itself, in order, each with what it was given.
    pub(crate) used: Vec<Used>,
}

/// What an activation is performed with besides its script and its limits:
/// the modules its script may require, the node types its model may call,
/// what its record holds for it, and the mailbox the run answers through.
pub(crate) struct Performing {
    pub(crate) modules: Vec<Module>,
    pub(crate) callees: Vec<NodeType>,
    /// The node types its script may call itself.
    pub(crate) uses: Vec<NodeType>,
    pub(crate) replay: Replay,
    pub(crate) mailbox: Rc<Mailbox>,
    /// Whether the activation is a router's own, whose script names where its
    /// run goes on to.
    pub(crate) routes: bool,
    /// Whether the activation's node type declares endings, whose script returns the ending it
    /// reached after its output.
    pub(crate) endings: bool,
}

/// What a script produced: its one output, with the ending it reached where its node type
/// declares endings, or for a router's own activation, which produces no context, its route.
#[derive(Clone, Debug)]
pub(crate) enum Produced {
    Output(Context, Option<String>),
    Routed(Route),
}

/// Where a router's script said its run goes on to: the instances it named, in the order named,
/// or a branch by its name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Route {
    Instances(Vec<String>),
    Branch(String),
}

/// Perform `activation` by running `script` in a new state and a thread of its
/// own, or say how it failed.
///
/// The script is given two arguments, read as `local given, host = ...`: the
/// activation's inputs under their parameters' names; and the host functions -
/// `host.text(type, text)`, `host.compose(type, parts, separator)`,
/// `host.complete(role, prompt, type)`, `host.decide(role, state, questions,
/// type)`, `host.route(names)`, which a router's script calls once, and
/// `host.output`, the type the output is declared as. A global `require(name)`
/// gives it the module supplied under `name`, as [`require_function`] says.
///
/// Contexts the script makes are issued identifiers from `source`, which must be
/// the source the run's arguments came from; the run refuses another's.
// @A script run in a state and thread of its own,IMPL_HOST_PERFORM,impl,[CREQ_HOST_RUNS_THE_SCRIPT, CREQ_HOST_FRESH_STATE, CREQ_HOST_INSTRUCTION_LIMIT],[DEC_STATE_PER_ACTIVATION, DEC_SCRIPT_IS_THE_BODY, DEC_HOST_FUNCTIONS_CONTEXT_API, DEC_BEHAVIOUR_ASYNC, DEC_HOOK_ON_THE_THREAD]
pub(crate) async fn perform(
    script: &Script,
    activation: &Activation,
    source: &Rc<RefCell<IdSource>>,
    roster: &Roster,
    limits: Limits,
    performing: Performing,
) -> Result<Produced, ScriptFailure> {
    let lua = sandbox().map_err(raised)?;
    lua.set_memory_limit(limits.memory).map_err(raised)?;
    let calls = Rc::new(Calls::default());
    let routes = performing.routes;
    let endings = performing.endings;
    let route: Rc<RefCell<Option<Route>>> = Rc::default();
    let require = require_function(&lua, performing.modules.clone()).map_err(raised)?;
    lua.globals().raw_set("require", require).map_err(raised)?;

    let host = host_functions(&lua, activation, source, roster, &calls, limits, performing)
        .map_err(raised)?;
    host.raw_set(
        "route",
        route_function(&lua, routes, &route).map_err(raised)?,
    )
    .map_err(raised)?;
    close_coroutines(&lua).map_err(raised)?;
    let given = lua.create_table().map_err(raised)?;
    for (parameter, context) in activation.inputs() {
        given
            .raw_set(parameter.as_str(), Handed(context.clone()))
            .map_err(raised)?;
    }

    let body = lua
        .load(&script.source)
        .set_name(chunk_name(&script.document))
        .into_function()
        .map_err(raised)?;
    let thread = lua.create_thread(body).map_err(raised)?;
    let over_instructions = limit(&thread, limits).map_err(raised)?;
    let returned: LuaResult<LuaMultiValue> = match thread.into_async((given, host)) {
        Ok(running) => running.await,
        Err(error) => Err(error),
    };

    let returned = outcome(returned, &over_instructions, &calls)?;
    if routes {
        nothing_returned(returned)?;
        return route
            .take()
            .map(Produced::Routed)
            .ok_or(ScriptFailure::NoRoute);
    }
    if endings {
        return context_and_ending(returned)
            .map(|(output, ending)| Produced::Output(output, Some(ending)));
    }
    one_context(returned).map(|output| Produced::Output(output, None))
}

/// The Lua half of `require`, given the function compiling the module supplied
/// under a name: it keeps what each module returned, and marks each while it
/// runs.
const REQUIRE: &str = r#"
local compile = ...
local loaded, running = {}, {}
return function(name)
  if type(name) ~= "string" then
    error("require takes a module's name, which is a string, and was given a " .. type(name), 2)
  end
  local value = loaded[name]
  if value ~= nil then return value end
  if running[name] then
    error("the module " .. name .. " is required while it is running", 2)
  end
  running[name] = true
  value = compile(name)(name)
  running[name] = nil
  if value == nil then value = true end
  loaded[name] = value
  return value
end
"#;

/// `require(name)`: the module supplied under `name` among `modules`, run the
/// first time with its name as its one argument, and what it returned given
/// back every time - `true` when it returned nothing.
///
/// An error is raised in the script for anything but a string, for a name no
/// module is supplied under, and for a module required while it runs. Only
/// compiling a module's text is done here; the module itself runs from Lua, on
/// the thread the script runs on.
// @A module required by name run once on the script's thread,IMPL_HOST_REQUIRE,impl,[CREQ_HOST_REQUIRE_RUNS_MODULE, CREQ_HOST_REQUIRE_UNSUPPLIED, CREQ_HOST_REQUIRE_WHILE_RUNNING],[DEC_MODULES_REQUIRED_BY_NAME, DEC_HOOK_ON_THE_THREAD]
fn require_function(lua: &Lua, modules: Vec<Module>) -> LuaResult<LuaFunction> {
    let compile = lua.create_function(move |lua, name: String| {
        let Some(module) = modules.iter().find(|module| module.name == name) else {
            return Err(LuaError::external(format!(
                "no module is supplied under the name {name:?}"
            )));
        };
        lua.load(&module.source)
            .set_name(chunk_name(&module.document))
            .into_function()
    })?;
    lua.load(REQUIRE).set_name("=require").call(compile)
}

/// `host.route(names)`: in a router's script, the instances its run goes on
/// to in a table, or a branch of its instance as a string, named once;
/// anywhere else, a second time or given anything else, an error raised.
// @A router names where its run goes on to once,IMPL_HOST_ROUTE,impl,[CREQ_HOST_ROUTE_NAMED, CREQ_HOST_REFUSES_ROUTE],[DEC_ROUTER_DECLARED]
fn route_function(
    lua: &Lua,
    routes: bool,
    route: &Rc<RefCell<Option<Route>>>,
) -> LuaResult<LuaFunction> {
    let route = route.clone();
    lua.create_function(move |lua, names: LuaValue| {
        if !routes {
            return Err(LuaError::external(
                "host.route is a router's: this node type does not declare routes = true",
            ));
        }
        let mut named = route.borrow_mut();
        if named.is_some() {
            return Err(LuaError::external(
                "host.route was already called in this activation",
            ));
        }
        // @A string taken as a branch's name,IMPL_HOST_ROUTE_BY_BRANCH,impl,[CREQ_HOST_ROUTE_BY_BRANCH],[DEC_BRANCH_TAKEN_BY_ITS_NAME]
        *named = Some(match names {
            LuaValue::String(branch) => Route::Branch(branch.to_str()?.to_owned()),
            LuaValue::Table(_) => Route::Instances(Vec::from_lua(names, lua)?),
            other => {
                return Err(LuaError::external(format!(
                    "host.route takes a table of the instances to go on to, or a branch's name, and was given a {}",
                    other.type_name()
                )));
            }
        });
        Ok(())
    })
}

/// The host table: the context API, the one model call, and the output type.
///
/// `host.complete` checks the call limit before calling, takes its prompt as a
/// context and nothing else, and gives the answer back as a new context of the
/// type the script names, or of its output's declared type when it names none;
/// naming none where no output is declared, as a router's script, it fails
/// before calling. Between the two, its model may yield: see [`complete`].
// @A model call through the host,IMPL_HOST_COMPLETE,impl,[CREQ_HOST_MODEL_ANSWER, CREQ_HOST_PROMPT_IS_A_CONTEXT, CREQ_HOST_MODEL_CALL_LIMIT],[NOTE_HOST_OWNED_HANDLES]
fn host_functions(
    lua: &Lua,
    activation: &Activation,
    source: &Rc<RefCell<IdSource>>,
    roster: &Roster,
    calls: &Rc<Calls>,
    limits: Limits,
    performing: Performing,
) -> LuaResult<LuaTable> {
    let host = lua.create_table()?;
    if let Some(declared) = activation.output() {
        host.raw_set("output", declared.as_str())?;
    }
    // @The calls a step's model may make listed for its script,IMPL_HOST_CALLS,impl,[CREQ_HOST_LISTS_ITS_CALLS],[DEC_SCRIPT_READS_ITS_CALLS]
    let callable =
        lua.create_sequence_from(performing.callees.iter().map(|callee| callee.name.as_str()))?;
    host.raw_set("calls", callable)?;
    // @What a step's script may call listed for it,IMPL_HOST_USES,impl,[CREQ_HOST_LISTS_ITS_USES],[DEC_USES_APART_FROM_CALLS]
    let usable =
        lua.create_sequence_from(performing.uses.iter().map(|callee| callee.name.as_str()))?;
    host.raw_set("uses", usable)?;

    let issuing = source.clone();
    host.raw_set(
        "text",
        lua.create_function(move |_, (declared, text): (String, String)| {
            let declared = ContextType::new(&declared).map_err(LuaError::external)?;
            Context::text(&mut issuing.borrow_mut(), declared, text)
                .map(Handed)
                .map_err(LuaError::external)
        })?,
    )?;

    let issuing = source.clone();
    host.raw_set(
        "compose",
        lua.create_function(
            move |_,
                  (declared, parts, separator): (
                String,
                Vec<LuaUserDataRef<Handed>>,
                Option<String>,
            )| {
                let declared = ContextType::new(&declared).map_err(LuaError::external)?;
                let parts: Vec<Context> = parts.iter().map(|part| part.0.clone()).collect();
                let separator = separator.unwrap_or_default();
                Context::compose(&mut issuing.borrow_mut(), declared, &parts, &separator)
                    .map(Handed)
                    .map_err(LuaError::external)
            },
        )?,
    )?;

    let completing = Rc::new(Completing {
        source: source.clone(),
        roster: roster.clone(),
        calls: calls.clone(),
        limits,
        output: activation
            .output()
            .map(|declared| declared.as_str().to_owned()),
        callees: performing.callees,
        uses: performing.uses,
        called: activation.call().is_some(),
        replay: performing.replay,
        mailbox: performing.mailbox,
    });
    let deciding = completing.clone();
    let using = completing.clone();
    host.raw_set(
        "call",
        lua.create_async_function(move |lua, (name, inputs): (String, Option<LuaTable>)| {
            // Read before anything is awaited: a call the script may not make, or that does
            // not fill its node type, is refused before anything is performed.
            let filled = script_call(&using, &name, inputs.as_ref());
            let using = using.clone();
            async move {
                let (output, ending) = call(&using, &name, filled?).await?;
                let output = LuaValue::UserData(lua.create_userdata(Handed(output))?);
                let mut values = vec![output];
                if let Some(ending) = ending {
                    values.push(LuaValue::String(lua.create_string(ending)?));
                }
                Ok(LuaMultiValue::from_vec(values))
            }
        })?,
    )?;
    host.raw_set(
        "complete",
        lua.create_async_function(
            move |_, (role, prompt, declared): (String, LuaAnyUserData, Option<String>)| {
                // Read before anything is awaited: a prompt that is not a
                // context is refused before any call is made.
                let prompt = prompt.borrow::<Handed>().map(|handed| handed.0.clone());
                let completing = completing.clone();
                async move {
                    let prompt = prompt?;
                    let declared = declared.or_else(|| completing.output.clone()).ok_or_else(|| {
                        LuaError::external(
                            "a router declares no output to type a model's answer by: name the type, host.complete(role, prompt, type)",
                        )
                    })?;
                    let declared = ContextType::new(&declared).map_err(LuaError::external)?;
                    complete(&completing, &role, prompt, declared)
                        .await
                        .map(Handed)
                }
            },
        )?,
    )?;

    host.raw_set(
        "decide",
        lua.create_async_function(
            move |lua,
                  (role, state, questions, declared): (
                String,
                LuaAnyUserData,
                LuaTable,
                String,
            )| {
                // Read before anything is awaited: a state that is not a
                // context, and malformed questions, are refused before any
                // request is made.
                let state = state.borrow::<Handed>().map(|handed| handed.0.clone());
                let asked = asked_questions(&questions);
                let deciding = deciding.clone();
                async move {
                    let state = state?;
                    let asked = asked?;
                    let declared = ContextType::new(&declared).map_err(LuaError::external)?;
                    let (answer, chosen) = decide(&deciding, &role, state, asked, declared).await?;
                    let table = lua.create_table()?;
                    for chosen in chosen {
                        let one = lua.create_table()?;
                        one.raw_set("choice", chosen.choice)?;
                        one.raw_set("confidence", chosen.confidence)?;
                        table.raw_set(chosen.question, one)?;
                    }
                    Ok((Handed(answer), table))
                }
            },
        )?,
    )?;

    Ok(host)
}

/// Everything one activation's `host.complete` needs, owned.
struct Completing {
    source: Rc<RefCell<IdSource>>,
    roster: Roster,
    calls: Rc<Calls>,
    limits: Limits,
    /// The type the activation declares for its output, `None` for a router's.
    output: Option<String>,
    callees: Vec<NodeType>,
    /// The node types the script may call itself.
    uses: Vec<NodeType>,
    /// Whether the activation is itself a call's.
    called: bool,
    replay: Replay,
    mailbox: Rc<Mailbox>,
}

impl Completing {
    /// End the script with `failure`, which is what it will be reported as.
    fn fail(&self, failure: ScriptFailure) -> LuaError {
        let message = failure.to_string();
        *self.calls.failed.borrow_mut() = Some(failure);
        LuaError::runtime(message)
    }
}

/// One `host.complete`: the model asked about `prompt` and answering as a
/// context of `declared`, yielding to each call it makes.
///
/// The model is offered the node types the activation's instance declares calls
/// to, as contexts of the prompt's type made from their declarations. Every
/// request counts against the model call limit, checked before it is sent. Each
/// call of an answer is checked, and one that is malformed is refused: its
/// arguments and what it is answered with are contexts of the prompt's type. The
/// answer is reported to the run - window, offer, answer, every call and every
/// refused one - and the run hands its caller a record holding it. The calls are
/// then performed by the run in the order the answer gives them, a call the run
/// refuses answered as a malformed one is, and the model is sent a window
/// composing the last one, the answer, each call's contexts, each refused call's
/// arguments, each call's output and each refused call's answer, until it
/// answers without calling.
///
/// An activation resumed from its record answers each request its record holds
/// from the record instead, counted all the same, each call the record holds an
/// output for from that output, and each refused call with the answer the record
/// holds - once the window and the offer are seen to be the ones recorded, by
/// type and content. A difference fails the activation before anything is sent.
/// When they agree the activation goes on with the recorded contexts.
// @A model's calls performed or refused and the next window composed,IMPL_HOST_YIELD,impl,[CREQ_HOST_OFFERS_DECLARED, CREQ_HOST_PERFORMS_CALLS, CREQ_HOST_NEXT_WINDOW, CREQ_HOST_WINDOW_WITH_REFUSALS, CREQ_HOST_ANSWERS_REFUSAL, CREQ_HOST_REFUSES_MALFORMED_CALL, CREQ_HOST_REPORTS_EXCHANGES, CREQ_HOST_ANSWERS_FROM_RECORD, CREQ_HOST_REFUSAL_FROM_RECORD, CREQ_HOST_REPLAY_DIVERGED, CREQ_HOST_MODEL_CALL_LIMIT, CREQ_HOST_SPEND_LIMIT, CREQ_HOST_UNPRICEABLE_CALL, CREQ_RECORD_HOLDS_TOKENS, CREQ_HOST_EXCHANGE_NAMES_THE_MODEL, CREQ_HOST_KEEPS_WHAT_IS_KNOWN, CREQ_HOST_EXCHANGE_NAMES_THE_OUTGROWN, CREQ_HOST_COUNTS_RECORDED_REFUSALS, CREQ_HOST_HOLDS_THE_DEVICE, CREQ_HOST_EXCHANGE_HOLDS_REASONING_AND_TIME],[DEC_EVERY_TURN_COUNTED, DEC_CALL_IS_AN_ACTIVATION, DEC_WINDOW_IS_A_CONTEXT, DEC_REFUSED_CALL_ANSWERED, DEC_UNREFUSED_CALLS_PERFORMED, DEC_CALLS_IN_ORDER, DEC_RECORD_AFTER_EACH_ANSWER, DEC_SCRIPT_REPLAYED_FROM_ITS_RECORD, DEC_RECORD_HOLDS_REFUSED_CALLS]
async fn complete(
    completing: &Completing,
    role: &str,
    prompt: Context,
    declared: ContextType,
) -> LuaResult<Context> {
    let issuing = &completing.source;
    let calls = &completing.calls;
    let kind = prompt.declared_type().clone();
    let (offered, offer) = offer_for(issuing, &kind, &completing.callees)?;
    let mut parts = vec![Part::User(prompt.clone())];
    let mut window = prompt;

    let roster = &completing.roster;
    let mut step = Step::default();
    loop {
        let cursor = calls.replayed.get();
        let (answer, made, refused) = if let Some(recorded) =
            completing.replay.exchanges.get(cursor)
        {
            for outgrown in recorded.outgrown() {
                counted(completing, roster.price(outgrown))?;
            }
            let model = recorded.model().or_else(|| roster.first(role));
            counted(completing, model.and_then(|model| roster.price(model)))?;
            calls.replayed.set(cursor + 1);
            if !same(recorded.window(), &window) {
                return Err(completing.fail(ScriptFailure::Diverged {
                    exchange: cursor,
                    offer: false,
                }));
            }
            let recorded_offer = recorded.offer();
            if recorded_offer.len() != offer.len()
                || !recorded_offer.iter().zip(&offer).all(|(a, b)| same(a, b))
            {
                return Err(completing.fail(ScriptFailure::Diverged {
                    exchange: cursor,
                    offer: true,
                }));
            }
            for outgrown in recorded.outgrown() {
                step.refused(outgrown, None);
            }
            step.answered(recorded.tokens());
            if let Some(model) = recorded.model() {
                step.resumed(roster, role, model);
                roster.hold(role, model, &mut step);
            }
            window = recorded.window().clone();
            (
                recorded.answer().clone(),
                recorded.calls().to_vec(),
                recorded.refused().to_vec(),
            )
        } else {
            let (answered, outgrown) = asked(completing, role, &mut step, &parts, &offered).await?;
            if let Some(price) = roster.price(&answered.model).filter(|price| !price.free()) {
                let Some(tokens) = answered.tokens else {
                    let role = role.to_owned();
                    return Err(completing.fail(ScriptFailure::Unpriceable { role }));
                };
                roster.spend(price.of(tokens));
            }
            step.answered(answered.tokens);
            let tokens = answered.tokens;
            let checked = checked(&answered.calls, &completing.callees, issuing)?;
            let answer = Context::text(&mut issuing.borrow_mut(), declared.clone(), answered.text)
                .map_err(LuaError::external)?;
            let mut made = Vec::new();
            let mut refused = Vec::new();
            for call in checked {
                match call {
                    Checked::Made(call) => made.push(call),
                    Checked::Refused { asked, fault } => {
                        let mut source = issuing.borrow_mut();
                        let arguments =
                            Context::text(&mut source, kind.clone(), asked.arguments.to_string())
                                .map_err(LuaError::external)?;
                        let text = refusal_text(&asked.name, &fault, &completing.callees);
                        let answered_with = Context::text(&mut source, kind.clone(), text)
                            .map_err(LuaError::external)?;
                        refused.push(RefusedCall::new(
                            &asked.id,
                            &asked.name,
                            arguments,
                            answered_with,
                        ));
                    }
                }
            }
            let mut exchange = Exchange::new(window.clone(), answer.clone())
                .offering(offer.clone())
                .by(role)
                .answered_by(&answered.model)
                .lasting(answered.milliseconds);
            if let Some(reasoning) = &answered.reasoning {
                exchange = exchange.thinking(reasoning);
            }
            for model in &outgrown {
                exchange = exchange.outgrowing(model);
            }
            if let Some(tokens) = tokens {
                exchange = exchange.taking(tokens);
            }
            for call in &made {
                exchange = exchange.calling(call.clone());
            }
            for call in &refused {
                exchange = exchange.refusing(call.clone());
            }
            if !matches!(
                ask(&completing.mailbox, Asking::Exchange(exchange)).await,
                Given::Held
            ) {
                return Err(stopped());
            }
            (answer, made, refused)
        };

        if made.is_empty() && refused.is_empty() {
            return Ok(answer);
        }

        let mut outputs = Vec::new();
        for call in &made {
            let output = match completing.replay.outputs.get(call.id()) {
                Some(output) => output.clone(),
                None => match ask(&completing.mailbox, Asking::Call(call.clone())).await {
                    Given::Output(output, _) => output,
                    // The run performed nothing for it; the model is told why.
                    Given::Refused(refusal) => Context::text(
                        &mut issuing.borrow_mut(),
                        kind.clone(),
                        refusal_text(call.node_type(), &refusal, &completing.callees),
                    )
                    .map_err(LuaError::external)?,
                    Given::Held | Given::Stop => return Err(stopped()),
                },
            };
            outputs.push((call.id().to_owned(), output));
        }

        let mut composed: Vec<&Context> = vec![&window, &answer];
        for call in &made {
            composed.extend(call.inputs().iter().map(|(_, given)| given));
        }
        composed.extend(refused.iter().map(RefusedCall::arguments));
        composed.extend(outputs.iter().map(|(_, output)| output));
        composed.extend(refused.iter().map(RefusedCall::answer));
        let next = Context::compose(&mut issuing.borrow_mut(), kind.clone(), composed, "")
            .map_err(LuaError::external)?;

        let answering: Vec<(String, Context)> = refused
            .iter()
            .map(|call| (call.id().to_owned(), call.answer().clone()))
            .collect();
        parts.push(Part::Answer {
            answer,
            calls: made,
            refused,
        });
        for (call, output) in outputs.into_iter().chain(answering) {
            parts.push(Part::Result { call, output });
        }
        window = next;
    }
}

/// What a script gives for one parameter of a node type it calls.
enum Filling {
    /// A context, handed on.
    Context(Context),
    /// A text, made into a context of the parameter's type.
    Text(String),
}

impl Filling {
    /// Whether it is what the record holds as `given`: the same by type and content, a text being
    /// of the type of the parameter, as `given` is.
    fn is(&self, given: &Context) -> bool {
        match self {
            Self::Context(context) => same(context, given),
            Self::Text(text) => given.render() == text.as_str(),
        }
    }
}

/// What `inputs` gives for each parameter of the node type `name`, in the order it declares them,
/// or the script error naming the first fault: a node type the script may not call, a parameter it
/// does not declare or that is given nothing, or a value of no use for one.
// @A script's call refused unless its instance names it and it fills the node type,IMPL_HOST_SCRIPT_CALL_CHECKED,impl,[CREQ_HOST_REFUSES_SCRIPT_CALL],[DEC_USES_APART_FROM_CALLS]
fn script_call(
    using: &Completing,
    name: &str,
    inputs: Option<&LuaTable>,
) -> LuaResult<Vec<(String, ContextType, Filling)>> {
    let refused = |why: String| LuaError::runtime(format!("host.call('{name}'): {why}"));
    let Some(callee) = using.uses.iter().find(|callee| callee.name == name) else {
        return Err(refused(if using.called {
            "this script performs a call itself, and calls go one deep".to_owned()
        } else {
            let named: Vec<&str> = using.uses.iter().map(|used| used.name.as_str()).collect();
            let named = match named.as_slice() {
                [] => "nothing".to_owned(),
                named => named.join(", "),
            };
            format!("the step may call what its instance names under uses, which is {named}")
        }));
    };

    let mut strange = Vec::new();
    if let Some(inputs) = inputs {
        for pair in inputs.pairs::<LuaValue, LuaValue>() {
            let named = match pair?.0 {
                LuaValue::String(named) => named.to_str()?.to_owned(),
                LuaValue::Integer(at) => format!("[{at}]"),
                other => format!("[{}]", other.type_name()),
            };
            if !callee
                .required
                .iter()
                .any(|declared| declared.name == named)
            {
                strange.push(named);
            }
        }
    }
    strange.sort();
    if let Some(strange) = strange.first() {
        return Err(refused(format!("it declares no parameter {strange}")));
    }

    let mut filled = Vec::new();
    for declared in &callee.required {
        let given = match inputs {
            Some(inputs) => inputs.get::<LuaValue>(declared.name.as_str())?,
            None => LuaNil,
        };
        let parameter = &declared.name;
        let filling = match &given {
            LuaNil => {
                return Err(refused(format!(
                    "its parameter {parameter} is given nothing"
                )));
            }
            LuaValue::String(text) => Filling::Text(text.to_str()?.to_owned()),
            LuaValue::UserData(handed) if handed.is::<Handed>() => {
                let context = handed.borrow::<Handed>()?.0.clone();
                if *context.declared_type() != declared.context_type {
                    return Err(refused(format!(
                        "its parameter {parameter} takes a context of the type {}, and is given one of {}",
                        declared.context_type.as_str(),
                        context.declared_type().as_str()
                    )));
                }
                Filling::Context(context)
            }
            other => {
                return Err(refused(format!(
                    "its parameter {parameter} is given neither a context nor a text, but a value of the Lua type {}",
                    other.type_name()
                )));
            }
        };
        filled.push((
            declared.name.clone(),
            declared.context_type.clone(),
            filling,
        ));
    }
    Ok(filled)
}

/// One `host.call`: the node type `name` performed by the run with `filled`, and its output given
/// back with the ending it reached, if any - from the record where it holds the call, once it is
/// seen to be the same by node type and inputs; another fails the activation, nothing performed.
// @A script's call performed once and given back from the record after,IMPL_HOST_SCRIPT_CALL,impl,[CREQ_HOST_PERFORMS_SCRIPT_CALLS, CREQ_HOST_SCRIPT_CALL_FROM_RECORD],[DEC_SCRIPT_CALL_IS_AN_ACTIVATION, DEC_SCRIPT_REPLAYED_FROM_ITS_RECORD]
async fn call(
    using: &Completing,
    name: &str,
    filled: Vec<(String, ContextType, Filling)>,
) -> LuaResult<(Context, Option<String>)> {
    let made = using.calls.used.get();
    using.calls.used.set(made + 1);
    if let Some(recorded) = using.replay.used.get(made) {
        let was = recorded.call();
        let as_it_was = was.node_type() == name
            && filled.iter().all(|(parameter, _, filling)| {
                was.inputs()
                    .iter()
                    .any(|(given, context)| given == parameter && filling.is(context))
            });
        let given_back = recorded.given_back().filter(|_| as_it_was);
        let Some((output, ending)) = given_back else {
            return Err(using.fail(ScriptFailure::CallDiverged { call: made + 1 }));
        };
        return Ok((output.clone(), ending.map(str::to_owned)));
    }

    let mut asked = Call::new(&format!("script-{}", made + 1), name).by_the_script();
    for (parameter, declared, filling) in filled {
        let context = match filling {
            Filling::Context(context) => context,
            Filling::Text(text) => Context::text(&mut using.source.borrow_mut(), declared, text)
                .map_err(LuaError::external)?,
        };
        asked = asked.input(&parameter, context);
    }
    match ask(&using.mailbox, Asking::Call(asked)).await {
        Given::Output(output, ending) => Ok((output, ending)),
        Given::Refused(refusal) => Err(LuaError::external(refusal)),
        Given::Held | Given::Stop => Err(stopped()),
    }
}

/// One request counted against the activation's model call limit where
/// `price`, its model's, is none - or the error of one over it, sending nothing.
fn counted(completing: &Completing, price: Option<Price>) -> LuaResult<()> {
    let calls = &completing.calls;
    if price.is_some() {
        return Ok(());
    }
    if calls.made.get() >= completing.limits.model_calls {
        calls.over_limit.set(true);
        return Err(LuaError::runtime("model call limit exceeded"));
    }
    calls.made.set(calls.made.get() + 1);
    Ok(())
}

/// The answer to `parts` offering `offered` for `role`, from the first model
/// `step` does not know too small and on after each refusal for length, with
/// the models that refused - or the error ending the activation.
// @A request refused for its length sent on to the next model,IMPL_HOST_MOVES_ON,impl,[CREQ_HOST_MOVES_ON, CREQ_HOST_MODEL_CALL_LIMIT, CREQ_HOST_SPEND_LIMIT, CREQ_HOST_MODEL_FAILURE, CREQ_HOST_HOLDS_THE_DEVICE, CREQ_HOST_COUNTS_A_CUT_CALL],[DEC_MOVE_ON_IN_THE_SAME_CALL, DEC_FIRST_MODEL_NOT_KNOWN_TOO_SMALL, DEC_PRICES_PER_MODEL, DEC_EVERY_TURN_COUNTED, DEC_SWITCHED_PER_DEVICE]
async fn asked(
    completing: &Completing,
    role: &str,
    step: &mut Step,
    parts: &[Part],
    offered: &[Offered],
) -> LuaResult<(Answered, Vec<String>)> {
    let roster = &completing.roster;
    let mut refusal = None;
    let mut outgrown = Vec::new();
    loop {
        let model = match roster.choose(role, step) {
            Ok(Some(model)) => model,
            Ok(None) => {
                let failure = refusal.unwrap_or_else(|| ModelFailure::Outgrown {
                    role: role.to_owned(),
                    tokens: step.known(),
                });
                return Err(completing.fail(ScriptFailure::ModelFailed(failure)));
            }
            Err(failure) => return Err(completing.fail(ScriptFailure::ModelFailed(failure))),
        };
        let admitted = roster.admit(role, model, step).await;
        let model = admitted.model.clone();
        let price = roster.price(&model);
        counted(completing, price)?;
        if price.is_some_and(|price| !price.free()) && roster.spent_up() {
            completing.calls.over_spend.set(true);
            return Err(LuaError::runtime("spending limit reached"));
        }
        let sent = roster.send_to(role, &model, parts, offered).await;
        drop(admitted);
        match sent {
            Ok(answered) => return Ok((answered, outgrown)),
            Err(ModelFailure::TooLong {
                role,
                model,
                tokens,
                message,
            }) => {
                step.refused(&model, tokens);
                outgrown.push(model.clone());
                refusal = Some(ModelFailure::TooLong {
                    role,
                    model,
                    tokens,
                    message,
                });
            }
            Err(failure) => {
                if let (
                    ModelFailure::Ceiling {
                        tokens: Some(tokens),
                        ..
                    },
                    Some(price),
                ) = (&failure, price)
                {
                    roster.spend(price.of(*tokens));
                }
                return Err(completing.fail(ScriptFailure::ModelFailed(failure)));
            }
        }
    }
}

/// A question a script asks, as it wrote it: its name, its instructions, and
/// each option with what it means.
type Written = (String, String, Vec<(String, String)>);

/// The questions `table` asks, each a choice between options, in the order of
/// their names, each question's options in the order of theirs - or the script
/// error naming the first fault: no question, a name or a text that is not a
/// string, a key other than `instructions` and `options`, instructions missing,
/// or fewer than two options.
// @Each question a choice between two or more options written as strings,IMPL_HOST_QUESTIONS,impl,[CREQ_HOST_REFUSES_BAD_QUESTIONS],[DEC_CHOICE_QUESTIONS_ONLY]
fn asked_questions(table: &LuaTable) -> LuaResult<Vec<Written>> {
    let text = |value: LuaValue, what: &str| -> LuaResult<String> {
        match value {
            LuaValue::String(text) => Ok(text.to_str()?.to_owned()),
            other => Err(LuaError::runtime(format!(
                "{what} is {}, not a string",
                other.type_name()
            ))),
        }
    };
    let mut asked = Vec::new();
    for pair in table.pairs::<LuaValue, LuaValue>() {
        let (name, question) = pair?;
        let name = text(name, "a question's name")?;
        let LuaValue::Table(question) = question else {
            return Err(LuaError::runtime(format!(
                "the question {name} is not a table"
            )));
        };
        let mut instructions = None;
        let mut options = Vec::new();
        for pair in question.pairs::<LuaValue, LuaValue>() {
            let (key, value) = pair?;
            match text(key, &format!("a key of the question {name}"))?.as_str() {
                "instructions" => {
                    instructions =
                        Some(text(value, &format!("the question {name}'s instructions"))?);
                }
                "options" => {
                    let LuaValue::Table(given) = value else {
                        return Err(LuaError::runtime(format!(
                            "the question {name}'s options are not a table"
                        )));
                    };
                    for pair in given.pairs::<LuaValue, LuaValue>() {
                        let (option, meaning) = pair?;
                        let option = text(option, &format!("an option of the question {name}"))?;
                        let meaning =
                            text(meaning, &format!("the question {name}'s option {option}"))?;
                        options.push((option, meaning));
                    }
                }
                other => {
                    return Err(LuaError::runtime(format!(
                        "the question {name} has {other}, which is neither instructions nor options"
                    )));
                }
            }
        }
        let Some(instructions) = instructions else {
            return Err(LuaError::runtime(format!(
                "the question {name} has no instructions"
            )));
        };
        if options.len() < 2 {
            return Err(LuaError::runtime(format!(
                "the question {name} has {} option(s), and a choice needs two",
                options.len()
            )));
        }
        options.sort();
        asked.push((name, instructions, options));
    }
    if asked.is_empty() {
        return Err(LuaError::runtime("a decision needs a question"));
    }
    asked.sort_by(|a, b| a.0.cmp(&b.0));
    Ok(asked)
}

/// One `host.decide`: the decisions model `role` is mapped to asked `asked`
/// about `state`, and its answer given back as a context of `declared` beside
/// each question's choice.
///
/// Refused as a script error before anything is counted or sent when the
/// activation's instance declares calls. Each question's name and the question
/// itself become contexts of the state's type, and the window is the state and
/// each question's two, composed in the order of the questions' names. The
/// request counts against the model call limit, checked before it is sent. An
/// answer is reported to the run as an exchange of that window, no offer and
/// the answer, and the run hands its caller a record holding it.
///
/// An activation resumed from its record answers from the record instead,
/// counted all the same, once the window is seen to be the one recorded and the
/// recorded offer empty; a difference fails the activation before anything is
/// sent.
// @A decision asked as a model call and recorded as an exchange,IMPL_HOST_DECIDE,impl,[CREQ_HOST_GIVES_CHOICE, CREQ_HOST_REFUSES_CHOICE_WITH_CALLS, CREQ_HOST_MODEL_CALL_LIMIT, CREQ_HOST_REPORTS_EXCHANGES, CREQ_HOST_ANSWERS_FROM_RECORD, CREQ_HOST_REPLAY_DIVERGED, CREQ_HOST_MODEL_FAILURE, CREQ_HOST_EXCHANGE_NAMES_THE_MODEL, CREQ_HOST_EXCHANGE_HOLDS_REASONING_AND_TIME],[DEC_DECISION_IS_A_MODEL_CALL, DEC_QUESTIONS_ARE_CONTEXTS, DEC_DECIDING_WITHOUT_CALLS, DEC_DECIDE_GIVES_ANSWER_AND_CHOICES]
async fn decide(
    completing: &Completing,
    role: &str,
    state: Context,
    asked: Vec<Written>,
    declared: ContextType,
) -> LuaResult<(Context, Vec<Chosen>)> {
    if !completing.callees.is_empty() {
        return Err(LuaError::runtime(
            "a decision cannot be asked for where the instance declares calls",
        ));
    }
    let issuing = &completing.source;
    let calls = &completing.calls;
    let kind = state.declared_type().clone();
    let mut questions = Vec::new();
    for (name, instructions, options) in asked {
        let criteria: serde_json::Map<String, serde_json::Value> = options
            .iter()
            .map(|(option, meaning)| (option.clone(), meaning.clone().into()))
            .collect();
        let question = serde_json::json!({
            "type": "choice",
            "instructions": instructions,
            "criteria": criteria,
        })
        .to_string();
        let mut source = issuing.borrow_mut();
        questions.push(Question {
            name: Context::text(&mut source, kind.clone(), name).map_err(LuaError::external)?,
            options: options.into_iter().map(|(option, _)| option).collect(),
            context: Context::text(&mut source, kind.clone(), question)
                .map_err(LuaError::external)?,
        });
    }
    let mut parts = vec![&state];
    for question in &questions {
        parts.push(&question.name);
        parts.push(&question.context);
    }
    let window =
        Context::compose(&mut issuing.borrow_mut(), kind, parts, "").map_err(LuaError::external)?;

    if calls.made.get() >= completing.limits.model_calls {
        calls.over_limit.set(true);
        return Err(LuaError::runtime("model call limit exceeded"));
    }
    calls.made.set(calls.made.get() + 1);

    let cursor = calls.replayed.get();
    if let Some(recorded) = completing.replay.exchanges.get(cursor) {
        calls.replayed.set(cursor + 1);
        if !same(recorded.window(), &window) {
            return Err(completing.fail(ScriptFailure::Diverged {
                exchange: cursor,
                offer: false,
            }));
        }
        if !recorded.offer().is_empty() {
            return Err(completing.fail(ScriptFailure::Diverged {
                exchange: cursor,
                offer: true,
            }));
        }
        let answer = recorded.answer().clone();
        let chosen = chosen(&answer.render(), &questions).map_err(|question| {
            completing.fail(ScriptFailure::ModelFailed(ModelFailure::BadAnswer {
                role: role.to_owned(),
                question,
            }))
        })?;
        return Ok((answer, chosen));
    }

    let decided = match completing.roster.decide(role, &state, &questions).await {
        Ok(decided) => decided,
        Err(failure) => return Err(completing.fail(ScriptFailure::ModelFailed(failure))),
    };
    let answer = Context::text(&mut issuing.borrow_mut(), declared, decided.text)
        .map_err(LuaError::external)?;
    if !matches!(
        ask(
            &completing.mailbox,
            Asking::Exchange(
                Exchange::new(window, answer.clone())
                    .by(role)
                    .answered_by(&decided.model)
                    .lasting(decided.milliseconds)
            )
        )
        .await,
        Given::Held
    ) {
        return Err(stopped());
    }
    Ok((answer, decided.chosen))
}

/// The error a script ends with when the run stopped the activation; what
/// stopped it is the caller's to know.
fn stopped() -> LuaError {
    LuaError::runtime("the run stopped this activation")
}

/// Whether two contexts are the same by type and content.
fn same(a: &Context, b: &Context) -> bool {
    a.declared_type() == b.declared_type() && a.render() == b.render()
}

/// The offer: for each node type the instance declares a call to, once, a
/// composition of text contexts of `kind` - its name, its description, and each
/// parameter's name in declared order - and the same contexts as the roster
/// sends them.
// @The offer made from the declarations,IMPL_HOST_OFFER,impl,[CREQ_HOST_OFFERS_DECLARED],[DEC_TOOLS_OFFERED_AS_CONTEXTS]
fn offer_for(
    issuing: &Rc<RefCell<IdSource>>,
    kind: &ContextType,
    callees: &[NodeType],
) -> LuaResult<(Vec<Offered>, Vec<Context>)> {
    let mut source = issuing.borrow_mut();
    let mut text =
        |text: &str| Context::text(&mut source, kind.clone(), text).map_err(LuaError::external);
    let mut offered = Vec::new();
    for callee in callees {
        let name = text(&callee.name)?;
        let description = text(&callee.description)?;
        let mut parameters = Vec::new();
        for parameter in &callee.required {
            parameters.push((text(&parameter.name)?, true));
        }
        offered.push(Offered {
            name,
            description,
            parameters,
        });
    }
    let mut offer = Vec::new();
    for tool in &offered {
        let mut parts = vec![&tool.name, &tool.description];
        parts.extend(tool.parameters.iter().map(|(parameter, _)| parameter));
        offer.push(
            Context::compose(&mut source, kind.clone(), parts, "").map_err(LuaError::external)?,
        );
    }
    Ok((offered, offer))
}

/// One call of a model's answer once checked: made into a call, or refused for
/// its fault as the model made it.
enum Checked {
    Made(Call),
    Refused { asked: Asked, fault: ModelCallFault },
}

/// Each call of an answer checked against what was offered, in the order the
/// model made them. One naming a node type offered and filling its parameters
/// with strings is made into a call, each argument a text context of the type
/// its parameter is declared for, in the order the model gave them; any other is
/// refused with the first fault found in it.
// @Each call checked on its own and a malformed one refused,IMPL_HOST_CHECK_CALLS,impl,[CREQ_HOST_REFUSES_MALFORMED_CALL],[DEC_CALL_CARRIES_STRING_VALUES, DEC_REFUSED_CALL_ANSWERED]
fn checked(
    asked: &[Asked],
    callees: &[NodeType],
    issuing: &Rc<RefCell<IdSource>>,
) -> LuaResult<Vec<Checked>> {
    let mut checked = Vec::new();
    for call in asked {
        match filled(call, callees) {
            Err(fault) => checked.push(Checked::Refused {
                asked: call.clone(),
                fault,
            }),
            Ok((node_type, inputs)) => {
                let mut source = issuing.borrow_mut();
                let mut made = Call::new(&call.id, node_type);
                for (parameter, text) in inputs {
                    let given = Context::text(&mut source, parameter.context_type.clone(), text)
                        .map_err(LuaError::external)?;
                    made = made.input(&parameter.name, given);
                }
                checked.push(Checked::Made(made));
            }
        }
    }
    Ok(checked)
}

/// A call as filled: the node type it names, and each parameter it fills with
/// the text given for it.
type Filled<'c> = (&'c str, Vec<(&'c Parameter, String)>);

/// The node type `call` names and the text for each parameter it fills, in the
/// order the model gave them - or the first fault found in it.
fn filled<'c>(call: &Asked, callees: &'c [NodeType]) -> Result<Filled<'c>, ModelCallFault> {
    let Some(callee) = callees.iter().find(|callee| callee.name == call.name) else {
        return Err(ModelCallFault::NotOffered);
    };
    let Some(arguments) = call.arguments.as_object() else {
        return Err(ModelCallFault::NotAnObject);
    };
    let mut inputs = Vec::new();
    for (parameter, value) in arguments {
        let Some(declared) = callee
            .required
            .iter()
            .find(|declared| declared.name == *parameter)
        else {
            return Err(ModelCallFault::UndeclaredParameter {
                parameter: parameter.clone(),
            });
        };
        let Some(text) = value.as_str() else {
            return Err(ModelCallFault::NotAString {
                parameter: parameter.clone(),
            });
        };
        inputs.push((declared, text.to_owned()));
    }
    if let Some(missing) = callee
        .required
        .iter()
        .find(|required| !arguments.contains_key(&required.name))
    {
        return Err(ModelCallFault::RequiredMissing {
            parameter: missing.name.clone(),
        });
    }
    Ok((callee.name.as_str(), inputs))
}

/// What a model is told of its call to `node_type`, refused for `fault`: the
/// node type, the fault, and the node types the step may call.
// @A refusal naming the node type the fault and what may be called,IMPL_HOST_REFUSAL_TEXT,impl,[CREQ_HOST_ANSWERS_REFUSAL],[DEC_REFUSED_CALL_ANSWERED]
fn refusal_text(node_type: &str, fault: &dyn fmt::Display, callees: &[NodeType]) -> String {
    let may = if callees.is_empty() {
        "nothing".to_owned()
    } else {
        callees
            .iter()
            .map(|callee| callee.name.as_str())
            .collect::<Vec<_>>()
            .join(", ")
    };
    format!("Agconflo refused this call to {node_type}: {fault}. This step may call {may}.")
}

/// Take the coroutine library, which `mlua` loads with the first asynchronous
/// function, back out of the script's reach.
// @Coroutines closed after the host is built,IMPL_HOST_CLOSE_COROUTINES,impl,[CREQ_HOST_NO_CATCHING],[DEC_COROUTINES_CLOSED_AFTER_HOST]
fn close_coroutines(lua: &Lua) -> LuaResult<()> {
    lua.globals().raw_set("coroutine", LuaNil)
}

/// Hold `thread` to its instruction limit with a hook every thousand
/// instructions, returning the flag the count sets once it passes the limit.
// @Both limits set on every activation,IMPL_HOST_LIMITS,impl,[CREQ_HOST_INSTRUCTION_LIMIT, CREQ_HOST_MEMORY_LIMIT],[DEC_LIMITS_NOT_TIME, DEC_HOOK_ON_THE_THREAD]
fn limit(thread: &LuaThread, limits: Limits) -> LuaResult<Rc<Cell<bool>>> {
    const EVERY: u32 = 1000;
    let over = Rc::new(Cell::new(false));
    let flag = over.clone();
    let spent = Cell::new(0u64);
    thread.set_hook(
        LuaHookTriggers::new().every_nth_instruction(EVERY),
        move |_, _| {
            spent.set(spent.get() + u64::from(EVERY));
            if spent.get() > limits.instructions {
                flag.set(true);
                Err(LuaError::runtime("instruction limit exceeded"))
            } else {
                Ok(LuaVmState::Continue)
            }
        },
    )?;
    Ok(over)
}

/// What the script's run comes to: the instruction limit, the model call limit
/// and a host function's failure first, then the error or the values returned.
// @A limit is a limit and a failed call is a failed call,IMPL_HOST_OUTCOME,impl,[CREQ_HOST_MODEL_FAILURE, CREQ_HOST_MODEL_CALL_LIMIT, CREQ_HOST_SPEND_LIMIT, CREQ_HOST_INSTRUCTION_LIMIT],[NOTE_HOST_FAILURE_ORDER]
fn outcome(
    returned: LuaResult<LuaMultiValue>,
    over_instructions: &Cell<bool>,
    calls: &Calls,
) -> Result<LuaMultiValue, ScriptFailure> {
    if over_instructions.get() {
        return Err(ScriptFailure::InstructionLimit);
    }
    if calls.over_limit.get() {
        return Err(ScriptFailure::ModelCallLimit);
    }
    if calls.over_spend.get() {
        return Err(ScriptFailure::SpendLimit);
    }
    if let Some(failed) = calls.failed.borrow_mut().take() {
        return Err(failed);
    }
    returned.map_err(failure)
}

/// Nothing, which is what a router's script returns, or a failure saying what
/// it returned instead: a context, a Lua type's name, or how many values.
// @A router's script returns nothing,IMPL_HOST_ROUTER_RETURNS_NOTHING,impl,[CREQ_HOST_ONE_CONTEXT, CREQ_HOST_ROUTE_NAMED],[DEC_ROUTER_PASSES_ON_ITS_INPUTS]
fn nothing_returned(values: LuaMultiValue) -> Result<(), ScriptFailure> {
    let returned = |found: String| Err(ScriptFailure::RouterReturned { found });
    let values: Vec<LuaValue> = values.into_iter().collect();
    match values.as_slice() {
        [] => Ok(()),
        [LuaValue::UserData(handed)] if handed.borrow::<Handed>().is_ok() => {
            returned("a context".to_owned())
        }
        [one] => returned(one.type_name().to_owned()),
        several => returned(format!("{} values", several.len())),
    }
}

/// The one context `values` holds, or a failure saying what they held instead:
/// nothing, a Lua type's name, or how many values. A string is not a context.
// @Exactly one context or a failure naming what came back,IMPL_HOST_ONE_CONTEXT,impl,[CREQ_HOST_ONE_CONTEXT]
fn one_context(values: LuaMultiValue) -> Result<Context, ScriptFailure> {
    let not_one = |found: String| Err(ScriptFailure::NotOneContext { found });
    let values: Vec<LuaValue> = values.into_iter().collect();
    match values.as_slice() {
        [] => not_one("nothing".to_owned()),
        [LuaValue::UserData(handed)] => match handed.borrow::<Handed>() {
            Ok(handed) => Ok(handed.0.clone()),
            Err(_) => not_one("userdata".to_owned()),
        },
        [one] => not_one(one.type_name().to_owned()),
        several => not_one(format!("{} values", several.len())),
    }
}

/// The one context `values` holds and the name after it of the ending reached, or a failure
/// saying what they held instead: nothing, one context, Lua types' names, or how many values.
// @A context and the ending reached returned by the script,IMPL_HOST_CONTEXT_AND_ENDING,impl,[CREQ_HOST_TAKES_THE_ENDING_RETURNED],[DEC_SCRIPT_RETURNS_ITS_ENDING]
fn context_and_ending(values: LuaMultiValue) -> Result<(Context, String), ScriptFailure> {
    let not = |found: String| Err(ScriptFailure::NotContextAndEnding { found });
    let values: Vec<LuaValue> = values.into_iter().collect();
    let context = |value: &LuaValue| match value {
        LuaValue::UserData(handed) => handed
            .borrow::<Handed>()
            .ok()
            .map(|handed| handed.0.clone()),
        _ => None,
    };
    match values.as_slice() {
        [] => not("nothing".to_owned()),
        [one] if context(one).is_some() => not("one context".to_owned()),
        [one] => not(one.type_name().to_owned()),
        [first, LuaValue::String(name)] if context(first).is_some() => match name.to_str() {
            Ok(name) => Ok((
                context(first).expect("matched as a context"),
                name.to_owned(),
            )),
            Err(_) => not("a context and a string that is not UTF-8".to_owned()),
        },
        [first, second] if context(first).is_some() => not(format!(
            "a context and a value of the Lua type {}",
            second.type_name()
        )),
        [first, second] => not(format!(
            "values of the Lua types {} and {}",
            first.type_name(),
            second.type_name()
        )),
        several => not(format!("{} values", several.len())),
    }
}

/// The failure a Lua error stands for, once the flags have been asked: a memory
/// error is the memory limit, whatever raised it, and anything else is the
/// script's own error, kept whole.
// @A limit is a limit and an error is an error,IMPL_HOST_FAILURE,impl,[CREQ_HOST_ERROR_CARRIED, CREQ_HOST_MEMORY_LIMIT],[NOTE_HOST_FAILURE_ORDER]
fn failure(error: LuaError) -> ScriptFailure {
    match error {
        LuaError::MemoryError(_) => ScriptFailure::MemoryLimit,
        other => raised(other),
    }
}

/// A Lua error reported as the script's own.
fn raised(error: LuaError) -> ScriptFailure {
    ScriptFailure::Raised {
        message: error.to_string(),
    }
}
#[cfg(test)]
use crate::Behaviours;
#[cfg(test)]
use crate::scripted::{
    CHAIN, CHAIN_TYPES, SMALL, appending, failed, note, rendered, run_with, workflow,
};

/// Two instances ready from the start: `a`, which runs first and whose type is
/// `first`, and `b`, designated, whose type is `second`. A script failing in `a`
/// ends the run before `b` is performed.
#[cfg(test)]
const PAIR_TYPES: &str = r#"
[types.first]
output = "note"

[types.second]
output = "note"

[types.pass]
required = { input = "note" }
output = "note"
"#;

#[cfg(test)]
const PAIR: &str = r#"
name = "pair"
output = "b"

[instances.a]
node_type = "first"

[instances.b]
node_type = "second"
"#;

/// Run the pair with `script` as `a`'s behaviour, and return how `a` failed;
/// `b` is ready the whole time.
#[cfg(test)]
fn first_fails_with(script: &str) -> ScriptFailure {
    let behaviours = Behaviours::new()
        .define("first", "first.lua", script)
        .define(
            "second",
            "second.lua",
            "local given, host = ...\nreturn host.text(host.output, 'b')",
        );
    let (instance, failure) = failed(run_with(&workflow(PAIR_TYPES, PAIR), &behaviours, None));
    assert_eq!(instance, "a", "the run ended on the failing instance");
    failure
}

/// Run `script` as the behaviour of an instance whose output the designated
/// instance passes on, and return what the run rendered.
#[cfg(test)]
fn first_renders(script: &str) -> String {
    let flow = r#"
name = "pair"
output = "b"

[instances.a]
node_type = "first"

[instances.b]
node_type = "pass"
bindings = { input = "a" }
"#;
    let behaviours = Behaviours::new()
        .define("first", "first.lua", script)
        .define(
            "pass",
            "pass.lua",
            "local given, host = ...\nreturn host.compose(host.output, {given.input}, '')",
        );
    rendered(run_with(&workflow(PAIR_TYPES, flow), &behaviours, None))
}

#[cfg(test)]
#[test]
fn inputs_by_parameter_name() {
    // Declared `second` then `first`: neither alphabetical nor the order the
    // script names them in.
    let types = r#"
[types.make]
required = { input = "note" }
output = "note"

[types.join]
required = { second = "note", first = "note" }
output = "note"
"#;
    let flow = r#"
name = "join"
output = "j"

[instances.one]
node_type = "make"

[instances.two]
node_type = "make"

[instances.j]
node_type = "join"
bindings = { first = "one", second = "two" }
"#;
    let behaviours = Behaviours::new()
        .define(
            "make",
            "make.lua",
            "local given, host = ...\nreturn host.compose(host.output, {given.input}, '')",
        )
        .define(
            "join",
            "join.lua",
            "local given, host = ...\nreturn host.compose(host.output, {given.first, given.second}, '+')",
        );

    let mut source = IdSource::new();
    let arguments = agconflo_core::Arguments::new()
        .supply("one", "input", note(&mut source, "note", "ONE"))
        .supply("two", "input", note(&mut source, "note", "TWO"));
    let ending = crate::scripted::block(crate::run_scripted(
        &workflow(types, flow),
        &behaviours,
        &crate::scripted::offline(),
        arguments,
        &mut source,
        10,
        SMALL,
        |_| {},
    ));
    assert_eq!(rendered(ending), "ONE+TWO");
}

#[cfg(test)]
#[test]
fn each_type_runs_its_own_script() {
    let types = format!(
        "{CHAIN_TYPES}\n[types.other]\nrequired = {{ input = \"note\" }}\noutput = \"note\"\n"
    );
    let flow = CHAIN.replace(
        "[instances.third]\nnode_type = \"step\"",
        "[instances.third]\nnode_type = \"other\"",
    );
    assert_ne!(flow, CHAIN, "the third instance's type was changed");
    let behaviours = Behaviours::new()
        .define("seed", "seed.lua", &appending("x"))
        .define("step", "step.lua", &appending("y"))
        .define("other", "other.lua", &appending("z"));

    assert_eq!(
        rendered(run_with(
            &workflow(&types, &flow),
            &behaviours,
            Some(("first", "hello"))
        )),
        "hello x y z"
    );
}

#[cfg(test)]
#[test]
fn output_type_is_given() {
    let types = r#"
[types.summarise]
output = "summary"

[types.judge]
required = { input = "summary" }
output = "verdict"
"#;
    let flow = r#"
name = "typed"
output = "j"

[instances.s]
node_type = "summarise"

[instances.j]
node_type = "judge"
bindings = { input = "s" }
"#;
    // The same script for both, writing no type of its own.
    let script = "local given, host = ...\nreturn host.text(host.output, host.output)";
    let behaviours = Behaviours::new()
        .define("summarise", "s.lua", script)
        .define("judge", "j.lua", script);
    assert_eq!(
        rendered(run_with(&workflow(types, flow), &behaviours, None)),
        "verdict"
    );
}

#[cfg(test)]
#[test]
fn calls_listed() {
    let types = r#"
[types.first]
output = "note"

[types.second]
required = { before = "note" }
output = "note"

[types.fetch]
required = { path = "note" }
output = "note"

[types.exec]
required = { command = "note" }
output = "note"
"#;
    let flow = r#"
name = "calling"
output = "s"

[instances.f]
node_type = "first"

[instances.s]
node_type = "second"
bindings = { before = "f" }
calls = ["exec", "fetch", "exec"]
"#;
    let listed = "\"[\" .. table.concat(host.calls, \",\") .. \"]\"";
    let behaviours = Behaviours::new()
        .define(
            "first",
            "f.lua",
            &format!("local given, host = ...\nreturn host.text(host.output, {listed})"),
        )
        .define(
            "second",
            "s.lua",
            &format!(
                "local given, host = ...\nreturn host.text(host.output, given.before:render() .. {listed})"
            ),
        )
        .person("fetch")
        .person("exec");
    assert_eq!(
        rendered(run_with(&workflow(types, flow), &behaviours, None)),
        "[][exec,fetch]"
    );
}

#[cfg(test)]
#[test]
fn not_one_context_fails() {
    let cases = [
        ("return nil", "nil"),
        ("return", "nothing"),
        (
            "local given, host = ...\nreturn host.text(host.output, 'x'), host.text(host.output, 'y')",
            "2 values",
        ),
        ("return 'plain'", "string"),
        ("return {}", "table"),
    ];
    for (script, found) in cases {
        assert_eq!(
            first_fails_with(script),
            ScriptFailure::NotOneContext {
                found: found.to_owned()
            },
            "{script}"
        );
    }

    // A router's script, whose type declares no output, returning anything
    // having named its route: a context, a string, two values. `host.output`
    // is not there to make one with.
    let cases = [
        (
            "local given, host = ...\nhost.route({'a'})\nreturn host.text('note', 'x')",
            "a context",
        ),
        (
            "local given, host = ...\nhost.route({'a'})\nreturn 'plain'",
            "string",
        ),
        (
            "local given, host = ...\nhost.route({'a'})\nreturn given.input, given.input",
            "2 values",
        ),
    ];
    for (script, found) in cases {
        let (instance, failure) = failed(routed_run(script).0);
        assert_eq!(
            (instance.as_str(), failure),
            (
                "r",
                ScriptFailure::RouterReturned {
                    found: found.to_owned()
                }
            ),
            "{script}"
        );
    }
    let (instance, failure) = failed(
        routed_run(
            "local given, host = ...\nhost.route({'a'})\nreturn host.text(host.output, 'x')",
        )
        .0,
    );
    assert_eq!(instance, "r");
    assert!(
        matches!(&failure, ScriptFailure::Raised { message } if message.contains("bad argument")),
        "{failure:?}"
    );
}

#[cfg(test)]
#[test]
fn refused_output_fails_with_the_refusal() {
    // A type the node type does not declare.
    assert_eq!(
        first_fails_with("local given, host = ...\nreturn host.text('banana', 'x')"),
        ScriptFailure::OutputRefused(OutputRefusal::UndeclaredType {
            instance: "a".to_owned(),
            declared: ContextType::new("note").expect("a name"),
            reported: ContextType::new("banana").expect("a name"),
        })
    );

    // The input handed back: the run holds its identifier.
    let behaviours = Behaviours::new()
        .define("seed", "seed.lua", "local given = ...\nreturn given.input")
        .define("step", "step.lua", &appending("stepped"));
    let (instance, failure) = failed(run_with(
        &workflow(CHAIN_TYPES, CHAIN),
        &behaviours,
        Some(("first", "hello")),
    ));
    assert_eq!(instance, "first");
    assert!(
        matches!(
            failure,
            ScriptFailure::OutputRefused(OutputRefusal::IdentifierHeld { ref instance, .. })
                if instance == "first"
        ),
        "{failure:?}"
    );
}

#[cfg(test)]
#[test]
fn nothing_survives_an_activation() {
    // `second` and `third` are two instances of one type, `step`.
    let leaky = r#"
local given, host = ...
local seen = tostring(secret) .. '/' .. tostring(string.secret)
secret = 'left'
string.secret = 'left'
return host.compose(host.output, {given.input, host.text(host.output, seen)}, ' ')
"#;
    let behaviours = Behaviours::new()
        .define("seed", "seed.lua", leaky)
        .define("step", "step.lua", leaky);
    assert_eq!(
        rendered(run_with(
            &workflow(CHAIN_TYPES, CHAIN),
            &behaviours,
            Some(("first", "hello"))
        )),
        "hello nil/nil nil/nil nil/nil"
    );
}

#[cfg(test)]
#[test]
fn nothing_reads_outside() {
    let listing = r#"
local given, host = ...
local seen = {}
for _, name in ipairs({'io', 'os', 'package', 'dofile', 'loadfile', 'load', 'loadstring', 'debug'}) do
  if _G[name] ~= nil then seen[#seen + 1] = name end
end
if math.random ~= nil then seen[#seen + 1] = 'math.random' end
if math.randomseed ~= nil then seen[#seen + 1] = 'math.randomseed' end
return host.text(host.output, 'reachable:' .. table.concat(seen, ','))
"#;
    assert_eq!(first_renders(listing), "reachable:");

    // And reaching for one fails as the script's error, having opened nothing.
    match first_fails_with("local f = io.open('anything')") {
        ScriptFailure::Raised { message } => assert!(message.contains("'io'"), "{message}"),
        other => panic!("expected a script error, got {other:?}"),
    }
}

/// Run `first_renders`' pair with `modules` supplied, each a name and its
/// text, from a document named after it.
#[cfg(test)]
fn run_with_modules(
    first: &str,
    pass: &str,
    modules: &[(&str, &str)],
) -> Result<crate::Outcome, crate::scripted::ScriptedRefusal> {
    let flow = r#"
name = "pair"
output = "b"

[instances.a]
node_type = "first"

[instances.b]
node_type = "pass"
bindings = { input = "a" }
"#;
    let behaviours = modules.iter().fold(
        Behaviours::new()
            .define("first", "first.lua", first)
            .define("pass", "pass.lua", pass),
        |behaviours, (name, text)| behaviours.module(name, &format!("{name}.lua"), text),
    );
    run_with(&workflow(PAIR_TYPES, flow), &behaviours, None)
}

/// `pass`'s script when it requires nothing: its input passed on.
#[cfg(test)]
const PASSES: &str = "local given, host = ...\nreturn host.compose(host.output, {given.input}, '')";

/// How `a` failed, its script `first`, with `modules` supplied.
#[cfg(test)]
fn first_fails_with_modules(first: &str, modules: &[(&str, &str)]) -> ScriptFailure {
    let (instance, failure) = failed(run_with_modules(first, PASSES, modules));
    assert_eq!(instance, "a", "the run ended on the failing instance");
    failure
}

#[cfg(test)]
#[test]
fn module_required() {
    // Required twice: one table, the module run once, given its name alone.
    let help = "ran = (ran or 0) + 1\nlocal name = ...\nreturn { shout = function(text) return text:upper() .. '!' end, name = name, count = select('#', ...) }";
    let script = "local given, host = ...\nlocal a = require('help')\nlocal b = require('help')\nreturn host.text(host.output, a.shout('hi') .. ' ' .. tostring(a == b) .. ' ' .. ran .. ' ' .. a.name .. ' ' .. a.count)";
    assert_eq!(
        rendered(run_with_modules(script, PASSES, &[("help", help)])),
        "HI! true 1 help 1"
    );

    // Nothing returned is true; a module requiring another gives that one's value.
    let script = "local given, host = ...\nreturn host.text(host.output, tostring(require('quiet')) .. ' ' .. require('outer'))";
    let modules = [
        ("quiet", "local x = 1"),
        ("outer", "return require('inner') .. '+outer'"),
        ("inner", "return 'inner'"),
    ];
    assert_eq!(
        rendered(run_with_modules(script, PASSES, &modules)),
        "true inner+outer"
    );
}

#[cfg(test)]
#[test]
fn module_under_the_limits() {
    let requiring = |module: &str| {
        format!(
            "local given, host = ...\nrequire('{module}')\nreturn host.text(host.output, 'ran')"
        )
    };
    let started = std::time::Instant::now();
    assert_eq!(
        first_fails_with_modules(&requiring("spin"), &[("spin", "while true do end")]),
        ScriptFailure::InstructionLimit
    );
    assert_eq!(
        first_fails_with_modules(
            &requiring("hog"),
            &[("hog", "local s = 'x'\nwhile true do s = s .. s end")]
        ),
        ScriptFailure::MemoryLimit
    );
    assert!(
        started.elapsed() < std::time::Duration::from_secs(5),
        "stopped by the limits, not by the clock: {:?}",
        started.elapsed()
    );

    // The control: a module that ends lets the script go on.
    assert_eq!(
        rendered(run_with_modules(
            &requiring("ends"),
            PASSES,
            &[("ends", "return 1")]
        )),
        "ran"
    );
}

#[cfg(test)]
#[test]
fn module_per_activation() {
    // Both instances require `counter`, which counts in a global how often it
    // ran; each activation finds it ran once.
    let counter = "count = (count or 0) + 1\nlocal seen = count\nreturn function() return seen end";
    let first =
        "local given, host = ...\nreturn host.text(host.output, tostring(require('counter')()))";
    let pass = "local given, host = ...\nreturn host.text(host.output, given.input:render() .. ' ' .. require('counter')())";
    assert_eq!(
        rendered(run_with_modules(first, pass, &[("counter", counter)])),
        "1 1"
    );
}

#[cfg(test)]
#[test]
fn unsupplied_module_fails() {
    let requiring = |what: &str| {
        format!(
            "local given, host = ...\nlocal got = require({what})\nreturn host.text(host.output, 'given ' .. type(got))"
        )
    };
    let help = [("help", "return {}")];
    for (what, named) in [
        ("'absent'", "absent"),
        ("'io'", "io"),
        ("'os'", "os"),
        ("'return 1'", "return 1"),
    ] {
        match first_fails_with_modules(&requiring(what), &help) {
            ScriptFailure::Raised { message } => assert!(
                message.contains(&format!("no module is supplied under the name {named:?}")),
                "{what}: {message}"
            ),
            other => panic!("{what}: expected a script error, got {other:?}"),
        }
    }
    match first_fails_with_modules(&requiring("42"), &help) {
        ScriptFailure::Raised { message } => assert!(
            message.contains("which is a string, and was given a number"),
            "{message}"
        ),
        other => panic!("expected a script error, got {other:?}"),
    }

    // The control: the supplied module, required the same way.
    assert_eq!(
        rendered(run_with_modules(&requiring("'help'"), PASSES, &help)),
        "given table"
    );
}

#[cfg(test)]
#[test]
fn module_while_running_fails() {
    let script = "local given, host = ...\nrequire('a')\nreturn host.text(host.output, 'ran')";
    let itself = [("a", "return require('a')")];
    let each_other = [("a", "return require('b')"), ("b", "return require('a')")];
    for modules in [&itself[..], &each_other[..]] {
        match first_fails_with_modules(script, modules) {
            ScriptFailure::Raised { message } => assert!(
                message.contains("the module a is required while it is running"),
                "{modules:?}: {message}"
            ),
            other => panic!("{modules:?}: expected a script error, got {other:?}"),
        }
    }
}

#[cfg(test)]
#[test]
fn nothing_catches_an_error() {
    assert_eq!(
        first_renders(
            "local given, host = ...\nreturn host.text(host.output, tostring(pcall) .. tostring(xpcall) .. tostring(coroutine))"
        ),
        "nilnilnil"
    );

    // Each wraps its trouble in whatever catcher it can find, and returns
    // normally if one caught it. With none to find, the limit is what ends it.
    let guarded = |trouble: &str| {
        format!(
            r#"
local given, host = ...
local function trouble() {trouble} end
if pcall then pcall(trouble) return host.text(host.output, 'survived') end
if xpcall then xpcall(trouble, function(e) return e end) return host.text(host.output, 'survived') end
if coroutine then coroutine.resume(coroutine.create(trouble)) return host.text(host.output, 'survived') end
trouble()
"#
        )
    };
    assert_eq!(
        first_fails_with(&guarded("while true do end")),
        ScriptFailure::InstructionLimit
    );
    assert_eq!(
        first_fails_with(&guarded("return string.rep('x', 1 << 30)")),
        ScriptFailure::MemoryLimit
    );
}

#[cfg(test)]
#[test]
fn error_carries_its_message() {
    let script = "local given, host = ...\nlocal unused = 1\nerror('first line\\nsecond line')";
    match first_fails_with(script) {
        ScriptFailure::Raised { message } => {
            assert!(
                message.contains("first.lua:3:"),
                "document and line: {message}"
            );
            assert!(
                message.contains("first line\nsecond line"),
                "both lines: {message}"
            );
        }
        other => panic!("a script's error is not a limit: {other:?}"),
    }
}

#[cfg(test)]
#[test]
fn non_string_error_is_raised() {
    for script in ["error({code = 7})", "error(nil)"] {
        assert!(
            matches!(first_fails_with(script), ScriptFailure::Raised { .. }),
            "{script}"
        );
    }
}

#[cfg(test)]
#[test]
fn runaway_script_is_stopped() {
    assert_eq!(
        first_fails_with("while true do end"),
        ScriptFailure::InstructionLimit
    );
}

/// A script spending `iterations` of an empty loop, then passing its input on.
#[cfg(test)]
fn spending(iterations: u64) -> String {
    format!(
        "local given, host = ...\nfor i = 1, {iterations} do end\nreturn host.compose(host.output, {{given.input}}, '')"
    )
}

#[cfg(test)]
#[test]
fn instruction_limit_is_per_activation() {
    // `spend` iterations fit one activation's limit, and twice as many do not.
    let spend = SMALL.instructions * 2 / 3;
    let chained = |seed: &str| {
        let behaviours = Behaviours::new().define("seed", "seed.lua", seed).define(
            "step",
            "step.lua",
            &spending(spend),
        );
        run_with(
            &workflow(CHAIN_TYPES, CHAIN),
            &behaviours,
            Some(("first", "hello")),
        )
    };
    let (instance, failure) = failed(chained(&spending(spend * 2)));
    assert_eq!(
        (instance.as_str(), failure),
        ("first", ScriptFailure::InstructionLimit)
    );

    assert_eq!(rendered(chained(&spending(spend))), "hello");
}

#[cfg(test)]
#[test]
fn memory_bomb_is_stopped() {
    assert_eq!(
        first_fails_with("return string.rep('x', 1 << 30)"),
        ScriptFailure::MemoryLimit
    );
}

/// A script holding a string of `bytes` while it makes its output.
#[cfg(test)]
fn holding(bytes: usize) -> String {
    format!(
        "local given, host = ...\nlocal held = string.rep('x', {bytes})\nreturn host.compose(host.output, {{given.input}}, '')"
    )
}

#[cfg(test)]
#[test]
fn memory_limit_is_per_activation() {
    // `hold` fits one activation's limit, and twice as much does not.
    let hold = SMALL.memory * 2 / 3;
    let chained = |seed: &str| {
        let behaviours = Behaviours::new().define("seed", "seed.lua", seed).define(
            "step",
            "step.lua",
            &holding(hold),
        );
        run_with(
            &workflow(CHAIN_TYPES, CHAIN),
            &behaviours,
            Some(("first", "hello")),
        )
    };
    let (instance, failure) = failed(chained(&holding(hold * 2)));
    assert_eq!(
        (instance.as_str(), failure),
        ("first", ScriptFailure::MemoryLimit)
    );

    assert_eq!(rendered(chained(&holding(hold))), "hello");
}

/// Run the pair with `script` as `a`'s behaviour and `roster` for its calls, and
/// return how `a` failed.
#[cfg(test)]
fn first_fails_calling(script: &str, roster: &crate::Roster) -> ScriptFailure {
    let behaviours = Behaviours::new()
        .define("first", "first.lua", script)
        .define(
            "second",
            "second.lua",
            "local given, host = ...\nreturn host.text(host.output, 'b')",
        );
    let (instance, failure) = failed(crate::scripted::run_with_roster(
        &workflow(PAIR_TYPES, PAIR),
        &behaviours,
        roster,
        None,
    ));
    assert_eq!(instance, "a", "the run ended on the failing instance");
    failure
}

/// A roster mapping `drafting` to an OpenAI model at `stub`.
#[cfg(test)]
fn drafting(stub: &crate::models::Stub) -> crate::Roster {
    crate::Roster::new(crate::models::client_for(&stub.base)).map("drafting", "openai::m")
}

#[cfg(test)]
#[test]
fn model_answer_is_a_context() {
    let answer = "  an answer\nwith its whitespace \n";
    let stub = crate::models::Stub::answering(200, answer);
    let script = r#"
local given, host = ...
local named = host.complete('drafting', host.text(host.output, 'first'), 'draft')
local plain = host.complete('drafting', host.text(host.output, 'second'))
return host.compose(host.output, {host.text(host.output, named:type()), named, plain, host.text(host.output, plain:type())}, '|')
"#;
    let behaviours = Behaviours::new().define("first", "first.lua", script);
    let flow = r#"
name = "one"
output = "a"

[instances.a]
node_type = "first"
"#;
    let result = rendered(crate::scripted::run_with_roster(
        &workflow(PAIR_TYPES, flow),
        &behaviours,
        &drafting(&stub),
        None,
    ));
    // Both answers exactly as sent, the first of the type named and the second
    // of the output's declared type - and the output made of them accepted.
    assert_eq!(result, format!("draft|{answer}|{answer}|note"));
    assert_eq!(stub.requests().len(), 2);
}

#[cfg(test)]
#[test]
fn untyped_answer_in_router_fails() {
    let stub = crate::models::Stub::answering(200, "go");
    let pass = "local given, host = ...\nreturn host.text(host.output, given.input:render())";
    let join =
        "local given, host = ...\nreturn host.compose(host.output, {given.left, given.right}, ' ')";
    let routed = |router: &str| {
        let behaviours = Behaviours::new()
            .define("seed", "seed.lua", pass)
            .define("route", "route.lua", router)
            .define("take", "take.lua", pass)
            .define("join", "join.lua", join);
        crate::scripted::run_with_roster(
            &workflow(ROUTED_TYPES, ROUTED),
            &behaviours,
            &drafting(&stub),
            Some(("s", "seed")),
        )
    };

    // A router's script asking a model with no type: its node type declares
    // no output to type the answer by, so the call fails, naming the type
    // argument it lacks, and nothing is sent.
    let (instance, failure) = failed(routed(
        "local given, host = ...\nlocal verdict = host.complete('drafting', given.input)\nhost.route({'a', 'b'})",
    ));
    assert_eq!(instance, "r");
    assert!(
        matches!(&failure, ScriptFailure::Raised { message } if message.contains("a router declares no output to type a model's answer by: name the type")),
        "{failure:?}"
    );
    assert!(stub.requests().is_empty(), "no call was made");

    // The control: naming the type, the router is answered and routes.
    let result = rendered(routed(
        "local given, host = ...\nlocal verdict = host.complete('drafting', given.input, 'verdict')\nassert(verdict:type() == 'verdict' and verdict:render() == 'go')\nhost.route({'a', 'b'})",
    ));
    assert_eq!(result, "seed seed");
    assert_eq!(stub.requests().len(), 1);
}

#[cfg(test)]
#[test]
fn prompt_must_be_a_context() {
    let stub = crate::models::Stub::answering(200, "unused");
    let failure = first_fails_calling(
        "local given, host = ...\nreturn host.complete('drafting', 'a plain string')",
        &drafting(&stub),
    );
    assert!(
        matches!(failure, ScriptFailure::Raised { .. }),
        "{failure:?}"
    );
    assert!(stub.requests().is_empty(), "no call was made");
}

#[cfg(test)]
#[test]
fn model_call_limit_holds() {
    let stub = crate::models::Stub::answering(200, "ok");
    let asking = |times: u32| {
        format!(
            "local given, host = ...\nlocal last\nfor i = 1, {times} do last = host.complete('drafting', host.text(host.output, 'q')) end\nreturn host.compose(host.output, {{given.input, last}}, ' ')"
        )
    };

    // Three calls against a limit of two: the third is refused before it is
    // made, as the limit rather than as a script error.
    let behaviours = Behaviours::new()
        .define("seed", "seed.lua", &asking(SMALL.model_calls + 1))
        .define("step", "step.lua", &asking(1));
    let (instance, failure) = failed(crate::scripted::run_with_roster(
        &workflow(CHAIN_TYPES, CHAIN),
        &behaviours,
        &drafting(&stub),
        Some(("first", "hello")),
    ));
    assert_eq!(
        (instance.as_str(), failure),
        ("first", ScriptFailure::ModelCallLimit)
    );
    assert_eq!(stub.requests().len(), 2);

    // Two calls in each of three activations: each activation's own count.
    let behaviours = Behaviours::new()
        .define("seed", "seed.lua", &asking(SMALL.model_calls))
        .define("step", "step.lua", &asking(SMALL.model_calls));
    let result = rendered(crate::scripted::run_with_roster(
        &workflow(CHAIN_TYPES, CHAIN),
        &behaviours,
        &drafting(&stub),
        Some(("first", "hello")),
    ));
    assert_eq!(result, "hello ok ok ok");
    assert_eq!(stub.requests().len(), 2 + 6);
}

/// A script asking the drafting model `times` times, then composing the last
/// answer after its input.
#[cfg(test)]
fn asking_times(times: u32) -> String {
    format!(
        "local given, host = ...\nlocal last\nfor i = 1, {times} do last = host.complete('drafting', host.text(host.output, 'q')) end\nreturn host.compose(host.output, {{given.input, last}}, ' ')"
    )
}

#[cfg(test)]
#[test]
fn free_model_not_counted() {
    let stub = crate::models::Stub::answering(200, "ok");
    let free = crate::Price {
        input: 0.0,
        output: 0.0,
    };
    let behaviours = Behaviours::new()
        .define("seed", "seed.lua", &asking_times(SMALL.model_calls + 3))
        .define("step", "step.lua", &asking_times(1));
    let result = rendered(crate::scripted::run_with_roster(
        &workflow(CHAIN_TYPES, CHAIN),
        &behaviours,
        &drafting(&stub).priced("openai::m", free),
        Some(("first", "hello")),
    ));
    assert_eq!(result, "hello ok ok ok");
    assert_eq!(stub.requests().len(), SMALL.model_calls as usize + 3 + 2);
}

#[cfg(test)]
#[test]
fn spend_limit_holds() {
    // Each call takes one token each way, at a million for a million: two.
    let stub = crate::models::Stub::answering(200, "ok");
    let price = crate::Price {
        input: 1_000_000.0,
        output: 1_000_000.0,
    };
    let roster = drafting(&stub)
        .priced("openai::m", price)
        .spending_at_most(5.0);
    let failure = first_fails_calling(&asking_times(10), &roster);
    assert_eq!(failure, ScriptFailure::SpendLimit);
    assert_eq!(
        stub.requests().len(),
        3,
        "spent 0, 2 and 4 before each call"
    );
    assert_eq!(roster.spent(), 6.0);

    // A roster that has already spent its limit sends nothing more.
    let stub = crate::models::Stub::answering(200, "ok");
    let roster = drafting(&stub)
        .priced("openai::m", price)
        .spending_at_most(5.0);
    roster.spend(5.0);
    assert_eq!(
        first_fails_calling(&asking_times(1), &roster),
        ScriptFailure::SpendLimit
    );
    assert!(stub.requests().is_empty());
}

#[cfg(test)]
#[test]
fn unpriceable_call_fails() {
    let body = r#"{"id":"c","object":"chat.completion","created":0,"model":"m","choices":[{"index":0,"finish_reason":"stop","message":{"role":"assistant","content":"ok"}}]}"#;
    let priced = crate::Price {
        input: 2.5,
        output: 10.0,
    };
    let stub = crate::models::Stub::sending(body);
    let roster = drafting(&stub)
        .priced("openai::m", priced)
        .spending_at_most(1.0);
    assert_eq!(
        first_fails_calling(&asking_times(1), &roster),
        ScriptFailure::Unpriceable {
            role: "drafting".to_owned()
        }
    );
    assert_eq!(stub.requests().len(), 1);

    // The same answer from a free model is taken.
    let free = crate::Price {
        input: 0.0,
        output: 0.0,
    };
    let behaviours = Behaviours::new()
        .define("seed", "seed.lua", &asking_times(1))
        .define("step", "step.lua", &asking_times(1));
    let result = rendered(crate::scripted::run_with_roster(
        &workflow(CHAIN_TYPES, CHAIN),
        &behaviours,
        &drafting(&stub).priced("openai::m", free),
        Some(("first", "hello")),
    ));
    assert_eq!(result, "hello ok ok ok");
}

#[cfg(test)]
#[test]
fn cut_call_counted_then_failed() {
    // The cut call takes one token each way, at a million for a million: two.
    let stub = crate::models::Stub::replying(vec![crate::models::Reply::text("half").cut()]);
    let price = crate::Price {
        input: 1_000_000.0,
        output: 1_000_000.0,
    };
    let roster = drafting(&stub)
        .priced("openai::m", price)
        .capped("openai::m", 64)
        .spending_at_most(5.0);
    match first_fails_calling(&asking_times(3), &roster) {
        ScriptFailure::ModelFailed(crate::ModelFailure::Ceiling { model, ceiling, .. }) => {
            assert_eq!((model.as_str(), ceiling), ("openai::m", 64));
        }
        other => panic!("a call cut at its ceiling fails as such, not {other:?}"),
    }
    assert_eq!(
        roster.spent(),
        2.0,
        "the cut call is counted before the step fails"
    );
    assert_eq!(stub.requests().len(), 1, "nothing is asked after it");
}

#[cfg(test)]
#[test]
fn model_failure_ends_the_activation() {
    let stub = crate::models::Stub::answering(503, "unused");
    let failure = first_fails_calling(
        "local given, host = ...\nreturn host.complete('drafting', host.text(host.output, 'q'))",
        &drafting(&stub),
    );
    match failure {
        ScriptFailure::ModelFailed(crate::ModelFailure::Provider { role, status, .. }) => {
            assert_eq!(role, "drafting");
            assert_eq!(status, Some(503));
        }
        other => panic!("a failed call is a model failure, not {other:?}"),
    }
}

#[cfg(test)]
#[test]
fn instruction_limit_holds_across_a_model_call() {
    let stub = crate::models::Stub::answering(200, "ok");
    let failure = first_fails_calling(
        "local given, host = ...\nhost.complete('drafting', host.text(host.output, 'q'))\nwhile true do end",
        &drafting(&stub),
    );
    assert_eq!(failure, ScriptFailure::InstructionLimit);
    assert_eq!(
        stub.requests().len(),
        1,
        "the call was made before the loop"
    );
}

#[cfg(test)]
#[test]
fn memory_limit_holds_across_a_model_call() {
    let stub = crate::models::Stub::answering(200, "ok");
    let failure = first_fails_calling(
        "local given, host = ...\nhost.complete('drafting', host.text(host.output, 'q'))\nreturn string.rep('x', 1 << 30)",
        &drafting(&stub),
    );
    assert_eq!(failure, ScriptFailure::MemoryLimit);
    assert_eq!(stub.requests().len(), 1);
}

// --- decisions -----------------------------------------------------------------

#[cfg(test)]
use crate::models::Reply;
#[cfg(test)]
use crate::scripted::{DECIDED, ROUTE_TYPES, ROUTING, YIELD_TYPES, YIELDING, decider_at, deciding};

#[cfg(test)]
#[test]
fn decision_chosen() {
    let stub = crate::models::Stub::replying(vec![Reply::decision(DECIDED)]);
    let behaviours = Behaviours::new().define("route", "route.lua", &deciding("Revise?"));
    let result = rendered(crate::scripted::run_with_roster(
        &workflow(ROUTE_TYPES, ROUTING),
        &behaviours,
        &decider_at(&stub),
        None,
    ));
    // Each choice under its own question's name, though answered in the
    // reverse order; the answer a context of the type named, as sent.
    assert_eq!(result, format!("revise 0.75 low 0.5 decision {DECIDED}"));
    assert_eq!(stub.requests().len(), 1);
}

#[cfg(test)]
#[test]
fn bad_questions_refused() {
    let asking = |questions: &str| {
        format!(
            "local given, host = ...\nlocal answer = host.decide('routing', host.text('note', 's'), {questions}, 'decision')\nreturn answer"
        )
    };
    for (questions, said) in [
        ("{}", "needs a question"),
        (
            "{ q = { options = { a = 'x', b = 'y' } } }",
            "has no instructions",
        ),
        (
            "{ q = { instructions = 'i', options = { a = 'x' } } }",
            "a choice needs two",
        ),
        (
            "{ q = { instructions = 'i', options = { a = 5, b = 'y' } } }",
            "is integer, not a string",
        ),
        (
            "{ q = { instructions = 'i', options = { a = 'x', b = 'y' }, type = 'score' } }",
            "neither instructions nor options",
        ),
    ] {
        let stub = crate::models::Stub::replying(vec![Reply::decision(DECIDED)]);
        let behaviours = Behaviours::new().define("route", "route.lua", &asking(questions));
        let (_, failure) = failed(crate::scripted::run_with_roster(
            &workflow(ROUTE_TYPES, ROUTING),
            &behaviours,
            &decider_at(&stub),
            None,
        ));
        match failure {
            ScriptFailure::Raised { message } => {
                assert!(message.contains(said), "{questions}: {message}")
            }
            other => panic!("expected {questions} refused as a script error, got {other:?}"),
        }
        assert!(stub.requests().is_empty(), "{questions}: nothing sent");
    }
}

#[cfg(test)]
#[test]
fn decision_with_calls_refused() {
    let stub = crate::models::Stub::replying(vec![Reply::decision(DECIDED)]);
    let behaviours = Behaviours::new()
        .define("ask", "ask.lua", &deciding("Revise?"))
        .define(
            "lookup",
            "lookup.lua",
            "local given, host = ...\nreturn host.text(host.output, 'x')",
        );
    let (instance, failure) = failed(crate::scripted::run_with_roster(
        &workflow(YIELD_TYPES, YIELDING),
        &behaviours,
        &decider_at(&stub),
        None,
    ));
    assert_eq!(instance, "asker");
    match failure {
        ScriptFailure::Raised { message } => {
            assert!(message.contains("declares calls"), "{message}")
        }
        other => panic!("expected a script error, got {other:?}"),
    }
    assert!(stub.requests().is_empty(), "nothing sent");

    // The same script where the instance declares none: the control.
    let behaviours = Behaviours::new().define("route", "route.lua", &deciding("Revise?"));
    rendered(crate::scripted::run_with_roster(
        &workflow(ROUTE_TYPES, ROUTING),
        &behaviours,
        &decider_at(&stub),
        None,
    ));
    assert_eq!(stub.requests().len(), 1);
}

#[cfg(test)]
#[test]
fn decisions_counted() {
    // A chat call and a decision spend the limit of two; the second decision
    // is refused before it is sent, as the limit.
    let stub = crate::models::Stub::replying(vec![Reply::text("ok"), Reply::decision(DECIDED)]);
    let decide = "host.decide('routing', host.text('note', 's'), { verdict = { instructions = 'i', options = { accept = 'x', revise = 'y' } }, risk = { instructions = 'r', options = { high = 'h', low = 'l' } } }, 'decision')";
    let script = format!(
        "local given, host = ...\nlocal first = host.complete('drafting', host.text('note', 'q'))\n{decide}\nlocal answer = {decide}\nreturn answer"
    );
    let behaviours = Behaviours::new().define("route", "route.lua", &script);
    let (_, failure) = failed(crate::scripted::run_with_roster(
        &workflow(ROUTE_TYPES, ROUTING),
        &behaviours,
        &decider_at(&stub),
        None,
    ));
    assert_eq!(failure, ScriptFailure::ModelCallLimit);
    assert_eq!(stub.requests().len(), 2);
}

/// A router `r` reading a seed and sending it on to `a`, `b`, both or neither,
/// with `j` joining the two designated.
#[cfg(test)]
const ROUTED_TYPES: &str = r#"
[types.seed]
required = { input = "note" }
output = "note"

[types.route]
required = { input = "note" }
routes = true

[types.take]
required = { input = "note" }
output = "note"

[types.join]
required = { left = "note", right = "note" }
output = "note"
"#;

#[cfg(test)]
const ROUTED: &str = r#"
name = "routed"
output = "j"

[instances.s]
node_type = "seed"

[instances.r]
node_type = "route"
bindings = { input = "s" }
branches = { a = ["a"], b = ["b"], both = ["a", "b"] }

[instances.a]
node_type = "take"
bindings = { input = { from = "r", input = "input" } }

[instances.b]
node_type = "take"
bindings = { input = { from = "r", input = "input" } }

[instances.j]
node_type = "join"
bindings = { left = "a", right = "b" }
"#;

/// `ROUTED` run with the router performed by `router`, and every record the
/// run handed over.
#[cfg(test)]
fn routed_run(router: &str) -> (Result<crate::Outcome, crate::ScriptedRefusal>, Vec<String>) {
    let definition = workflow(ROUTED_TYPES, ROUTED);
    let pass = "local given, host = ...\nreturn host.text(host.output, given.input:render())";
    let join =
        "local given, host = ...\nreturn host.compose(host.output, {given.left, given.right}, ' ')";
    let behaviours = Behaviours::new()
        .define("seed", "seed.lua", pass)
        .define("route", "route.lua", router)
        .define("take", "take.lua", pass)
        .define("join", "join.lua", join);
    let mut source = agconflo_core::IdSource::new();
    let arguments =
        agconflo_core::Arguments::new().supply("s", "input", note(&mut source, "note", "seed"));
    let mut records = Vec::new();
    let ended = crate::scripted::block(crate::run_scripted(
        &definition,
        &behaviours,
        &crate::scripted::offline(),
        arguments,
        &mut source,
        20,
        SMALL,
        |record| records.push(record),
    ));
    (ended, records)
}

#[cfg(test)]
#[test]
fn route_named() {
    // Two names, in an order that is not the definition's: both branches run,
    // each given the router's input, and the router is reported with the names
    // as named and no output.
    let (ended, records) = routed_run("local given, host = ...\nhost.route({'b', 'a'})");
    assert_eq!(rendered(ended), "seed seed");
    assert!(
        records
            .iter()
            .any(|record| record.contains("route = [\"b\", \"a\"]")),
        "{records:?}"
    );

    // None: the router is reported with no names, and the run goes nowhere
    // from it.
    let (ended, records) = routed_run("local given, host = ...\nhost.route({})");
    assert!(
        matches!(
            ended,
            Ok(crate::Outcome::Ended(
                agconflo_core::RunEnding::Quiescent { .. }
            ))
        ),
        "{ended:?}"
    );
    assert!(
        records.iter().any(|record| record.contains("route = []")),
        "{records:?}"
    );
}

#[cfg(test)]
#[test]
fn route_refused() {
    // A transform's script routing.
    let definition = workflow(CHAIN_TYPES, CHAIN);
    let behaviours = Behaviours::new()
        .define("seed", "seed.lua", &appending("a"))
        .define(
            "step",
            "step.lua",
            "local given, host = ...\nhost.route({'third'})\nreturn given.input",
        );
    let (instance, failure) = failed(run_with(&definition, &behaviours, Some(("first", "x"))));
    assert_eq!(instance, "second");
    assert!(
        matches!(&failure, ScriptFailure::Raised { message } if message.contains("host.route is a router's")),
        "{failure:?}"
    );

    // A router naming twice.
    let (ended, _) = routed_run("local given, host = ...\nhost.route({'a'})\nhost.route({'b'})");
    let (instance, failure) = failed(ended);
    assert_eq!(instance, "r");
    assert!(
        matches!(&failure, ScriptFailure::Raised { message } if message.contains("already called")),
        "{failure:?}"
    );

    // A router ending without naming.
    let (ended, _) = routed_run("local given, host = ...\nlocal _ = given.input:render()");
    let (instance, failure) = failed(ended);
    assert_eq!(
        (instance.as_str(), &failure),
        ("r", &ScriptFailure::NoRoute)
    );
}

#[cfg(test)]
#[test]
fn globals_by_their_type() {
    // `b`, written first, reads what `a` makes and what the run is given beside its parameter;
    // `c`, of a type declaring neither, is given neither.
    let types = r#"
[types.read]
output = "issue"

[types.judge]
required = { seen = "note" }
globals = ["issue", "house rules"]
output = "note"

[types.look]
output = "note"
"#;
    let flow = r#"
name = "read"
output = "b"

[globals]
issue = "a"

[instances.b]
node_type = "judge"
bindings = { seen = "c" }

[instances.c]
node_type = "look"

[instances.a]
node_type = "read"
"#;
    let behaviours = Behaviours::new()
        .define(
            "read",
            "read.lua",
            "local given, host = ...\nreturn host.text(host.output, 'the issue')",
        )
        .define(
            "judge",
            "judge.lua",
            "local given, host = ...\nlocal rules = given['house rules']\nreturn host.compose(host.output, {given.seen, given.issue, rules, host.text('note', rules:type())}, '|')",
        )
        .define(
            "look",
            "look.lua",
            "local given, host = ...\nreturn host.text(host.output, tostring(next(given)))",
        );
    let mut source = IdSource::new();
    let rules = note(&mut source, "house rules", "be brief");
    let ending = crate::scripted::block(crate::run_scripted(
        &workflow(types, flow),
        &behaviours,
        &crate::scripted::offline(),
        agconflo_core::Arguments::new().supply_global(rules),
        &mut source,
        10,
        SMALL,
        |_| {},
    ));
    assert_eq!(rendered(ending), "nil|the issue|be brief|house rules");
}

#[cfg(test)]
#[test]
fn route_by_branch() {
    // A string is a branch's name: `both` runs both, reported as the instances it names.
    let (ended, records) = routed_run("local given, host = ...\nhost.route('both')");
    assert_eq!(rendered(ended), "seed seed");
    assert!(
        records
            .iter()
            .any(|record| record.contains("route = [\"a\", \"b\"]")),
        "{records:?}"
    );

    // A string that is no branch fails the step, an instance's name in a table is no branch's,
    // and anything else is refused where it is given.
    let (instance, failure) =
        failed(routed_run("local given, host = ...\nhost.route('neither')").0);
    assert_eq!(instance, "r");
    assert_eq!(
        failure.to_string(),
        "the run refused the output: r named the branch neither, which is not one of its branches: a = a; b = b; both = a, b"
    );
    let (_, failure) = failed(routed_run("local given, host = ...\nhost.route({'both'})").0);
    assert!(
        failure
            .to_string()
            .contains("r named both, which no edge out of it enters"),
        "{failure}"
    );
    for (given, kind) in [
        ("3", "integer"),
        ("nil", "nil"),
        ("given.input", "userdata"),
    ] {
        let script = format!("local given, host = ...\nhost.route({given})");
        let (_, failure) = failed(routed_run(&script).0);
        assert!(
            failure.to_string().contains(&format!(
                "host.route takes a table of the instances to go on to, or a branch's name, and was given a {kind}"
            )),
            "{failure}"
        );
    }
}
