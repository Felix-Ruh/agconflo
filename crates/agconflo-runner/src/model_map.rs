//! The model map: a model mapping file, defining models by name and mapping
//! each role to some of them in order, read into the roster a scripted run
//! calls models through.

use std::collections::HashMap;
use std::fmt;
use std::path::Path;

use crate::text::{FileFault, KeyFault, Place, Toml, article, path, read_text};
use agconflo_lua::{Price, Roster};
use genai::adapter::AdapterKind;
use genai::resolver::{AuthData, Endpoint, ServiceTargetResolver};
use genai::{Client, ModelIden, ServiceTarget};

/// A model mapping read: the roster its roles are played through.
#[derive(Clone, Debug)]
pub struct ModelMap {
    roster: Roster,
    unpriced: Option<(String, String)>,
}

impl ModelMap {
    /// A mapping of no role at all, for a run whose scripts call no model.
    pub fn none() -> Result<Self, ModelsFault> {
        Ok(Self {
            roster: Roster::new(client(HashMap::new())?),
            unpriced: None,
        })
    }

    /// The roster the mapping's roles are played through.
    pub fn roster(&self) -> &Roster {
        &self.roster
    }

    /// The first role, in the mapping's order, mapped to a model given no
    /// price - a decisions model among them - with that model's name, or
    /// `None` when there is none.
    // @The first role mapped to a model given no price,IMPL_MODEL_MAP_UNPRICED,impl,[CREQ_MODEL_MAP_NAMES_UNPRICED_ROLE],[DEC_STEPS_BOUNDED_BY_PRICE_OR_COUNT, DEC_PRICES_PER_MODEL]
    pub fn unpriced(&self) -> Option<(&str, &str)> {
        self.unpriced
            .as_ref()
            .map(|(role, model)| (role.as_str(), model.as_str()))
    }
}

/// Why a model mapping cannot be read. Each fault names the mapping's file as
/// it was given.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ModelsFault {
    /// The file cannot be read as text.
    File(FileFault),
    /// The file is not a model mapping, and where.
    Mapping {
        /// Where in the file.
        place: Place,
        /// What is wrong there.
        fault: KeyFault,
    },
    /// A model is not named with the name of one of genai's adapters before a
    /// double colon, and a name after it.
    UnknownProvider {
        /// Where the model is named.
        place: Place,
        /// The name the mapping defines the model under.
        name: String,
        /// The model as the mapping names it.
        model: String,
    },
    /// A model's entry names a decisions model it cannot be read with.
    Decisions {
        /// Where in the entry.
        place: Place,
        /// The name the mapping defines the model under.
        name: String,
        /// What is wrong with it.
        fault: DecisionsFault,
    },
    /// A model's key is in a variable that is not set.
    UnsetVariable {
        /// Where the variable is named.
        place: Place,
        /// The name the mapping defines the model under.
        name: String,
        /// The variable.
        variable: String,
    },
    /// No client to reach models through could be made.
    Client {
        /// genai's account of why.
        message: String,
    },
    /// A model is priced above nothing and the mapping names no spending
    /// limit.
    Unbounded {
        /// Where the price is given.
        place: Place,
        /// The name the mapping defines the model under.
        name: String,
    },
    /// A role's models cannot play it.
    Role {
        /// Where in the role's entry.
        place: Place,
        /// The role.
        role: String,
        /// What is wrong with its models.
        fault: RoleFault,
    },
}

/// Why a role's models are refused.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum RoleFault {
    /// The role names no model.
    NoModel,
    /// The role names a model the mapping does not define.
    Undefined {
        /// The name as the role gives it.
        model: String,
    },
    /// The role names a chat model and a decisions model.
    BothKinds,
    /// The role names more than one decisions model.
    SeveralDecisions,
}

impl fmt::Display for RoleFault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoModel => f.write_str("it names no model"),
            Self::Undefined { model } => {
                write!(
                    f,
                    "it names {model}, which the models table does not define"
                )
            }
            Self::BothKinds => f.write_str("it names both chat models and decisions models"),
            Self::SeveralDecisions => {
                f.write_str("it names several decisions models, and a decisions role takes one")
            }
        }
    }
}

/// Why a role's decisions entry is refused.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum DecisionsFault {
    /// The entry also names a chat model.
    BothKinds,
    /// The entry names no endpoint.
    NoEndpoint,
    /// The entry's endpoint does not end in a slash.
    EndpointWithoutSlash {
        /// The endpoint as the mapping names it.
        endpoint: String,
    },
    /// The entry names no variable to take the key from.
    NoKeyVariable,
    /// The entry gives a price, which a decisions model is not given.
    Priced,
}

impl fmt::Display for DecisionsFault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BothKinds => f.write_str("it names both a model and a decisions model"),
            Self::NoEndpoint => f.write_str("a decisions model needs an endpoint"),
            Self::EndpointWithoutSlash { endpoint } => write!(
                f,
                "its endpoint {endpoint} does not end in a slash, and decisions is joined to it"
            ),
            Self::NoKeyVariable => {
                f.write_str("a decisions model needs key_env, the variable its key is in")
            }
            Self::Priced => f.write_str(
                "a decisions model is not priced; its calls are counted against the manifest's limit",
            ),
        }
    }
}

impl fmt::Display for ModelsFault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::File(fault) => fault.fmt(f),
            Self::Mapping { place, fault } => write!(f, "{place}: {fault}"),
            Self::UnknownProvider { place, name, model } => write!(
                f,
                "{place}: the model {name} names {model}, which does not name a provider as provider::model"
            ),
            Self::Decisions { place, name, fault } => {
                write!(f, "{place}: the model {name}'s entry is refused: {fault}")
            }
            Self::UnsetVariable {
                place,
                name,
                variable,
            } => write!(
                f,
                "{place}: the key for the model {name} is in {variable}, which is not set"
            ),
            Self::Client { message } => {
                write!(f, "no client for the models could be made: {message}")
            }
            Self::Unbounded { place, name } => write!(
                f,
                "{place}: the model {name} is priced above nothing and the mapping names no spending limit; give one as spend = <amount> beside the tables"
            ),
            Self::Role { place, role, fault } => {
                write!(f, "{place}: the role {role} is refused: {fault}")
            }
        }
    }
}

impl std::error::Error for ModelsFault {}

/// The model mapping at `path`, each key variable looked up in `env` and
/// each model reached at the endpoint it names or its provider's own, or the
/// first fault met reading it.
// @A mapping read into a roster with every key from a variable it names,IMPL_MODEL_MAP_READ,impl,[CREQ_MODEL_MAP_ROLE_TO_MODEL, CREQ_MODEL_MAP_REFUSES_UNREADABLE],[DEC_MODELS_IN_A_FILE_OF_THEIR_OWN, DEC_KEYS_ONLY_BY_NAMED_VARIABLE, DEC_UNKNOWN_KEYS_REFUSED, DEC_MODELS_LISTED_BY_ROLE]
pub fn read_models(
    path: &Path,
    env: impl Fn(&str) -> Option<String>,
) -> Result<ModelMap, ModelsFault> {
    let file = path.display().to_string();
    let text = read_text(path, &file).map_err(ModelsFault::File)?;
    let Mapping {
        models,
        roles,
        spend,
    } = mapping(&file, &text, &env)?;
    let targets = models
        .iter()
        .filter_map(|model| match &model.kind {
            Kind::Chat(target) => Some((model.called_as(target), target.clone())),
            Kind::Decisions { .. } => None,
        })
        .collect();
    let mut roster = Roster::new(client(targets)?);
    for model in &models {
        roster = match &model.kind {
            Kind::Chat(target) => roster.chat(&model.name, &model.called_as(target)),
            Kind::Decisions {
                model: decider,
                endpoint,
                key,
            } => roster.decisions(&model.name, decider, endpoint, key),
        };
        if let Some(price) = model.price {
            roster = roster.priced(&model.name, price);
        }
        if let Some(tokens) = model.context {
            roster = roster.holding(&model.name, tokens);
        }
        if let Some(device) = &model.device {
            roster = roster.on(&model.name, device);
        }
        if let Some(tokens) = model.ceiling {
            roster = roster.capped(&model.name, tokens);
        }
    }
    for role in &roles {
        let names: Vec<&str> = role.models.iter().map(String::as_str).collect();
        roster = roster.role(&role.name, &names);
    }
    if let Some(spend) = spend {
        roster = roster.spending_at_most(spend);
    }
    let unpriced = roles.iter().find_map(|role| {
        role.models
            .iter()
            .find(|name| {
                models
                    .iter()
                    .any(|model| &model.name == *name && model.price.is_none())
            })
            .map(|model| (role.name.clone(), model.clone()))
    });
    Ok(ModelMap { roster, unpriced })
}

/// One model as the mapping defines it: its name, what it is and where it is
/// reached, and its price, context, device and ceiling where it has them.
struct Model {
    name: String,
    kind: Kind,
    price: Option<Price>,
    context: Option<u64>,
    device: Option<String>,
    ceiling: Option<u32>,
}

/// A chat model at its target, or a decisions model at its endpoint with its
/// key.
enum Kind {
    Chat(Target),
    Decisions {
        model: String,
        endpoint: String,
        key: String,
    },
}

impl Model {
    /// The name the roster calls the chat model by: the provider's namespace
    /// and the model's name in the mapping, which the client's resolver looks
    /// its target up by.
    fn called_as(&self, target: &Target) -> String {
        format!("{}::{}", target.adapter.as_lower_str(), self.name)
    }
}

/// One role as the mapping gives it: its name and its models' names, the
/// first preferred.
struct Role {
    name: String,
    models: Vec<String>,
}

/// Where one model's calls go: the adapter, the model's name without its
/// namespace, the endpoint when the mapping names one, and the key.
#[derive(Clone)]
struct Target {
    adapter: AdapterKind,
    model: String,
    endpoint: Option<String>,
    key: String,
}

/// What a mapping gives: its models, its roles and its spending limit.
struct Mapping {
    models: Vec<Model>,
    roles: Vec<Role>,
    spend: Option<f64>,
}

/// Every model and every role the mapping `text` gives, named `file` in its
/// faults, and the spending limit it names, if any.
// @Each model named with its provider and each key variable set,IMPL_MODEL_MAP_ROLES,impl,[CREQ_MODEL_MAP_REFUSES_UNNAMESPACED, CREQ_MODEL_MAP_REFUSES_UNSET_VARIABLE, CREQ_MODEL_MAP_REFUSES_UNREADABLE, CREQ_MODEL_MAP_READS_PRICES, CREQ_MODEL_MAP_REFUSES_UNBOUNDED_PRICE],[DEC_MODELS_NAMED_WITH_THEIR_PROVIDER, DEC_KEYS_ONLY_BY_NAMED_VARIABLE, DEC_PRICES_PER_MODEL, DEC_SPEND_LIMIT_PER_RUN, DEC_MODELS_LISTED_BY_ROLE]
fn mapping(
    file: &str,
    text: &str,
    env: &impl Fn(&str) -> Option<String>,
) -> Result<Mapping, ModelsFault> {
    let mapping = |(place, fault)| ModelsFault::Mapping { place, fault };
    let toml = Toml::parse(file, text).map_err(mapping)?;
    let root = toml.root();
    let top: &[String] = &[];
    toml.only(root, top, &["models", "roles", "spend"])
        .map_err(mapping)?;
    let spend = root
        .get("spend")
        .map(|item| amount(&toml, item, &path(top, "spend"), true))
        .transpose()?;

    let under = path(top, "models");
    let table = toml
        .table(toml.needed(root, top, "models").map_err(mapping)?, &under)
        .map_err(mapping)?;
    let mut models = Vec::new();
    for (name, item) in table.iter() {
        models.push(model(&toml, env, name, &path(&under, name), item, spend)?);
    }

    let under = path(top, "roles");
    let table = toml
        .table(toml.needed(root, top, "roles").map_err(mapping)?, &under)
        .map_err(mapping)?;
    let mut roles = Vec::new();
    for (name, item) in table.iter() {
        roles.push(role(&toml, name, &path(&under, name), item, &models)?);
    }
    Ok(Mapping {
        models,
        roles,
        spend,
    })
}

/// The model `name`, whose entry `item` under `key` names it with its
/// provider or is a table, read with its price - refused where it is priced
/// above nothing and `spend` is none - or the fault at the first wrong key.
fn model(
    toml: &Toml<'_>,
    env: &impl Fn(&str) -> Option<String>,
    name: &str,
    key: &[String],
    item: &toml_edit::Item,
    spend: Option<f64>,
) -> Result<Model, ModelsFault> {
    let mapping = |(place, fault)| ModelsFault::Mapping { place, fault };
    let (model, model_key, endpoint, variable) = match item.as_str() {
        Some(_) => (item, key.to_vec(), None, None),
        None => {
            let entry = toml
                .table(item, key)
                .map_err(|(place, _)| ModelsFault::Mapping {
                    place,
                    fault: KeyFault::WrongKind {
                        key: key.to_vec(),
                        expected: "a model's name or a table",
                        found: article(item.type_name()),
                    },
                })?;
            toml.only(
                entry,
                key,
                &[
                    "model",
                    "decisions",
                    "endpoint",
                    "key_env",
                    "price",
                    "context",
                    "device",
                    "max_tokens",
                ],
            )
            .map_err(mapping)?;
            if let Some(decisions) = entry.get("decisions") {
                if let Some(price) = entry.get("price") {
                    return Err(ModelsFault::Decisions {
                        place: toml.place(price.span()),
                        name: name.to_owned(),
                        fault: DecisionsFault::Priced,
                    });
                }
                for unread in ["context", "device", "max_tokens"] {
                    if let Some(item) = entry.get(unread) {
                        return Err(ModelsFault::Mapping {
                            place: toml.place(item.span()),
                            fault: KeyFault::Unexpected {
                                key: path(key, unread),
                            },
                        });
                    }
                }
                return decider(toml, env, name, key, entry, decisions);
            }
            (
                toml.needed(entry, key, "model").map_err(mapping)?,
                path(key, "model"),
                entry.get("endpoint"),
                entry.get("key_env"),
            )
        }
    };
    let price = match item.as_table_like().and_then(|entry| entry.get("price")) {
        Some(written) => {
            let price = price(toml, written, &path(key, "price"))?;
            if !price.free() && spend.is_none() {
                return Err(ModelsFault::Unbounded {
                    place: toml.place(written.span()),
                    name: name.to_owned(),
                });
            }
            Some(price)
        }
        None => None,
    };
    let context = item
        .as_table_like()
        .and_then(|entry| entry.get("context"))
        .map(|written| context(toml, written, &path(key, "context")))
        .transpose()?;
    // @A model's device read as its name,IMPL_MODEL_MAP_DEVICE,impl,[CREQ_MODEL_MAP_READS_DEVICES],[DEC_SWITCHED_PER_DEVICE]
    let device = item
        .as_table_like()
        .and_then(|entry| entry.get("device"))
        .map(|written| {
            toml.string(written, &path(key, "device"))
                .map(str::to_owned)
        })
        .transpose()
        .map_err(mapping)?;
    let ceiling = item
        .as_table_like()
        .and_then(|entry| entry.get("max_tokens"))
        .map(|written| ceiling(toml, written, &path(key, "max_tokens")))
        .transpose()?;

    let written = toml.string(model, &model_key).map_err(mapping)?;
    let (adapter, model_name) = provider(written).ok_or_else(|| ModelsFault::UnknownProvider {
        place: toml.place(model.span()),
        name: name.to_owned(),
        model: written.to_owned(),
    })?;
    let endpoint = endpoint
        .map(|item| toml.string(item, &path(key, "endpoint")).map(str::to_owned))
        .transpose()
        .map_err(mapping)?;
    let key_value = match variable {
        None => String::new(),
        Some(item) => {
            let variable = toml.string(item, &path(key, "key_env")).map_err(mapping)?;
            env(variable).ok_or_else(|| ModelsFault::UnsetVariable {
                place: toml.place(item.span()),
                name: name.to_owned(),
                variable: variable.to_owned(),
            })?
        }
    };

    Ok(Model {
        name: name.to_owned(),
        kind: Kind::Chat(Target {
            adapter,
            model: model_name.to_owned(),
            endpoint,
            key: key_value,
        }),
        price,
        context,
        device,
        ceiling,
    })
}

/// The ceiling `item`, under `key`, gives: a whole number of tokens from 1 to
/// the most a request can name - or the fault naming what it is instead.
// @A model's ceiling read as its tokens,IMPL_MODEL_MAP_CEILING,impl,[CREQ_MODEL_MAP_READS_CEILINGS],[DEC_CEILING_ON_THE_MODEL]
fn ceiling(toml: &Toml<'_>, item: &toml_edit::Item, key: &[String]) -> Result<u32, ModelsFault> {
    match item.as_integer().map(u32::try_from) {
        Some(Ok(tokens)) if tokens > 0 => Ok(tokens),
        _ => Err(ModelsFault::Mapping {
            place: toml.place(item.span()),
            fault: KeyFault::WrongKind {
                key: key.to_vec(),
                expected: "a whole number of tokens from 1 to 4294967295",
                found: item.to_string().trim().to_owned(),
            },
        }),
    }
}

/// The context `item`, under `key`, gives: a whole number of tokens above 0 -
/// or the fault naming what it is instead.
// @A model's context read as its tokens,IMPL_MODEL_MAP_CONTEXT,impl,[CREQ_MODEL_MAP_READS_CONTEXTS],[DEC_FIRST_MODEL_NOT_KNOWN_TOO_SMALL]
fn context(toml: &Toml<'_>, item: &toml_edit::Item, key: &[String]) -> Result<u64, ModelsFault> {
    match item.as_integer() {
        Some(tokens) if tokens > 0 => Ok(tokens as u64),
        _ => Err(ModelsFault::Mapping {
            place: toml.place(item.span()),
            fault: KeyFault::WrongKind {
                key: key.to_vec(),
                expected: "a whole number of tokens above 0",
                found: item.to_string().trim().to_owned(),
            },
        }),
    }
}

/// The role `name`, whose entry `item` under `key` names its models in order:
/// each defined among `models`, all of one kind and one alone for decisions -
/// or the fault at the entry, or at the name at fault.
// @A role's models named in order and each defined,IMPL_MODEL_MAP_ROLE_MODELS,impl,[CREQ_MODEL_MAP_REFUSES_BAD_ROLE],[DEC_MODELS_LISTED_BY_ROLE]
fn role(
    toml: &Toml<'_>,
    name: &str,
    key: &[String],
    item: &toml_edit::Item,
    models: &[Model],
) -> Result<Role, ModelsFault> {
    let refused = |span, fault| ModelsFault::Role {
        place: toml.place(span),
        role: name.to_owned(),
        fault,
    };
    let wrong = |span, found| ModelsFault::Mapping {
        place: toml.place(span),
        fault: KeyFault::WrongKind {
            key: key.to_vec(),
            expected: "an array of model names",
            found,
        },
    };
    let array = item
        .as_array()
        .ok_or_else(|| wrong(item.span(), article(item.type_name())))?;
    if array.is_empty() {
        return Err(refused(item.span(), RoleFault::NoModel));
    }
    let mut named = Vec::new();
    let mut deciding = 0;
    for value in array.iter() {
        let Some(model) = value.as_str() else {
            let found = format!("an array holding {}", article(value.type_name()));
            return Err(wrong(value.span(), found));
        };
        let Some(defined) = models.iter().find(|defined| defined.name == model) else {
            let fault = RoleFault::Undefined {
                model: model.to_owned(),
            };
            return Err(refused(value.span(), fault));
        };
        if matches!(defined.kind, Kind::Decisions { .. }) {
            deciding += 1;
        }
        named.push(model.to_owned());
    }
    if deciding > 0 && deciding < named.len() {
        return Err(refused(item.span(), RoleFault::BothKinds));
    }
    if deciding > 1 {
        return Err(refused(item.span(), RoleFault::SeveralDecisions));
    }
    Ok(Role {
        name: name.to_owned(),
        models: named,
    })
}

/// The price `item`, under `key`, gives: a table of `input` and `output`, each
/// an amount for a million tokens from 0 - or the fault at the first wrong key.
fn price(toml: &Toml<'_>, item: &toml_edit::Item, key: &[String]) -> Result<Price, ModelsFault> {
    let mapping = |(place, fault)| ModelsFault::Mapping { place, fault };
    let table = toml.table(item, key).map_err(mapping)?;
    toml.only(table, key, &["input", "output"])
        .map_err(mapping)?;
    let each = |name: &str| {
        let item = toml.needed(table, key, name).map_err(mapping)?;
        amount(toml, item, &path(key, name), false)
    };
    Ok(Price {
        input: each("input")?,
        output: each("output")?,
    })
}

/// `item`, under `key`, read as an amount: a finite number from 0, or above 0
/// when `positive` - or the fault naming what it is instead.
fn amount(
    toml: &Toml<'_>,
    item: &toml_edit::Item,
    key: &[String],
    positive: bool,
) -> Result<f64, ModelsFault> {
    let number = item
        .as_float()
        .or_else(|| item.as_integer().map(|whole| whole as f64));
    match number {
        Some(number) if number.is_finite() && (number > 0.0 || !positive && number == 0.0) => {
            Ok(number)
        }
        _ => Err(ModelsFault::Mapping {
            place: toml.place(item.span()),
            fault: KeyFault::WrongKind {
                key: key.to_vec(),
                expected: if positive {
                    "a number above 0"
                } else {
                    "a number from 0"
                },
                found: item.to_string().trim().to_owned(),
            },
        }),
    }
}

/// The model `name`, whose entry `entry` under `key` names the decisions
/// model `decisions`: read with its endpoint and the key from the variable it
/// names, or refused at the entry.
// @A decisions entry read whole or refused at the entry,IMPL_MODEL_MAP_DECISIONS,impl,[CREQ_MODEL_MAP_READS_DECISIONS, CREQ_MODEL_MAP_REFUSES_BAD_DECISIONS_ENTRY, CREQ_MODEL_MAP_REFUSES_UNSET_VARIABLE],[DEC_MODELS_LISTED_BY_ROLE, DEC_KEYS_ONLY_BY_NAMED_VARIABLE]
fn decider(
    toml: &Toml<'_>,
    env: &impl Fn(&str) -> Option<String>,
    name: &str,
    key: &[String],
    entry: &dyn toml_edit::TableLike,
    decisions: &toml_edit::Item,
) -> Result<Model, ModelsFault> {
    let mapping = |(place, fault)| ModelsFault::Mapping { place, fault };
    let refused = |item: &toml_edit::Item, fault| ModelsFault::Decisions {
        place: toml.place(item.span()),
        name: name.to_owned(),
        fault,
    };
    let model = toml
        .string(decisions, &path(key, "decisions"))
        .map_err(mapping)?;
    if entry.get("model").is_some() {
        return Err(refused(decisions, DecisionsFault::BothKinds));
    }
    let Some(endpoint_item) = entry.get("endpoint") else {
        return Err(refused(decisions, DecisionsFault::NoEndpoint));
    };
    let endpoint = toml
        .string(endpoint_item, &path(key, "endpoint"))
        .map_err(mapping)?;
    if !endpoint.ends_with('/') {
        return Err(refused(
            endpoint_item,
            DecisionsFault::EndpointWithoutSlash {
                endpoint: endpoint.to_owned(),
            },
        ));
    }
    let Some(variable_item) = entry.get("key_env") else {
        return Err(refused(decisions, DecisionsFault::NoKeyVariable));
    };
    let variable = toml
        .string(variable_item, &path(key, "key_env"))
        .map_err(mapping)?;
    let key_value = env(variable).ok_or_else(|| ModelsFault::UnsetVariable {
        place: toml.place(variable_item.span()),
        name: name.to_owned(),
        variable: variable.to_owned(),
    })?;
    Ok(Model {
        name: name.to_owned(),
        kind: Kind::Decisions {
            model: model.to_owned(),
            endpoint: endpoint.to_owned(),
            key: key_value,
        },
        price: None,
        context: None,
        device: None,
        ceiling: None,
    })
}

/// The adapter a model named `provider::model` goes through, and the model's
/// name without the namespace, or `None` when the namespace names none of
/// genai's adapters or no name follows it.
fn provider(written: &str) -> Option<(AdapterKind, &str)> {
    let (namespace, model) = written.split_once("::")?;
    let adapter = AdapterKind::from_lower_str(namespace)?;
    (!model.is_empty()).then_some((adapter, model))
}

/// A client that sends each model called as one of `targets` to its target,
/// with its key, and every other as genai would.
// @Each role's calls resolved to its target and nothing else,TRACE_MODEL_MAP_RESOLVER,trace,[],[DEC_KEYS_ONLY_BY_NAMED_VARIABLE, DEC_CONNECTION_FOR_EACH_REQUEST]
fn client(targets: HashMap<String, Target>) -> Result<Client, ModelsFault> {
    let resolver = ServiceTargetResolver::from_resolver_fn(
        move |service: ServiceTarget| -> Result<ServiceTarget, genai::resolver::Error> {
            let Some(target) = targets.get(&service.model.model_name.to_string()) else {
                return Ok(service);
            };
            Ok(ServiceTarget {
                endpoint: target
                    .endpoint
                    .clone()
                    .map_or(service.endpoint, Endpoint::from_owned),
                auth: AuthData::from_single(target.key.clone()),
                model: ModelIden::new(target.adapter, target.model.clone()),
            })
        },
    );
    let failed = |message: String| ModelsFault::Client { message };
    let web = agconflo_lua::web_client().map_err(|error| failed(error.to_string()))?;
    Client::builder()
        .with_reqwest(web)
        .with_service_target_resolver(resolver)
        .build()
        .map_err(|error| failed(error.to_string()))
}

// --- tests -------------------------------------------------------------------
// Bare functions named after their test cases.

#[cfg(test)]
use crate::testing::{Request, Scratch, Stub, without_keys};
#[cfg(test)]
use agconflo_core::{
    Arguments, IdSource, RunEnding, TypeCatalogue, WorkflowDefinition, read_node_types,
    read_workflow,
};
#[cfg(test)]
use agconflo_lua::{Behaviours, Limits, ModelFailure, Outcome, ScriptFailure, run_scripted};

/// A workflow of one node whose script asks each of `roles` in turn and
/// composes their answers, joined by `|`.
#[cfg(test)]
fn asking(roles: &[&str]) -> (WorkflowDefinition, Behaviours) {
    let types = read_node_types("types.toml", "[types.ask]\noutput = \"note\"\n").expect("types");
    let catalogue = TypeCatalogue::gather([types]).expect("declared once");
    let (definition, _) = read_workflow(
        "flow.toml",
        "name = \"asking\"\noutput = \"asked\"\n\n[instances.asked]\nnode_type = \"ask\"\n",
        &catalogue,
    )
    .expect("the workflow");
    let calls: String = roles
        .iter()
        .map(|role| format!("answers[#answers + 1] = host.complete('{role}', prompt)\n"))
        .collect();
    let script = format!(
        "local given, host = ...\nlocal prompt = host.text('note', 'hi')\nlocal answers = {{}}\n{calls}return host.compose(host.output, answers, '|')\n"
    );
    (
        definition,
        Behaviours::new().define("ask", "ask.lua", &script),
    )
}

/// What the asking workflow completes with through `map`, or a panic naming
/// how it ended instead.
#[cfg(test)]
fn asked(map: &ModelMap, roles: &[&str]) -> String {
    let (definition, behaviours) = asking(roles);
    let limits = Limits {
        model_calls: roles.len() as u32,
        ..Limits::default()
    };
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("a runtime");
    let outcome = runtime.block_on(run_scripted(
        &definition,
        &behaviours,
        map.roster(),
        Arguments::new(),
        &mut IdSource::new(),
        3,
        limits,
        |_| {},
    ));
    match outcome {
        Ok(Outcome::Ended(RunEnding::Completed(result))) => result.render().into_owned(),
        other => panic!("expected the run to complete, got {other:?}"),
    }
}

/// An environment holding exactly `pairs`.
#[cfg(test)]
fn env(pairs: &[(&str, &str)]) -> impl Fn(&str) -> Option<String> {
    let pairs: Vec<(String, String)> = pairs
        .iter()
        .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
        .collect();
    move |name| {
        pairs
            .iter()
            .find(|(k, _)| k == name)
            .map(|(_, v)| v.clone())
    }
}

/// A request as the stub records it.
#[cfg(test)]
fn sent(path: &str, model: &str, authorization: Option<usize>, api_key: Option<usize>) -> Request {
    Request {
        path: path.to_owned(),
        model: model.to_owned(),
        authorization,
        api_key,
    }
}

/// The mapping `text` written and read with nothing in its environment.
#[cfg(test)]
fn mapped(scratch: &Scratch, text: &str) -> Result<ModelMap, ModelsFault> {
    read_models(&scratch.write("models.toml", text), env(&[]))
}

/// A mapping defining the models `entries` gives, one `name = model` a line,
/// and mapping a role of each name to its model alone.
#[cfg(test)]
fn each_its_own(entries: &str) -> String {
    let roles: String = entries
        .lines()
        .filter_map(|line| line.split_once(" = "))
        .map(|(name, _)| format!("{name} = [\"{name}\"]\n"))
        .collect();
    format!("[models]\n{entries}[roles]\n{roles}")
}

#[cfg(test)]
#[test]
fn roles_reach_their_models() {
    let first = Stub::answering("one");
    let second = Stub::answering("two");
    let scratch = Scratch::new("roles_reach_their_models");
    let mapping = scratch.write(
        "models.toml",
        format!(
            "{}both = [\"third\", \"first\"]\n",
            each_its_own(&format!(
                "first = {{ model = \"openai::alpha\", endpoint = \"{}\", key_env = \"FIRST_KEY\" }}\nsecond = {{ model = \"anthropic::beta\", endpoint = \"{}\" }}\nthird = {{ model = \"openai::gamma\", endpoint = \"{}\", key_env = \"THIRD_KEY\" }}\n",
                first.base, second.base, second.base
            ))
        ),
    );

    let map = read_models(
        &mapping,
        env(&[("FIRST_KEY", "k1"), ("THIRD_KEY", "three")]),
    )
    .expect("the mapping reads");

    assert_eq!(
        asked(&map, &["first", "second", "third", "both"]),
        "one|two|two|two"
    );
    assert_eq!(
        first.requests(),
        [sent("/v1/chat/completions", "alpha", Some(2), None)]
    );
    assert_eq!(
        second.requests(),
        [
            sent("/v1/messages", "beta", None, Some(0)),
            sent("/v1/chat/completions", "gamma", Some(5), None),
            sent("/v1/chat/completions", "gamma", Some(5), None),
        ]
    );
}

#[cfg(test)]
#[test]
fn default_key_never_sent() {
    if std::env::var_os("AGCONFLO_RUNNER_TEST_CHILD").is_none() {
        let child = without_keys(&mut std::process::Command::new(
            std::env::current_exe().expect("the test binary"),
        ))
        .args([
            "--exact",
            "model_map::default_key_never_sent",
            "--nocapture",
        ])
        .env("AGCONFLO_RUNNER_TEST_CHILD", "1")
        .env("ANTHROPIC_API_KEY", "planted-anthropic-key")
        .env("OPENAI_API_KEY", "planted-openai-key-of-another-length")
        .output()
        .expect("the child ran");
        let out = String::from_utf8_lossy(&child.stdout);
        assert!(child.status.success(), "{out}");
        assert!(out.contains("1 passed"), "the child ran no test: {out}");
        return;
    }

    let stub = Stub::answering("a");
    let scratch = Scratch::new("default_key_never_sent");
    let map = mapped(
        &scratch,
        &each_its_own(&format!(
            "writing = {{ model = \"anthropic::claude-probe\", endpoint = \"{0}\" }}\nasking = {{ model = \"openai::gpt-probe\", endpoint = \"{0}\" }}\n",
            stub.base
        )),
    )
    .expect("the mapping reads");

    asked(&map, &["writing", "asking"]);

    assert_eq!(
        stub.requests(),
        [
            sent("/v1/messages", "claude-probe", None, Some(0)),
            sent("/v1/chat/completions", "gpt-probe", Some(0), None),
        ]
    );
}

#[cfg(test)]
#[test]
fn unnamespaced_refused() {
    let scratch = Scratch::new("unnamespaced_refused");
    for model in [
        "claude-sonnet",
        "gpt-probe",
        "cluade-probe",
        "opnai::probe",
        "::probe",
        "openai::",
    ] {
        match mapped(&scratch, &each_its_own(&format!("writing = \"{model}\"\n"))) {
            Err(ModelsFault::UnknownProvider {
                place,
                name,
                model: named,
            }) => {
                assert_eq!((place.line, place.column), (2, 11));
                assert_eq!(name, "writing");
                assert_eq!(named, model);
            }
            other => panic!("expected {model} refused, got {other:?}"),
        }
    }

    mapped(
        &scratch,
        &each_its_own("writing = \"anthropic::claude-sonnet\"\n"),
    )
    .expect("a model with its provider reads");

    match mapped(
        &scratch,
        &each_its_own("first = \"openai::alpha\"\nlast = \"cluade-probe\"\n"),
    ) {
        Err(ModelsFault::UnknownProvider { name, .. }) => assert_eq!(name, "last"),
        other => panic!("expected the last model refused, got {other:?}"),
    }
}

#[cfg(test)]
#[test]
fn unset_variable_refused() {
    let stub = Stub::answering("a");
    let scratch = Scratch::new("unset_variable_refused");
    let text = each_its_own(&format!(
        "asking = {{ model = \"openai::alpha\", endpoint = \"{}\", key_env = \"NOT_SET_KEY\" }}\n",
        stub.base
    ));
    let mapping = scratch.write("models.toml", &text);
    let column = text
        .lines()
        .nth(1)
        .expect("the role")
        .find("\"NOT_SET_KEY\"")
        .expect("the variable")
        + 1;

    match read_models(&mapping, env(&[])) {
        Err(ModelsFault::UnsetVariable {
            place,
            name,
            variable,
        }) => {
            assert_eq!((place.line, place.column), (2, column));
            assert_eq!(name, "asking");
            assert_eq!(variable, "NOT_SET_KEY");
        }
        other => panic!("expected the variable refused, got {other:?}"),
    }
    assert_eq!(stub.requests(), []);

    let map = read_models(&mapping, env(&[("NOT_SET_KEY", "")])).expect("an empty variable is set");
    asked(&map, &["asking"]);
    assert_eq!(
        stub.requests(),
        [sent("/v1/chat/completions", "alpha", Some(0), None)]
    );
}

#[cfg(test)]
#[test]
fn unreadable_refused() {
    let scratch = Scratch::new("unreadable_refused");
    let key = |names: &[&str]| names.iter().map(|n| (*n).to_owned()).collect::<Vec<_>>();
    let refused = |text: &str| match mapped(&scratch, text) {
        Err(ModelsFault::Mapping { place, fault }) => {
            assert_eq!(
                place.file,
                scratch.path("models.toml").display().to_string()
            );
            ((place.line, place.column), fault)
        }
        other => panic!("expected {text:?} refused, got {other:?}"),
    };

    let (at, fault) = refused("[roles\n");
    assert_eq!(at.0, 1);
    assert!(matches!(fault, KeyFault::Syntax { .. }), "{fault:?}");

    assert_eq!(
        refused(""),
        (
            (1, 1),
            KeyFault::Missing {
                key: key(&["models"])
            }
        )
    );
    assert_eq!(
        refused("[models]\n"),
        (
            (1, 1),
            KeyFault::Missing {
                key: key(&["roles"])
            }
        )
    );
    assert_eq!(
        refused("timeout = 5\n[models]\n[roles]\n"),
        (
            (1, 1),
            KeyFault::Unexpected {
                key: key(&["timeout"])
            }
        )
    );
    let model = "asking = { model = \"openai::a\", key_evn = \"X\" }";
    let column = model.find("key_evn").expect("the key") + 1;
    assert_eq!(
        refused(&each_its_own(&format!("{model}\n"))),
        (
            (2, column),
            KeyFault::Unexpected {
                key: key(&["models", "asking", "key_evn"])
            }
        )
    );
    for (value, found) in [("5", "an integer"), ("[\"openai::a\"]", "an array")] {
        let (at, fault) = refused(&each_its_own(&format!("asking = {value}\n")));
        assert_eq!(at, (2, 10));
        assert_eq!(
            fault,
            KeyFault::WrongKind {
                key: key(&["models", "asking"]),
                expected: "a model's name or a table",
                found: found.to_owned(),
            }
        );
    }
    for (value, at, found) in [
        ("\"m\"", 10, "a string"),
        ("{ m = 1 }", 10, "an inline table"),
        ("[\"m\", 5]", 16, "an array holding an integer"),
    ] {
        let text = format!("[models]\nm = \"openai::a\"\n[roles]\nasking = {value}\n");
        assert_eq!(
            refused(&text),
            (
                (4, at),
                KeyFault::WrongKind {
                    key: key(&["roles", "asking"]),
                    expected: "an array of model names",
                    found: found.to_owned(),
                }
            ),
            "{value}"
        );
    }

    let absent = scratch.path("absent.toml");
    assert!(matches!(
        read_models(&absent, env(&[])),
        Err(ModelsFault::File(FileFault::Unreadable { file, .. })) if file == absent.display().to_string()
    ));
}

/// What a one-node workflow completes with through `map`, its script `script`,
/// under a limit of `calls` model calls - or a panic naming how it ended.
#[cfg(test)]
fn scripted(map: &ModelMap, script: &str, calls: u32) -> String {
    let types = read_node_types("types.toml", "[types.ask]\noutput = \"note\"\n").expect("types");
    let catalogue = TypeCatalogue::gather([types]).expect("declared once");
    let (definition, _) = read_workflow(
        "flow.toml",
        "name = \"asking\"\noutput = \"asked\"\n\n[instances.asked]\nnode_type = \"ask\"\n",
        &catalogue,
    )
    .expect("the workflow");
    let behaviours = Behaviours::new().define("ask", "ask.lua", script);
    let limits = Limits {
        model_calls: calls,
        ..Limits::default()
    };
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("a runtime");
    match runtime.block_on(run_scripted(
        &definition,
        &behaviours,
        map.roster(),
        Arguments::new(),
        &mut IdSource::new(),
        3,
        limits,
        |_| {},
    )) {
        Ok(Outcome::Ended(RunEnding::Completed(result))) => result.render().into_owned(),
        other => panic!("expected the run to complete, got {other:?}"),
    }
}

#[cfg(test)]
#[test]
fn decisions_reach_their_model() {
    let chat = Stub::answering("chatted");
    let decider = Stub::answering(r#"{"verdict":{"choice":"accept","confidence":1}}"#);
    let scratch = Scratch::new("decisions_reach_their_model");
    let mapping = scratch.write(
        "models.toml",
        format!(
            "[models]\nalpha = {{ model = \"openai::alpha\", endpoint = \"{}\", key_env = \"CHAT_KEY\" }}\njev = {{ decisions = \"~typesafe/jev-latest\", endpoint = \"{}\", key_env = \"ROUTE_KEY\" }}\n[roles]\nasking = [\"alpha\"]\nrouting = [\"jev\"]\n",
            chat.base, decider.base
        ),
    );
    let map = read_models(
        &mapping,
        env(&[("CHAT_KEY", "k1"), ("ROUTE_KEY", "route-key")]),
    )
    .expect("the mapping reads");

    let script = "local given, host = ...\nlocal said = host.complete('asking', host.text('note', 'q'))\nlocal answer, chosen = host.decide('routing', host.text('note', 's'), { verdict = { instructions = 'i', options = { accept = 'a', revise = 'r' } } }, 'decision')\nreturn host.text(host.output, said:render() .. ' ' .. chosen.verdict.choice)";
    assert_eq!(scripted(&map, script, 2), "chatted accept");
    assert_eq!(
        chat.requests(),
        [sent("/v1/chat/completions", "alpha", Some(2), None)]
    );
    assert_eq!(
        decider.requests(),
        [sent("/v1/decisions", "~typesafe/jev-latest", Some(9), None)]
    );
}

#[cfg(test)]
#[test]
fn bad_decisions_entry_refused() {
    let scratch = Scratch::new("bad_decisions_entry_refused");
    let refused = |entry: &str| {
        let text = each_its_own(&format!("routing = {{ {entry} }}\n"));
        match read_models(&scratch.write("models.toml", &text), env(&[("K", "k")])) {
            Err(ModelsFault::Decisions { place, name, fault }) => {
                assert_eq!(place.line, 2, "{entry}");
                assert_eq!(name, "routing");
                fault
            }
            other => panic!("expected {entry} refused, got {other:?}"),
        }
    };

    assert_eq!(
        refused(
            "model = \"openai::a\", decisions = \"~d\", endpoint = \"http://x/\", key_env = \"K\""
        ),
        DecisionsFault::BothKinds
    );
    assert_eq!(
        refused("decisions = \"~d\", endpoint = \"http://x/\""),
        DecisionsFault::NoKeyVariable
    );
    assert_eq!(
        refused("decisions = \"~d\", key_env = \"K\""),
        DecisionsFault::NoEndpoint
    );
    assert_eq!(
        refused("decisions = \"~d\", endpoint = \"http://x/api/alpha\", key_env = \"K\""),
        DecisionsFault::EndpointWithoutSlash {
            endpoint: "http://x/api/alpha".to_owned()
        }
    );

    read_models(
        &scratch.write(
            "models.toml",
            each_its_own(
                "routing = { decisions = \"~d\", endpoint = \"http://x/\", key_env = \"K\" }\n",
            ),
        ),
        env(&[("K", "k")]),
    )
    .expect("a whole entry reads");
}

#[cfg(test)]
#[test]
fn unpriced_role_named() {
    let scratch = Scratch::new("unpriced_role_named");
    let free = "local = { model = \"openai::q\", price = { input = 0, output = 0 } }\n";
    let paid = "paid = { model = \"openai::g\", price = { input = 2.5, output = 10 } }\n";
    let priced = mapped(
        &scratch,
        &format!("spend = 5\n{}", each_its_own(&format!("{free}{paid}"))),
    )
    .expect("reads");
    assert_eq!(priced.unpriced(), None);

    let mixed = format!(
        "spend = 5\n{}",
        each_its_own(&format!(
            "{free}plain = \"openai::m\"\n{paid}late = \"openai::n\"\n"
        ))
    );
    assert_eq!(
        mapped(&scratch, &mixed).expect("reads").unpriced(),
        Some(("plain", "plain"))
    );

    let listed = format!(
        "spend = 5\n[models]\n{free}{paid}plain = \"openai::m\"\n[roles]\npriced = [\"local\", \"paid\"]\nfalling = [\"paid\", \"plain\"]\n"
    );
    assert_eq!(
        mapped(&scratch, &listed).expect("reads").unpriced(),
        Some(("falling", "plain"))
    );

    let deciding = read_models(
        &scratch.write(
            "models.toml",
            each_its_own(&format!(
                "{free}routing = {{ decisions = \"~d\", endpoint = \"http://x/\", key_env = \"K\" }}\n"
            )),
        ),
        env(&[("K", "k")]),
    )
    .expect("reads");
    assert_eq!(deciding.unpriced(), Some(("routing", "routing")));

    let unused = format!("[models]\n{free}plain = \"openai::m\"\n[roles]\nasking = [\"local\"]\n");
    assert_eq!(mapped(&scratch, &unused).expect("reads").unpriced(), None);

    assert_eq!(ModelMap::none().expect("no roles").unpriced(), None);
}

#[cfg(test)]
#[test]
fn prices_read() {
    let scratch = Scratch::new("prices_read");
    let map = mapped(
        &scratch,
        &format!(
            "spend = 5\n\n{}",
            each_its_own(
                "plain = \"openai::m\"\nlocal = { model = \"openai::q\", price = { input = 0, output = 0 } }\npaid = { model = \"openai::g\", price = { input = 2.5, output = 10 } }\n"
            )
        ),
    )
    .expect("the mapping reads");
    let roster = map.roster();
    assert_eq!(roster.price("plain"), None);
    assert_eq!(
        roster.price("local"),
        Some(Price {
            input: 0.0,
            output: 0.0
        })
    );
    assert_eq!(
        roster.price("paid"),
        Some(Price {
            input: 2.5,
            output: 10.0
        })
    );
    assert!(!roster.spent_up());
    roster.spend(5.0);
    assert!(roster.spent_up());

    let free_alone = mapped(
        &scratch,
        &each_its_own("local = { model = \"openai::q\", price = { input = 0, output = 0 } }\n"),
    )
    .expect("a free model needs no spending limit");
    free_alone.roster().spend(1e9);
    assert!(!free_alone.roster().spent_up());
}

#[cfg(test)]
#[test]
fn unbounded_price_refused() {
    let scratch = Scratch::new("unbounded_price_refused");
    match mapped(
        &scratch,
        &each_its_own("paid = { model = \"openai::g\", price = { input = 0, output = 0.5 } }\n"),
    ) {
        Err(ModelsFault::Unbounded { place, name }) => {
            assert_eq!((place.line, name.as_str()), (2, "paid"));
        }
        other => panic!("expected the paid model refused, got {other:?}"),
    }
    let one = |spend: &str, model: &str| format!("{spend}\n{}", each_its_own(model));
    for (text, key) in [
        (one("spend = 0", "r = \"openai::m\"\n"), vec!["spend"]),
        (one("spend = -1", "r = \"openai::m\"\n"), vec!["spend"]),
        (one("spend = \"5\"", "r = \"openai::m\"\n"), vec!["spend"]),
        (
            one(
                "spend = 1",
                "r = { model = \"openai::m\", price = { input = -1, output = 0 } }\n",
            ),
            vec!["models", "r", "price", "input"],
        ),
        (
            one(
                "spend = 1",
                "r = { model = \"openai::m\", price = { input = 1 } }\n",
            ),
            vec!["models", "r", "price", "output"],
        ),
        (
            one(
                "spend = 1",
                "r = { model = \"openai::m\", price = { input = 1, output = 1, cached = 1 } }\n",
            ),
            vec!["models", "r", "price", "cached"],
        ),
    ] {
        let fault = mapped(&scratch, &text).expect_err(&text);
        let named = match &fault {
            ModelsFault::Mapping {
                fault:
                    KeyFault::WrongKind { key, .. }
                    | KeyFault::Missing { key }
                    | KeyFault::Unexpected { key },
                ..
            } => key.clone(),
            other => panic!("expected {text:?} refused at a key, got {other:?}"),
        };
        assert_eq!(named, key, "{text}");
    }
    match mapped(
        &scratch,
        &one(
            "spend = 1",
            "d = { decisions = \"x\", endpoint = \"http://e/\", key_env = \"K\", price = { input = 1, output = 1 } }\n",
        ),
    ) {
        Err(ModelsFault::Decisions {
            fault: DecisionsFault::Priced,
            ..
        }) => {}
        other => panic!("expected a priced decisions model refused, got {other:?}"),
    }
}

#[cfg(test)]
#[test]
fn bad_role_refused() {
    let scratch = Scratch::new("bad_role_refused");
    let models = "[models]\nchat = \"openai::m\"\nother = \"openai::n\"\njev = { decisions = \"~d\", endpoint = \"http://x/\", key_env = \"K\" }\nveto = { decisions = \"~v\", endpoint = \"http://x/\", key_env = \"K\" }\n[roles]\n";
    let refused = |role: &str| {
        let text = format!("{models}asking = {role}\n");
        match read_models(&scratch.write("models.toml", &text), env(&[("K", "k")])) {
            Err(ModelsFault::Role {
                place,
                role: named,
                fault,
            }) => {
                assert_eq!(place.line, 7, "{role}");
                assert_eq!(named, "asking");
                (place.column, fault)
            }
            other => panic!("expected {role} refused, got {other:?}"),
        }
    };

    assert_eq!(refused("[]"), (10, RoleFault::NoModel));
    assert_eq!(
        refused("[\"chat\", \"absent\"]"),
        (
            19,
            RoleFault::Undefined {
                model: "absent".to_owned()
            }
        )
    );
    assert_eq!(refused("[\"chat\", \"jev\"]"), (10, RoleFault::BothKinds));
    assert_eq!(
        refused("[\"jev\", \"veto\"]"),
        (10, RoleFault::SeveralDecisions)
    );

    let fault = mapped(
        &scratch,
        "[models]\nm = \"openai::m\"\n[roles]\nasking = [\"n\"]\n",
    )
    .expect_err("an undefined model is refused");
    assert_eq!(
        fault.to_string(),
        format!(
            "{}:4:11: the role asking is refused: it names n, which the models table does not define",
            scratch.path("models.toml").display()
        )
    );

    let map = read_models(
        &scratch.write(
            "models.toml",
            format!("{models}asking = [\"other\", \"chat\"]\nrouting = [\"jev\"]\n"),
        ),
        env(&[("K", "k")]),
    )
    .expect("roles of one kind read");
    assert_eq!(map.roster().first("asking"), Some("other"));
    assert_eq!(map.roster().first("routing"), Some("jev"));
    assert_eq!(map.roster().first("absent"), None);
}

#[cfg(test)]
#[test]
fn contexts_read() {
    let scratch = Scratch::new("contexts_read");
    let map = mapped(
        &scratch,
        "[models]\nsteps = { model = \"openai::s\", context = 65536 }\nlong = { model = \"openai::l\", context = 409600 }\nopen = \"openai::o\"\n[roles]\nworker = [\"steps\", \"long\", \"open\"]\n",
    )
    .expect("the mapping reads");
    let roster = map.roster();
    assert_eq!(
        [
            roster.context("steps"),
            roster.context("long"),
            roster.context("open")
        ],
        [Some(65_536), Some(409_600), None]
    );

    for (value, found) in [
        ("0", "0"),
        ("-1", "-1"),
        ("1.5", "1.5"),
        ("\"64k\"", "\"64k\""),
    ] {
        let text = format!(
            "[models]\nsteps = {{ model = \"openai::s\", context = {value} }}\n[roles]\nworker = [\"steps\"]\n"
        );
        match mapped(&scratch, &text) {
            Err(ModelsFault::Mapping {
                place,
                fault:
                    KeyFault::WrongKind {
                        key, found: got, ..
                    },
            }) => {
                assert_eq!(place.line, 2, "{value}");
                assert_eq!(key, ["models", "steps", "context"], "{value}");
                assert_eq!(got, found, "{value}");
            }
            other => panic!("expected the context {value} refused, got {other:?}"),
        }
    }

    let deciding = "[models]\njev = { decisions = \"~d\", endpoint = \"http://x/\", key_env = \"K\", context = 5 }\n[roles]\nrouting = [\"jev\"]\n";
    match read_models(&scratch.write("models.toml", deciding), env(&[("K", "k")])) {
        Err(ModelsFault::Mapping {
            fault: KeyFault::Unexpected { key },
            ..
        }) => assert_eq!(key, ["models", "jev", "context"]),
        other => panic!("expected a decisions model's context refused, got {other:?}"),
    }
}

/// The one workflow's own mapping, read with its one endpoint replaced by
/// `stub`'s; a panic where the mapping names no such endpoint.
#[cfg(test)]
fn workflow_mapping(scratch: &Scratch, stub: &Stub) -> ModelMap {
    let own = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../workflows/agconflo-workflow/models.toml"),
    )
    .expect("the workflow's mapping");
    let pointed = own.replace("http://127.0.0.1:9932/v1/", &stub.base);
    assert_ne!(
        pointed, own,
        "the mapping names the local server's endpoint"
    );
    mapped(scratch, &pointed).expect("the workflow's mapping reads")
}

/// A stub answering first with a call to `lookup`, then with "done", each
/// answer saying it took `input` tokens of request.
#[cfg(test)]
fn looking_up_at(input: u64) -> Stub {
    let call = (
        "call_1".to_owned(),
        "lookup".to_owned(),
        "{\"query\": \"w\"}".to_owned(),
    );
    Stub::replying_using(
        vec![(String::new(), vec![call]), ("done".to_owned(), Vec::new())],
        input,
        0,
    )
}

/// How a run of one step asking the role `worker` of `map`, its model given
/// `lookup` to call, ends; a panic where it does not end.
#[cfg(test)]
fn worker_looked_up(map: &ModelMap) -> RunEnding<ScriptFailure> {
    let types = read_node_types(
        "types.toml",
        "[types.ask]\noutput = \"note\"\n\n[types.lookup]\ndescription = \"Looks a word up.\"\nrequired = { query = \"note\" }\noutput = \"note\"\n",
    )
    .expect("types");
    let catalogue = TypeCatalogue::gather([types]).expect("declared once");
    let (definition, _) = read_workflow(
        "flow.toml",
        "name = \"looking\"\noutput = \"asker\"\n\n[instances.asker]\nnode_type = \"ask\"\ncalls = [\"lookup\"]\n",
        &catalogue,
    )
    .expect("the workflow");
    let behaviours = Behaviours::new()
        .define(
            "ask",
            "ask.lua",
            "local given, host = ...\nlocal answer = host.complete('worker', host.text('note', 'q'))\nreturn host.compose(host.output, {answer}, '')",
        )
        .define(
            "lookup",
            "lookup.lua",
            "local given, host = ...\nreturn host.text(host.output, 'found')",
        );
    let limits = Limits {
        model_calls: 4,
        ..Limits::default()
    };
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("a runtime");
    match runtime.block_on(run_scripted(
        &definition,
        &behaviours,
        map.roster(),
        Arguments::new(),
        &mut IdSource::new(),
        3,
        limits,
        |_| {},
    )) {
        Ok(Outcome::Ended(ending)) => ending,
        other => panic!("expected the run to end, got {other:?}"),
    }
}

#[cfg(test)]
#[test]
fn workflow_mapping_read() {
    let stub = Stub::answering("a");
    let scratch = Scratch::new("workflow_mapping_read");
    let map = workflow_mapping(&scratch, &stub);
    let roster = map.roster();
    assert_eq!(roster.first("worker"), Some("local"));
    assert_eq!(
        (roster.context("local"), roster.ceiling("local")),
        (Some(1_048_576), Some(131_072))
    );
}

#[cfg(test)]
#[test]
fn workflow_step_grows_past_409600() {
    let stub = looking_up_at(500_000);
    let scratch = Scratch::new("workflow_step_grows_past_409600");
    match worker_looked_up(&workflow_mapping(&scratch, &stub)) {
        RunEnding::Completed(result) => assert_eq!(result.render(), "done"),
        other => panic!("expected the step to go on past 409600 tokens, got {other:?}"),
    }
    assert_eq!(stub.requests().len(), 2, "the second request sent");
}

#[cfg(test)]
#[test]
fn workflow_step_outgrows_its_window() {
    let stub = looking_up_at(1_048_576);
    let scratch = Scratch::new("workflow_step_outgrows_its_window");
    match worker_looked_up(&workflow_mapping(&scratch, &stub)) {
        RunEnding::NodeFailed { instance, failure } => {
            assert_eq!(instance, "asker");
            assert_eq!(
                failure,
                ScriptFailure::ModelFailed(ModelFailure::Outgrown {
                    role: "worker".to_owned(),
                    tokens: 1_048_576
                })
            );
            assert!(
                failure
                    .to_string()
                    .contains("holds a request of more than 1048576 tokens"),
                "{failure}"
            );
        }
        other => panic!("expected the step to fail as outgrown, got {other:?}"),
    }
    assert_eq!(stub.requests().len(), 1, "no request sent past the window");
}

#[cfg(test)]
#[test]
fn ceilings_read() {
    let scratch = Scratch::new("ceilings_read");
    let map = mapped(
        &scratch,
        "[models]\nlocal = { model = \"openai::l\", max_tokens = 65536 }\nwide = { model = \"openai::w\", max_tokens = 4294967295 }\nopen = \"openai::o\"\n[roles]\nworker = [\"local\", \"wide\", \"open\"]\n",
    )
    .expect("the mapping reads");
    let roster = map.roster();
    assert_eq!(
        [
            roster.ceiling("local"),
            roster.ceiling("wide"),
            roster.ceiling("open")
        ],
        [Some(65_536), Some(u32::MAX), None]
    );

    for (value, found) in [
        ("0", "0"),
        ("-1", "-1"),
        ("4294967297", "4294967297"),
        ("1.5", "1.5"),
        ("\"64k\"", "\"64k\""),
    ] {
        let text = format!(
            "[models]\nlocal = {{ model = \"openai::l\", max_tokens = {value} }}\n[roles]\nworker = [\"local\"]\n"
        );
        match mapped(&scratch, &text) {
            Err(ModelsFault::Mapping {
                place,
                fault:
                    KeyFault::WrongKind {
                        key, found: got, ..
                    },
            }) => {
                assert_eq!(place.line, 2, "{value}");
                assert_eq!(key, ["models", "local", "max_tokens"], "{value}");
                assert_eq!(got, found, "{value}");
            }
            other => panic!("expected the ceiling {value} refused, got {other:?}"),
        }
    }

    let deciding = "[models]\njev = { decisions = \"~d\", endpoint = \"http://x/\", key_env = \"K\", max_tokens = 5 }\n[roles]\nrouting = [\"jev\"]\n";
    match read_models(&scratch.write("models.toml", deciding), env(&[("K", "k")])) {
        Err(ModelsFault::Mapping {
            fault: KeyFault::Unexpected { key },
            ..
        }) => assert_eq!(key, ["models", "jev", "max_tokens"]),
        other => panic!("expected a decisions model's ceiling refused, got {other:?}"),
    }
}

#[cfg(test)]
#[test]
fn devices_read() {
    let scratch = Scratch::new("devices_read");
    let map = mapped(
        &scratch,
        "[models]\nsteps = { model = \"openai::s\", device = \"gpu\" }\nlong = { model = \"openai::l\", device = \"gpu\" }\nhosted = \"openai::h\"\n[roles]\nworker = [\"steps\", \"long\", \"hosted\"]\n",
    )
    .expect("the mapping reads");
    let roster = map.roster();
    assert_eq!(
        [
            roster.device("steps"),
            roster.device("long"),
            roster.device("hosted")
        ],
        [Some("gpu"), Some("gpu"), None]
    );

    match mapped(
        &scratch,
        "[models]\nsteps = { model = \"openai::s\", device = 1 }\n[roles]\nworker = [\"steps\"]\n",
    ) {
        Err(ModelsFault::Mapping {
            place,
            fault: KeyFault::WrongKind { key, .. },
        }) => {
            assert_eq!(place.line, 2);
            assert_eq!(key, ["models", "steps", "device"]);
        }
        other => panic!("expected a device that is no name refused, got {other:?}"),
    }
    let deciding = "[models]\njev = { decisions = \"~d\", endpoint = \"http://x/\", key_env = \"K\", device = \"gpu\" }\n[roles]\nrouting = [\"jev\"]\n";
    match read_models(&scratch.write("models.toml", deciding), env(&[("K", "k")])) {
        Err(ModelsFault::Mapping {
            fault: KeyFault::Unexpected { key },
            ..
        }) => assert_eq!(key, ["models", "jev", "device"]),
        other => panic!("expected a decisions model's device refused, got {other:?}"),
    }
}
