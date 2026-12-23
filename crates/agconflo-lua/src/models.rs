//! The model roster: the caller's mapping from role to model, and the client
//! that reaches them. Nothing here knows about scripts or activations.

use std::collections::HashMap;
use std::fmt;

use agconflo_core::{Call, Context, RefusedCall, Tokens};
use genai::Client;
use genai::chat::{
    CacheControl, ChatMessage, ChatOptions, ChatRequest, ContentPart, MessageContent, Tool,
    ToolCall, ToolResponse,
};

/// The models the caller defined by name, each a chat model reached through
/// the caller's `genai` client or a decisions model at its endpoint with its
/// key, and the models each role is mapped to, the first preferred.
// @Roles mapped to models defined by name,IMPL_MODELS_ROSTER,impl,[CREQ_ROSTER_ROLE_TO_MODEL],[DEC_MODELS_BY_ROLE, DEC_DECISIONS_THROUGH_THEIR_ENDPOINT, DEC_MODELS_LISTED_BY_ROLE]
#[derive(Clone, Debug)]
pub struct Roster {
    client: Client,
    models: HashMap<String, Model>,
    roles: HashMap<String, Vec<String>>,
    /// The client decisions are sent through, made at the first decision.
    http: std::sync::OnceLock<reqwest::Client>,
    /// What the run has spent and may spend, shared by every clone.
    spending: std::sync::Arc<std::sync::Mutex<Spending>>,
    /// The devices models are loaded on, shared by every clone.
    gate: std::sync::Arc<Gate>,
    /// The waits before each further try of a request that got no answer.
    waits: Vec<std::time::Duration>,
}

/// One model the caller defined: what kind it is and how it is reached, and
/// its price, the tokens it holds, its device and the most tokens one of its
/// answers may take, where the caller gave them.
#[derive(Clone, Debug)]
struct Model {
    kind: Kind,
    price: Option<Price>,
    context: Option<u64>,
    device: Option<String>,
    ceiling: Option<u32>,
}

/// Each device the caller named, its models loaded one at a time, and a wake
/// for the requests waiting on any of them.
#[derive(Debug, Default)]
struct Gate {
    devices: std::sync::Mutex<HashMap<String, Device>>,
    changed: tokio::sync::Notify,
}

/// One device: the model it serves, its requests running, the model a waiting
/// request would switch it to, and the model each long call on it holds.
#[derive(Debug, Default)]
struct Device {
    serving: Option<String>,
    running: usize,
    pending: Option<String>,
    long: Vec<String>,
}

impl Gate {
    fn lock(&self) -> std::sync::MutexGuard<'_, HashMap<String, Device>> {
        self.devices
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}

/// A request's room on its device, given back when the request ends.
#[derive(Debug)]
pub(crate) struct Room {
    gate: std::sync::Arc<Gate>,
    device: String,
}

impl Drop for Room {
    fn drop(&mut self) {
        if let Some(device) = self.gate.lock().get_mut(&self.device) {
            device.running = device.running.saturating_sub(1);
        }
        self.gate.changed.notify_waiters();
    }
}

/// A long call's hold on the model it went on with, given back when the call
/// ends.
#[derive(Debug)]
struct Hold {
    gate: std::sync::Arc<Gate>,
    device: String,
    model: String,
}

impl Drop for Hold {
    fn drop(&mut self) {
        if let Some(device) = self.gate.lock().get_mut(&self.device)
            && let Some(at) = device.long.iter().position(|held| *held == self.model)
        {
            device.long.remove(at);
        }
        self.gate.changed.notify_waiters();
    }
}

/// A waiting request's claim on its device's next switch, dropped when it is
/// let in or gives up.
struct Claim<'g> {
    gate: &'g Gate,
    device: &'g str,
    model: Option<String>,
}

impl Drop for Claim<'_> {
    fn drop(&mut self) {
        let Some(model) = self.model.take() else {
            return;
        };
        if let Some(device) = self.gate.lock().get_mut(self.device)
            && device.pending.as_ref() == Some(&model)
        {
            device.pending = None;
        }
        self.gate.changed.notify_waiters();
    }
}

/// The model a request is let in to, and its room on that model's device.
#[derive(Debug)]
pub(crate) struct Admitted {
    pub(crate) model: String,
    _room: Option<Room>,
}

/// A chat model, by the name the client resolves, or a decisions model.
#[derive(Clone, Debug)]
enum Kind {
    Chat(String),
    Decisions(Decider),
}

/// What a model's calls cost: an amount for each million tokens read and for
/// each million written, in whatever currency the person keeps.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Price {
    /// For each million tokens of a request.
    pub input: f64,
    /// For each million tokens of an answer.
    pub output: f64,
}

impl Price {
    /// Whether a call of the model costs nothing.
    pub fn free(&self) -> bool {
        self.input == 0.0 && self.output == 0.0
    }

    /// What a call that took `tokens` cost.
    // @A call's cost from its tokens and its model's price,IMPL_MODELS_PRICE,impl,[CREQ_HOST_SPEND_LIMIT],[DEC_PRICES_PER_MODEL]
    pub fn of(&self, tokens: Tokens) -> f64 {
        (tokens.input as f64 * self.input + tokens.output as f64 * self.output) / 1_000_000.0
    }
}

/// What a run has spent on priced models, and what it may spend.
#[derive(Clone, Copy, Debug, Default)]
struct Spending {
    limit: Option<f64>,
    spent: f64,
}

/// Where a role's decisions go: the model, the endpoint the decisions path is
/// joined to, and the key.
#[derive(Clone)]
struct Decider {
    model: String,
    endpoint: String,
    key: String,
}

impl fmt::Debug for Decider {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Decider")
            .field("model", &self.model)
            .field("endpoint", &self.endpoint)
            .finish_non_exhaustive()
    }
}

impl Roster {
    /// A roster reaching chat models through `client`, itself made with
    /// [`web_client`], with no model defined and no role mapped yet.
    pub fn new(client: Client) -> Self {
        Self {
            client,
            models: HashMap::new(),
            roles: HashMap::new(),
            http: std::sync::OnceLock::new(),
            spending: std::sync::Arc::default(),
            gate: std::sync::Arc::default(),
            waits: WAITS.to_vec(),
        }
    }

    /// The same roster, a request that got no answer sent again after each of
    /// `waits` in turn, and failed once they are spent.
    pub fn waiting(mut self, waits: &[std::time::Duration]) -> Self {
        self.waits = waits.to_vec();
        self
    }

    /// The same roster, with the chat model `name` defined as the model the
    /// client reaches as `called`. Defining a name again replaces it.
    pub fn chat(mut self, name: &str, called: &str) -> Self {
        let model = Model {
            kind: Kind::Chat(called.to_owned()),
            price: None,
            context: None,
            device: None,
            ceiling: None,
        };
        self.models.insert(name.to_owned(), model);
        self
    }

    /// The same roster, with the decisions model `name` defined as `model`,
    /// reached at `endpoint` - to which the path `decisions` is joined - with
    /// `key` as its bearer token. Defining a name again replaces it.
    // @A decisions model defined at its endpoint with its key,IMPL_MODELS_MAP_DECISIONS,impl,[CREQ_MODEL_MAP_READS_DECISIONS],[DEC_MODELS_LISTED_BY_ROLE]
    pub fn decisions(mut self, name: &str, model: &str, endpoint: &str, key: &str) -> Self {
        let decider = Decider {
            model: model.to_owned(),
            endpoint: endpoint.to_owned(),
            key: key.to_owned(),
        };
        let model = Model {
            kind: Kind::Decisions(decider),
            price: None,
            context: None,
            device: None,
            ceiling: None,
        };
        self.models.insert(name.to_owned(), model);
        self
    }

    /// The same roster, with `role` played by the models `models` names, the
    /// first preferred. Mapping a role again replaces what it was mapped to.
    pub fn role(mut self, role: &str, models: &[&str]) -> Self {
        let models = models.iter().map(|&model| model.to_owned()).collect();
        self.roles.insert(role.to_owned(), models);
        self
    }

    /// The same roster, with `role` played by the chat model the client
    /// reaches as `model` alone, defined under that name.
    pub fn map(self, role: &str, model: &str) -> Self {
        self.chat(model, model).role(role, &[model])
    }

    /// The same roster, with `role` played by the decisions model `model`
    /// alone, defined under that name as [`Roster::decisions`] defines it.
    pub fn map_decisions(self, role: &str, model: &str, endpoint: &str, key: &str) -> Self {
        self.decisions(model, model, endpoint, key)
            .role(role, &[model])
    }

    /// The same roster, the model `name` priced at `price`; a name no model
    /// is defined under is left as it is.
    pub fn priced(mut self, name: &str, price: Price) -> Self {
        if let Some(model) = self.models.get_mut(name) {
            model.price = Some(price);
        }
        self
    }

    /// The same roster, its run allowed to spend `limit` on priced models.
    pub fn spending_at_most(self, limit: f64) -> Self {
        self.meter().limit = Some(limit);
        self
    }

    /// The price of the model defined as `name`, if it has one.
    pub fn price(&self, name: &str) -> Option<Price> {
        self.models.get(name).and_then(|model| model.price)
    }

    /// Whether a model is defined as `name`.
    pub fn defines(&self, name: &str) -> bool {
        self.models.contains_key(name)
    }

    /// The tokens the model defined as `name` holds, where the caller said.
    pub fn context(&self, name: &str) -> Option<u64> {
        self.models.get(name).and_then(|model| model.context)
    }

    /// The device the model defined as `name` is loaded on, where the caller
    /// named one.
    pub fn device(&self, name: &str) -> Option<&str> {
        self.models
            .get(name)
            .and_then(|model| model.device.as_deref())
    }

    /// The same roster, the model `name` holding requests of fewer than
    /// `tokens` tokens; a name no model is defined under is left as it is.
    pub fn holding(mut self, name: &str, tokens: u64) -> Self {
        if let Some(model) = self.models.get_mut(name) {
            model.context = Some(tokens);
        }
        self
    }

    /// The model the next request of `step` for `role` goes to: the first the
    /// role is mapped to that `step` does not know too small - `None` where
    /// none is left - or the failure of a role mapped to none or to decisions.
    // @The first model of a role not known too small,IMPL_MODELS_CHOOSE,impl,[CREQ_ROSTER_FIRST_THAT_FITS],[DEC_FIRST_MODEL_NOT_KNOWN_TOO_SMALL, DEC_CHOSEN_BY_SIZE_ALONE]
    pub(crate) fn choose(&self, role: &str, step: &Step) -> Result<Option<String>, ModelFailure> {
        let (_, first) = self.first_of(role)?;
        if matches!(first.kind, Kind::Decisions(_)) {
            return Err(ModelFailure::KindMismatch {
                role: role.to_owned(),
                decisions: true,
            });
        }
        let names = self.roles.get(role).map(Vec::as_slice).unwrap_or_default();
        Ok(names.iter().find(|name| self.fits(name, step)).cloned())
    }

    /// Whether `step` does not know the model defined as `name` too small.
    fn fits(&self, name: &str, step: &Step) -> bool {
        let context = self.models.get(name).and_then(|model| model.context);
        !step.refused.contains(name) && context.is_none_or(|tokens| tokens > step.known)
    }

    /// The same roster, each answer of the model `name` taking at most
    /// `tokens` tokens; a name no model is defined under is left as it is.
    pub fn capped(mut self, name: &str, tokens: u32) -> Self {
        if let Some(model) = self.models.get_mut(name) {
            model.ceiling = Some(tokens);
        }
        self
    }

    /// The most tokens an answer of the model defined as `name` may take,
    /// where the caller said.
    pub fn ceiling(&self, name: &str) -> Option<u32> {
        self.models.get(name).and_then(|model| model.ceiling)
    }

    /// The same roster, the model `name` loaded on `device`, one at a time
    /// with the others there; a name no model is defined under is left as it is.
    pub fn on(mut self, name: &str, device: &str) -> Self {
        if let Some(model) = self.models.get_mut(name) {
            model.device = Some(device.to_owned());
        }
        self
    }

    /// The model `chosen` for `step`'s request for `role`, or the model a long
    /// call on its device holds where the role plays it and it fits - let in
    /// once no request to another model of that device runs.
    // @A request let in on its device between requests to another model,IMPL_MODELS_ADMIT,impl,[CREQ_ROSTER_SWITCHES_BETWEEN_REQUESTS, CREQ_ROSTER_KEEPS_THE_LONG_MODEL],[DEC_SWITCHED_PER_DEVICE]
    pub(crate) async fn admit(&self, role: &str, chosen: String, step: &mut Step) -> Admitted {
        let Some(device) = self
            .models
            .get(&chosen)
            .and_then(|model| model.device.clone())
        else {
            step.long = None;
            return Admitted {
                model: chosen,
                _room: None,
            };
        };
        let long = self.first(role) != Some(chosen.as_str());
        let plays = |held: &String| {
            self.roles
                .get(role)
                .is_some_and(|names| names.contains(held))
        };
        let mut claim = Claim {
            gate: &self.gate,
            device: &device,
            model: None,
        };
        loop {
            let notified = std::pin::pin!(self.gate.changed.notified());
            let mut notified = notified;
            notified.as_mut().enable();
            let hold = {
                let mut devices = self.gate.lock();
                let state = devices.entry(device.clone()).or_default();
                let target = if state.long.contains(&chosen) {
                    chosen.clone()
                } else {
                    state
                        .long
                        .iter()
                        .rev()
                        .find(|held| plays(held) && self.fits(held, step))
                        .cloned()
                        .unwrap_or_else(|| chosen.clone())
                };
                if let Some(claimed) = claim.model.take_if(|claimed| *claimed != target)
                    && state.pending.as_ref() == Some(&claimed)
                {
                    state.pending = None;
                }
                let let_in = if state.pending.as_ref().is_some_and(|model| *model != target) {
                    false
                } else if state.serving.as_ref() == Some(&target) {
                    true
                } else if state.running == 0 {
                    state.serving = Some(target.clone());
                    state.pending = None;
                    true
                } else {
                    if state.pending.is_none() {
                        state.pending = Some(target.clone());
                        claim.model = Some(target.clone());
                    }
                    false
                };
                if let_in {
                    state.running += 1;
                    claim.model = None;
                    let hold = long.then(|| {
                        state.long.push(target.clone());
                        Hold {
                            gate: self.gate.clone(),
                            device: device.clone(),
                            model: target.clone(),
                        }
                    });
                    Some((target, hold))
                } else {
                    None
                }
            };
            if let Some((model, hold)) = hold {
                if let Some(hold) = hold {
                    step.long = Some(hold);
                }
                return Admitted {
                    model,
                    _room: Some(Room {
                        gate: self.gate.clone(),
                        device: device.clone(),
                    }),
                };
            }
            notified.await;
        }
    }

    /// The step, resumed at a request `model` answered for `role`, holding that
    /// model on its device where the step is long, as a fresh step would.
    // @A resumed long call holding its model as it did fresh,IMPL_MODELS_HOLD,impl,[CREQ_HOST_HOLDS_THE_DEVICE],[DEC_SWITCHED_PER_DEVICE]
    pub(crate) fn hold(&self, role: &str, model: &str, step: &mut Step) {
        let Some(device) = self
            .models
            .get(model)
            .and_then(|model| model.device.clone())
        else {
            step.long = None;
            return;
        };
        let long = self
            .first(role)
            .is_some_and(|first| !self.fits(first, step));
        if !long {
            return;
        }
        self.gate
            .lock()
            .entry(device.clone())
            .or_default()
            .long
            .push(model.to_owned());
        step.long = Some(Hold {
            gate: self.gate.clone(),
            device,
            model: model.to_owned(),
        });
    }

    /// Where `role` is mapped to `model` behind others, those others; none
    /// otherwise.
    fn before(&self, role: &str, model: &str) -> &[String] {
        let names = self.roles.get(role).map(Vec::as_slice).unwrap_or_default();
        names
            .iter()
            .position(|name| name == model)
            .map_or(&[], |at| &names[..at])
    }

    /// The name of the first model `role` is mapped to, or `None` for a role
    /// mapped to none.
    pub fn first(&self, role: &str) -> Option<&str> {
        self.roles.get(role)?.first().map(String::as_str)
    }

    /// What the run has spent on priced models so far.
    pub fn spent(&self) -> f64 {
        self.meter().spent
    }

    /// The run's spending counted as `amount` more.
    pub fn spend(&self, amount: f64) {
        self.meter().spent += amount;
    }

    /// Whether the run has spent its spending limit, where it has one.
    pub fn spent_up(&self) -> bool {
        let meter = self.meter();
        meter.limit.is_some_and(|limit| meter.spent >= limit)
    }

    fn meter(&self) -> std::sync::MutexGuard<'_, Spending> {
        self.spending
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// The first model `role` is mapped to, with its name, or the failure of a
    /// role mapped to none.
    fn first_of(&self, role: &str) -> Result<(&str, &Model), ModelFailure> {
        self.first(role)
            .and_then(|name| self.models.get_key_value(name))
            .map(|(name, model)| (name.as_str(), model))
            .ok_or_else(|| ModelFailure::Unmapped {
                role: role.to_owned(),
            })
    }

    /// Ask the model `role` is mapped to about `prompt`, offering it nothing, and
    /// return its answer's text: a window of one part, the user's.
    #[cfg(test)]
    pub(crate) async fn call(&self, role: &str, prompt: &Context) -> Result<String, ModelFailure> {
        self.send(role, &[Part::User(prompt.clone())], &[])
            .await
            .map(|answered| answered.text)
    }

    /// [`Roster::send_to`] the first model `role` is mapped to.
    #[cfg(test)]
    pub(crate) async fn send(
        &self,
        role: &str,
        window: &[Part],
        offer: &[Offered],
    ) -> Result<Answered, ModelFailure> {
        let model = self.first(role).unwrap_or_default().to_owned();
        self.send_to(role, &model, window, offer).await
    }

    /// Send the model defined as `model`, for `role`, the parts of `window` as
    /// their messages and `offer` as tools, and return what it answered - or
    /// the failure: the provider's, or that it holds no request so long.
    // @One model and every part as it is,IMPL_MODELS_CALL,impl,[CREQ_ROSTER_ROLE_TO_MODEL, CREQ_ROSTER_CONTEXTS_WHOLE, CREQ_ROSTER_UNMAPPED_ROLE, CREQ_ROSTER_PROVIDER_FAILURE, CREQ_ROSTER_ANSWER_AS_SENT, CREQ_ROSTER_REPORTS_TOKENS, CREQ_ROSTER_SAYS_WHICH_MODEL, CREQ_ROSTER_TELLS_TOO_LONG, CREQ_ROSTER_REPORTS_REASONING, CREQ_ROSTER_TIMES_THE_REQUEST, CREQ_ROSTER_SENDS_THE_CEILING],[DEC_WINDOW_IS_A_CONTEXT, DEC_ANSWER_AS_SENT, DEC_MODELS_BY_ROLE, DEC_RECORD_HOLDS_THE_MODEL, DEC_TOO_LONG_READ_FROM_THE_ANSWER, DEC_REASONING_AS_SENT, DEC_CALL_TIMED_BY_THE_ENGINE, DEC_CEILING_ON_THE_MODEL]
    pub(crate) async fn send_to(
        &self,
        role: &str,
        model: &str,
        window: &[Part],
        offer: &[Offered],
    ) -> Result<Answered, ModelFailure> {
        let Some((name, model)) = self.models.get_key_value(model) else {
            return Err(ModelFailure::Unmapped {
                role: role.to_owned(),
            });
        };
        let Kind::Chat(called) = &model.kind else {
            return Err(ModelFailure::KindMismatch {
                role: role.to_owned(),
                decisions: true,
            });
        };
        let mut request = ChatRequest::default();
        for message in marked(messages(window), window, !offer.is_empty()) {
            request = request.append_message(message);
        }
        if !offer.is_empty() {
            request = request.with_tools(offer.iter().map(tool).collect::<Vec<_>>());
        }
        let mut options = ChatOptions::default().with_capture_raw_body(true);
        if let Some(ceiling) = model.ceiling {
            options = options.with_max_tokens(ceiling);
        }
        let priced = model.price.is_some_and(|price| !price.free());
        let mut tried = 0;
        let (result, milliseconds) = loop {
            let sent = std::time::Instant::now();
            let result = self
                .client
                .exec_chat(called, request.clone(), Some(&options))
                .await;
            let milliseconds = elapsed_milliseconds(sent);
            let again = match &result {
                Err(error) => transport(error)
                    .filter(|cause| unanswered(cause, priced))
                    .map(|cause| with_causes(cause.to_string(), std::error::Error::source(cause))),
                Ok(_) => None,
            };
            match (again, self.waits.get(tried)) {
                (Some(causes), Some(&wait)) => {
                    tried_again(name, role, wait, &causes);
                    tokio::time::sleep(wait).await;
                    tried += 1;
                }
                _ => break (result, milliseconds),
            }
        };
        match result {
            Ok(response) => {
                let tokens = match (
                    response.usage.prompt_tokens,
                    response.usage.completion_tokens,
                ) {
                    (Some(input), Some(output)) => u64::try_from(input)
                        .ok()
                        .zip(u64::try_from(output).ok())
                        .map(|(input, output)| Tokens { input, output }),
                    _ => None,
                };
                if let Some(ceiling) = cut(&response, model.ceiling) {
                    return Err(ModelFailure::Ceiling {
                        role: role.to_owned(),
                        model: name.to_owned(),
                        ceiling,
                        tokens,
                    });
                }
                let calls = returned_calls(&response.tool_calls());
                let reasoning = match response.captured_raw_body.as_ref() {
                    Some(raw) if raw["choices"][0]["message"].is_object() => reasoning_as_sent(raw),
                    _ => response.reasoning_content.clone(),
                };
                let text = response
                    .captured_raw_body
                    .as_ref()
                    .and_then(answer_as_sent)
                    .unwrap_or_else(|| response.into_first_text().unwrap_or_default());
                Ok(Answered {
                    text,
                    calls,
                    tokens,
                    model: name.to_owned(),
                    reasoning,
                    milliseconds,
                })
            }
            Err(error) => Err(match too_long(&error) {
                Some(tokens) => ModelFailure::TooLong {
                    role: role.to_owned(),
                    model: name.to_owned(),
                    tokens,
                    message: error.to_string(),
                },
                None => ModelFailure::Provider {
                    role: role.to_owned(),
                    status: error.status().map(|status| status.as_u16()),
                    message: with_causes(
                        error.to_string(),
                        transport(&error).and_then(std::error::Error::source),
                    ),
                },
            }),
        }
    }
}

impl Roster {
    /// Ask the decisions model `role` is mapped to each of `questions` about
    /// `state`, and return what it answered: the answers as the provider sent
    /// them, and each question's choice.
    ///
    /// The request goes to the decisions path of the role's endpoint and holds
    /// the model's name, the state's rendering, and each question's rendering
    /// whole under its name - nothing else. A role mapped to a chat model, or to
    /// nothing, fails before anything is sent; so does an answer that lacks a
    /// question asked or chooses an option that was not.
    // @A decision sent to its endpoint as its contexts,IMPL_MODELS_DECIDE,impl,[CREQ_ROSTER_SENDS_DECISION, CREQ_ROSTER_REFUSES_KIND_MISMATCH, CREQ_ROSTER_UNMAPPED_ROLE, CREQ_ROSTER_PROVIDER_FAILURE, CREQ_ROSTER_SAYS_WHICH_MODEL, CREQ_ROSTER_TIMES_THE_REQUEST],[DEC_DECISIONS_THROUGH_THEIR_ENDPOINT, DEC_QUESTIONS_ARE_CONTEXTS, DEC_CALL_TIMED_BY_THE_ENGINE]
    pub(crate) async fn decide(
        &self,
        role: &str,
        state: &Context,
        questions: &[Question],
    ) -> Result<Decided, ModelFailure> {
        let (name, model) = self.first_of(role)?;
        let Kind::Decisions(decider) = &model.kind else {
            return Err(ModelFailure::KindMismatch {
                role: role.to_owned(),
                decisions: false,
            });
        };
        let string = |text: &str| serde_json::Value::String(text.to_owned()).to_string();
        let mut body = format!(
            "{{\"model\":{},\"state\":{},\"questions\":{{",
            string(&decider.model),
            string(&state.render())
        );
        for (index, question) in questions.iter().enumerate() {
            if index > 0 {
                body.push(',');
            }
            body.push_str(&string(&question.name.render()));
            body.push(':');
            body.push_str(&question.context.render());
        }
        body.push_str("}}");

        let failed = |status: Option<u16>, message: String| ModelFailure::Provider {
            role: role.to_owned(),
            status,
            message,
        };
        let http = match self.http.get() {
            Some(http) => http,
            None => {
                let made = web_client().map_err(|error| {
                    let cause = std::error::Error::source(&error);
                    failed(None, with_causes(error.to_string(), cause))
                })?;
                self.http.get_or_init(|| made)
            }
        };
        let priced = model.price.is_some_and(|price| !price.free());
        let mut sent;
        let mut tried = 0;
        let response = loop {
            sent = std::time::Instant::now();
            let sending = http
                .post(format!("{}decisions", decider.endpoint))
                .bearer_auth(&decider.key)
                .header(reqwest::header::CONTENT_TYPE, "application/json")
                .body(body.clone())
                .send()
                .await;
            let error = match sending {
                Ok(response) => break response,
                Err(error) => error,
            };
            let causes = with_causes(error.to_string(), std::error::Error::source(&error));
            match self.waits.get(tried) {
                Some(&wait) if unanswered(&error, priced) => {
                    tried_again(name, role, wait, &causes);
                    tokio::time::sleep(wait).await;
                    tried += 1;
                }
                _ => return Err(failed(None, causes)),
            }
        };
        let status = response.status();
        let text = response
            .text()
            .await
            .map_err(|error| failed(Some(status.as_u16()), error.to_string()))?;
        let milliseconds = elapsed_milliseconds(sent);
        if !status.is_success() {
            return Err(failed(Some(status.as_u16()), text));
        }
        let answers = answers_as_sent(&text).ok_or_else(|| {
            failed(
                Some(status.as_u16()),
                format!("the response holds no answers: {text}"),
            )
        })?;
        let chosen = chosen(&answers, questions).map_err(|question| ModelFailure::BadAnswer {
            role: role.to_owned(),
            question,
        })?;
        Ok(Decided {
            text: answers,
            chosen,
            model: name.to_owned(),
            milliseconds,
        })
    }
}

/// A client with the settings `genai` gives its own, except that it opens a connection for each
/// request and keeps none; or why none can be made.
// @A connection for each request and none kept,IMPL_MODELS_WEB_CLIENT,impl,[CREQ_ROSTER_NO_IDLE_CONNECTION],[DEC_CONNECTION_FOR_EACH_REQUEST, DEC_DECISIONS_THROUGH_THEIR_ENDPOINT]
pub fn web_client() -> Result<reqwest::Client, reqwest::Error> {
    genai::WebConfig::default()
        .apply_to_builder(reqwest::Client::builder())
        .pool_max_idle_per_host(0)
        .build()
}

/// The `reqwest` error a `genai` failure carries, where the call failed in
/// reaching the provider rather than in what it answered.
fn transport(error: &genai::Error) -> Option<&reqwest::Error> {
    match error {
        genai::Error::WebModelCall {
            webc_error: genai::webc::Error::Reqwest(cause),
            ..
        }
        | genai::Error::WebAdapterCall {
            webc_error: genai::webc::Error::Reqwest(cause),
            ..
        } => Some(cause),
        _ => None,
    }
}

/// The waits before each further try of a request that got no answer.
// @Three more tries after 5 15 and 45 seconds,IMPL_MODELS_WAITS,impl,[CREQ_ROSTER_TRIES_AGAIN_UNANSWERED],[DEC_MODEL_REQUEST_TRIED_AGAIN]
const WAITS: [std::time::Duration; 3] = [
    std::time::Duration::from_secs(5),
    std::time::Duration::from_secs(15),
    std::time::Duration::from_secs(45),
];

/// Whether a request that failed with `error` got no response and may be sent again: any such to
/// a model that costs nothing, only a refused connection to one that does.
// @A request sent again only when unanswered,IMPL_MODELS_UNANSWERED,impl,[CREQ_ROSTER_TRIES_AGAIN_UNANSWERED],[DEC_MODEL_REQUEST_TRIED_AGAIN]
fn unanswered(error: &reqwest::Error, priced: bool) -> bool {
    error.status().is_none() && (error.is_connect() || (!priced && error.is_request()))
}

/// Say on standard error that a request to `model` for `role` got no answer, why, and when it goes again;
/// lost where it cannot be written.
// @A failed try told on standard error,IMPL_MODELS_TRIED_AGAIN,impl,[CREQ_ROSTER_TRIES_AGAIN_UNANSWERED],[DEC_MODEL_FAILED_TRY_REPORTED, DEC_MESSAGE_LOST_NOT_THE_RUN]
fn tried_again(model: &str, role: &str, wait: std::time::Duration, causes: &str) {
    let told = format!(
        "agconflo: a request to the model {model} for {role} got no answer, sent again in {} s: {}\n",
        wait.as_secs_f64(),
        causes.replace('\n', " ")
    );
    let _ = std::io::Write::write_all(&mut std::io::stderr(), told.as_bytes());
}

/// `message`, then each cause from `cause` down, a line of its own.
// @A failure's causes in its message,IMPL_MODELS_CAUSES,impl,[CREQ_ROSTER_PROVIDER_FAILURE],[DEC_MODEL_FAILURE_GIVES_ITS_CAUSES]
fn with_causes(
    mut message: String,
    mut cause: Option<&(dyn std::error::Error + 'static)>,
) -> String {
    while let Some(next) = cause {
        message.push_str("\nCause: ");
        message.push_str(&next.to_string());
        cause = next.source();
    }
    message
}

/// One choice question a decision asks: the context whose rendering is its
/// name, the options it offers, and the context whose rendering is the question
/// as the endpoint reads it.
#[derive(Clone, Debug)]
pub(crate) struct Question {
    pub(crate) name: Context,
    pub(crate) options: Vec<String>,
    pub(crate) context: Context,
}

/// What a decisions model answered: the answers as the provider sent them, each
/// question's choice in the order the questions were asked, the name of the
/// model that answered, and how long its request took, in milliseconds.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Decided {
    pub(crate) text: String,
    pub(crate) chosen: Vec<Chosen>,
    pub(crate) model: String,
    pub(crate) milliseconds: u64,
}

/// The option chosen for one question, and the model's confidence in it.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Chosen {
    pub(crate) question: String,
    pub(crate) choice: String,
    pub(crate) confidence: f64,
}

/// The `answers` of a decisions response, as the text the provider sent, or
/// `None` when the response is not JSON or holds none.
fn answers_as_sent(response: &str) -> Option<String> {
    let read: HashMap<String, Box<serde_json::value::RawValue>> =
        serde_json::from_str(response).ok()?;
    read.get("answers").map(|raw| raw.get().to_owned())
}

/// Each question's choice read from `answers`, in the order the questions were
/// asked, or the name of the first question the answers do not answer with
/// one of its options.
// @Every question answered with an option it offered,IMPL_MODELS_CHOSEN,impl,[CREQ_ROSTER_REFUSES_BAD_ANSWER],[DEC_DECISION_ANSWER_CHECKED]
pub(crate) fn chosen(answers: &str, questions: &[Question]) -> Result<Vec<Chosen>, String> {
    let read: serde_json::Value = serde_json::from_str(answers).unwrap_or_default();
    questions
        .iter()
        .map(|question| {
            let name = question.name.render().into_owned();
            let answer = &read[&name];
            match answer["choice"].as_str() {
                Some(choice) if question.options.iter().any(|option| option == choice) => {
                    Ok(Chosen {
                        question: name,
                        choice: choice.to_owned(),
                        confidence: answer["confidence"].as_f64().unwrap_or(0.0),
                    })
                }
                _ => Err(name),
            }
        })
        .collect()
}

/// One part of a model call's window, as the script host knows it from what the
/// run holds.
// @A window's part by its provenance,TRACE_MODELS_PART,trace,[],[DEC_WINDOW_IS_A_CONTEXT]
#[derive(Clone, Debug)]
pub(crate) enum Part {
    /// A part no answer or call produced - a script's prompt among them - sent
    /// as the user's.
    User(Context),
    /// A model's answer, sent as the model's turn with the calls it made: each
    /// named by its node type and filled with its contexts' renderings, then
    /// each refused call as the model made it.
    Answer {
        answer: Context,
        calls: Vec<Call>,
        refused: Vec<RefusedCall>,
    },
    /// A call's output, sent as that call's result, paired with it by the
    /// provider's identifier.
    Result { call: String, output: Context },
}

/// One node type offered to a model, as the contexts its offer is made of: its
/// name, its description, and each parameter's name with whether it is required.
// @An offer made of contexts,TRACE_MODELS_OFFERED,trace,[],[DEC_TOOLS_OFFERED_AS_CONTEXTS]
#[derive(Clone, Debug)]
pub(crate) struct Offered {
    pub(crate) name: Context,
    pub(crate) description: Context,
    pub(crate) parameters: Vec<(Context, bool)>,
}

/// What a model answered: its text, each call it made, the tokens its provider
/// reported, the name of the model that answered, the reasoning its provider
/// sent beside the answer, and how long the request took, in milliseconds.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Answered {
    pub(crate) text: String,
    pub(crate) calls: Vec<Asked>,
    pub(crate) tokens: Option<Tokens>,
    pub(crate) model: String,
    pub(crate) reasoning: Option<String>,
    pub(crate) milliseconds: u64,
}

/// One call a model's answer made, as the provider sent it: its identifier, the
/// name it called, and its arguments as `genai` parsed them. Nothing about it
/// has been checked.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Asked {
    pub(crate) id: String,
    pub(crate) name: String,
    pub(crate) arguments: serde_json::Value,
}

/// The window's parts as the messages they are.
///
/// A model's turn holds its text beside its calls when it has any, and no text
/// part when its answer is empty, which sends the whole of an empty rendering.
/// A call's arguments are an object of its contexts' renderings under their
/// parameters' names, in the order the call gave them; `genai` writes the JSON
/// around them. A refused call's arguments are the JSON the model sent, whatever
/// its shape.
// @Each part of a window sent as the message it is,IMPL_MODELS_MESSAGES,impl,[CREQ_ROSTER_PARTS_AS_MESSAGES, CREQ_ROSTER_CONTEXTS_WHOLE, CREQ_ROSTER_REFUSED_CALL_AS_MADE],[DEC_WINDOW_IS_A_CONTEXT, DEC_CALL_CARRIES_STRING_VALUES, DEC_REFUSED_CALL_ANSWERED]
fn messages(window: &[Part]) -> Vec<ChatMessage> {
    window
        .iter()
        .map(|part| match part {
            Part::User(context) => ChatMessage::user(context.render().into_owned()),
            Part::Answer {
                answer,
                calls,
                refused,
            } => {
                let mut content = Vec::new();
                let text = answer.render();
                if !text.is_empty() {
                    content.push(ContentPart::Text(text.into_owned()));
                }
                for call in calls {
                    let arguments: serde_json::Map<String, serde_json::Value> = call
                        .inputs()
                        .iter()
                        .map(|(parameter, given)| {
                            (parameter.clone(), given.render().into_owned().into())
                        })
                        .collect();
                    content.push(ContentPart::ToolCall(ToolCall {
                        call_id: call.id().to_owned(),
                        fn_name: call.node_type().to_owned(),
                        fn_arguments: serde_json::Value::Object(arguments),
                        thought_signatures: None,
                    }));
                }
                for call in refused {
                    let sent = call.arguments().render();
                    let arguments = serde_json::from_str(&sent)
                        .unwrap_or_else(|_| serde_json::Value::String(sent.into_owned()));
                    content.push(ContentPart::ToolCall(ToolCall {
                        call_id: call.id().to_owned(),
                        fn_name: call.node_type().to_owned(),
                        fn_arguments: arguments,
                        thought_signatures: None,
                    }));
                }
                ChatMessage::assistant(MessageContent::from_parts(content))
            }
            Part::Result { call, output } => ChatMessage::from(ToolResponse::new(
                call.clone(),
                output.render().into_owned(),
            )),
        })
        .collect()
}

/// `messages`, one for each part of `window`, with the last and the one before
/// the window's last answer marked for the provider's cache when `offered`,
/// and none marked otherwise. A window holding no answer has only its last
/// message marked.
// @A window that may be continued marked where it and the turn before end,IMPL_MODELS_CACHE_MARKS,impl,[CREQ_ROSTER_MARKS_CONTINUATION, CREQ_ROSTER_UNOFFERED_UNMARKED],[DEC_CACHE_MARKED_BEFORE_A_CONTINUATION, DEC_CACHE_MARKS_THROUGH_GENAI]
fn marked(messages: Vec<ChatMessage>, window: &[Part], offered: bool) -> Vec<ChatMessage> {
    if !offered {
        return messages;
    }
    let last = messages.len().checked_sub(1);
    // The message the turn before ended with: the one before the last answer.
    let before = window
        .iter()
        .rposition(|part| matches!(part, Part::Answer { .. }))
        .and_then(|answer| answer.checked_sub(1));
    messages
        .into_iter()
        .enumerate()
        .map(|(index, message)| {
            if Some(index) == last || Some(index) == before {
                message.with_options(CacheControl::Ephemeral)
            } else {
                message
            }
        })
        .collect()
}

/// One offered node type as a tool: named and described by its contexts'
/// renderings, taking one string for each parameter, the required ones marked
/// required.
// @An offered node type sent as a tool,IMPL_MODELS_TOOLS,impl,[CREQ_ROSTER_OFFER_AS_TOOLS],[DEC_TOOLS_OFFERED_AS_CONTEXTS]
fn tool(offered: &Offered) -> Tool {
    let mut properties = serde_json::Map::new();
    let mut required = Vec::new();
    for (parameter, is_required) in &offered.parameters {
        let name = parameter.render().into_owned();
        properties.insert(name.clone(), serde_json::json!({"type": "string"}));
        if *is_required {
            required.push(serde_json::Value::String(name));
        }
    }
    Tool::new(offered.name.render().into_owned())
        .with_description(offered.description.render().into_owned())
        .with_schema(serde_json::json!({
            "type": "object",
            "properties": properties,
            "required": required,
        }))
}

/// Every call a response made, in its order, as the provider sent it.
// @Every call an answer makes handed back unjudged,IMPL_MODELS_CALLS_RETURNED,impl,[CREQ_ROSTER_CALLS_RETURNED]
fn returned_calls(calls: &[&ToolCall]) -> Vec<Asked> {
    calls
        .iter()
        .map(|call| Asked {
            id: call.call_id.clone(),
            name: call.fn_name.clone(),
            arguments: call.fn_arguments.clone(),
        })
        .collect()
}

/// The answer's text as the provider sent it, read from the response body: in
/// OpenAI's format one string, in Anthropic's the text blocks joined in order.
/// `None` for any other format.
// @The answer as the provider sent it,IMPL_MODELS_ANSWER_AS_SENT,impl,[CREQ_ROSTER_ANSWER_AS_SENT],[DEC_ANSWER_AS_SENT]
fn answer_as_sent(raw: &serde_json::Value) -> Option<String> {
    if let Some(content) = raw["choices"][0]["message"]["content"].as_str() {
        return Some(content.to_owned());
    }
    let blocks = raw["content"].as_array()?;
    let texts: Vec<&str> = blocks
        .iter()
        .filter(|block| block["type"] == "text")
        .filter_map(|block| block["text"].as_str())
        .collect();
    (!texts.is_empty()).then(|| texts.concat())
}

/// The reasoning an OpenAI-format response sent beside its answer, read from
/// the response body: under `reasoning`, else under `reasoning_content`; `None`
/// where it sent neither.
// @The reasoning as the provider sent it,IMPL_MODELS_REASONING_AS_SENT,impl,[CREQ_ROSTER_REPORTS_REASONING],[DEC_REASONING_AS_SENT]
fn reasoning_as_sent(raw: &serde_json::Value) -> Option<String> {
    let message = &raw["choices"][0]["message"];
    message["reasoning"]
        .as_str()
        .or_else(|| message["reasoning_content"].as_str())
        .map(str::to_owned)
}

/// The whole milliseconds since `sent`, or the most a `u64` holds.
fn elapsed_milliseconds(sent: std::time::Instant) -> u64 {
    u64::try_from(sent.elapsed().as_millis()).unwrap_or(u64::MAX)
}

/// Where `ceiling` is set and `response` stopped at the most tokens it may
/// take, that ceiling; `None` otherwise, and for a model without a ceiling.
// @An answer stopped at its model's ceiling told apart,IMPL_MODELS_CEILING,impl,[CREQ_ROSTER_TELLS_CEILING_REACHED],[DEC_CEILING_REACHED_FAILS]
fn cut(response: &genai::chat::ChatResponse, ceiling: Option<u32>) -> Option<u32> {
    use genai::chat::StopReason;
    ceiling.filter(|_| matches!(response.stop_reason, Some(StopReason::MaxTokens(_))))
}

/// Where `error` is a model's answer that a request is too long for it, the
/// request's tokens as the answer reports them, if it does; `None` otherwise.
// @A request too long told by its answer's error type,IMPL_MODELS_TOO_LONG,impl,[CREQ_ROSTER_TELLS_TOO_LONG],[DEC_TOO_LONG_READ_FROM_THE_ANSWER]
fn too_long(error: &genai::Error) -> Option<Option<u64>> {
    use genai::webc::Error as Web;
    let (status, body) = match error {
        genai::Error::WebModelCall { webc_error, .. }
        | genai::Error::WebAdapterCall { webc_error, .. } => match webc_error {
            Web::ResponseFailedStatus { status, body, .. } => (*status, body),
            _ => return None,
        },
        genai::Error::HttpError { status, body, .. } => (*status, body),
        _ => return None,
    };
    let answer: serde_json::Value = serde_json::from_str(body).ok()?;
    let refused = &answer["error"];
    (status.as_u16() == 400 && refused["type"] == "exceed_context_size_error")
        .then(|| refused["n_prompt_tokens"].as_u64())
}

/// What one model call knows of the size of its next request, the models
/// that refused one of its requests as too long, and its hold while long.
#[derive(Debug, Default)]
pub(crate) struct Step {
    known: u64,
    refused: std::collections::HashSet<String>,
    long: Option<Hold>,
}

impl Step {
    /// The step, its last request and its answer having taken `tokens`.
    pub(crate) fn answered(&mut self, tokens: Option<Tokens>) {
        if let Some(tokens) = tokens {
            self.known = self.known.max(tokens.input + tokens.output);
        }
    }

    /// The step, the model `model` having refused its request of `tokens`
    /// tokens, where the refusal said, as too long.
    pub(crate) fn refused(&mut self, model: &str, tokens: Option<u64>) {
        self.refused.insert(model.to_owned());
        self.known = self.known.max(tokens.unwrap_or(0));
    }

    /// The step, resumed at a request `roster`'s `model` answered for `role`,
    /// every model before it in the role's order passed over.
    pub(crate) fn resumed(&mut self, roster: &Roster, role: &str, model: &str) {
        self.refused
            .extend(roster.before(role, model).iter().cloned());
    }

    /// What is known of the size of the step's next request, in tokens.
    pub(crate) fn known(&self) -> u64 {
        self.known
    }
}

/// Why a model call failed.
// @A model call's failure as values,IMPL_MODELS_FAILURE,impl,[CREQ_ROSTER_PROVIDER_FAILURE, CREQ_ROSTER_UNMAPPED_ROLE],[DEC_FAILURES_NON_EXHAUSTIVE]
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ModelFailure {
    /// The role is mapped to no model, and nothing was sent.
    Unmapped {
        /// The role the script called.
        role: String,
    },
    /// The role is mapped to the other kind of model than the call needs, and
    /// nothing was sent.
    KindMismatch {
        /// The role the script called.
        role: String,
        /// Whether the role is mapped to a decisions model, which a chat call
        /// cannot use; otherwise it is mapped to a chat model, which a decision
        /// cannot use.
        decisions: bool,
    },
    /// A decisions model's answer lacks a question that was asked, or chose an
    /// option the question did not offer.
    BadAnswer {
        /// The role the script called.
        role: String,
        /// The question.
        question: String,
    },
    /// The provider failed the call, or could not be reached.
    Provider {
        /// The role the script called.
        role: String,
        /// The HTTP status the provider answered with; none when there was no
        /// answer at all.
        status: Option<u16>,
        /// The failure as `genai` reports it, or as the decisions endpoint
        /// answered it.
        message: String,
    },
    /// The model answered that the request is too long for it.
    TooLong {
        /// The role the script called.
        role: String,
        /// The name the caller defined the model under.
        model: String,
        /// The request's tokens, where the answer said.
        tokens: Option<u64>,
        /// The answer as `genai` reports it.
        message: String,
    },
    /// No model the role is mapped to is left that could take the request.
    Outgrown {
        /// The role the script called.
        role: String,
        /// What is known of the request's size, in tokens.
        tokens: u64,
    },
    /// The model stopped its answer at the most tokens an answer of it may
    /// take, and the answer was not used.
    Ceiling {
        /// The role the script called.
        role: String,
        /// The name the caller defined the model under.
        model: String,
        /// The most tokens an answer of the model may take.
        ceiling: u32,
        /// The tokens the call took, where its provider reported them.
        tokens: Option<Tokens>,
    },
}

impl fmt::Display for ModelFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unmapped { role } => write!(f, "the role {role} is mapped to no model"),
            Self::KindMismatch {
                role,
                decisions: true,
            } => write!(
                f,
                "the role {role} is mapped to a decisions model, which answers no chat call"
            ),
            Self::KindMismatch {
                role,
                decisions: false,
            } => write!(
                f,
                "the role {role} is mapped to a chat model, which answers no decision"
            ),
            Self::BadAnswer { role, question } => write!(
                f,
                "the decisions model for {role} did not answer {question} with one of its options"
            ),
            Self::Provider {
                role,
                status: Some(status),
                message,
            } => write!(f, "the model for {role} answered {status}: {message}"),
            Self::Provider {
                role,
                status: None,
                message,
            } => write!(f, "the model for {role} could not be reached: {message}"),
            Self::TooLong {
                role,
                model,
                tokens: Some(tokens),
                message,
            } => write!(
                f,
                "the model {model} for {role} holds no request of {tokens} tokens: {message}"
            ),
            Self::TooLong {
                role,
                model,
                tokens: None,
                message,
            } => write!(
                f,
                "the model {model} for {role} holds no request so long: {message}"
            ),
            Self::Outgrown { role, tokens } => write!(
                f,
                "no model the role {role} is mapped to holds a request of more than {tokens} tokens"
            ),
            Self::Ceiling {
                role,
                model,
                ceiling,
                tokens: Some(tokens),
            } if tokens.output < u64::from(*ceiling) => write!(
                f,
                "the model {model} for {role} stopped at a limit after {} tokens, under its ceiling of {ceiling}, before it finished its answer",
                tokens.output
            ),
            Self::Ceiling {
                role,
                model,
                ceiling,
                ..
            } => write!(
                f,
                "the model {model} for {role} reached its ceiling of {ceiling} tokens before it finished its answer"
            ),
        }
    }
}

impl std::error::Error for ModelFailure {}

// --- test builders -----------------------------------------------------------
// A stub provider, and a client pointed at it, for every module's model tests.

#[cfg(test)]
use std::io::{Read, Write};
#[cfg(test)]
use std::sync::{Arc, Mutex};

/// A stub provider on the loopback interface, answering OpenAI's
/// chat-completions format at `/v1/chat/completions`, Anthropic's messages
/// format at `/v1/messages` and the decisions endpoint's at `/v1/decisions`,
/// and recording every request it was sent.
#[cfg(test)]
pub(crate) struct Stub {
    pub(crate) base: String,
    seen: Arc<Mutex<Vec<(String, serde_json::Value)>>>,
    raw: Arc<Mutex<Vec<String>>>,
}

#[cfg(test)]
impl Stub {
    /// A stub answering every request with `status`, and with `answer` as the
    /// model's text when that is 200. It serves from a thread of its own, under
    /// whatever runtime a test makes.
    pub(crate) fn answering(status: u16, answer: &str) -> Self {
        Self::serving(status, vec![Reply::text(answer)], true, usize::MAX, None)
    }

    /// A stub answering every request with 200 and `body`, as it is.
    pub(crate) fn sending(body: &str) -> Self {
        Self::refusing(200, body)
    }

    /// A stub refusing every request with `status` and `body`, as it is.
    pub(crate) fn refusing(status: u16, body: &str) -> Self {
        Self::serving(
            status,
            vec![Reply::text("")],
            true,
            usize::MAX,
            Some(body.to_owned()),
        )
    }

    /// A stub answering the first `answered` requests with `answer`, and
    /// holding every later one open without a word - a provider a run can be
    /// interrupted while waiting on.
    pub(crate) fn holding_after(answered: usize, answer: &str) -> Self {
        Self::serving(200, vec![Reply::text(answer)], true, answered, None)
    }

    /// A stub answering its n-th request with the n-th of `replies`, and
    /// holding every request past the last open without a word.
    pub(crate) fn replying(replies: Vec<Reply>) -> Self {
        let answered = replies.len();
        Self::serving(200, replies, false, answered, None)
    }

    fn serving(
        status: u16,
        replies: Vec<Reply>,
        repeat: bool,
        answered: usize,
        refusal: Option<String>,
    ) -> Self {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("a loopback port");
        let base = format!("http://{}/v1/", listener.local_addr().expect("an address"));
        let seen = Arc::new(Mutex::new(Vec::new()));
        let raw = Arc::new(Mutex::new(Vec::new()));
        let recorded = seen.clone();
        let bodies = raw.clone();
        std::thread::spawn(move || {
            let mut held = Vec::new();
            for mut connection in listener.incoming().flatten() {
                let Some((path, body)) = read_request(&mut connection) else {
                    continue;
                };
                bodies.lock().expect("the bodies").push(body.clone());
                let request = serde_json::from_str(&body).unwrap_or(serde_json::Value::Null);
                let mut log = recorded.lock().expect("the log");
                log.push((path.clone(), request));
                let index = log.len() - 1;
                if log.len() > answered {
                    held.push(connection);
                    continue;
                }
                drop(log);
                let reply = if repeat { &replies[0] } else { &replies[index] };
                if reply.dropped {
                    drop(connection);
                    continue;
                }
                std::thread::sleep(reply.delay);
                let status = reply.refused.as_ref().map_or(status, |(status, _)| *status);
                let reply = if let Some(body) = &refusal {
                    body.clone()
                } else if let Some((_, body)) = &reply.refused {
                    body.clone()
                } else if status != 200 {
                    serde_json::json!({"error": {"message": "the stub refused", "type": "stub"}})
                        .to_string()
                } else if path.ends_with("/decisions") {
                    reply.decisions()
                } else if path.ends_with("/messages") {
                    reply.anthropic().to_string()
                } else {
                    reply.openai().to_string()
                };
                let _ = write!(
                    connection,
                    "HTTP/1.1 {status} Stub\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{reply}",
                    reply.len()
                );
            }
        });
        Self { base, seen, raw }
    }

    /// The body of every request received so far, as it was sent.
    pub(crate) fn raw_bodies(&self) -> Vec<String> {
        self.raw.lock().expect("the bodies").clone()
    }

    /// Every request received so far: its path and its body.
    pub(crate) fn requests(&self) -> Vec<(String, serde_json::Value)> {
        self.seen.lock().expect("the log").clone()
    }
}

/// One reply the stub gives: the model's text, and the calls it makes - each an
/// identifier, a name and the arguments as JSON text, which is how OpenAI's
/// format carries them and what Anthropic's is parsed from.
#[cfg(test)]
#[derive(Clone, Debug)]
pub(crate) struct Reply {
    text: String,
    calls: Vec<(String, String, String)>,
    answers: String,
    refused: Option<(u16, String)>,
    reasoning: Option<String>,
    delay: std::time::Duration,
    cut: bool,
    dropped: bool,
}

#[cfg(test)]
impl Reply {
    /// A reply of `text` and no call.
    pub(crate) fn text(text: &str) -> Self {
        Self {
            text: text.to_owned(),
            calls: Vec::new(),
            answers: "{}".to_owned(),
            refused: None,
            reasoning: None,
            delay: std::time::Duration::ZERO,
            cut: false,
            dropped: false,
        }
    }

    /// No reply: the connection closed once the request is read.
    pub(crate) fn dropped() -> Self {
        Self {
            dropped: true,
            ..Self::text("")
        }
    }

    /// The same reply, stopped at the most tokens its request allowed: `length`
    /// in OpenAI's format, `max_tokens` in Anthropic's.
    pub(crate) fn cut(mut self) -> Self {
        self.cut = true;
        self
    }

    /// The same reply, sending `reasoning` beside the answer: as llama.cpp's
    /// `reasoning_content` in OpenAI's format, as a thinking block in Anthropic's.
    pub(crate) fn thinking(mut self, reasoning: &str) -> Self {
        self.reasoning = Some(reasoning.to_owned());
        self
    }

    /// The same reply, sent `milliseconds` after its request was read.
    pub(crate) fn after(mut self, milliseconds: u64) -> Self {
        self.delay = std::time::Duration::from_millis(milliseconds);
        self
    }

    /// A refusal with `status` and `body`, as it is.
    pub(crate) fn refusal(status: u16, body: &str) -> Self {
        Self {
            refused: Some((status, body.to_owned())),
            ..Self::text("")
        }
    }

    /// llama.cpp's refusal of a request of `tokens` tokens by a model holding
    /// `context`, as the local server sends it.
    pub(crate) fn too_long(tokens: u64, context: u64) -> Self {
        let body = format!(
            "{{\"error\":{{\"code\":400,\"message\":\"request ({tokens} tokens) exceeds the available context size ({context} tokens), try increasing it\",\"type\":\"exceed_context_size_error\",\"n_prompt_tokens\":{tokens},\"n_ctx\":{context}}}}}"
        );
        Self::refusal(400, &body)
    }

    /// A decisions reply whose `answers` are `answers`, JSON text as the
    /// endpoint writes it.
    pub(crate) fn decision(answers: &str) -> Self {
        Self {
            answers: answers.to_owned(),
            ..Self::text("")
        }
    }

    /// The reply in the decisions endpoint's format, with its answers as
    /// written.
    fn decisions(&self) -> String {
        format!(
            "{{\"model\":\"stub\",\"answers\":{},\"usage\":{{\"cost\":0}},\"provider\":\"Stub\"}}",
            self.answers
        )
    }

    /// The same reply, also calling `name` under `id` with `arguments`, JSON
    /// text written as the model wrote it.
    pub(crate) fn call(mut self, id: &str, name: &str, arguments: &str) -> Self {
        self.calls
            .push((id.to_owned(), name.to_owned(), arguments.to_owned()));
        self
    }

    /// The reply in OpenAI's chat-completions format: the text as `content`, or
    /// null beside calls when it is empty, any reasoning as `reasoning_content`,
    /// and each call's arguments as the string it was written as.
    fn openai(&self) -> serde_json::Value {
        let mut message = serde_json::json!({"role": "assistant", "content": self.text});
        if let Some(reasoning) = &self.reasoning {
            message["reasoning_content"] = reasoning.as_str().into();
        }
        if !self.calls.is_empty() {
            if self.text.is_empty() {
                message["content"] = serde_json::Value::Null;
            }
            message["tool_calls"] = self
                .calls
                .iter()
                .map(|(id, name, arguments)| {
                    serde_json::json!({"id": id, "type": "function",
                                       "function": {"name": name, "arguments": arguments}})
                })
                .collect();
        }
        let finish = if self.cut {
            "length"
        } else if self.calls.is_empty() {
            "stop"
        } else {
            "tool_calls"
        };
        serde_json::json!({
            "id": "c", "object": "chat.completion", "created": 0, "model": "stub",
            "choices": [{"index": 0, "finish_reason": finish, "message": message}],
            "usage": {"prompt_tokens": 1, "completion_tokens": 1, "total_tokens": 2}
        })
    }

    /// The reply in Anthropic's messages format: any reasoning as a thinking block,
    /// the text as a text block when there is any or no call, and each call as a
    /// `tool_use` block of its arguments parsed - or, not JSON, the text itself.
    fn anthropic(&self) -> serde_json::Value {
        let mut content = Vec::new();
        if let Some(reasoning) = &self.reasoning {
            content.push(
                serde_json::json!({"type": "thinking", "thinking": reasoning, "signature": "s"}),
            );
        }
        if !self.text.is_empty() || self.calls.is_empty() {
            content.push(serde_json::json!({"type": "text", "text": self.text}));
        }
        for (id, name, arguments) in &self.calls {
            let input = serde_json::from_str::<serde_json::Value>(arguments)
                .unwrap_or_else(|_| serde_json::Value::String(arguments.clone()));
            content.push(
                serde_json::json!({"type": "tool_use", "id": id, "name": name, "input": input}),
            );
        }
        let stop = if self.cut {
            "max_tokens"
        } else if self.calls.is_empty() {
            "end_turn"
        } else {
            "tool_use"
        };
        serde_json::json!({
            "id": "m", "type": "message", "role": "assistant", "model": "stub",
            "content": content, "stop_reason": stop,
            "usage": {"input_tokens": 1, "output_tokens": 1}
        })
    }
}

/// One HTTP request's path and body, or `None` if the connection closed first.
#[cfg(test)]
fn read_request(connection: &mut std::net::TcpStream) -> Option<(String, String)> {
    let mut received = Vec::new();
    let mut chunk = [0u8; 8192];
    let head_end = loop {
        let read = connection.read(&mut chunk).ok()?;
        if read == 0 {
            return None;
        }
        received.extend_from_slice(&chunk[..read]);
        if let Some(end) = received.windows(4).position(|w| w == b"\r\n\r\n") {
            break end;
        }
    };
    let head = String::from_utf8_lossy(&received[..head_end]).to_string();
    let length: usize = head
        .lines()
        .find_map(|line| {
            let line = line.to_ascii_lowercase();
            line.strip_prefix("content-length:")
                .map(|value| value.trim().parse().unwrap_or(0))
        })
        .unwrap_or(0);
    while received.len() < head_end + 4 + length {
        let read = connection.read(&mut chunk).ok()?;
        if read == 0 {
            break;
        }
        received.extend_from_slice(&chunk[..read]);
    }
    let path = head.split_whitespace().nth(1)?.to_owned();
    let body = String::from_utf8_lossy(&received[head_end + 4..]).to_string();
    Some((path, body))
}

/// A client sending every model to `base`: names beginning `anthropic::` in
/// Anthropic's format, all others in OpenAI's, the prefix taken off.
#[cfg(test)]
pub(crate) fn client_for(base: &str) -> Client {
    use genai::adapter::AdapterKind;
    use genai::resolver::{AuthData, Endpoint, ServiceTargetResolver};
    use genai::{ModelIden, ServiceTarget};

    let base = base.to_owned();
    let resolver = ServiceTargetResolver::from_resolver_fn(
        move |target: ServiceTarget| -> Result<ServiceTarget, genai::resolver::Error> {
            let name = target.model.model_name.to_string();
            let (kind, model) = match name.split_once("::") {
                Some(("anthropic", model)) => (AdapterKind::Anthropic, model.to_owned()),
                Some((_, model)) => (AdapterKind::OpenAI, model.to_owned()),
                None => (AdapterKind::OpenAI, name),
            };
            Ok(ServiceTarget {
                endpoint: Endpoint::from_owned(base.clone()),
                auth: AuthData::from_single("no-key-needed"),
                model: ModelIden::new(kind, model),
            })
        },
    );
    Client::builder()
        .with_reqwest(web_client().expect("a web client"))
        .with_service_target_resolver(resolver)
        .build()
        .expect("a client")
}

/// A base address nothing listens on: a port taken and given back.
#[cfg(test)]
pub(crate) fn nowhere() -> String {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("a loopback port");
    let address = listener.local_addr().expect("an address");
    drop(listener);
    format!("http://{address}/v1/")
}

/// The text of the one user message a request carried, whichever format it was
/// in, and how many messages it carried.
#[cfg(test)]
pub(crate) fn sent(request: &serde_json::Value) -> (usize, Option<String>, Option<String>) {
    let messages = request["messages"].as_array().cloned().unwrap_or_default();
    let first = messages.first().cloned().unwrap_or(serde_json::Value::Null);
    let text = first["content"]
        .as_str()
        .map(str::to_owned)
        .or_else(|| first["content"][0]["text"].as_str().map(str::to_owned));
    (
        messages.len(),
        first["role"].as_str().map(str::to_owned),
        text,
    )
}

#[cfg(test)]
use crate::scripted::{block, note};
#[cfg(test)]
use agconflo_core::IdSource;

#[cfg(test)]
#[test]
fn roles_reach_their_models() {
    let stub = Stub::answering(200, "answered");
    // `gpt-4o` is a role here that looks like a model name, mapped elsewhere.
    let roster = Roster::new(client_for(&stub.base))
        .map("drafting", "openai::gpt-draft")
        .map("review", "anthropic::claude-review")
        .map("gpt-4o", "openai::chosen");
    let prompt = note(&mut IdSource::new(), "note", "question");

    for role in ["drafting", "review", "gpt-4o"] {
        assert_eq!(block(roster.call(role, &prompt)), Ok("answered".to_owned()));
    }
    let seen: Vec<(String, String)> = stub
        .requests()
        .into_iter()
        .map(|(path, body)| (path, body["model"].as_str().unwrap_or("").to_owned()))
        .collect();
    assert_eq!(
        seen,
        [
            ("/v1/chat/completions".to_owned(), "gpt-draft".to_owned()),
            ("/v1/messages".to_owned(), "claude-review".to_owned()),
            ("/v1/chat/completions".to_owned(), "chosen".to_owned()),
        ]
    );
}

#[cfg(test)]
proptest::proptest! {
    #![proptest_config(proptest::prelude::ProptestConfig::with_cases(24))]

    /// For any prompt text, and for a prompt composed of parts, in either
    /// format: one message, from the user, holding the rendering byte for byte,
    /// and no system prompt.
    #[test]
    fn prompt_sent_exactly(
        first in "(?s)[ \t\r\na-z\u{e9}\u{2014}\u{1F600}]{0,24}",
        second in "(?s)[ \t\r\na-z\u{e9}]{0,12}",
        anthropic in proptest::prelude::any::<bool>(),
    ) {
        let stub = Stub::answering(200, "ok");
        let model = if anthropic { "anthropic::m" } else { "openai::m" };
        let roster = Roster::new(client_for(&stub.base)).map("asking", model);
        let mut source = IdSource::new();
        let plain = note(&mut source, "note", &first);
        let tail = note(&mut source, "note", &second);
        let composed = Context::compose(
            &mut source,
            agconflo_core::ContextType::new("note").expect("a name"),
            [&plain, &tail],
            "\n--\n",
        )
        .expect("a fresh source issues");

        for prompt in [&plain, &composed] {
            proptest::prop_assert!(block(roster.call("asking", prompt)).is_ok());
        }
        let requests = stub.requests();
        proptest::prop_assert_eq!(requests.len(), 2);
        for ((_, body), prompt) in requests.iter().zip([&plain, &composed]) {
            let (count, role, text) = sent(body);
            proptest::prop_assert_eq!(count, 1);
            proptest::prop_assert_eq!(role.as_deref(), Some("user"));
            proptest::prop_assert_eq!(text, Some(prompt.render().into_owned()));
            proptest::prop_assert!(body.get("system").is_none(), "{}", body);
        }
    }
}

#[cfg(test)]
#[test]
fn unmapped_role_fails() {
    let stub = Stub::answering(200, "answered");
    let roster = Roster::new(client_for(&stub.base)).map("drafting", "openai::m");
    let prompt = note(&mut IdSource::new(), "note", "question");

    // `gpt-4o` is a name the client would resolve on its own.
    for role in ["gpt-4o", "draftng"] {
        assert_eq!(
            block(roster.call(role, &prompt)),
            Err(ModelFailure::Unmapped {
                role: role.to_owned()
            })
        );
    }
    assert!(stub.requests().is_empty(), "nothing was sent");
}

#[cfg(test)]
#[test]
fn provider_failure_carried() {
    let prompt = note(&mut IdSource::new(), "note", "question");
    for status in [401, 503] {
        let stub = Stub::answering(status, "unused");
        let roster = Roster::new(client_for(&stub.base)).map("drafting", "openai::m");
        match block(roster.call("drafting", &prompt)) {
            Err(ModelFailure::Provider {
                role,
                status: got,
                message,
            }) => {
                assert_eq!(role, "drafting");
                assert_eq!(got, Some(status));
                assert!(!message.is_empty());
            }
            other => panic!("expected the provider's failure, got {other:?}"),
        }
    }
}

#[cfg(test)]
#[test]
fn unreachable_provider_has_no_status() {
    let roster = Roster::new(client_for(&nowhere()))
        .map("drafting", "openai::m")
        .waiting(&QUICK);
    let prompt = note(&mut IdSource::new(), "note", "question");
    match block(roster.call("drafting", &prompt)) {
        Err(ModelFailure::Provider {
            role,
            status,
            message,
        }) => {
            assert_eq!(role, "drafting");
            assert_eq!(status, None, "there was no answer to have a status");
            assert!(
                message.contains("\nCause: ") && message.contains("Connection refused"),
                "the message names what failed below the request: {message}"
            );
        }
        other => panic!("expected the call to fail, got {other:?}"),
    }
}

/// Waits short enough for a test, as many as a roster's own.
#[cfg(test)]
const QUICK: [std::time::Duration; 3] = [std::time::Duration::from_millis(1); 3];

/// A call for `drafting` to `stub`, its model priced or not, with quick waits.
#[cfg(test)]
fn call_at(stub: &Stub, priced: bool) -> Result<String, ModelFailure> {
    let mut roster = Roster::new(client_for(&stub.base))
        .map("drafting", "openai::m")
        .waiting(&QUICK);
    if priced {
        let price = Price {
            input: 1.0,
            output: 1.0,
        };
        roster = roster.priced("openai::m", price);
    }
    let prompt = note(&mut IdSource::new(), "note", "question");
    block(roster.call("drafting", &prompt))
}

#[cfg(test)]
#[test]
fn dropped_request_sent_again() {
    let stub = Stub::replying(vec![Reply::dropped(), Reply::text("answered")]);
    assert_eq!(call_at(&stub, false).as_deref(), Ok("answered"));
    assert_eq!(stub.requests().len(), 2, "the dropped request went again");
}

#[cfg(test)]
#[test]
fn dropped_request_to_a_priced_model_not_sent_again() {
    let stub = Stub::replying(vec![Reply::dropped(), Reply::text("answered")]);
    match call_at(&stub, true) {
        Err(ModelFailure::Provider { status: None, .. }) => {}
        other => panic!("expected the call to fail unanswered, got {other:?}"),
    }
    assert_eq!(
        stub.requests().len(),
        1,
        "a request that may be charged goes once"
    );
}

#[cfg(test)]
#[test]
fn refused_connection_to_a_priced_model_sent_again() {
    let base = nowhere();
    let address = base
        .trim_start_matches("http://")
        .trim_end_matches("/v1/")
        .to_owned();
    let late = std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(30));
        let listener = std::net::TcpListener::bind(&address).expect("the port again");
        let (mut connection, _) = listener.accept().expect("the second try");
        read_request(&mut connection).expect("a request");
        let reply = Reply::text("late").openai().to_string();
        write!(
            connection,
            "HTTP/1.1 200 Stub\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{reply}",
            reply.len()
        )
        .expect("the reply");
    });
    let price = Price {
        input: 1.0,
        output: 1.0,
    };
    let roster = Roster::new(client_for(&base))
        .map("drafting", "openai::m")
        .priced("openai::m", price)
        .waiting(&[std::time::Duration::from_millis(200)]);
    let prompt = note(&mut IdSource::new(), "note", "question");
    assert_eq!(
        block(roster.call("drafting", &prompt)).as_deref(),
        Ok("late"),
        "nothing was sent while the connection was refused, so it goes again"
    );
    late.join().expect("the late server");
}

#[cfg(test)]
#[test]
fn answered_refusal_not_sent_again() {
    for status in [400, 500] {
        let stub = Stub::refusing(status, r#"{"error":{"message":"no","type":"stub"}}"#);
        match call_at(&stub, false) {
            Err(ModelFailure::Provider { status: got, .. }) => assert_eq!(got, Some(status)),
            other => panic!("expected the call to fail with {status}, got {other:?}"),
        }
        assert_eq!(stub.requests().len(), 1, "a status is an answer");
    }
}

#[cfg(test)]
#[test]
fn unanswered_request_fails_after_its_tries() {
    let stub = Stub::replying((0..4).map(|_| Reply::dropped()).collect());
    match call_at(&stub, false) {
        Err(ModelFailure::Provider {
            status: None,
            message,
            ..
        }) => assert!(message.contains("\nCause: "), "{message}"),
        other => panic!("expected the call to fail unanswered, got {other:?}"),
    }
    assert_eq!(stub.requests().len(), 4, "the request and its three tries");
}

#[cfg(test)]
#[test]
fn answer_kept_as_sent() {
    // Whitespace at both ends, which `genai`'s OpenAI adapter trims.
    let answer = "\n  an answer, spaced \n\n";
    let stub = Stub::answering(200, answer);
    let roster = Roster::new(client_for(&stub.base))
        .map("openai", "openai::m")
        .map("anthropic", "anthropic::m");
    let prompt = note(&mut IdSource::new(), "note", "question");

    for role in ["openai", "anthropic"] {
        assert_eq!(
            block(roster.call(role, &prompt)),
            Ok(answer.to_owned()),
            "{role}"
        );
    }
}

#[cfg(test)]
#[test]
fn reasoning_kept_as_sent() {
    // Whitespace at both ends, which `genai`'s OpenAI adapter trims.
    let thought = "\n  I should check both ends.\n\n  ";
    let stub = Stub::replying(vec![
        Reply::text("YES").thinking(thought),
        Reply::text("YES").thinking(thought),
    ]);
    let roster = Roster::new(client_for(&stub.base))
        .map("openai", "openai::m")
        .map("anthropic", "anthropic::m");
    let window = [Part::User(note(&mut IdSource::new(), "note", "question"))];
    for role in ["openai", "anthropic"] {
        let answered = block(roster.send(role, &window, &[])).expect("answered");
        assert_eq!(answered.reasoning.as_deref(), Some(thought), "{role}");
        assert_eq!(
            answered.text, "YES",
            "{role}: the reasoning is no part of the answer"
        );
    }

    // A server sending it under `reasoning` too: that one, as genai reads them.
    let both = r#"{"id":"c","object":"chat.completion","created":0,"model":"stub","choices":[{"index":0,"finish_reason":"stop","message":{"role":"assistant","content":"YES","reasoning":" first ","reasoning_content":"second"}}],"usage":{"prompt_tokens":1,"completion_tokens":1,"total_tokens":2}}"#;
    let stub = Stub::sending(both);
    let roster = Roster::new(client_for(&stub.base)).map("openai", "openai::m");
    let answered = block(roster.send("openai", &window, &[])).expect("answered");
    assert_eq!(answered.reasoning.as_deref(), Some(" first "));
}

#[cfg(test)]
#[test]
fn reasoning_absent_told_from_empty() {
    let stub = Stub::replying(vec![
        Reply::text("YES"),
        Reply::text("YES").thinking(""),
        Reply::text("YES"),
        Reply::text("YES").thinking(""),
    ]);
    let roster = Roster::new(client_for(&stub.base))
        .map("openai", "openai::m")
        .map("anthropic", "anthropic::m");
    let window = [Part::User(note(&mut IdSource::new(), "note", "question"))];
    for (role, sent) in [
        ("openai", None),
        ("openai", Some("")),
        ("anthropic", None),
        ("anthropic", Some("")),
    ] {
        let answered = block(roster.send(role, &window, &[])).expect("answered");
        assert_eq!(answered.reasoning.as_deref(), sent, "{role}");
        assert_eq!(answered.text, "YES", "{role}");
    }
    assert_eq!(stub.requests().len(), 4, "each case sent");
}

#[cfg(test)]
#[test]
fn request_timed() {
    let stub = Stub::replying(vec![
        Reply::text("slow").after(200),
        Reply::text("slow").after(200),
        Reply::decision(r#"{"verdict":{"type":"choice","choice":"revise","confidence":1}}"#)
            .after(200),
    ]);
    let roster = Roster::new(client_for(&stub.base))
        .map("openai", "openai::m")
        .map("anthropic", "anthropic::m");
    let mut source = IdSource::new();
    let window = [Part::User(note(&mut source, "note", "question"))];
    for role in ["openai", "anthropic"] {
        let answered = block(roster.send(role, &window, &[])).expect("answered");
        assert!(
            (200..60_000).contains(&answered.milliseconds),
            "{role}: {} ms for an answer sent after 200",
            answered.milliseconds
        );
    }

    let state = note(&mut source, "note", "a review");
    let written =
        r#"{"type":"choice","instructions":"Revise?","criteria":{"accept":"no","revise":"yes"}}"#;
    let verdict = question(&mut source, "verdict", written, &["accept", "revise"]);
    let decided = block(deciding_at(&stub).decide("routing", &state, &[verdict])).expect("decided");
    assert!(
        (200..60_000).contains(&decided.milliseconds),
        "a decision: {} ms for an answer sent after 200",
        decided.milliseconds
    );
}

// --- windows, offers and calls ---------------------------------------------------

/// One message a request carried, whichever format: its role, its texts, the
/// calls it made - identifier, name, arguments - and the results it carried -
/// the call's identifier and the text.
#[cfg(test)]
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct SentMessage {
    pub(crate) role: String,
    pub(crate) texts: Vec<String>,
    pub(crate) calls: Vec<(String, String, serde_json::Value)>,
    pub(crate) results: Vec<(String, String)>,
}

/// Every message `request` carried, read from either format.
#[cfg(test)]
pub(crate) fn sent_messages(request: &serde_json::Value) -> Vec<SentMessage> {
    let text_of = |content: &serde_json::Value| -> String {
        match content {
            serde_json::Value::String(text) => text.clone(),
            serde_json::Value::Array(blocks) => blocks
                .iter()
                .filter_map(|block| block["text"].as_str())
                .collect(),
            _ => String::new(),
        }
    };
    let mut sent = Vec::new();
    for message in request["messages"].as_array().cloned().unwrap_or_default() {
        let mut this = SentMessage {
            role: message["role"].as_str().unwrap_or("").to_owned(),
            texts: Vec::new(),
            calls: Vec::new(),
            results: Vec::new(),
        };
        if this.role == "tool" {
            this.results.push((
                message["tool_call_id"].as_str().unwrap_or("").to_owned(),
                text_of(&message["content"]),
            ));
            sent.push(this);
            continue;
        }
        match &message["content"] {
            serde_json::Value::String(text) => this.texts.push(text.clone()),
            serde_json::Value::Array(blocks) => {
                for block in blocks {
                    match block["type"].as_str() {
                        Some("text") => this
                            .texts
                            .push(block["text"].as_str().unwrap_or("").to_owned()),
                        Some("tool_use") => this.calls.push((
                            block["id"].as_str().unwrap_or("").to_owned(),
                            block["name"].as_str().unwrap_or("").to_owned(),
                            block["input"].clone(),
                        )),
                        Some("tool_result") => this.results.push((
                            block["tool_use_id"].as_str().unwrap_or("").to_owned(),
                            text_of(&block["content"]),
                        )),
                        _ => {}
                    }
                }
            }
            _ => {}
        }
        for call in message["tool_calls"]
            .as_array()
            .cloned()
            .unwrap_or_default()
        {
            let arguments = call["function"]["arguments"].as_str().unwrap_or("null");
            this.calls.push((
                call["id"].as_str().unwrap_or("").to_owned(),
                call["function"]["name"].as_str().unwrap_or("").to_owned(),
                serde_json::from_str(arguments).unwrap_or(serde_json::Value::Null),
            ));
        }
        sent.push(this);
    }
    sent
}

/// Every tool `request` offered, read from either format: its name, its
/// description, its parameters' names with the type each is declared as, and
/// the names listed as required - or `None` when it offered no tools at all.
#[cfg(test)]
#[allow(clippy::type_complexity)]
pub(crate) fn sent_tools(
    request: &serde_json::Value,
) -> Option<Vec<(String, Option<String>, Vec<(String, String)>, Vec<String>)>> {
    let tools = request.get("tools")?.as_array()?;
    Some(
        tools
            .iter()
            .map(|tool| {
                let described = if tool["function"].is_object() {
                    &tool["function"]
                } else {
                    tool
                };
                let schema = if described["parameters"].is_object() {
                    &described["parameters"]
                } else {
                    &described["input_schema"]
                };
                let properties = schema["properties"]
                    .as_object()
                    .map(|properties| {
                        properties
                            .iter()
                            .map(|(name, declared)| {
                                (
                                    name.clone(),
                                    declared["type"].as_str().unwrap_or("").to_owned(),
                                )
                            })
                            .collect()
                    })
                    .unwrap_or_default();
                let required = schema["required"]
                    .as_array()
                    .map(|required| {
                        required
                            .iter()
                            .filter_map(|name| name.as_str().map(str::to_owned))
                            .collect()
                    })
                    .unwrap_or_default();
                (
                    described["name"].as_str().unwrap_or("").to_owned(),
                    described["description"].as_str().map(str::to_owned),
                    properties,
                    required,
                )
            })
            .collect(),
    )
}

/// The node type `lookup` offered: one required parameter `query` and one
/// optional `hint`, described as `description`.
#[cfg(test)]
fn lookup_offered(source: &mut IdSource, description: &str) -> Offered {
    Offered {
        name: note(source, "note", "lookup"),
        description: note(source, "note", description),
        parameters: vec![
            (note(source, "note", "query"), true),
            (note(source, "note", "hint"), false),
        ],
    }
}

#[cfg(test)]
#[test]
fn window_parts_as_messages() {
    let stub = Stub::answering(200, "done");
    let roster = Roster::new(client_for(&stub.base))
        .map("openai", "openai::m")
        .map("anthropic", "anthropic::m");
    let mut source = IdSource::new();
    let prompt = note(&mut source, "note", "What is amber-7?");
    let answer = note(&mut source, "note", "Let me look.");
    let query = note(&mut source, "note", "amber-7");
    let output = note(&mut source, "note", "the harbour is closed");
    let window = [
        Part::User(prompt),
        Part::Answer {
            answer,
            calls: vec![Call::new("call_7", "lookup").input("query", query)],
            refused: Vec::new(),
        },
        Part::Result {
            call: "call_7".to_owned(),
            output,
        },
    ];
    let offer = [lookup_offered(&mut source, "Looks a codeword up.")];

    for role in ["openai", "anthropic"] {
        let answered = block(roster.send(role, &window, &offer)).expect("answered");
        assert_eq!(answered.text, "done");
    }
    let requests = stub.requests();
    for (_, body) in &requests {
        let sent = sent_messages(body);
        // The prompt as the user's; the answer as the model's turn, its text
        // beside its call under the provider's identifier; the output as that
        // call's result - a tool message in one format, a user turn holding a
        // result in the other.
        assert_eq!(sent.len(), 3, "{body}");
        assert_eq!(
            (sent[0].role.as_str(), sent[0].texts.as_slice()),
            ("user", &["What is amber-7?".to_owned()][..])
        );
        assert_eq!(sent[1].role, "assistant");
        assert_eq!(sent[1].texts, ["Let me look."], "{body}");
        assert_eq!(
            sent[1].calls,
            [(
                "call_7".to_owned(),
                "lookup".to_owned(),
                serde_json::json!({"query": "amber-7"})
            )]
        );
        assert_eq!(
            sent[2].results,
            [("call_7".to_owned(), "the harbour is closed".to_owned())],
            "{body}"
        );
    }
}

#[cfg(test)]
#[test]
fn offer_sent_as_tools() {
    let stub = Stub::answering(200, "done");
    let roster = Roster::new(client_for(&stub.base))
        .map("openai", "openai::m")
        .map("anthropic", "anthropic::m");
    let mut source = IdSource::new();
    let prompt = note(&mut source, "note", "q");
    // An empty description, which is sent as the empty text it is.
    let offer = [lookup_offered(&mut source, "")];

    for role in ["openai", "anthropic"] {
        block(roster.send(role, &[Part::User(prompt.clone())], &offer)).expect("answered");
        block(roster.send(role, &[Part::User(prompt.clone())], &[])).expect("answered");
    }
    let requests = stub.requests();
    assert_eq!(requests.len(), 4);
    for (index, (_, body)) in requests.iter().enumerate() {
        let tools = sent_tools(body);
        if index % 2 == 1 {
            assert_eq!(tools, None, "nothing offered, no tools field: {body}");
            continue;
        }
        assert_eq!(
            tools,
            Some(vec![(
                "lookup".to_owned(),
                Some(String::new()),
                vec![
                    ("query".to_owned(), "string".to_owned()),
                    ("hint".to_owned(), "string".to_owned())
                ],
                vec!["query".to_owned()],
            )]),
            "{body}"
        );
    }
}

#[cfg(test)]
#[test]
fn calls_returned_as_sent() {
    // Two calls: one offered, filled; one to a name never offered, whose
    // arguments are a bare string. Text beside them in Anthropic's format;
    // OpenAI's carries none beside a call.
    let replies = |text: &str| {
        Reply::text(text)
            .call("call_7", "lookup", "{\"query\": \"amber-7\"}")
            .call("toolu_9", "delete_everything", "\"amber-7\"")
    };
    let roster_for =
        |stub: &Stub, model: &str| Roster::new(client_for(&stub.base)).map("asking", model);
    let mut source = IdSource::new();
    let prompt = note(&mut source, "note", "q");
    let offer = [lookup_offered(&mut source, "Looks a codeword up.")];

    for (model, text) in [("openai::m", ""), ("anthropic::m", "Let me look.")] {
        let stub = Stub::replying(vec![replies(text)]);
        let answered =
            block(roster_for(&stub, model).send("asking", &[Part::User(prompt.clone())], &offer))
                .expect("answered");
        assert_eq!(answered.text, text, "{model}");
        assert_eq!(
            answered.calls,
            [
                Asked {
                    id: "call_7".to_owned(),
                    name: "lookup".to_owned(),
                    arguments: serde_json::json!({"query": "amber-7"}),
                },
                Asked {
                    id: "toolu_9".to_owned(),
                    name: "delete_everything".to_owned(),
                    arguments: serde_json::json!("amber-7"),
                },
            ],
            "{model}: in order, as sent, the unoffered one and its bare string included"
        );
    }
}

#[cfg(test)]
proptest::proptest! {
    #![proptest_config(proptest::prelude::ProptestConfig::with_cases(24))]

    /// For any prompt, answer, description, argument and output - whitespace at
    /// either end, both line endings, characters outside ASCII, quotes and
    /// backslashes - every text a continuation's request carries in either format
    /// is the rendering of one of the window's or the offer's contexts, byte for
    /// byte, and every rendering that is not empty is carried.
    #[test]
    fn continuation_sends_contexts_whole(
        prompt in "(?s)[ \t\r\na-z\u{e9}\"\\\\\u{1F600}]{0,12}",
        answer in "(?s)[ \t\r\na-z\u{e9}\"\\\\]{0,12}",
        description in "(?s)[ \t\r\na-z\u{e9}\"\\\\]{0,12}",
        argument in "(?s)[ \t\r\na-z\u{e9}\"\\\\\u{1F600}]{0,12}",
        output in "(?s)[ \t\r\na-z\u{e9}\"\\\\]{0,12}",
        anthropic in proptest::prelude::any::<bool>(),
    ) {
        let stub = Stub::answering(200, "done");
        let model = if anthropic { "anthropic::m" } else { "openai::m" };
        let roster = Roster::new(client_for(&stub.base)).map("asking", model);
        let mut source = IdSource::new();
        let window = [
            Part::User(note(&mut source, "note", &prompt)),
            Part::Answer {
                answer: note(&mut source, "note", &answer),
                calls: vec![Call::new("call_1", "lookup").input("query", note(&mut source, "note", &argument))],
                refused: Vec::new(),
            },
            Part::Result { call: "call_1".to_owned(), output: note(&mut source, "note", &output) },
        ];
        let offer = [lookup_offered(&mut source, &description)];
        proptest::prop_assert!(block(roster.send("asking", &window, &offer)).is_ok());

        let renderings: Vec<&str> = vec![
            &prompt, &answer, &argument, &output, "lookup", &description, "query", "hint",
        ];
        let (_, body) = stub.requests().pop().expect("one request");
        let mut carried: Vec<String> = Vec::new();
        for message in sent_messages(&body) {
            carried.extend(message.texts);
            for (_, name, arguments) in message.calls {
                carried.push(name);
                if let Some(arguments) = arguments.as_object() {
                    for (parameter, value) in arguments {
                        carried.push(parameter.clone());
                        carried.push(value.as_str().unwrap_or("<not a string>").to_owned());
                    }
                }
            }
            carried.extend(message.results.into_iter().map(|(_, text)| text));
        }
        for (name, description, parameters, required) in sent_tools(&body).unwrap_or_default() {
            carried.push(name);
            carried.extend(description);
            carried.extend(parameters.into_iter().map(|(parameter, _)| parameter));
            carried.extend(required);
        }
        for text in &carried {
            proptest::prop_assert!(renderings.contains(&text.as_str()), "{:?} is no context's rendering: {}", text, body);
        }
        for rendering in renderings.iter().filter(|rendering| !rendering.is_empty()) {
            proptest::prop_assert!(carried.iter().any(|text| text == rendering), "{:?} was not carried: {}", rendering, body);
        }
    }
}

// --- cache marks ---------------------------------------------------------------

/// The index of each message `request` carried that holds a mark for the
/// provider's cache, in either format: `cache_control` on a block in
/// Anthropic's, `prompt_cache_breakpoint` on a block in OpenAI's.
#[cfg(test)]
pub(crate) fn cache_marks(request: &serde_json::Value) -> Vec<usize> {
    let messages = request["messages"].as_array().cloned().unwrap_or_default();
    messages
        .iter()
        .enumerate()
        .filter(|(_, message)| {
            message["content"].as_array().is_some_and(|blocks| {
                blocks.iter().any(|block| {
                    block.get("cache_control").is_some()
                        || block.get("prompt_cache_breakpoint").is_some()
                })
            })
        })
        .map(|(index, _)| index)
        .collect()
}

/// A window of a prompt and then, for each of `turns`, an answer - with text
/// or empty - making that many calls to `lookup`, and each call's result.
#[cfg(test)]
fn continued(source: &mut IdSource, turns: &[(bool, usize)]) -> Vec<Part> {
    let mut window = vec![Part::User(note(source, "note", "What is amber-7?"))];
    for (turn, &(text, calls)) in turns.iter().enumerate() {
        let made: Vec<Call> = (0..calls)
            .map(|call| {
                Call::new(&format!("call_{turn}_{call}"), "lookup")
                    .input("query", note(source, "note", "amber-7"))
            })
            .collect();
        let ids: Vec<String> = made.iter().map(|call| call.id().to_owned()).collect();
        let said = if text { "Let me look." } else { "" };
        window.push(Part::Answer {
            answer: note(source, "note", said),
            calls: made,
            refused: Vec::new(),
        });
        for call in ids {
            window.push(Part::Result {
                call,
                output: note(source, "note", "the harbour is closed"),
            });
        }
    }
    window
}

#[cfg(test)]
proptest::proptest! {
    #![proptest_config(proptest::prelude::ProptestConfig::with_cases(24))]

    /// For any number of turns up to three, each answer with text or none and
    /// making one to twelve calls: in Anthropic's format, offering a node type,
    /// the marked messages are the last and the one before the last answer,
    /// each on its last block alone; in OpenAI's, to a model caching by
    /// itself, nothing about caching is sent.
    #[test]
    fn continuation_marked_for_cache(
        turns in proptest::collection::vec((proptest::prelude::any::<bool>(), 1usize..=12), 0..=3),
    ) {
        let stub = Stub::answering(200, "done");
        let roster = Roster::new(client_for(&stub.base))
            .map("anthropic", "anthropic::m")
            .map("openai", "openai::m");
        let mut source = IdSource::new();
        let window = continued(&mut source, &turns);
        let offer = [lookup_offered(&mut source, "Looks a codeword up.")];
        for role in ["anthropic", "openai"] {
            proptest::prop_assert!(block(roster.send(role, &window, &offer)).is_ok());
        }

        // A turn is an answer and its results; the turn before ended where
        // the last turn begins.
        let length = |turn: &(bool, usize)| 1 + turn.1;
        let last = turns.iter().map(length).sum::<usize>();
        let mut expected = Vec::new();
        if let Some((_, earlier)) = turns.split_last() {
            expected.push(earlier.iter().map(length).sum::<usize>());
        }
        expected.push(last);

        let (_, anthropic) = &stub.requests()[0];
        proptest::prop_assert_eq!(cache_marks(anthropic), expected.clone(), "{}", anthropic);
        for &index in &expected {
            let blocks = anthropic["messages"][index]["content"].as_array().cloned().unwrap_or_default();
            let marked: Vec<usize> = (0..blocks.len())
                .filter(|&block| blocks[block].get("cache_control").is_some())
                .collect();
            proptest::prop_assert_eq!(marked, vec![blocks.len() - 1], "{}", anthropic);
        }
        let openai = &stub.raw_bodies()[1];
        proptest::prop_assert!(!openai.contains("cache"), "{}", openai);
    }
}

#[cfg(test)]
#[test]
fn unoffered_window_unmarked() {
    let stub = Stub::answering(200, "done");
    let roster = Roster::new(client_for(&stub.base))
        .map("anthropic", "anthropic::m")
        .map("openai", "openai::m");
    let mut source = IdSource::new();
    let first = continued(&mut source, &[]);
    let later = continued(&mut source, &[(true, 2)]);
    for role in ["anthropic", "openai"] {
        for window in [&first, &later] {
            block(roster.send(role, window, &[])).expect("answered");
        }
    }
    let bodies = stub.raw_bodies();
    assert_eq!(bodies.len(), 4);
    for body in &bodies {
        assert!(!body.contains("cache"), "nothing about caching: {body}");
    }

    // The control: the later window offering a node type is marked.
    let offer = [lookup_offered(&mut source, "Looks a codeword up.")];
    block(roster.send("anthropic", &later, &offer)).expect("answered");
    let (_, offered) = stub.requests().pop().expect("a request");
    assert_eq!(cache_marks(&offered), [0, 3], "{offered}");
}

#[cfg(test)]
#[test]
fn explicit_openai_marks_the_prompt_only() {
    let stub = Stub::answering(200, "done");
    let roster = Roster::new(client_for(&stub.base)).map("asking", "openai::gpt-5.6");
    let mut source = IdSource::new();
    let offer = [lookup_offered(&mut source, "Looks a codeword up.")];
    let windows = [
        continued(&mut source, &[]),
        continued(&mut source, &[(true, 1)]),
        continued(&mut source, &[(true, 1), (true, 1)]),
    ];
    for window in &windows {
        block(roster.send("asking", window, &offer)).expect("answered");
    }
    // The prompt's mark kept on the first two turns, a result's dropped: the
    // third turn's marks both fall on results.
    let marks: Vec<Vec<usize>> = stub
        .requests()
        .iter()
        .map(|(_, body)| cache_marks(body))
        .collect();
    assert_eq!(marks, [vec![0], vec![0], vec![]]);
}

// --- decisions -----------------------------------------------------------------

/// A roster mapping `drafting` to a chat model and `routing` to a decisions
/// model, both at `stub`.
#[cfg(test)]
fn deciding_at(stub: &Stub) -> Roster {
    Roster::new(client_for(&stub.base))
        .map("drafting", "openai::m")
        .map_decisions("routing", "~stub/decider", &stub.base, "the-key")
}

/// The question `name`, choosing among `options`, written as `text`.
#[cfg(test)]
fn question(source: &mut IdSource, name: &str, text: &str, options: &[&str]) -> Question {
    Question {
        name: note(source, "note", name),
        options: options.iter().map(|option| (*option).to_owned()).collect(),
        context: note(source, "note", text),
    }
}

#[cfg(test)]
#[test]
fn decision_sent_to_its_endpoint() {
    let stub = Stub::replying(vec![Reply::decision(
        r#"{"verdict":{"type":"choice","choice":"revise","probabilities":{"accept":0,"revise":1},"confidence":1}}"#,
    )]);
    let mut source = IdSource::new();
    let state = note(
        &mut source,
        "note",
        "  A review, \"quoted\",\nwith findings. ",
    );
    // Spaced as no serializer spaces it, so a question rebuilt from its parts
    // would not match.
    let written = r#"{ "type" : "choice",  "instructions": "Revise?", "criteria": {"accept": "no", "revise": "yes"} }"#;
    let verdict = question(&mut source, "verdict", written, &["accept", "revise"]);

    let decided = block(deciding_at(&stub).decide("routing", &state, &[verdict])).expect("decided");
    assert_eq!(decided.chosen[0].choice, "revise");

    let requests = stub.requests();
    assert_eq!(requests.len(), 1);
    let (path, body) = &requests[0];
    assert_eq!(path, "/v1/decisions");
    assert_eq!(body["model"], "~stub/decider");
    assert_eq!(body["state"], state.render().as_ref());
    let raw = &stub.raw_bodies()[0];
    assert!(
        raw.contains(&format!("\"verdict\":{written}")),
        "the question byte for byte under its name: {raw}"
    );
    let mut keys: Vec<&String> = body.as_object().expect("an object").keys().collect();
    keys.sort();
    assert_eq!(keys, ["model", "questions", "state"], "nothing else: {raw}");
}

#[cfg(test)]
#[test]
fn kind_mismatch_fails() {
    let stub = Stub::answering(200, "unused");
    let roster = deciding_at(&stub);
    let mut source = IdSource::new();
    let state = note(&mut source, "note", "state");
    let verdict = question(&mut source, "verdict", "{}", &["accept", "revise"]);

    assert_eq!(
        block(roster.decide("drafting", &state, &[verdict])),
        Err(ModelFailure::KindMismatch {
            role: "drafting".to_owned(),
            decisions: false
        })
    );
    assert_eq!(
        block(roster.call("routing", &state)),
        Err(ModelFailure::KindMismatch {
            role: "routing".to_owned(),
            decisions: true
        })
    );
    assert!(stub.requests().is_empty(), "nothing was sent");
}

#[cfg(test)]
#[test]
fn bad_decision_answer_fails() {
    let mut source = IdSource::new();
    let state = note(&mut source, "note", "state");
    let questions = [
        question(&mut source, "risk", "{}", &["high", "low"]),
        question(&mut source, "verdict", "{}", &["accept", "revise"]),
    ];
    for (answers, missing) in [
        (r#"{"verdict":{"choice":"accept","confidence":1}}"#, "risk"),
        (
            r#"{"risk":{"choice":"low","confidence":1},"verdict":{"choice":"reject","confidence":1}}"#,
            "verdict",
        ),
    ] {
        let stub = Stub::replying(vec![Reply::decision(answers)]);
        assert_eq!(
            block(deciding_at(&stub).decide("routing", &state, &questions)),
            Err(ModelFailure::BadAnswer {
                role: "routing".to_owned(),
                question: missing.to_owned()
            }),
            "{answers}"
        );
    }
}

#[cfg(test)]
#[test]
fn decision_refusal_carried() {
    let mut source = IdSource::new();
    let state = note(&mut source, "note", "state");
    let verdict = question(&mut source, "verdict", "{}", &["accept", "revise"]);
    for (status, body) in [
        (
            400,
            r#"{"error":{"code":400,"message":"[{\"code\":\"invalid_type\",\"path\":[\"questions\",\"q\",\"criteria\"]}]"}}"#,
        ),
        (401, r#"{"error":{"code":401,"message":"User not found."}}"#),
        (
            404,
            r#"{"error":{"code":404,"message":"0 endpoints out of 1 requested are available matching your guardrail restrictions","metadata":{"reason":"provider-not-allowed-by-guardrail"}}}"#,
        ),
    ] {
        let stub = Stub::refusing(status, body);
        assert_eq!(
            block(deciding_at(&stub).decide("routing", &state, std::slice::from_ref(&verdict))),
            Err(ModelFailure::Provider {
                role: "routing".to_owned(),
                status: Some(status),
                message: body.to_owned(),
            })
        );
    }
}

#[cfg(test)]
#[test]
fn unreachable_decisions_endpoint_names_its_causes() {
    let roster = Roster::new(client_for(&nowhere()))
        .map_decisions("routing", "~stub/decider", &nowhere(), "the-key")
        .waiting(&QUICK);
    let mut source = IdSource::new();
    let state = note(&mut source, "note", "state");
    let verdict = question(&mut source, "verdict", "{}", &["accept", "revise"]);
    match block(roster.decide("routing", &state, &[verdict])) {
        Err(ModelFailure::Provider {
            status: None,
            message,
            ..
        }) => assert!(
            message.contains("\nCause: ") && message.contains("Connection refused"),
            "the message names what failed below the request: {message}"
        ),
        other => panic!("expected the decision to fail unanswered, got {other:?}"),
    }
}

#[cfg(test)]
#[test]
fn dropped_decision_sent_again() {
    let stub = Stub::replying(vec![
        Reply::dropped(),
        Reply::decision(
            r#"{"verdict":{"type":"choice","choice":"accept","probabilities":{"accept":1,"revise":0},"confidence":1}}"#,
        ),
    ]);
    let mut source = IdSource::new();
    let state = note(&mut source, "note", "state");
    let verdict = question(&mut source, "verdict", "{}", &["accept", "revise"]);
    let roster = deciding_at(&stub).waiting(&QUICK);
    let decided =
        block(roster.decide("routing", &state, &[verdict])).expect("decided on the second try");
    assert_eq!(decided.chosen[0].choice, "accept");
    assert_eq!(stub.requests().len(), 2);
}

/// A server keeping each connection until it has been idle for `idle` after an answer, which is
/// "answered" for chat requests and decisions with `accept`: its base address, and how many requests it was sent.
#[cfg(test)]
fn keeping(idle: std::time::Duration) -> (String, Arc<Mutex<usize>>) {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("a loopback port");
    let base = format!("http://{}/v1/", listener.local_addr().expect("an address"));
    let requests = Arc::new(Mutex::new(0));
    let counted = Arc::clone(&requests);
    std::thread::spawn(move || {
        for mut connection in listener.incoming().flatten() {
            let counted = Arc::clone(&counted);
            std::thread::spawn(move || {
                while let Some((path, _)) = read_request(&mut connection) {
                    *counted.lock().expect("the count") += 1;
                    let reply = match path.ends_with("/decisions") {
                        true => Reply::decision(r#"{"verdict":{"choice":"accept"}}"#).decisions(),
                        false => Reply::text("answered").openai().to_string(),
                    };
                    let _ = write!(
                        connection,
                        "HTTP/1.1 200 Stub\r\ncontent-type: application/json\r\ncontent-length: {}\r\n\r\n{reply}",
                        reply.len()
                    );
                    let _ = connection.set_read_timeout(Some(idle));
                }
            });
        }
    });
    (base, requests)
}

#[cfg(test)]
#[test]
fn requests_answered_after_their_server_closed_an_idle_connection() {
    let (base, requests) = keeping(std::time::Duration::from_millis(100));
    let roster = Roster::new(client_for(&base))
        .map("drafting", "openai::m")
        .map_decisions("routing", "~stub/decider", &base, "the-key")
        .waiting(&[]);
    let mut source = IdSource::new();
    let prompt = note(&mut source, "note", "question");
    let verdict = question(&mut source, "verdict", "{}", &["accept", "revise"]);

    // The runtime's thread is held between two requests, as a step holds it, so that it sees no
    // connection closed; one failed try would fail its call. Each kind apart, first after its pause.
    let pause = || std::thread::sleep(std::time::Duration::from_millis(400));
    block(async {
        for round in 0..2 {
            let answer = roster.call("drafting", &prompt).await;
            assert_eq!(answer.as_deref(), Ok("answered"), "round {round}");
            pause();
        }
    });
    block(async {
        for round in 0..2 {
            let questions = std::slice::from_ref(&verdict);
            let decided = roster.decide("routing", &prompt, questions).await;
            let decided = decided.unwrap_or_else(|failure| panic!("round {round}: {failure}"));
            assert_eq!(decided.chosen[0].choice, "accept");
            pause();
        }
    });
    assert_eq!(*requests.lock().expect("the count"), 4);
}

#[cfg(test)]
#[test]
fn refused_call_sent_as_made() {
    let stub = Stub::answering(200, "done");
    let roster = Roster::new(client_for(&stub.base))
        .map("openai", "openai::m")
        .map("anthropic", "anthropic::m");
    let refusal =
        "Agconflo refused this call to bash: it was not offered. This step may call lookup.";
    let shapes = ["\"ls -la\"", "42", "[\"ls\",\"-la\"]", "{\"path\":7}"];
    for shape in shapes {
        let mut source = IdSource::new();
        let answered_with = note(&mut source, "note", refusal);
        let window = [
            Part::User(note(&mut source, "note", "Fix the tests.")),
            Part::Answer {
                answer: note(&mut source, "note", "Running it."),
                calls: Vec::new(),
                refused: vec![RefusedCall::new(
                    "call_1",
                    "bash",
                    note(&mut source, "note", shape),
                    answered_with.clone(),
                )],
            },
            Part::Result {
                call: "call_1".to_owned(),
                output: answered_with,
            },
        ];
        for role in ["openai", "anthropic"] {
            block(roster.send(role, &window, &[])).expect("answered");
        }
    }

    let requests = stub.requests();
    assert_eq!(requests.len(), 8);
    for (index, (_, body)) in requests.iter().enumerate() {
        // The model's turn holds the refused call under its identifier, with its
        // arguments as the model sent them, whatever their shape; its answer is
        // that call's result.
        let expected: serde_json::Value =
            serde_json::from_str(shapes[index / 2]).expect("each shape is JSON");
        let sent = sent_messages(body);
        assert_eq!(
            sent[1].calls,
            [("call_1".to_owned(), "bash".to_owned(), expected)],
            "{body}"
        );
        assert_eq!(
            sent[2].results,
            [("call_1".to_owned(), refusal.to_owned())],
            "{body}"
        );
    }
}

#[cfg(test)]
#[test]
fn chosen_by_what_is_known() {
    let roster = Roster::new(client_for(&nowhere()))
        .chat("small", "openai::small")
        .chat("open", "openai::open")
        .chat("large", "openai::large")
        .holding("small", 65_536)
        .holding("large", 409_600)
        .role("asking", &["small", "open", "large"])
        .role("sized", &["small", "large"]);
    let chosen = |role: &str, step: &Step| roster.choose(role, step).expect("a chat role");

    let mut step = Step::default();
    assert_eq!(chosen("asking", &step).as_deref(), Some("small"));
    step.answered(Some(Tokens {
        input: 65_000,
        output: 536,
    }));
    assert_eq!(
        chosen("asking", &step).as_deref(),
        Some("open"),
        "a model holding no more than what is known is passed over"
    );
    assert_eq!(chosen("sized", &step).as_deref(), Some("large"));
    step.refused("open", None);
    assert_eq!(
        chosen("asking", &step).as_deref(),
        Some("large"),
        "a model giving no context is passed over once it refused"
    );
    step.refused("large", Some(500_000));
    assert_eq!(chosen("asking", &step), None);
    assert_eq!(step.known(), 500_000);

    let mut resumed = Step::default();
    resumed.resumed(&roster, "asking", "large");
    assert_eq!(chosen("asking", &resumed).as_deref(), Some("large"));
    assert_eq!(
        Roster::new(client_for(&nowhere())).choose("absent", &Step::default()),
        Err(ModelFailure::Unmapped {
            role: "absent".to_owned()
        })
    );
}

#[cfg(test)]
#[test]
fn too_long_told_apart() {
    let prompt = note(&mut IdSource::new(), "note", "question");
    let window = [Part::User(prompt)];
    let sent = |stub: &Stub| {
        let roster = Roster::new(client_for(&stub.base)).map("asking", "openai::m");
        block(roster.send_to("asking", "openai::m", &window, &[]))
    };

    let refused = Stub::replying(vec![Reply::too_long(70_024, 65_536)]);
    match sent(&refused) {
        Err(ModelFailure::TooLong {
            role,
            model,
            tokens,
            message,
        }) => {
            assert_eq!(
                (role.as_str(), model.as_str(), tokens),
                ("asking", "openai::m", Some(70_024))
            );
            assert!(
                message.contains("exceeds the available context size"),
                "{message}"
            );
        }
        other => panic!("expected the refusal told as too long, got {other:?}"),
    }

    let unsized_refusal =
        r#"{"error":{"code":400,"message":"too long","type":"exceed_context_size_error"}}"#;
    let sizeless = Stub::replying(vec![Reply::refusal(400, unsized_refusal)]);
    assert!(matches!(
        sent(&sizeless),
        Err(ModelFailure::TooLong { tokens: None, .. })
    ));

    for (status, body) in [
        (
            400,
            r#"{"error":{"code":400,"message":"bad","type":"invalid_request_error"}}"#,
        ),
        (
            500,
            r#"{"error":{"code":500,"message":"too long","type":"exceed_context_size_error"}}"#,
        ),
        (400, "not JSON"),
    ] {
        let other = Stub::replying(vec![Reply::refusal(status, body)]);
        match sent(&other) {
            Err(ModelFailure::Provider { status: got, .. }) => assert_eq!(got, Some(status)),
            other => panic!("expected {status} {body} carried as the provider's, got {other:?}"),
        }
    }
}

/// A roster of `small` and `large` on the device `gpu` and `other` on `cpu`:
/// `asking` plays the first two in order, `solo` the small one alone, and
/// `elsewhere` the other.
#[cfg(test)]
fn on_devices() -> Roster {
    Roster::new(client_for(&nowhere()))
        .chat("small", "openai::small")
        .chat("large", "openai::large")
        .chat("other", "openai::other")
        .chat("free", "openai::free")
        .on("small", "gpu")
        .on("large", "gpu")
        .on("other", "cpu")
        .role("asking", &["small", "large"])
        .role("solo", &["small"])
        .role("elsewhere", &["other"])
        .role("anywhere", &["free"])
}

/// A step that knows its requests too long for `small`.
#[cfg(test)]
fn long_step() -> Step {
    let mut step = Step::default();
    step.refused("small", Some(70_024));
    step
}

/// `admitting` driven for 50 ms: what it let in, or `None` while it waits.
#[cfg(test)]
async fn let_in<F: std::future::Future + Unpin>(admitting: &mut F) -> Option<F::Output> {
    tokio::time::timeout(std::time::Duration::from_millis(50), admitting)
        .await
        .ok()
}

/// A runtime for the gate's tests, its clock real.
#[cfg(test)]
fn gate_runtime() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_current_thread()
        .enable_time()
        .build()
        .expect("a runtime")
}

#[cfg(test)]
#[test]
fn switch_waits_for_running_requests() {
    gate_runtime().block_on(async {
        let roster = on_devices();
        let mut first = Step::default();
        let small = roster.admit("asking", "small".to_owned(), &mut first).await;
        assert_eq!(small.model, "small");

        let mut long = long_step();
        let mut large = Box::pin(roster.admit("asking", "large".to_owned(), &mut long));
        assert!(let_in(&mut large).await.is_none(), "waits while small runs");
        let mut later = Step::default();
        let mut paused = Box::pin(roster.admit("solo", "small".to_owned(), &mut later));
        assert!(
            let_in(&mut paused).await.is_none(),
            "a new request for small waits behind the switch"
        );

        drop(small);
        let large = let_in(&mut large).await.expect("let in once small ended");
        assert_eq!(large.model, "large");
        assert!(
            let_in(&mut paused).await.is_none(),
            "small waits while large runs"
        );
        drop(large);
        let small = let_in(&mut paused).await.expect("let in once large ended");
        assert_eq!(
            small.model, "small",
            "solo cannot take large, so it switches"
        );

        // A request waiting to switch that gives up leaves no claim behind.
        let mut quitting = long_step();
        let mut given_up = Box::pin(roster.admit("asking", "large".to_owned(), &mut quitting));
        assert!(let_in(&mut given_up).await.is_none());
        drop(given_up);
        let mut next = Step::default();
        let mut after = Box::pin(roster.admit("solo", "small".to_owned(), &mut next));
        assert_eq!(
            let_in(&mut after)
                .await
                .expect("no switch waits any more")
                .model,
            "small"
        );
    });
}

#[cfg(test)]
#[test]
fn other_devices_never_wait() {
    gate_runtime().block_on(async {
        let roster = on_devices();
        let mut first = Step::default();
        let _small = roster.admit("asking", "small".to_owned(), &mut first).await;
        let mut long = long_step();
        let mut large = Box::pin(roster.admit("asking", "large".to_owned(), &mut long));
        assert!(let_in(&mut large).await.is_none());

        let mut elsewhere = Step::default();
        let mut other = Box::pin(roster.admit("elsewhere", "other".to_owned(), &mut elsewhere));
        assert_eq!(
            let_in(&mut other).await.expect("another device").model,
            "other"
        );
        let mut anywhere = Step::default();
        let mut free = Box::pin(roster.admit("anywhere", "free".to_owned(), &mut anywhere));
        assert_eq!(let_in(&mut free).await.expect("no device").model, "free");
    });
}

#[cfg(test)]
#[test]
fn long_call_keeps_its_model() {
    gate_runtime().block_on(async {
        let roster = on_devices();
        let mut long = long_step();
        let large = roster.admit("asking", "large".to_owned(), &mut long).await;
        assert_eq!(large.model, "large");
        drop(large);

        // Between the long call's requests: another call goes to large.
        let mut short = Step::default();
        let mut deferred = Box::pin(roster.admit("asking", "small".to_owned(), &mut short));
        let deferred = let_in(&mut deferred).await.expect("no switch to wait for");
        assert_eq!(deferred.model, "large");
        drop(deferred);
        // One whose role large does not play switches, waiting for nothing.
        let mut callee = Step::default();
        let mut switched = Box::pin(roster.admit("solo", "small".to_owned(), &mut callee));
        let switched = let_in(&mut switched).await.expect("nothing running");
        assert_eq!(switched.model, "small");
        drop(switched);

        drop(long);
        let mut after = Step::default();
        let back = roster.admit("asking", "small".to_owned(), &mut after).await;
        assert_eq!(back.model, "small", "the long call ended");
    });
}

#[cfg(test)]
#[test]
fn back_only_after_the_last_long_call() {
    gate_runtime().block_on(async {
        let roster = on_devices();
        let mut first = long_step();
        drop(roster.admit("asking", "large".to_owned(), &mut first).await);
        let mut second = long_step();
        drop(
            roster
                .admit("asking", "large".to_owned(), &mut second)
                .await,
        );

        drop(first);
        let mut short = Step::default();
        let still = roster.admit("asking", "small".to_owned(), &mut short).await;
        assert_eq!(still.model, "large", "one long call is left");
        drop(still);

        drop(second);
        let mut after = Step::default();
        let back = roster.admit("asking", "small".to_owned(), &mut after).await;
        assert_eq!(back.model, "small");
    });
}

/// A roster of `small`, `large` and `huge`, all on `gpu`: `asking` plays the
/// first two in order and `big` the third.
#[cfg(test)]
fn three_on_one_device() -> Roster {
    Roster::new(client_for(&nowhere()))
        .chat("small", "openai::small")
        .chat("large", "openai::large")
        .chat("huge", "openai::huge")
        .on("small", "gpu")
        .on("large", "gpu")
        .on("huge", "gpu")
        .role("asking", &["small", "large"])
        .role("big", &["huge"])
}

#[cfg(test)]
#[test]
fn claim_follows_its_target() {
    gate_runtime().block_on(async {
        let roster = three_on_one_device();
        let mut long = long_step();
        drop(roster.admit("asking", "large".to_owned(), &mut long).await);
        let mut running = Step::default();
        let huge = roster.admit("big", "huge".to_owned(), &mut running).await;
        // Sent on to large, the long call's, it waits behind huge and claims large.
        let mut short = Step::default();
        let mut waiting = Box::pin(roster.admit("asking", "small".to_owned(), &mut short));
        assert!(let_in(&mut waiting).await.is_none());

        drop(long);
        drop(huge);
        let let_in_at_last = let_in(&mut waiting)
            .await
            .expect("let in once the device is idle, its claim following its target");
        assert_eq!(let_in_at_last.model, "small");
        drop(let_in_at_last);
        let mut later = Step::default();
        let mut huge_again = Box::pin(roster.admit("big", "huge".to_owned(), &mut later));
        assert!(
            let_in(&mut huge_again).await.is_some(),
            "no claim left behind"
        );
    });
}

#[cfg(test)]
#[test]
fn hold_follows_the_call_off_its_device() {
    gate_runtime().block_on(async {
        let roster = Roster::new(client_for(&nowhere()))
            .chat("small", "openai::small")
            .chat("large", "openai::large")
            .chat("cloud", "openai::cloud")
            .on("small", "gpu")
            .on("large", "gpu")
            .role("asking", &["small", "large", "cloud"]);
        let mut long = long_step();
        drop(roster.admit("asking", "large".to_owned(), &mut long).await);
        long.refused("large", Some(500_000));
        let cloud = roster.admit("asking", "cloud".to_owned(), &mut long).await;
        assert_eq!(cloud.model, "cloud");
        drop(cloud);

        let mut short = Step::default();
        let other = roster.admit("asking", "small".to_owned(), &mut short).await;
        assert_eq!(
            other.model, "small",
            "the long call left large, so nothing holds it"
        );
    });
}

#[cfg(test)]
#[test]
fn chosen_held_model_kept() {
    gate_runtime().block_on(async {
        let roster = Roster::new(client_for(&nowhere()))
            .chat("small", "openai::small")
            .chat("large", "openai::large")
            .chat("huge", "openai::huge")
            .on("small", "gpu")
            .on("large", "gpu")
            .on("huge", "gpu")
            .role("asking", &["small", "large", "huge"])
            .role("tall", &["small", "huge"])
            .role("only_large", &["large"]);
        let mut outer = long_step();
        drop(roster.admit("asking", "large".to_owned(), &mut outer).await);
        let mut callee = long_step();
        drop(roster.admit("tall", "huge".to_owned(), &mut callee).await);
        let mut alone = Step::default();
        drop(
            roster
                .admit("only_large", "large".to_owned(), &mut alone)
                .await,
        );

        let next = roster.admit("asking", "large".to_owned(), &mut outer).await;
        assert_eq!(
            next.model, "large",
            "a call keeps the held model it chose, serving, over another held one"
        );
    });
}

#[cfg(test)]
#[test]
fn ceiling_sent_as_max_tokens() {
    let stub = Stub::answering(200, "answered");
    let roster = Roster::new(client_for(&stub.base))
        .chat("capped", "openai::capped")
        .chat("claude", "anthropic::claude")
        .chat("open", "openai::open")
        .capped("capped", 512)
        .capped("claude", 2048)
        .role("short", &["capped"])
        .role("review", &["claude"])
        .role("free", &["open"]);
    let prompt = note(&mut IdSource::new(), "note", "question");

    for role in ["short", "review", "free"] {
        assert_eq!(block(roster.call(role, &prompt)), Ok("answered".to_owned()));
    }
    let sent: Vec<Option<u64>> = stub
        .requests()
        .iter()
        .map(|(_, body)| body["max_tokens"].as_u64())
        .collect();
    assert_eq!(sent, [Some(512), Some(2048), None]);
    let open = &stub.requests()[2].1;
    assert!(open.get("max_completion_tokens").is_none(), "{open}");
}

#[cfg(test)]
#[test]
fn answer_at_its_ceiling_fails() {
    let prompt = note(&mut IdSource::new(), "note", "question");
    for model in ["openai::m", "anthropic::m"] {
        let stub = Stub::replying(vec![
            Reply::text("half an ans").cut(),
            Reply::text("half an ans").cut(),
            Reply::text("whole"),
        ]);
        let capped = Roster::new(client_for(&stub.base))
            .chat("m", model)
            .capped("m", 64)
            .role("asking", &["m"]);
        let failure = block(capped.call("asking", &prompt)).expect_err("cut at its ceiling");
        assert_eq!(
            failure,
            ModelFailure::Ceiling {
                role: "asking".to_owned(),
                model: "m".to_owned(),
                ceiling: 64,
                tokens: Some(Tokens {
                    input: 1,
                    output: 1
                }),
            },
            "{model}"
        );
        assert_eq!(
            failure.to_string(),
            "the model m for asking stopped at a limit after 1 tokens, under its ceiling of 64, before it finished its answer",
            "{model}: stopped under its ceiling, by another limit"
        );

        let uncapped = Roster::new(client_for(&stub.base)).map("asking", model);
        assert_eq!(
            block(uncapped.call("asking", &prompt)),
            Ok("half an ans".to_owned()),
            "{model}: a model without a ceiling hands on what it was sent, as before"
        );
        assert_eq!(
            block(capped.call("asking", &prompt)),
            Ok("whole".to_owned()),
            "{model}: an answer ending under its ceiling is used"
        );
    }

    let stub = Stub::replying(vec![
        Reply::text("")
            .call("c1", "lookup", "{\"query\": \"x\"}")
            .cut(),
    ]);
    let capped = Roster::new(client_for(&stub.base))
        .chat("m", "openai::m")
        .capped("m", 64)
        .role("asking", &["m"]);
    let mut source = IdSource::new();
    let offered = lookup_offered(&mut source, "looks a word up");
    let window = [Part::User(note(&mut source, "note", "question"))];
    assert!(
        matches!(
            block(capped.send("asking", &window, &[offered])),
            Err(ModelFailure::Ceiling { .. })
        ),
        "a call cut while it was being written is no call"
    );

    let reached = |tokens| ModelFailure::Ceiling {
        role: "asking".to_owned(),
        model: "m".to_owned(),
        ceiling: 64,
        tokens,
    };
    for tokens in [
        Some(Tokens {
            input: 9,
            output: 64,
        }),
        None,
    ] {
        assert_eq!(
            reached(tokens).to_string(),
            "the model m for asking reached its ceiling of 64 tokens before it finished its answer",
            "{tokens:?}"
        );
    }
}
