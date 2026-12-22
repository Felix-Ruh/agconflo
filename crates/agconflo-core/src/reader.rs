//! The topology reader: one document's text turned into what it describes, and a
//! fault in that text refused with its place.
//!
//! Read with toml_edit alone, walking the parsed document by hand; keys the
//! model does not name are passed over.

use std::fmt;
use std::ops::Range;

use toml_edit::{Document, DocumentMut, Item, TableLike, Value};

use crate::catalogue::TypeCatalogue;
use crate::context::{ContextType, InvalidTypeName};
use crate::sections::{Section, Sections};
use crate::workflow::{
    After, Binding, Branch, Ending, EndingBranch, GlobalSource, NodeInstance, NodeType, Parameter,
    Produces, Source, WorkflowDefinition,
};

/// The node types one document declares, under the name its caller gave the
/// document.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NodeTypeDocument {
    pub(crate) document: String,
    pub(crate) node_types: Vec<NodeType>,
}

impl NodeTypeDocument {
    /// The name the caller gave this document when handing it over.
    pub fn document(&self) -> &str {
        &self.document
    }

    /// The node types this document declares, in the order it declares them.
    pub fn node_types(&self) -> &[NodeType] {
        &self.node_types
    }
}

/// A document that cannot be read, and where: the document as its caller named
/// it, and the line and the column in characters, each counted from one as the
/// parser's own message counts them.
#[derive(Clone, Debug, PartialEq, Eq)]
// @A fault in the text located as values,IMPL_READER_PLACE,impl,[CREQ_READER_FAULT_LOCATED]
pub struct ReadFault {
    document: String,
    line: usize,
    column: usize,
    kind: FaultKind,
}

impl ReadFault {
    /// The name the caller gave the document that cannot be read.
    pub fn document(&self) -> &str {
        &self.document
    }

    /// The line of the fault, counting the first line as 1.
    pub fn line(&self) -> usize {
        self.line
    }

    /// The column of the fault in characters, counting the first as 1.
    pub fn column(&self) -> usize {
        self.column
    }

    /// What is wrong at that place.
    pub fn kind(&self) -> &FaultKind {
        &self.kind
    }
}

/// What makes a document unreadable: a fault in the text, never a name that
/// resolves to nothing.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum FaultKind {
    /// The text is not TOML, a name written twice within one table among it.
    // @A repeated name refused as TOML refuses it,TRACE_READER_SYNTAX,trace,[],[DEC_NAMES_AS_KEYS]
    Syntax {
        /// The parser's own account of the fault, without its place.
        message: String,
    },
    /// A value is not of the kind its key holds.
    WrongType {
        /// The key holding the value, from the top of the document down.
        key: Vec<String>,
        /// The kind of value that key holds, as toml_edit names kinds.
        expected: &'static str,
        /// The kind of value it holds instead.
        found: &'static str,
    },
    /// A key the reader needs is absent. The place is the table that lacks it.
    MissingKey {
        /// The absent key, from the top of the document down.
        key: Vec<String>,
    },
    /// A context type name that the model refuses, though the text holds it as a
    /// well-formed string.
    InvalidContextType {
        /// The key holding the name, from the top of the document down.
        key: Vec<String>,
        /// Why the model refuses it.
        reason: InvalidTypeName,
    },
    /// A node type declares optional parameters, which there are none of: a
    /// parameter with nothing to carry is required and given an empty context.
    /// The place is the key declaring them.
    OptionalParameters {
        /// The key, from the top of the document down.
        key: Vec<String>,
    },
    /// An instance is marked as an entry, which no instance is: a run is given
    /// a context for each parameter nothing binds, on any instance. The place is
    /// the key marking it.
    EntryMarked {
        /// The key, from the top of the document down.
        key: Vec<String>,
    },
    /// A table holds a key the reader has no place for, where it reads every key of that
    /// table: a binding's table holds `from`, `input`, `first`, `each` and `failed`, or `either`
    /// alone.
    UnknownKey {
        /// The key, from the top of the document down.
        key: Vec<String>,
    },
    /// A binding's `either` names fewer than two sources, where a binding naming
    /// one is written as that source. The place is the array.
    FewerThanTwoSources {
        /// The key, from the top of the document down.
        key: Vec<String>,
    },
    /// A binding says what a failed part is without taking its source part by part, so it has no
    /// parts. The place is the key `failed`.
    FailedWithoutEach {
        /// The key, from the top of the document down.
        key: Vec<String>,
    },
    /// A binding takes a list in rounds without taking its source part by part. The place is the
    /// key `rounds`.
    RoundsWithoutEach {
        /// The key, from the top of the document down.
        key: Vec<String>,
    },
    /// A binding's most rounds is a whole number below 1. The place is the key `rounds`.
    RoundsNotPositive {
        /// The key, from the top of the document down.
        key: Vec<String>,
    },
    /// A binding names the most parts of a list without taking its source part by part. The place
    /// is the key `most`.
    MostWithoutEach {
        /// The key, from the top of the document down.
        key: Vec<String>,
    },
    /// A binding's most parts is a whole number below 1. The place is the number.
    MostNotPositive {
        /// The key, from the top of the document down.
        key: Vec<String>,
    },
    /// A binding names the most parts of a list it takes in rounds. The place is the key `most`.
    MostBesideRounds {
        /// The key, from the top of the document down.
        key: Vec<String>,
    },
    /// A binding names endings its list goes on at without taking its source part by part. The
    /// place is the key `goes_on`.
    GoesOnWithoutEach {
        /// The key, from the top of the document down.
        key: Vec<String>,
    },
    /// A binding's `goes_on` names no ending. The place is the array.
    GoesOnNamesNone {
        /// The key, from the top of the document down.
        key: Vec<String>,
    },
    /// A workflow names both its endings and an output. The place is the key `output`.
    EndingsBesideOutput {
        /// The key, from the top of the document down.
        key: Vec<String>,
    },
    /// A router's node type declares endings, where a router makes no output to end with. The
    /// place is the key `endings`.
    EndingsOnARouter {
        /// The key, from the top of the document down.
        key: Vec<String>,
    },
    /// A node type declares one ending twice, or a binding names one its list goes on at twice.
    /// The place is the second.
    EndingTwice {
        /// The key, from the top of the document down.
        key: Vec<String>,
        /// The ending written twice.
        ending: String,
    },
    /// A binding says that it does not take the workflow's argument, where one that does not names
    /// its source. The place is the value.
    ArgumentFalse {
        /// The key, from the top of the document down.
        key: Vec<String>,
    },
    /// A workflow's ending names an ending passed on beside a router's branch, where a router ends
    /// in no named way. The place is the key `ending`.
    EndingBesideBranch {
        /// The key, from the top of the document down.
        key: Vec<String>,
    },
    /// A node type declares its output standing, which no output is: an
    /// instance reads a context made outside its passes from the pass it
    /// belongs to. The place is the key declaring it.
    StandingDeclared {
        /// The key, from the top of the document down.
        key: Vec<String>,
    },
    /// A node type that routes declares an output, which a router does not
    /// make: what goes along its edges is what it was given. The place is the
    /// key declaring it.
    RouterOutput {
        /// The key, from the top of the document down.
        key: Vec<String>,
    },
}

impl fmt::Display for ReadFault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}:{}:{}: {}",
            self.document, self.line, self.column, self.kind
        )
    }
}

impl fmt::Display for FaultKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Syntax { message } => write!(f, "not TOML: {message}"),
            Self::WrongType {
                key,
                expected,
                found,
            } => write!(
                f,
                "'{}' is of type {found}, where type {expected} is expected",
                key.join(".")
            ),
            Self::MissingKey { key } => write!(f, "'{}' is missing", key.join(".")),
            Self::InvalidContextType { key, reason } => {
                write!(f, "'{}' is not a context type: {reason}", key.join("."))
            }
            Self::OptionalParameters { key } => write!(
                f,
                "'{}' declares optional parameters, and every parameter is required: declare each under required and bind it an empty context when it has nothing to carry",
                key.join(".")
            ),
            Self::UnknownKey { key } => {
                write!(f, "'{}' is not a key this table holds", key.join("."))
            }
            Self::FewerThanTwoSources { key } => write!(
                f,
                "'{}' names fewer than two sources, and a binding naming one is written as that source, without either",
                key.join(".")
            ),
            Self::FailedWithoutEach { key } => write!(
                f,
                "'{}' says what a failed part is, and only a binding taking its source part by part, with each = true, has parts",
                key.join(".")
            ),
            Self::RoundsWithoutEach { key } => write!(
                f,
                "'{}' takes a list in rounds, and only a binding taking its source part by part, with each = true, takes a list",
                key.join(".")
            ),
            Self::RoundsNotPositive { key } => write!(
                f,
                "'{}' is below 1, and the most rounds there may be is a whole number from 1 up",
                key.join(".")
            ),
            Self::MostWithoutEach { key } => write!(
                f,
                "'{}' names the most parts of a list, and only a binding taking its source part by part, with each = true, takes a list",
                key.join(".")
            ),
            Self::MostNotPositive { key } => write!(
                f,
                "'{}' is below 1, and the most parts taken of a list is a whole number from 1 up",
                key.join(".")
            ),
            Self::MostBesideRounds { key } => write!(
                f,
                "'{}' names the most parts of a list taken in 'rounds', and what a round left would be listed by no later one; remove one of them",
                key.join(".")
            ),
            Self::GoesOnWithoutEach { key } => write!(
                f,
                "'{}' names endings a list goes on at, and only a binding taking its source part by part, with each = true, takes a list",
                key.join(".")
            ),
            Self::GoesOnNamesNone { key } => write!(
                f,
                "'{}' names no ending the list goes on at; name one, or leave the key out where every ending but the first stops the list",
                key.join(".")
            ),
            Self::EndingsBesideOutput { key } => write!(
                f,
                "'{}' names the workflow's one output beside 'endings', which name the ways it ends in its place; remove one of them",
                key.join(".")
            ),
            Self::EndingsOnARouter { key } => write!(
                f,
                "'{}' names endings for a router's type, and a router makes no output to end with",
                key.join(".")
            ),
            Self::EndingTwice { key, ending } => {
                write!(f, "'{}' names the ending '{ending}' twice", key.join("."))
            }
            Self::ArgumentFalse { key } => write!(
                f,
                "'{}' is false, where a binding that takes no argument of the workflow names its source with 'from'",
                key.join(".")
            ),
            Self::EndingBesideBranch { key } => write!(
                f,
                "'{}' names an ending passed on beside 'branch', and a router ends in no named way; remove one of them",
                key.join(".")
            ),
            Self::EntryMarked { key } => write!(
                f,
                "'{}' marks an entry, and there are none: a run is given a context for each parameter nothing binds, on any instance; remove the key",
                key.join(".")
            ),
            Self::StandingDeclared { key } => write!(
                f,
                "'{}' declares a standing output, and no output stands: a node reads a context made outside its passes from the pass it belongs to; remove the key",
                key.join(".")
            ),
            Self::RouterOutput { key } => write!(
                f,
                "'{}' declares an output for a router, which makes none: what goes along a router's edges is what it was given; remove the key",
                key.join(".")
            ),
        }
    }
}

impl std::error::Error for ReadFault {}

/// The node types `text` declares, read from a document its caller calls
/// `document`.
///
/// Each type is a table under `types`, keyed by its name, holding `required`,
/// a table keying a parameter's context type by the parameter's name,
/// `globals`, an array of the context types read by declaration, and `output`,
/// the one context type it produces; it may hold a `description` and `routes`,
/// whether it is a router. Only `output` is needed, and only of a type that
/// does not route: a router's is refused at its key. An absent list is an
/// empty one, an absent description is empty, an absent `routes` is false, and
/// a document without `types` declares none. An `optional` list and a
/// `standing` key are refused at their keys.
/// Parameters come back in the order they are written, in whichever TOML form.
// @A node type document read in the order it is written,IMPL_READER_TYPES,impl,[CREQ_READER_TYPES],[DEC_NAMES_AS_KEYS, DEC_TYPES_IN_OWN_DOCUMENTS]
pub fn read_node_types(document: &str, text: &str) -> Result<NodeTypeDocument, ReadFault> {
    let reading = Reading { document, text };
    let parsed = reading.parse()?;

    let mut node_types = Vec::new();
    if let Some(types) = parsed.get("types") {
        let types = reading.table(types, &["types"])?;
        for (name, declaration) in types.iter() {
            node_types.push(reading.node_type(name, declaration)?);
        }
    }

    Ok(NodeTypeDocument {
        document: document.to_owned(),
        node_types,
    })
}

/// A workflow document as it was read, handed on with the definition so that
/// writing it back edits this document. Its text is what [`fmt::Display`]
/// writes.
#[derive(Clone, Debug)]
pub struct WorkflowDocument {
    pub(crate) document: String,
    pub(crate) toml: DocumentMut,
    /// Whether the text read ended its lines in CRLF.
    pub(crate) crlf: bool,
}

impl WorkflowDocument {
    /// The name the caller gave this document when handing it over.
    pub fn document(&self) -> &str {
        &self.document
    }
}

/// The workflow `text` describes, read from a document its caller calls
/// `document`, with the node types of `catalogue` - and the document itself, for
/// the writer.
///
/// The document names the workflow with `name` and may designate its output
/// with `output`. Each instance is a table under `instances`, keyed by its name,
/// holding the `node_type` it names and its `bindings`, each keying the
/// instance a parameter is wired to by the parameter's name. Only `name` and
/// each `node_type` are needed: an absent `output` designates none, and absent
/// `instances` or `bindings` are none. An instance holding an `entry` key is
/// refused at the key. The definition carries every declaration in the
/// catalogue.
// @A workflow document read into a definition,IMPL_READER_WORKFLOW,impl,[CREQ_READER_WORKFLOW],[DEC_ONE_OUTPUT_KEY, DEC_TOPOLOGY_IN_TOML]
pub fn read_workflow(
    document: &str,
    text: &str,
    catalogue: &TypeCatalogue,
) -> Result<(WorkflowDefinition, WorkflowDocument), ReadFault> {
    let reading = Reading { document, text };
    let parsed = reading.parse()?;

    let name = reading.needed(parsed.as_item(), parsed.as_table(), &[], "name")?;
    let name = reading.string(name, &["name"])?.to_owned();

    let mut instances = Vec::new();
    if let Some(item) = parsed.get("instances") {
        for (instance, written) in reading.table(item, &["instances"])?.iter() {
            instances.push(reading.instance(instance, written)?);
        }
    }

    let mut designated_outputs = Vec::new();
    if let Some(output) = parsed.get("output") {
        designated_outputs.push(reading.string(output, &["output"])?.to_owned());
    }
    let endings = reading.endings(parsed.as_table())?;
    if !endings.is_empty()
        && let Some((written, _)) = parsed.get_key_value("output")
    {
        return Err(reading.fault(
            written.span(),
            FaultKind::EndingsBesideOutput {
                key: vec!["output".to_owned()],
            },
        ));
    }

    let definition = WorkflowDefinition {
        name,
        node_types: catalogue.node_types().to_vec(),
        instances,
        designated_outputs,
        endings,
        globals: reading.global_sources(parsed.as_table())?,
    };
    let document = WorkflowDocument {
        document: document.to_owned(),
        toml: parsed.into_mut(),
        crlf: text.contains("\r\n"),
    };
    Ok((definition, document))
}

/// The sections a workflow document declares under `sections`, each a table of an optional
/// `title`, `within` and `label`, and the `section` each instance names; a key a section's table
/// does not take, or a value of the wrong kind, refused where it is written.
// @A workflow document's sections read apart from its definition,IMPL_READER_SECTIONS,impl,[CREQ_READER_READS_SECTIONS],[DEC_SECTIONS_READ_APART]
pub fn read_sections(document: &str, text: &str) -> Result<Sections, ReadFault> {
    let reading = Reading { document, text };
    let parsed = reading.parse()?;
    let mut read = Sections::default();
    if let Some(item) = parsed.get("sections") {
        for (name, written) in reading.table(item, &["sections"])?.iter() {
            let key = ["sections", name];
            let table = reading.table(written, &key)?;
            reading.only(table, &key, &["title", "within", "label"])?;
            let text = |name: &str| -> Result<Option<String>, ReadFault> {
                table
                    .get(name)
                    .map(|item| {
                        reading
                            .string(item, &[&key[..], &[name]].concat())
                            .map(str::to_owned)
                    })
                    .transpose()
            };
            read.sections.push(Section {
                name: name.to_owned(),
                title: text("title")?,
                within: text("within")?,
                label: text("label")?,
            });
        }
    }
    if let Some(item) = parsed.get("instances") {
        for (instance, written) in reading.table(item, &["instances"])?.iter() {
            let key = ["instances", instance];
            if let Some(section) = reading.table(written, &key)?.get("section") {
                let section = reading.string(section, &[&key[..], &["section"]].concat())?;
                read.placed.push((instance.to_owned(), section.to_owned()));
            }
        }
    }
    Ok(read)
}

/// One document being read: what its caller calls it, and its text, which is
/// what every fault in it is located against.
struct Reading<'t> {
    document: &'t str,
    text: &'t str,
}

impl<'t> Reading<'t> {
    /// The text parsed, or refused where the parser stopped.
    fn parse(&self) -> Result<Document<&'t str>, ReadFault> {
        Document::parse(self.text).map_err(|refused| {
            self.fault(
                refused.span(),
                FaultKind::Syntax {
                    message: refused.message().to_owned(),
                },
            )
        })
    }

    /// A fault of `kind` at the start of `span`, or at the start of the document
    /// for an item without one.
    fn fault(&self, span: Option<Range<usize>>, kind: FaultKind) -> ReadFault {
        let (line, column) = line_and_column(self.text, span.map_or(0, |span| span.start));
        ReadFault {
            document: self.document.to_owned(),
            line,
            column,
            kind,
        }
    }

    /// `item` read as a table, whichever of TOML's ways of writing one it is.
    fn table<'i>(&self, item: &'i Item, key: &[&str]) -> Result<&'i dyn TableLike, ReadFault> {
        item.as_table_like()
            .ok_or_else(|| self.wrong_type(item.span(), key, "table", item.type_name()))
    }

    /// The item under `name` in `table`, which `owner` is written as, or a fault
    /// at `owner` for its absence.
    fn needed<'i>(
        &self,
        owner: &Item,
        table: &'i dyn TableLike,
        key: &[&str],
        name: &str,
    ) -> Result<&'i Item, ReadFault> {
        table.get(name).ok_or_else(|| {
            self.fault(
                owner.span(),
                FaultKind::MissingKey {
                    key: path(&[key, &[name]].concat()),
                },
            )
        })
    }

    /// `item` read as a string.
    fn string<'i>(&self, item: &'i Item, key: &[&str]) -> Result<&'i str, ReadFault> {
        item.as_str()
            .ok_or_else(|| self.wrong_type(item.span(), key, "string", item.type_name()))
    }

    /// One instance, written under `instances.<name>`, every name in it copied as
    /// written and looked up nowhere.
    // @Names read as written and looked up nowhere,IMPL_READER_NAMES_AS_WRITTEN,impl,[CREQ_READER_NAMES_UNRESOLVED]
    fn instance(&self, name: &str, item: &Item) -> Result<NodeInstance, ReadFault> {
        let key = ["instances", name];
        let table = self.table(item, &key)?;

        let node_type = self.needed(item, table, &key, "node_type")?;
        let node_type = self
            .string(node_type, &[&key[..], &["node_type"]].concat())?
            .to_owned();

        self.no_entry(table, &key)?;

        let mut bindings = Vec::new();
        if let Some(item) = table.get("bindings") {
            let key = [&key[..], &["bindings"]].concat();
            for (parameter, source) in self.table(item, &key)?.iter() {
                bindings.push(self.binding(parameter, source, &key)?);
            }
        }

        // @An instance's failure type read from it,IMPL_READER_INSTANCE_FAILED,impl,[CREQ_READER_READS_PASS_FAILURE],[DEC_PASS_FAILURE_DECLARED_ON_THE_INSTANCE]
        let failed = table
            .get("failed")
            .map(|item| self.context_type(item, &[&key[..], &["failed"]].concat()))
            .transpose()?;
        Ok(NodeInstance {
            name: name.to_owned(),
            node_type,
            bindings,
            // @What a script calls read apart from what a model may,IMPL_READER_USES,impl,[CREQ_READER_READS_USES],[DEC_USES_APART_FROM_CALLS]
            uses: self.names(table, &key, "uses")?,
            calls: self.names(table, &key, "calls")?,
            withheld: Vec::new(),
            branches: self.branches(table, &key)?,
            failed,
            label: self.label(table, &key)?,
            default: self.default(table, &key)?,
            after: self.after(table, &key)?,
        })
    }

    /// The instances an instance comes after, under `after` in the instance's table written
    /// under `key`: an array of names, or of tables of `from` and any `ending` and `label`, in the
    /// order written, or none when it has no such key. Anything else is refused where it is written.
    // @An instance's orders read from after,IMPL_READER_AFTER,impl,[CREQ_READER_READS_AFTER],[DEC_ORDER_WRITTEN_AS_AFTER]
    fn after(&self, table: &dyn TableLike, key: &[&str]) -> Result<Vec<After>, ReadFault> {
        let Some(item) = table.get("after") else {
            return Ok(Vec::new());
        };
        let key = [key, &["after"]].concat();
        let Some(array) = item.as_array() else {
            return Err(self.wrong_type(item.span(), &key, "array", item.type_name()));
        };
        array
            .iter()
            .map(|entry| {
                if let Some(name) = entry.as_str() {
                    return Ok(After {
                        instance: name.to_owned(),
                        ending: None,
                        label: None,
                    });
                }
                let Some(order) = entry.as_inline_table() else {
                    return Err(self.wrong_type(
                        entry.span(),
                        &key,
                        "string or table",
                        entry.type_name(),
                    ));
                };
                let order: &dyn TableLike = order;
                self.only(order, &key, &["from", "ending", "label"])?;
                let at = [&key[..], &["from"]].concat();
                let from = order.get("from").ok_or_else(|| {
                    self.fault(entry.span(), FaultKind::MissingKey { key: path(&at) })
                })?;
                Ok(After {
                    instance: self.string(from, &at)?.to_owned(),
                    // @The ending an order is kept on read from it,IMPL_READER_ORDER_ENDING,impl,[CREQ_READER_READS_ORDER_ENDING],[DEC_ORDER_AFTER_AN_ENDING]
                    ending: self.optional_string(order, &key, "ending")?,
                    label: self.label(order, &key)?,
                })
            })
            .collect()
    }

    /// The ways the workflow written as `root` ends, under `endings`, each keyed by its name to the
    /// instance whose output ends a run there or a table of `from`, any `ending` or `branch` and
    /// `input`, and any `label`, in the order written; anything else is refused where written.
    // @A workflow's endings read in the order written,IMPL_READER_ENDINGS,impl,[CREQ_READER_READS_ENDINGS],[DEC_ENDINGS_DECLARED_BY_THE_WORKFLOW]
    fn endings(&self, root: &dyn TableLike) -> Result<Vec<Ending>, ReadFault> {
        let Some(item) = root.get("endings") else {
            return Ok(Vec::new());
        };
        let mut endings = Vec::new();
        for (name, entry) in self.table(item, &["endings"])?.iter() {
            let key = ["endings", name];
            let ending = if let Some(instance) = entry.as_str() {
                Ending {
                    name: name.to_owned(),
                    instance: instance.to_owned(),
                    ending: None,
                    branch: None,
                    input: None,
                    label: None,
                }
            } else if let Some(table) = entry.as_table_like() {
                self.only(table, &key, &["from", "ending", "branch", "input", "label"])?;
                let from = self.needed(entry, table, &key, "from")?;
                let branch = self.ending_branch(entry, table, &key)?;
                // @The input a workflow ends with read from its ending,IMPL_READER_ENDING_INPUT,impl,[CREQ_READER_READS_ENDING_INPUT],[DEC_ENDING_GIVES_AN_INPUT]
                let input = match branch {
                    Some(_) => None,
                    None => self.optional_string(table, &key, "input")?,
                };
                Ending {
                    name: name.to_owned(),
                    instance: self.string(from, &["endings", name, "from"])?.to_owned(),
                    ending: self.optional_string(table, &key, "ending")?,
                    branch,
                    input,
                    label: self.label(table, &key)?,
                }
            } else {
                return Err(self.wrong_type(
                    entry.span(),
                    &key,
                    "string or table",
                    entry.type_name(),
                ));
            };
            endings.push(ending);
        }
        Ok(endings)
    }

    /// The global context types the workflow written as `root` supplies itself, under `globals`,
    /// each keyed by its type to the name of the instance supplying it, in the order written; none
    /// without the key. A value of another kind is refused where it is written.
    // @A workflow's globals read in the order written,IMPL_READER_GLOBALS,impl,[CREQ_READER_READS_GLOBALS],[DEC_GLOBAL_FROM_AN_INSTANCE_OR_AN_ARGUMENT]
    fn global_sources(&self, root: &dyn TableLike) -> Result<Vec<GlobalSource>, ReadFault> {
        let Some(item) = root.get("globals") else {
            return Ok(Vec::new());
        };
        let table = self.table(item, &["globals"])?;
        table
            .iter()
            .map(|(name, supplier)| {
                let key = ["globals", name];
                let written = table.key(name).and_then(|written| written.span());
                Ok(GlobalSource {
                    context_type: self.context_type_at(Some(name), "string", written, &key)?,
                    instance: self.string(supplier, &key)?.to_owned(),
                })
            })
            .collect()
    }

    /// The router's branch the ending written as `entry` under `key` ends a run on, its `branch`
    /// and `input`, or `None` where it has no `branch`; refused without the `input`, and at the
    /// key `ending` beside them.
    // @A branch a workflow ends on read with the input it ends with,IMPL_READER_ENDING_BRANCH,impl,[CREQ_READER_READS_ENDING_BRANCH],[DEC_WORKFLOW_ENDS_ON_A_BRANCH]
    fn ending_branch(
        &self,
        entry: &Item,
        table: &dyn TableLike,
        key: &[&str],
    ) -> Result<Option<EndingBranch>, ReadFault> {
        if !table.contains_key("branch") {
            return Ok(None);
        }
        if let Some((written, _)) = table.get_key_value("ending") {
            return Err(self.fault(
                written.span(),
                FaultKind::EndingBesideBranch {
                    key: path(&[key, &["ending"]].concat()),
                },
            ));
        }
        let named = |name: &str| -> Result<String, ReadFault> {
            let item = self.needed(entry, table, key, name)?;
            Ok(self.string(item, &[key, &[name]].concat())?.to_owned())
        };
        Ok(Some(EndingBranch {
            branch: named("branch")?,
            input: named("input")?,
        }))
    }

    /// The branch named by the `default` key of an instance's table written under `key`, or
    /// `None` when it has none; any other kind of value is refused where it is written.
    // @A router's default branch read from its instance,IMPL_READER_DEFAULT,impl,[CREQ_READER_READS_DEFAULT],[DEC_DEFAULT_ROUTE_WHERE_NOBODY_ANSWERS]
    fn default(&self, table: &dyn TableLike, key: &[&str]) -> Result<Option<String>, ReadFault> {
        table
            .get("default")
            .map(|default| {
                self.string(default, &[key, &["default"]].concat())
                    .map(str::to_owned)
            })
            .transpose()
    }

    /// The text of the key `name` of a table written under `key`, or `None` when it has none;
    /// any other kind of value is refused where it is written.
    fn optional_string(
        &self,
        table: &dyn TableLike,
        key: &[&str],
        name: &str,
    ) -> Result<Option<String>, ReadFault> {
        table
            .get(name)
            .map(|item| {
                self.string(item, &[key, &[name]].concat())
                    .map(str::to_owned)
            })
            .transpose()
    }

    /// The text of the `label` key of an instance's or a binding's table written under `key`,
    /// or `None` when it has none; any other kind of value is refused where it is written.
    // @A label read as the text it is,IMPL_READER_LABEL,impl,[CREQ_READER_READS_LABEL],[DEC_LABEL_ON_INSTANCES_AND_BINDINGS]
    fn label(&self, table: &dyn TableLike, key: &[&str]) -> Result<Option<String>, ReadFault> {
        self.optional_string(table, key, "label")
    }

    /// The branches an instance declares under `branches`, a table keying the
    /// instances each names by the branch's name, in the order written, or
    /// none when it has no such key. A value of the wrong kind is refused where
    /// it is written.
    // @A router's branches read in the order written,IMPL_READER_BRANCHES,impl,[CREQ_READER_READS_BRANCHES],[DEC_ROUTER_BRANCHES_DECLARED]
    fn branches(&self, table: &dyn TableLike, key: &[&str]) -> Result<Vec<Branch>, ReadFault> {
        let Some(item) = table.get("branches") else {
            return Ok(Vec::new());
        };
        let key = [key, &["branches"]].concat();
        self.table(item, &key)?
            .iter()
            .map(|(name, named)| {
                let at = [&key[..], &[name]].concat();
                let Some(array) = named.as_array() else {
                    return Err(self.wrong_type(named.span(), &at, "array", named.type_name()));
                };
                let instances = array
                    .iter()
                    .map(|instance| {
                        instance.as_str().map(str::to_owned).ok_or_else(|| {
                            self.wrong_type(instance.span(), &at, "string", instance.type_name())
                        })
                    })
                    .collect::<Result<_, _>>()?;
                Ok(Branch {
                    name: name.to_owned(),
                    instances,
                })
            })
            .collect()
    }

    /// Nothing, or a fault for the `entry` key `instance` holds, placed at the
    /// key.
    // @An entry mark refused at its key,IMPL_READER_NO_ENTRY,impl,[CREQ_READER_FAULT_LOCATED],[DEC_ENTRY_MARK_REFUSED]
    fn no_entry(&self, instance: &dyn TableLike, key: &[&str]) -> Result<(), ReadFault> {
        match instance.get_key_value("entry") {
            None => Ok(()),
            Some((written, _)) => Err(self.fault(
                written.span(),
                FaultKind::EntryMarked {
                    key: path(&[key, &["entry"]].concat()),
                },
            )),
        }
    }

    /// The node types an instance lists under `under`, in the order written, a name listed twice
    /// read twice, or none when it has no such key. A key that is not an array of strings is
    /// refused where it is written.
    // @An instance's calls read in the order written,IMPL_READER_CALLS,impl,[CREQ_READER_CALLS, CREQ_READER_READS_USES]
    fn names(
        &self,
        table: &dyn TableLike,
        key: &[&str],
        under: &str,
    ) -> Result<Vec<String>, ReadFault> {
        let Some(item) = table.get(under) else {
            return Ok(Vec::new());
        };
        let key = [key, &[under]].concat();
        let Some(array) = item.as_array() else {
            return Err(self.wrong_type(item.span(), &key, "array", item.type_name()));
        };

        array
            .iter()
            .map(|call| {
                call.as_str()
                    .map(str::to_owned)
                    .ok_or_else(|| self.wrong_type(call.span(), &key, "string", call.type_name()))
            })
            .collect()
    }

    /// `item` read as a context type, whose name has to be a string and one the
    /// model accepts.
    fn context_type(&self, item: &Item, key: &[&str]) -> Result<ContextType, ReadFault> {
        self.context_type_at(item.as_str(), item.type_name(), item.span(), key)
    }

    /// A context type from what a value holds: `name` if it is a string, `kind`
    /// naming what it is otherwise, and `span` where it is written.
    fn context_type_at(
        &self,
        name: Option<&str>,
        kind: &'static str,
        span: Option<Range<usize>>,
        key: &[&str],
    ) -> Result<ContextType, ReadFault> {
        let Some(name) = name else {
            return Err(self.wrong_type(span, key, "string", kind));
        };
        ContextType::new(name).map_err(|reason| {
            self.fault(
                span,
                FaultKind::InvalidContextType {
                    key: path(key),
                    reason,
                },
            )
        })
    }

    fn wrong_type(
        &self,
        span: Option<Range<usize>>,
        key: &[&str],
        expected: &'static str,
        found: &'static str,
    ) -> ReadFault {
        self.fault(
            span,
            FaultKind::WrongType {
                key: path(key),
                expected,
                found,
            },
        )
    }

    /// One node type, declared under `types.<name>`.
    fn node_type(&self, name: &str, item: &Item) -> Result<NodeType, ReadFault> {
        let key = ["types", name];
        let declaration = self.table(item, &key)?;
        let routes = self.flag(declaration, &key, "routes")?;
        let produces = self.produces(item, declaration, &key, routes)?;
        self.no_optional(declaration, &key)?;
        self.no_standing(declaration, &key)?;
        let required = self.parameters(declaration, &key, "required")?;

        let description = match declaration.get("description") {
            None => String::new(),
            Some(item) => self
                .string(item, &[&key[..], &["description"]].concat())?
                .to_owned(),
        };

        Ok(NodeType {
            name: name.to_owned(),
            description,
            required,
            globals: self.globals(declaration, &key)?,
            produces,
            endings: self.node_endings(declaration, &key, routes)?,
        })
    }

    /// The endings the node type declared under `key` reaches, its `endings`, in the order
    /// written, or none without the key; refused at the key on a router's type, and at a name
    /// written twice.
    // @A node type's endings read beside its output,IMPL_READER_NODE_ENDINGS,impl,[CREQ_READER_READS_NODE_ENDINGS],[DEC_ENDING_A_BRANCH_OF_ITS_INSTANCE]
    fn node_endings(
        &self,
        declaration: &dyn TableLike,
        key: &[&str],
        routes: bool,
    ) -> Result<Vec<String>, ReadFault> {
        let Some((written, item)) = declaration.get_key_value("endings") else {
            return Ok(Vec::new());
        };
        let at = [key, &["endings"]].concat();
        if routes {
            return Err(self.fault(
                written.span(),
                FaultKind::EndingsOnARouter { key: path(&at) },
            ));
        }
        self.ending_names(item, &at)
    }

    /// The names of endings `item` lists, written under `key`, in the order written; refused
    /// where it is no array of strings, and at a name written twice.
    fn ending_names(&self, item: &Item, key: &[&str]) -> Result<Vec<String>, ReadFault> {
        let Some(array) = item.as_array() else {
            return Err(self.wrong_type(item.span(), key, "array", item.type_name()));
        };
        let mut endings: Vec<String> = Vec::new();
        for entry in array {
            let Some(name) = entry.as_str() else {
                return Err(self.wrong_type(entry.span(), key, "string", entry.type_name()));
            };
            if endings.iter().any(|ending| ending == name) {
                return Err(self.fault(
                    entry.span(),
                    FaultKind::EndingTwice {
                        key: path(key),
                        ending: name.to_owned(),
                    },
                ));
            }
            endings.push(name.to_owned());
        }
        Ok(endings)
    }

    /// The endings at which the list the binding written as `binding` under `key` takes goes on,
    /// its `goes_on`, none without the key; refused at the key unless the binding is `each`, and
    /// at an array naming none or one twice.
    // @The endings a list goes on at read from its binding,IMPL_READER_GOES_ON,impl,[CREQ_READER_READS_GOES_ON],[DEC_LIST_GOES_ON_AT_NAMED_ENDINGS]
    fn goes_on(
        &self,
        binding: &dyn TableLike,
        key: &[&str],
        each: bool,
    ) -> Result<Vec<String>, ReadFault> {
        let Some((written, item)) = binding.get_key_value("goes_on") else {
            return Ok(Vec::new());
        };
        let at = [key, &["goes_on"]].concat();
        if !each {
            return Err(self.fault(
                written.span(),
                FaultKind::GoesOnWithoutEach { key: path(&at) },
            ));
        }
        let endings = self.ending_names(item, &at)?;
        if endings.is_empty() {
            return Err(self.fault(item.span(), FaultKind::GoesOnNamesNone { key: path(&at) }));
        }
        Ok(endings)
    }

    /// What `declaration` says a node of its type produces: the output it
    /// declares, needed of a node type that does not route, or a route, the
    /// output refused at its key for a node type that does.
    // @A router's type declares no output and every other one,IMPL_READER_ROUTER_OUTPUT,impl,[CREQ_READER_ROUTER_DECLARES_NO_OUTPUT],[DEC_ROUTER_DECLARES_NO_OUTPUT]
    fn produces(
        &self,
        item: &Item,
        declaration: &dyn TableLike,
        key: &[&str],
        routes: bool,
    ) -> Result<Produces, ReadFault> {
        if !routes {
            let output = self.needed(item, declaration, key, "output")?;
            return self
                .context_type(output, &[key, &["output"]].concat())
                .map(Produces::Output);
        }
        match declaration.get_key_value("output") {
            None => Ok(Produces::Route),
            Some((written, _)) => Err(self.fault(
                written.span(),
                FaultKind::RouterOutput {
                    key: path(&[key, &["output"]].concat()),
                },
            )),
        }
    }

    /// What `declaration` says under `name`, a boolean, or false when it has
    /// none.
    // @Whether a type routes read from its type,IMPL_READER_ROUTES,impl,[CREQ_READER_READS_ROUTES],[DEC_ROUTER_DECLARED]
    fn flag(
        &self,
        declaration: &dyn TableLike,
        key: &[&str],
        name: &str,
    ) -> Result<bool, ReadFault> {
        let Some(item) = declaration.get(name) else {
            return Ok(false);
        };
        item.as_bool().ok_or_else(|| {
            self.wrong_type(
                item.span(),
                &[key, &[name]].concat(),
                "boolean",
                item.type_name(),
            )
        })
    }

    /// A binding taking the workflow's argument for `parameter`, written under `key` as a table of
    /// `argument = true` and any of `each`, what goes beside that but `rounds`, and `label`;
    /// refused at any other key, and where `argument` is not true.
    // @A binding taking the workflow's argument read from argument,IMPL_READER_ARGUMENT,impl,[CREQ_READER_READS_ARGUMENT],[DEC_ARGUMENT_TAKEN_PART_BY_PART]
    fn argument(
        &self,
        parameter: &str,
        table: &dyn TableLike,
        argument: &Item,
        key: &[&str],
    ) -> Result<Binding, ReadFault> {
        self.only(
            table,
            key,
            &["argument", "each", "failed", "goes_on", "most", "label"],
        )?;
        if !self.flag(table, key, "argument")? {
            let key = path(&[key, &["argument"]].concat());
            return Err(self.fault(argument.span(), FaultKind::ArgumentFalse { key }));
        }
        let each = self.flag(table, key, "each")?;
        Ok(Binding {
            parameter: parameter.to_owned(),
            argument: true,
            source: String::new(),
            input: None,
            first: None,
            otherwise: None,
            each,
            failed: self.failed(table, key, each)?,
            failure: false,
            alternatives: Vec::new(),
            label: self.label(table, key)?,
            rounds: None,
            most: self.most(table, key, each)?,
            goes_on: self.goes_on(table, key, each)?,
            ending: None,
        })
    }

    /// One binding, written under `key` as `parameter = source`: the instance's name, a table of
    /// `from` and any of the keys that go with it, `input` needed where no other but `failed` and
    /// `rounds` is, or a table holding `either` or `failure`.
    // @A binding read as an output or an input of an instance,IMPL_READER_ROUTED_INPUT,impl,[CREQ_READER_READS_ROUTED_INPUT],[DEC_ROUTED_INPUT_BOUND_BY_TABLE, DEC_INPUT_OF_ANY_STEP]
    fn binding(&self, parameter: &str, source: &Item, key: &[&str]) -> Result<Binding, ReadFault> {
        let at = [key, &[parameter]].concat();
        if let Some(source) = source.as_str() {
            return Ok(Binding {
                parameter: parameter.to_owned(),
                source: source.to_owned(),
                input: None,
                first: None,
                otherwise: None,
                each: false,
                failed: None,
                failure: false,
                alternatives: Vec::new(),
                label: None,
                rounds: None,
                argument: false,
                most: None,
                goes_on: Vec::new(),
                ending: None,
            });
        }
        let Some(table) = source.as_table_like() else {
            return Err(self.wrong_type(source.span(), &at, "string or table", source.type_name()));
        };
        if let Some(either) = table.get("either") {
            return self.alternatives(parameter, table, either, &at);
        }
        if let Some(argument) = table.get("argument") {
            return self.argument(parameter, table, argument, &at);
        }
        // @A binding taking an instance's failure read from failure,IMPL_READER_FAILURE_SOURCE,impl,[CREQ_READER_READS_PASS_FAILURE],[DEC_PASS_FAILURE_DECLARED_ON_THE_INSTANCE]
        if let Some(failure) = table.get("failure") {
            self.only(table, &at, &["failure", "label"])?;
            return Ok(Binding {
                parameter: parameter.to_owned(),
                source: self
                    .string(failure, &[&at[..], &["failure"]].concat())?
                    .to_owned(),
                input: None,
                first: None,
                otherwise: None,
                each: false,
                failed: None,
                failure: true,
                alternatives: Vec::new(),
                label: self.label(table, &at)?,
                rounds: None,
                argument: false,
                most: None,
                goes_on: Vec::new(),
                ending: None,
            });
        }
        self.only(
            table,
            &at,
            &[
                "from",
                "input",
                "first",
                "otherwise",
                "each",
                "failed",
                "label",
                "rounds",
                "ending",
                "goes_on",
                "most",
            ],
        )?;
        let from = self.needed(source, table, &at, "from")?;
        // @Whether a binding is taken part by part read from it,IMPL_READER_EACH,impl,[CREQ_READER_READS_EACH],[DEC_EACH_DECLARED_ON_THE_BINDING]
        let each = self.flag(table, &at, "each")?;
        let failed = self.failed(table, &at, each)?;
        let rounds = self.rounds(table, &at, each)?;
        let goes_on = self.goes_on(table, &at, each)?;
        let most = self.most(table, &at, each)?;
        let input = if table.contains_key("input")
            || !["first", "otherwise", "each", "label", "ending"]
                .iter()
                .any(|key| table.contains_key(key))
        {
            let input = self.needed(source, table, &at, "input")?;
            Some(
                self.string(input, &[&at[..], &["input"]].concat())?
                    .to_owned(),
            )
        } else {
            None
        };
        Ok(Binding {
            parameter: parameter.to_owned(),
            source: self
                .string(from, &[&at[..], &["from"]].concat())?
                .to_owned(),
            input,
            first: self.text_beside(table, &at, "first")?,
            otherwise: self.text_beside(table, &at, "otherwise")?,
            each,
            failed,
            failure: false,
            alternatives: Vec::new(),
            label: self.label(table, &at)?,
            rounds,
            most,
            goes_on,
            argument: false,
            // @The ending of its source a binding takes read from it,IMPL_READER_BINDING_ENDING,impl,[CREQ_READER_READS_NODE_ENDINGS],[DEC_ENDING_A_BRANCH_OF_ITS_INSTANCE]
            ending: self.optional_string(table, &at, "ending")?,
        })
    }

    /// The most rounds the binding written as `binding` under `key` takes its list in, its
    /// `rounds`, or `None` when it has none; refused at the key unless the binding is `each` and
    /// the value a whole number from 1 up.
    // @A binding's rounds read from it,IMPL_READER_ROUNDS,impl,[CREQ_READER_READS_ROUNDS],[DEC_ROUNDS_DECLARED_ON_THE_EACH_BINDING]
    fn rounds(
        &self,
        binding: &dyn TableLike,
        key: &[&str],
        each: bool,
    ) -> Result<Option<u64>, ReadFault> {
        let Some((written, rounds)) = binding.get_key_value("rounds") else {
            return Ok(None);
        };
        let at = [key, &["rounds"]].concat();
        if !each {
            return Err(self.fault(
                written.span(),
                FaultKind::RoundsWithoutEach { key: path(&at) },
            ));
        }
        let below = FaultKind::RoundsNotPositive { key: path(&at) };
        self.positive(rounds, &at, below).map(Some)
    }

    /// The most parts the binding written as `binding` under `key` takes of its list, its `most`,
    /// or `None` when it has none; refused at the key unless the binding is `each` and has no
    /// `rounds`, and where the value is no whole number from 1 up.
    // @The most parts taken of a list read from its binding,IMPL_READER_MOST,impl,[CREQ_READER_READS_MOST],[DEC_LIST_TAKEN_SHORT_BY_ITS_BINDING]
    fn most(
        &self,
        binding: &dyn TableLike,
        key: &[&str],
        each: bool,
    ) -> Result<Option<u64>, ReadFault> {
        let Some((written, most)) = binding.get_key_value("most") else {
            return Ok(None);
        };
        let at = [key, &["most"]].concat();
        if !each || binding.contains_key("rounds") {
            let kind = match each {
                false => FaultKind::MostWithoutEach { key: path(&at) },
                true => FaultKind::MostBesideRounds { key: path(&at) },
            };
            return Err(self.fault(written.span(), kind));
        }
        let below = FaultKind::MostNotPositive { key: path(&at) };
        self.positive(most, &at, below).map(Some)
    }

    /// `item`, written under `key`, as a whole number from 1 up, or refused where it is written:
    /// as `below` for a smaller one.
    fn positive(&self, item: &Item, key: &[&str], below: FaultKind) -> Result<u64, ReadFault> {
        let Some(number) = item.as_integer() else {
            return Err(self.wrong_type(item.span(), key, "integer", item.type_name()));
        };
        let number = u64::try_from(number).ok().filter(|&number| number > 0);
        number.ok_or_else(|| self.fault(item.span(), below))
    }

    /// The type of a failed part the binding written as `binding` under `key` declares, its
    /// `failed`, or `None` when it declares none; refused at the key unless the binding is `each`.
    // @What a failed part is read from the binding taking the parts,IMPL_READER_FAILED,impl,[CREQ_READER_READS_FAILED],[DEC_ITEM_FAILURE_DECLARED_ON_THE_BINDING]
    fn failed(
        &self,
        binding: &dyn TableLike,
        key: &[&str],
        each: bool,
    ) -> Result<Option<ContextType>, ReadFault> {
        let Some((written, failed)) = binding.get_key_value("failed") else {
            return Ok(None);
        };
        let at = [key, &["failed"]].concat();
        if !each {
            return Err(self.fault(
                written.span(),
                FaultKind::FailedWithoutEach { key: path(&at) },
            ));
        }
        self.context_type(failed, &at).map(Some)
    }

    /// A binding naming several sources, written under `key` as a table holding `either`, an array
    /// of two or more sources, and any `first`, `otherwise` and `label`: each source an instance's
    /// name, or a table of `from` and any of `input` and `ending`, or one of `failure` alone.
    // @A binding naming alternatives read from either,IMPL_READER_EITHER,impl,[CREQ_READER_READS_EITHER],[DEC_ALTERNATIVES_WHERE_THE_RUN_GOES_ON]
    fn alternatives(
        &self,
        parameter: &str,
        table: &dyn TableLike,
        either: &Item,
        key: &[&str],
    ) -> Result<Binding, ReadFault> {
        self.only(table, key, &["either", "first", "otherwise", "label"])?;
        let at = [key, &["either"]].concat();
        let Some(array) = either.as_array() else {
            return Err(self.wrong_type(either.span(), &at, "array", either.type_name()));
        };
        let sources = array
            .iter()
            .map(|entry| self.source(entry, &at))
            .collect::<Result<Vec<Source>, _>>()?;
        let Some((first, rest)) = sources.split_first().filter(|(_, rest)| !rest.is_empty()) else {
            return Err(self.fault(
                either.span(),
                FaultKind::FewerThanTwoSources { key: path(&at) },
            ));
        };
        Ok(Binding {
            parameter: parameter.to_owned(),
            source: first.instance.clone(),
            input: first.input.clone(),
            // @The first context of a binding naming alternatives read beside them,IMPL_READER_EITHER_FIRST,impl,[CREQ_READER_READS_FIRST],[DEC_ALTERNATIVES_WHERE_THE_RUN_GOES_ON]
            first: self.text_beside(table, key, "first")?,
            otherwise: self.text_beside(table, key, "otherwise")?,
            each: false,
            failed: None,
            failure: first.failure,
            alternatives: rest.to_vec(),
            label: self.label(table, key)?,
            rounds: None,
            argument: false,
            most: None,
            goes_on: Vec::new(),
            ending: first.ending.clone(),
        })
    }

    /// One source of a binding's `either`, written under `key`: an instance's name, a table of
    /// `from` and `input` or `ending` or both, or a table holding `failure` alone, the instance
    /// whose failure is carried.
    fn source(&self, entry: &Value, key: &[&str]) -> Result<Source, ReadFault> {
        if let Some(name) = entry.as_str() {
            return Ok(Source {
                instance: name.to_owned(),
                input: None,
                failure: false,
                ending: None,
            });
        }
        let Some(table) = entry.as_inline_table() else {
            return Err(self.wrong_type(entry.span(), key, "string or table", entry.type_name()));
        };
        let table: &dyn TableLike = table;
        if let Some(failure) = table.get("failure") {
            self.only(table, key, &["failure"])?;
            return Ok(Source {
                instance: self
                    .string(failure, &[key, &["failure"]].concat())?
                    .to_owned(),
                input: None,
                failure: true,
                ending: None,
            });
        }
        let named = |name: &str| -> Result<String, ReadFault> {
            let at = [key, &[name]].concat();
            let item = table.get(name).ok_or_else(|| {
                self.fault(entry.span(), FaultKind::MissingKey { key: path(&at) })
            })?;
            Ok(self.string(item, &at)?.to_owned())
        };
        // @A source of an either naming the ending it takes,IMPL_READER_SOURCE_ENDING,impl,[CREQ_READER_READS_NODE_ENDINGS],[DEC_ENDING_A_BRANCH_OF_ITS_INSTANCE]
        self.only(table, key, &["from", "input", "ending"])?;
        let ending = table
            .contains_key("ending")
            .then(|| named("ending"))
            .transpose()?;
        let input = if ending.is_none() || table.contains_key("input") {
            Some(named("input")?)
        } else {
            None
        };
        Ok(Source {
            instance: named("from")?,
            input,
            failure: false,
            ending,
        })
    }

    /// The text the binding written as `binding` under `key` declares under
    /// `name`, `first` or `otherwise`: a table holding `text`, a string, and
    /// nothing else, or `None` when it declares none.
    // @A binding's first context and what is read otherwise read as texts,IMPL_READER_FIRST,impl,[CREQ_READER_READS_FIRST, CREQ_READER_READS_OTHERWISE],[DEC_FIRST_CONTEXT_DECLARED, DEC_OTHERWISE_DECLARED_ON_THE_BINDING]
    fn text_beside(
        &self,
        binding: &dyn TableLike,
        key: &[&str],
        name: &str,
    ) -> Result<Option<String>, ReadFault> {
        let Some(declared) = binding.get(name) else {
            return Ok(None);
        };
        let at = [key, &[name]].concat();
        let table = self.table(declared, &at)?;
        self.only(table, &at, &["text"])?;
        let text = self.needed(declared, table, &at, "text")?;
        Ok(Some(
            self.string(text, &[&at[..], &["text"]].concat())?
                .to_owned(),
        ))
    }

    /// Nothing, or a fault at the first key of `table`, written under `key`,
    /// that is not one of `known`.
    fn only(&self, table: &dyn TableLike, key: &[&str], known: &[&str]) -> Result<(), ReadFault> {
        for (name, _) in table.iter() {
            if !known.contains(&name) {
                let span = table.key(name).and_then(|written| written.span());
                return Err(self.fault(
                    span,
                    FaultKind::UnknownKey {
                        key: path(&[key, &[name]].concat()),
                    },
                ));
            }
        }
        Ok(())
    }

    /// Nothing, or a fault for the `standing` key `declaration` holds, placed
    /// at the key.
    // @A standing output refused at its key,IMPL_READER_NO_STANDING,impl,[CREQ_READER_FAULT_LOCATED],[DEC_STANDING_REFUSED]
    fn no_standing(&self, declaration: &dyn TableLike, key: &[&str]) -> Result<(), ReadFault> {
        match declaration.get_key_value("standing") {
            None => Ok(()),
            Some((written, _)) => Err(self.fault(
                written.span(),
                FaultKind::StandingDeclared {
                    key: path(&[key, &["standing"]].concat()),
                },
            )),
        }
    }

    /// Nothing, or a fault for the `optional` list `declaration` holds, placed
    /// at its key.
    // @An optional list refused at its key,IMPL_READER_NO_OPTIONAL,impl,[CREQ_READER_FAULT_LOCATED],[DEC_OPTIONAL_PARAMETERS_REFUSED, DEC_EVERY_INPUT_REQUIRED]
    fn no_optional(&self, declaration: &dyn TableLike, key: &[&str]) -> Result<(), ReadFault> {
        match declaration.get_key_value("optional") {
            None => Ok(()),
            Some((written, _)) => Err(self.fault(
                written.span(),
                FaultKind::OptionalParameters {
                    key: path(&[key, &["optional"]].concat()),
                },
            )),
        }
    }

    /// The parameters listed under `list`, in the order they are written: each
    /// key a parameter's name, each value its context type.
    fn parameters(
        &self,
        declaration: &dyn TableLike,
        key: &[&str],
        list: &str,
    ) -> Result<Vec<Parameter>, ReadFault> {
        let Some(item) = declaration.get(list) else {
            return Ok(Vec::new());
        };
        let key = [key, &[list]].concat();

        self.table(item, &key)?
            .iter()
            .map(|(name, declared)| {
                Ok(Parameter {
                    name: name.to_owned(),
                    context_type: self.context_type(declared, &[&key[..], &[name]].concat())?,
                })
            })
            .collect()
    }

    /// The context types a node type reads by declaration, in the order written.
    fn globals(
        &self,
        declaration: &dyn TableLike,
        key: &[&str],
    ) -> Result<Vec<ContextType>, ReadFault> {
        let Some(item) = declaration.get("globals") else {
            return Ok(Vec::new());
        };
        let key = [key, &["globals"]].concat();
        let Some(array) = item.as_array() else {
            return Err(self.wrong_type(item.span(), &key, "array", item.type_name()));
        };

        array
            .iter()
            .map(|global| {
                self.context_type_at(global.as_str(), global.type_name(), global.span(), &key)
            })
            .collect()
    }
}

/// A key path as the fault carries it.
fn path(key: &[&str]) -> Vec<String> {
    key.iter().map(|&part| part.to_owned()).collect()
}

/// The line and column of byte `offset` in `text`, counted from one, the column
/// in characters, as toml_edit counts them in its own messages: an offset at or
/// past the end is placed just after the last character, and one inside a
/// character wider than a byte falls back to counting bytes.
pub(crate) fn line_and_column(text: &str, offset: usize) -> (usize, usize) {
    let bytes = text.as_bytes();
    if bytes.is_empty() {
        return (1, offset + 1);
    }

    let within = offset.min(bytes.len() - 1);
    let past_the_end = offset - within;
    let line_start = bytes[..within]
        .iter()
        .rposition(|&byte| byte == b'\n')
        .map_or(0, |newline| newline + 1);
    let line = bytes[..line_start]
        .iter()
        .filter(|&&byte| byte == b'\n')
        .count();
    let column = std::str::from_utf8(&bytes[line_start..=within])
        .map_or(within - line_start, |up_to| up_to.chars().count() - 1);

    (line + 1, column + past_the_end + 1)
}

// --- tests -------------------------------------------------------------------
// Bare functions named after their test cases.

#[cfg(test)]
use crate::catalogue::node_type_document;
#[cfg(test)]
use crate::defect::WiringDefect;
#[cfg(test)]
use crate::wiring::validate_wiring;
#[cfg(test)]
use crate::workflow::{context_type, instance, node_type};
#[cfg(test)]
use proptest::collection::vec;
#[cfg(test)]
use proptest::prelude::*;

// --- documents the tests write -----------------------------------------------
// Written without the writer, and used by the writer's tests too.

/// A workflow document as a test writes it: a definition's worth of names, and
/// the choices about how each is written that a definition has no place for.
#[cfg(test)]
#[derive(Clone, Debug)]
pub(crate) struct Written {
    pub(crate) name: String,
    pub(crate) output: Option<String>,
    /// Whether the instances not written as header tables are dotted keys at
    /// the top of the document rather than inline tables under `[instances]`.
    /// TOML allows one or the other alongside header tables, never both.
    pub(crate) dotted: bool,
    pub(crate) instances: Vec<WrittenInstance>,
}

/// One instance as a test writes it.
#[cfg(test)]
#[derive(Clone, Debug)]
pub(crate) struct WrittenInstance {
    pub(crate) name: String,
    pub(crate) node_type: String,
    pub(crate) bindings: Vec<(String, String)>,
    /// The node types it declares calls to, written as an array when there are
    /// any.
    pub(crate) calls: Vec<String>,
    /// Whether it is a header table of its own, `[instances.<name>]`.
    pub(crate) header: bool,
    /// For a header table, whether its bindings get a header of their own too.
    pub(crate) bindings_header: bool,
}

#[cfg(test)]
impl Written {
    /// The instances in the order the text holds them: TOML writes a table's own
    /// keys before its sub-tables, so every instance that is not a header table
    /// comes first.
    pub(crate) fn in_text_order(&self) -> Vec<&WrittenInstance> {
        let (headers, others): (Vec<_>, Vec<_>) =
            self.instances.iter().partition(|instance| instance.header);
        others.into_iter().chain(headers).collect()
    }

    /// The document's text.
    pub(crate) fn text(&self) -> String {
        let mut text = format!("name = {}\n", quoted(&self.name));
        if let Some(output) = &self.output {
            text += &format!("output = {}\n", quoted(output));
        }

        let others = self.instances.iter().filter(|instance| !instance.header);
        if self.dotted {
            for instance in others {
                let at = format!("instances.{}", key(&instance.name));
                text += &format!("{at}.node_type = {}\n", quoted(&instance.node_type));
                if !instance.calls.is_empty() {
                    text += &format!("{at}.calls = {}\n", array(&instance.calls));
                }
                for (parameter, source) in &instance.bindings {
                    text += &format!("{at}.bindings.{} = {}\n", key(parameter), quoted(source));
                }
            }
        } else {
            let others: Vec<&WrittenInstance> = others.collect();
            if !others.is_empty() {
                text += "\n[instances]\n";
            }
            for instance in others {
                let mut fields = vec![format!("node_type = {}", quoted(&instance.node_type))];
                if !instance.calls.is_empty() {
                    fields.push(format!("calls = {}", array(&instance.calls)));
                }
                if !instance.bindings.is_empty() {
                    fields.push(format!(
                        "bindings = {}",
                        inline_bindings(&instance.bindings)
                    ));
                }
                text += &format!("{} = {{ {} }}\n", key(&instance.name), fields.join(", "));
            }
        }

        for instance in self.instances.iter().filter(|instance| instance.header) {
            let at = format!("instances.{}", key(&instance.name));
            text += &format!("\n[{at}]\nnode_type = {}\n", quoted(&instance.node_type));
            if !instance.calls.is_empty() {
                text += &format!("calls = {}\n", array(&instance.calls));
            }
            if instance.bindings.is_empty() {
                continue;
            }
            if instance.bindings_header {
                text += &format!("\n[{at}.bindings]\n");
                for (parameter, source) in &instance.bindings {
                    text += &format!("{} = {}\n", key(parameter), quoted(source));
                }
            } else {
                text += &format!("bindings = {}\n", inline_bindings(&instance.bindings));
            }
        }
        text
    }

    /// The definition the text describes, read with `catalogue`.
    pub(crate) fn definition(&self, catalogue: &TypeCatalogue) -> WorkflowDefinition {
        WorkflowDefinition {
            name: self.name.clone(),
            node_types: catalogue.node_types().to_vec(),
            instances: self
                .in_text_order()
                .into_iter()
                .map(|written| NodeInstance {
                    name: written.name.clone(),
                    node_type: written.node_type.clone(),
                    bindings: written
                        .bindings
                        .iter()
                        .map(|(parameter, source)| Binding {
                            parameter: parameter.clone(),
                            input: None,
                            source: source.clone(),
                            first: None,
                            otherwise: None,
                            each: false,
                            failed: None,
                            failure: false,
                            alternatives: Vec::new(),
                            label: None,
                            rounds: None,
                            argument: false,
                            most: None,
                            goes_on: Vec::new(),
                            ending: None,
                        })
                        .collect(),
                    calls: written.calls.clone(),
                    uses: Vec::new(),
                    withheld: Vec::new(),
                    branches: Vec::new(),
                    failed: None,
                    label: None,
                    default: None,
                    after: Vec::new(),
                })
                .collect(),
            designated_outputs: self.output.iter().cloned().collect(),
            endings: Vec::new(),
            globals: Vec::new(),
        }
    }
}

/// `name` as a TOML key: bare where TOML allows it, quoted otherwise.
#[cfg(test)]
fn key(name: &str) -> String {
    let bare = !name.is_empty()
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-');
    if bare { name.to_owned() } else { quoted(name) }
}

/// `value` as a TOML basic string.
#[cfg(test)]
fn quoted(value: &str) -> String {
    format!("\"{}\"", value.replace('\\', "\\\\").replace('"', "\\\""))
}

/// `names` as a TOML array written the way a person might: padded inside its
/// brackets, and its first name as a literal string where TOML allows one - not
/// the writer's own way of writing one.
#[cfg(test)]
fn array(names: &[String]) -> String {
    let items: Vec<String> = names
        .iter()
        .enumerate()
        .map(|(position, name)| {
            if position == 0 && !name.contains('\'') && !name.contains('\n') {
                format!("'{name}'")
            } else {
                quoted(name)
            }
        })
        .collect();
    format!("[ {} ]", items.join(" , "))
}

#[cfg(test)]
fn inline_bindings(bindings: &[(String, String)]) -> String {
    let pairs: Vec<String> = bindings
        .iter()
        .map(|(parameter, source)| format!("{} = {}", key(parameter), quoted(source)))
        .collect();
    format!("{{ {} }}", pairs.join(", "))
}

/// Where the names a written document holds are drawn from.
#[cfg(test)]
#[derive(Clone, Copy)]
pub(crate) struct Pools {
    /// Node types an instance may name.
    pub(crate) types: &'static [&'static str],
    /// Parameters a binding may fill.
    pub(crate) parameters: &'static [&'static str],
    /// Names a binding or the output may give besides the instances'.
    pub(crate) strangers: &'static [&'static str],
}

/// Names an instance may have, some of which TOML only takes quoted.
#[cfg(test)]
const INSTANCE_NAMES: [&str; 6] = ["a", "b", "fetch", "review", "two words", "x-1"];

/// Written workflow documents of every shape the format allows: instances as
/// header tables, inline tables and dotted keys, bindings inline and under a
/// header of their own, and an output or none - naming what `pools` offers.
#[cfg(test)]
pub(crate) fn any_written(pools: Pools) -> impl Strategy<Value = Written> {
    let shapes = vec(
        (
            any::<usize>(),
            any::<bool>(),
            any::<bool>(),
            vec((any::<usize>(), any::<usize>()), 0..=3),
            vec(any::<usize>(), 0..=3),
        ),
        INSTANCE_NAMES.len(),
    );
    (
        proptest::sample::subsequence(INSTANCE_NAMES.to_vec(), 0..=5).prop_shuffle(),
        shapes,
        "[a-zA-Z0-9 _\u{df}-]{0,10}",
        proptest::option::of(any::<usize>()),
        any::<bool>(),
    )
        .prop_map(move |(names, shapes, name, output, dotted)| {
            let named = |pick: usize| {
                let count = names.len() + pools.strangers.len();
                (count > 0).then(|| {
                    let pick = pick % count;
                    names
                        .get(pick)
                        .copied()
                        .unwrap_or_else(|| pools.strangers[pick - names.len()])
                        .to_owned()
                })
            };
            let instances = names
                .iter()
                .zip(&shapes)
                .map(
                    |(&instance, (declared, header, bindings_header, wires, calls))| {
                        let mut bindings: Vec<(String, String)> = Vec::new();
                        for &(parameter, source) in wires {
                            let parameter = pools.parameters[parameter % pools.parameters.len()];
                            let Some(source) = named(source) else {
                                continue;
                            };
                            if bindings.iter().all(|(filled, _)| filled != parameter) {
                                bindings.push((parameter.to_owned(), source));
                            }
                        }
                        WrittenInstance {
                            name: instance.to_owned(),
                            node_type: pools.types[declared % pools.types.len()].to_owned(),
                            bindings,
                            calls: calls
                                .iter()
                                .map(|&call| pools.types[call % pools.types.len()].to_owned())
                                .collect(),
                            header: *header,
                            bindings_header: *bindings_header,
                        }
                    },
                )
                .collect();
            Written {
                name,
                output: output.and_then(named),
                dotted,
                instances,
            }
        })
}

/// The node types most workflow documents here are read with.
#[cfg(test)]
pub(crate) fn catalogue() -> TypeCatalogue {
    TypeCatalogue::gather(vec![node_type_document(
        "types.toml",
        vec![
            node_type("source", &[], "note"),
            node_type("sink", &[("input", "note")], "note"),
        ],
    )])
    .expect("two distinct types gather")
}

/// Names that all resolve against `catalogue()`, so a reader that looked them
/// up would still read every document drawn from them.
#[cfg(test)]
const RESOLVABLE: Pools = Pools {
    types: &["source", "sink"],
    parameters: &["input", "hint"],
    strangers: &[],
};

#[cfg(test)]
proptest! {
    /// Any list of distinct names, written as a node type's required parameters,
    /// reads back in the order written - in an inline table, in dotted keys and
    /// under a header of their own, each in the order generated and
    /// reverse-sorted - and the whole declaration is compared.
    #[test]
    fn parameter_order_is_kept(names in vec("[a-z]{1,6}", 1..=8)) {
        let mut given: Vec<String> = Vec::new();
        for name in names {
            if !given.contains(&name) {
                given.push(name);
            }
        }
        let mut reversed = given.clone();
        reversed.sort();
        reversed.reverse();

        let mut text = String::new();
        let mut expected = Vec::new();
        for (label, order) in [("given", &given), ("reversed", &reversed)] {
            let inline: Vec<String> = order.iter().map(|name| format!("{name} = \"note\"")).collect();
            text += &format!(
                "[types.{label}_inline]\noutput = \"note\"\nrequired = {{ {} }}\n\n",
                inline.join(", ")
            );
            text += &format!("[types.{label}_dotted]\noutput = \"note\"\n");
            for name in order.iter() {
                text += &format!("required.{name} = \"note\"\n");
            }
            text += &format!("\n[types.{label}_header]\noutput = \"note\"\n\n[types.{label}_header.required]\n");
            for name in order.iter() {
                text += &format!("{name} = \"note\"\n");
            }
            text += "\n";

            let declared: Vec<(&str, &str)> = order.iter().map(|name| (name.as_str(), "note")).collect();
            for form in ["inline", "dotted", "header"] {
                expected.push(node_type(&format!("{label}_{form}"), &declared, "note"));
            }
        }

        let read = read_node_types("types.toml", &text);
        prop_assert_eq!(read.map(|document| document.node_types), Ok(expected));
    }
}

#[test]
fn lists_kept_apart() {
    // Written globals, then required - an order other than the model's - each
    // list declaring its own context types, with keys the model does not name
    // at the top and on a type.
    let text = "\
[editor]
zoom = 2

[types.review]
colour = \"teal\"
globals = [\"policy\", \"style\"]
required = { diff = \"diff\", notes = \"summary\", hint = \"note\" }
output = \"summary\"

[types.bare]
output = \"note\"
";

    let read = read_node_types("types.toml", text).expect("the document reads");
    assert_eq!(
        read.node_types(),
        [
            node_type(
                "review",
                &[("diff", "diff"), ("notes", "summary"), ("hint", "note")],
                "summary"
            )
            .with_globals(&["policy", "style"]),
            // Declaring neither is a type with two empty lists and its output,
            // not a fault.
            node_type("bare", &[], "note"),
        ]
    );
    assert_eq!(read.document(), "types.toml");
}

#[test]
fn empty_context_type_is_a_fault() {
    // A parameter, an output and a global each declared with the context type
    // "", each a fault at that value.
    let cases = [
        (
            "parameter.toml",
            "[types.t]\noutput = \"note\"\nrequired = { input = \"\" }\n",
            (3, 22),
            vec!["types", "t", "required", "input"],
        ),
        (
            "output.toml",
            "# a type producing nothing nameable\n[types.t]\noutput = \"\"\n",
            (3, 10),
            vec!["types", "t", "output"],
        ),
        (
            "global.toml",
            "[types.t]\noutput = \"note\"\nglobals = [\"policy\", \"\"]\n",
            (3, 22),
            vec!["types", "t", "globals"],
        ),
    ];

    for (document, text, place, key) in cases {
        let fault = read_node_types(document, text).expect_err("an empty type name is refused");
        assert_eq!(
            (fault.document(), fault.line(), fault.column()),
            (document, place.0, place.1),
            "{fault}"
        );
        assert_eq!(
            fault.kind(),
            &FaultKind::InvalidContextType {
                key: key.iter().map(|&part| part.to_owned()).collect(),
                reason: InvalidTypeName::Empty,
            }
        );
    }
}

#[cfg(test)]
proptest! {
    /// For any document written in any of the forms TOML allows, reading gives
    /// exactly what was written - the name, every instance with its type and
    /// bindings, and the output or none - and the catalogue's declarations as its
    /// node types.
    #[test]
    fn reads_what_is_written(written in any_written(RESOLVABLE)) {
        let catalogue = catalogue();
        let read = read_workflow("workflow.toml", &written.text(), &catalogue);
        prop_assert_eq!(
            read.map(|(definition, _)| definition),
            Ok(written.definition(&catalogue))
        );
    }
}

#[test]
fn absent_output_is_no_output() {
    // One instance, and no output designated.
    let text = "name = \"lonely\"\n\n[instances.only]\nnode_type = \"source\"\n";
    let (definition, _) = read_workflow("lonely.toml", text, &catalogue()).expect("it reads");

    assert_eq!(definition.designated_outputs, Vec::<String>::new());
    // And what holds afterwards: the absence is refused where every other wiring
    // defect is, by the validator, rather than lost.
    assert_eq!(
        validate_wiring(&definition),
        vec![WiringDefect::SignatureOutputs {
            definition: "lonely".to_owned(),
            designated: 0,
        }]
    );
}

#[test]
fn unnamed_keys_are_read() {
    // A table at the top and keys on each instance that the model does not
    // name - the document every editor produces.
    let annotated = "\
# laid out by an editor
name = \"review\"
output = \"b\"
version = 3

[editor]
zoom = 2
grid = { snap = true }

[instances.a]
node_type = \"source\"
position = [10, 20]
colour = \"teal\"

[instances.b]
node_type = \"sink\"
note = \"checked by hand\"
bindings = { input = \"a\" }
";
    let catalogue = catalogue();
    let (definition, _) = read_workflow("annotated.toml", annotated, &catalogue).expect("it reads");

    assert_eq!(
        definition,
        WorkflowDefinition {
            name: "review".to_owned(),
            node_types: catalogue.node_types().to_vec(),
            instances: vec![
                instance("a", "source", &[]),
                instance("b", "sink", &[("input", "a")]),
            ],
            designated_outputs: vec!["b".to_owned()],
            endings: Vec::new(),
            globals: Vec::new(),
        }
    );
}

#[test]
fn empty_documents_read() {
    let catalogue = catalogue();

    let (nothing, _) =
        read_workflow("empty.toml", "name = \"empty\"\n", &catalogue).expect("no instances reads");
    assert_eq!(
        nothing,
        WorkflowDefinition {
            name: "empty".to_owned(),
            node_types: catalogue.node_types().to_vec(),
            instances: Vec::new(),
            designated_outputs: Vec::new(),
            endings: Vec::new(),
            globals: Vec::new(),
        }
    );
    // A wiring question, and the one the validator refuses for its signature
    // alone.
    assert_eq!(
        validate_wiring(&nothing),
        vec![WiringDefect::SignatureOutputs {
            definition: "empty".to_owned(),
            designated: 0,
        }]
    );

    // No bindings anywhere: one instance without the key, one with an empty
    // table under it.
    let unwired = "\
name = \"unwired\"

[instances.a]
node_type = \"sink\"

[instances.b]
node_type = \"sink\"
bindings = {}
";
    let (definition, _) = read_workflow("unwired.toml", unwired, &catalogue).expect("it reads");
    assert_eq!(
        definition.instances,
        vec![instance("a", "sink", &[]), instance("b", "sink", &[])]
    );
}

#[test]
fn faults_carry_their_place() {
    // The four ways a workflow document cannot be read, each under a name of its
    // own, the places read from the fault's fields.
    let key = |parts: &[&str]| parts.iter().map(|&part| part.to_owned()).collect();
    let cases = [
        (
            "not-toml.toml",
            "name = \"w\"\n[instances.a\nnode_type = \"source\"\n",
            (2, 13),
            FaultKind::Syntax {
                message: "unclosed table, expected `]`".to_owned(),
            },
        ),
        // The wrong value follows a two-byte character on its line: its column
        // is 38 in characters, and 39 counted from the span's bytes.
        (
            "wrong-type.toml",
            "name = \"w\"\n\n[instances.b]\nnode_type = \"sink\"\nbindings = { \"stra\u{df}e\" = \"a\", input = 5 }\n",
            (5, 38),
            FaultKind::WrongType {
                key: key(&["instances", "b", "bindings", "input"]),
                expected: "string or table",
                found: "integer",
            },
        ),
        (
            "untyped.toml",
            "name = \"w\"\n\n[instances.a]\nbindings = { input = \"b\" }\n",
            (3, 1),
            FaultKind::MissingKey {
                key: key(&["instances", "a", "node_type"]),
            },
        ),
        (
            "repeated.toml",
            "name = \"w\"\n\n[instances.a]\nnode_type = \"source\"\n\n[instances.a]\nnode_type = \"sink\"\n",
            (6, 12),
            FaultKind::Syntax {
                message: "duplicate key".to_owned(),
            },
        ),
    ];

    for (document, text, (line, column), kind) in cases {
        let fault = read_workflow(document, text, &catalogue()).expect_err("it is refused");
        assert_eq!(
            (fault.document(), fault.line(), fault.column(), fault.kind()),
            (document, line, column, &kind),
            "{fault}"
        );
    }
}

/// The line and column in the first line of a toml_edit refusal's message.
#[cfg(test)]
fn place_in_message(message: &str) -> Option<(usize, usize)> {
    let rest = message.strip_prefix("TOML parse error at line ")?;
    let (line, rest) = rest.split_once(", column ")?;
    let column = rest.split(|c: char| !c.is_ascii_digit()).next()?;
    Some((line.parse().ok()?, column.parse().ok()?))
}

/// A valid document - a workflow or a node type document - with characters
/// deleted, inserted or swapped, or one value replaced by a value of another
/// kind.
// @Nearly valid text for the reader,TRACE_READER_NEAR_VALID,trace,[],[NOTE_READER_NEAR_VALID_TEXT]
#[cfg(test)]
fn nearly_valid() -> impl Strategy<Value = String> {
    const TYPES: &str = "\
[types.review]
globals = [\"policy\"]
required = { diff = \"diff\", hint = \"note\" }
output = \"summary\"
";
    const PERMISSIVE: Pools = Pools {
        types: &["source", "sink", "ghost"],
        parameters: &["input", "hint"],
        strangers: &["missing"],
    };
    const OTHER_KINDS: [&str; 6] = ["5", "true", "[]", "{}", "\"s\"", "1979-05-27"];
    (
        any_written(PERMISSIVE),
        any::<bool>(),
        0..4usize,
        any::<usize>(),
        any::<usize>(),
        any::<char>(),
    )
        .prop_map(|(written, types, change, at, other, inserted)| {
            let text = if types {
                TYPES.to_owned()
            } else {
                written.text()
            };
            if change == 3 {
                // One value, the rest of its line after " = ", replaced.
                let assignments: Vec<usize> =
                    text.match_indices(" = ").map(|(at, _)| at + 3).collect();
                if assignments.is_empty() {
                    return text;
                }
                let start = assignments[at % assignments.len()];
                let end = text[start..]
                    .find('\n')
                    .map_or(text.len(), |line| start + line);
                return format!(
                    "{}{}{}",
                    &text[..start],
                    OTHER_KINDS[other % OTHER_KINDS.len()],
                    &text[end..]
                );
            }

            let mut text: Vec<char> = text.chars().collect();
            if text.is_empty() {
                return String::new();
            }
            let at = at % text.len();
            match change {
                0 => {
                    let end = (at + 1 + other % 4).min(text.len());
                    text.drain(at..end);
                }
                1 => text.insert(at, inserted),
                _ => {
                    let other = other % text.len();
                    text.swap(at, other);
                }
            }
            text.into_iter().collect()
        })
}

#[cfg(test)]
proptest! {
    /// For any text, reading it as either kind of document returns what it
    /// describes or a refusal with a place, and never ends the run. Where the
    /// parser is what refused the text, the place is the one its own message
    /// gives, since a caller sees the two side by side.
    #[test]
    fn any_text_is_read_or_refused(text in prop_oneof![any::<String>(), nearly_valid()]) {
        let read_as_workflow = read_workflow("any.toml", &text, &catalogue()).map(|_| ());
        let read_as_types = read_node_types("any.toml", &text).map(|_| ());

        for fault in [read_as_workflow, read_as_types].into_iter().filter_map(Result::err) {
            prop_assert_eq!(fault.document(), "any.toml");
            prop_assert!(fault.line() >= 1 && fault.column() >= 1, "{}", fault);
            if let FaultKind::Syntax { .. } = fault.kind() {
                let message = Document::parse(text.as_str())
                    .expect_err("the parser refused it")
                    .to_string();
                prop_assert_eq!(
                    Some((fault.line(), fault.column())),
                    place_in_message(&message),
                    "{}",
                    message
                );
            }
        }
    }
}

#[test]
fn every_wiring_defect_reads() {
    // An instance of a type no document declares, a binding to an instance that
    // is not there, a wire whose ends declare different context types, a
    // binding to a parameter its type does not declare, and no output. Each is
    // a name, or an absent key, and the text is fine.
    let text = "\
name = \"broken\"

[instances.b]
node_type = \"not-declared\"

[instances.c]
node_type = \"sink\"
bindings = { input = \"deleted\" }

[instances.d]
node_type = \"sink\"
bindings = { input = \"e\" }

[instances.e]
node_type = \"differ\"

[instances.f]
node_type = \"differ\"
bindings = { nonesuch = \"e\" }
";
    let catalogue = TypeCatalogue::gather(vec![node_type_document(
        "types.toml",
        vec![
            node_type("sink", &[("input", "note")], "note"),
            node_type("differ", &[], "diff"),
        ],
    )])
    .expect("two distinct types gather");

    let (definition, _) = read_workflow("broken.toml", text, &catalogue).expect("it reads");

    // The point of the case: all five reach the validator together. A reader
    // that looked one name up would report that one alone.
    assert_eq!(
        validate_wiring(&definition),
        vec![
            WiringDefect::UnresolvedNodeType {
                instance: "b".to_owned(),
                unresolved: "not-declared".to_owned(),
            },
            WiringDefect::UnresolvedInstance {
                instance: "c".to_owned(),
                parameter: "input".to_owned(),
                unresolved: "deleted".to_owned(),
            },
            WiringDefect::ContextTypeDisagreement {
                instance: "d".to_owned(),
                parameter: "input".to_owned(),
                expected: context_type("note"),
                produced: context_type("diff"),
            },
            WiringDefect::UndeclaredParameter {
                instance: "f".to_owned(),
                parameter: "nonesuch".to_owned(),
            },
            WiringDefect::SignatureOutputs {
                definition: "broken".to_owned(),
                designated: 0,
            },
        ]
    );

    // The one wiring defect that cannot share a document with those: an output
    // naming no instance, where the first document has no output at all.
    let text = "\
name = \"renamed\"
output = \"nowhere\"

[instances.a]
node_type = \"differ\"
";
    let (definition, _) = read_workflow("renamed.toml", text, &catalogue).expect("it reads");
    assert_eq!(
        validate_wiring(&definition),
        vec![WiringDefect::UnresolvedOutput {
            definition: "renamed".to_owned(),
            unresolved: "nowhere".to_owned(),
        }]
    );
}

#[test]
fn entry_mark_refused() {
    let key = |parts: &[&str]| parts.iter().map(|&part| part.to_owned()).collect();
    let cases = [
        // Under a header, after the node type, and false: any value is refused.
        (
            "header.toml",
            "name = \"w\"\n\n[instances.a]\nnode_type = \"source\"\nentry = false\n",
            (5, 1),
        ),
        // Inline, before the node type.
        (
            "inline.toml",
            "name = \"w\"\n\n[instances]\na = { entry = true, node_type = \"source\" }\n",
            (4, 7),
        ),
    ];

    for (document, text, (line, column)) in cases {
        let fault = read_workflow(document, text, &catalogue()).expect_err("it is refused");
        assert_eq!(
            (fault.document(), fault.line(), fault.column(), fault.kind()),
            (
                document,
                line,
                column,
                &FaultKind::EntryMarked {
                    key: key(&["instances", "a", "entry"])
                }
            ),
            "{fault}"
        );
    }

    // The control: the same instance unmarked reads.
    let (definition, _) = read_workflow(
        "unmarked.toml",
        "name = \"w\"\n\n[instances.a]\nnode_type = \"source\"\n",
        &catalogue(),
    )
    .expect("an unmarked instance reads");
    assert_eq!(definition.instances.len(), 1);
}

#[test]
fn routes_read() {
    let text = "[types.route]\nroutes = true\n\n[types.draft]\noutput = \"note\"\nroutes = false\n\n[types.review]\noutput = \"note\"\n";
    let read = read_node_types("types.toml", text).expect("it reads");
    let routes: Vec<(&str, bool)> = read
        .node_types()
        .iter()
        .map(|declared| (declared.name.as_str(), declared.routes()))
        .collect();
    assert_eq!(
        routes,
        [("route", true), ("draft", false), ("review", false)]
    );

    // A value that is not a boolean is refused where it is written.
    let fault = read_node_types(
        "wrong.toml",
        "[types.route]\noutput = \"note\"\nroutes = 1\n",
    )
    .expect_err("a number is not a boolean");
    assert_eq!(
        (fault.line(), fault.column(), fault.kind()),
        (
            3,
            10,
            &FaultKind::WrongType {
                key: vec!["types".to_owned(), "route".to_owned(), "routes".to_owned()],
                expected: "boolean",
                found: "integer",
            }
        )
    );
}

#[test]
fn router_output_refused() {
    // A router declaring an output, refused at the key, line and column.
    let fault = read_node_types(
        "types.toml",
        "[types.ok]\noutput = \"note\"\n\n[types.route]\nroutes = true\noutput = \"note\"\n",
    )
    .expect_err("a router declares no output");
    assert_eq!(
        (fault.line(), fault.column(), fault.kind()),
        (
            6,
            1,
            &FaultKind::RouterOutput {
                key: vec!["types".to_owned(), "route".to_owned(), "output".to_owned()],
            }
        )
    );
    assert!(
        fault.to_string().contains("a router, which makes none"),
        "{fault}"
    );

    // A node type that does not route still needs its output.
    let fault = read_node_types("types.toml", "[types.plain]\nroutes = false\n")
        .expect_err("a node that does not route declares its output");
    assert!(
        matches!(fault.kind(), FaultKind::MissingKey { key } if key.join(".") == "types.plain.output"),
        "{fault:?}"
    );

    // The controls: a router declaring none reads without an output, and a
    // node type declaring one reads it.
    let read = read_node_types(
        "types.toml",
        "[types.route]\nroutes = true\n\n[types.plain]\noutput = \"note\"\n",
    )
    .expect("it reads");
    let outputs: Vec<(&str, Option<&str>)> = read
        .node_types()
        .iter()
        .map(|declared| {
            (
                declared.name.as_str(),
                declared.output().map(|t| t.as_str()),
            )
        })
        .collect();
    assert_eq!(outputs, [("route", None), ("plain", Some("note"))]);
}

#[test]
fn branches_read() {
    // In either TOML form, each branch's instances in the order written, the
    // branches in the order written.
    for text in [
        "name = \"w\"\n\n[instances.r]\nnode_type = \"source\"\nbranches = { again = [\"d\", \"r\"], done = [\"f\"], stop = [] }\n",
        "name = \"w\"\n\n[instances.r]\nnode_type = \"source\"\n\n[instances.r.branches]\nagain = [\"d\", \"r\"]\ndone = [\"f\"]\nstop = []\n",
    ] {
        let (definition, _) = read_workflow("w.toml", text, &catalogue()).expect("it reads");
        let branches: Vec<(&str, Vec<&str>)> = definition.instances[0]
            .branches
            .iter()
            .map(|b| {
                (
                    b.name.as_str(),
                    b.instances.iter().map(String::as_str).collect(),
                )
            })
            .collect();
        assert_eq!(
            branches,
            [
                ("again", vec!["d", "r"]),
                ("done", vec!["f"]),
                ("stop", vec![])
            ],
            "{text}"
        );
    }

    // An instance declaring none has none.
    let (definition, _) = read_workflow(
        "w.toml",
        "name = \"w\"\n\n[instances.r]\nnode_type = \"source\"\n",
        &catalogue(),
    )
    .expect("it reads");
    assert!(definition.instances[0].branches.is_empty());

    // Each wrong kind is refused where it is written.
    let key = |parts: &[&str]| parts.iter().map(|&p| p.to_owned()).collect::<Vec<_>>();
    for (text, place, kind) in [
        (
            "name = \"w\"\n[instances.r]\nnode_type = \"source\"\nbranches = [\"d\"]\n",
            (4, 12),
            FaultKind::WrongType {
                key: key(&["instances", "r", "branches"]),
                expected: "table",
                found: "array",
            },
        ),
        (
            "name = \"w\"\n[instances.r]\nnode_type = \"source\"\nbranches = { again = \"d\" }\n",
            (4, 22),
            FaultKind::WrongType {
                key: key(&["instances", "r", "branches", "again"]),
                expected: "array",
                found: "string",
            },
        ),
        (
            "name = \"w\"\n[instances.r]\nnode_type = \"source\"\nbranches = { again = [\"d\", 1] }\n",
            (4, 28),
            FaultKind::WrongType {
                key: key(&["instances", "r", "branches", "again"]),
                expected: "string",
                found: "integer",
            },
        ),
    ] {
        let fault = read_workflow("w.toml", text, &catalogue()).expect_err(text);
        assert_eq!(
            ((fault.line(), fault.column()), fault.kind()),
            (place, &kind),
            "{text}"
        );
    }
}

#[test]
fn routed_input_read() {
    let key = |parts: &[&str]| {
        parts
            .iter()
            .map(|&part| part.to_owned())
            .collect::<Vec<_>>()
    };
    let text = "name = \"w\"\n\n[instances.next]\nnode_type = \"sink\"\nbindings = { input = { from = \"router\", input = \"draft\" }, hint = \"writer\" }\n";
    let (definition, _) = read_workflow("w.toml", text, &catalogue()).expect("it reads");
    let bindings: Vec<(&str, &str, Option<&str>)> = definition.instances[0]
        .bindings
        .iter()
        .map(|b| (b.parameter.as_str(), b.source.as_str(), b.input.as_deref()))
        .collect();
    // The table is the router's input `draft`, and the name beside it
    // another instance's output.
    assert_eq!(
        bindings,
        [("input", "router", Some("draft")), ("hint", "writer", None)]
    );

    // A table missing its input, and one holding a key besides the two, are
    // refused where they are written.
    let missing = read_workflow(
        "missing.toml",
        "name = \"w\"\n\n[instances.next]\nnode_type = \"sink\"\nbindings = { input = { from = \"router\" } }\n",
        &catalogue(),
    )
    .expect_err("no input");
    assert_eq!(
        (missing.line(), missing.column(), missing.kind()),
        (
            5,
            22,
            &FaultKind::MissingKey {
                key: key(&["instances", "next", "bindings", "input", "input"])
            }
        )
    );
    let extra = read_workflow(
        "extra.toml",
        "name = \"w\"\n\n[instances.next]\nnode_type = \"sink\"\nbindings = { input = { from = \"router\", input = \"draft\", as = \"x\" } }\n",
        &catalogue(),
    )
    .expect_err("a third key");
    assert_eq!(
        (extra.line(), extra.column(), extra.kind()),
        (
            5,
            58,
            &FaultKind::UnknownKey {
                key: key(&["instances", "next", "bindings", "input", "as"])
            }
        )
    );
}

#[test]
fn first_read() {
    let key = |parts: &[&str]| {
        parts
            .iter()
            .map(|&part| part.to_owned())
            .collect::<Vec<_>>()
    };
    let read = |text: &str| read_workflow("w.toml", text, &catalogue());

    // On a router's input, on an output, written inline or as tables of their
    // own, and with a line break in the text: each is read as written.
    let text = "name = \"w\"\n\n[instances.next]\nnode_type = \"sink\"\nbindings = { input = { from = \"router\", input = \"draft\", first = { text = \"\" } }, hint = { from = \"next\", first = { text = \"goal 1\\npass 1\" } } }\n";
    let (definition, _) = read(text).expect("it reads");
    let bindings: Vec<(&str, &str, Option<&str>, Option<&str>)> = definition.instances[0]
        .bindings
        .iter()
        .map(|b| {
            (
                b.parameter.as_str(),
                b.source.as_str(),
                b.input.as_deref(),
                b.first.as_deref(),
            )
        })
        .collect();
    assert_eq!(
        bindings,
        [
            ("input", "router", Some("draft"), Some("")),
            ("hint", "next", None, Some("goal 1\npass 1")),
        ]
    );
    let tables = "name = \"w\"\n\n[instances.next]\nnode_type = \"sink\"\n\n[instances.next.bindings.hint]\nfrom = \"next\"\n\n[instances.next.bindings.hint.first]\ntext = \"\"\"\nstart\nnotes:\n\"\"\"\n";
    let (definition, _) = read(tables).expect("it reads");
    assert_eq!(
        definition.instances[0].bindings[0].first.as_deref(),
        Some("start\nnotes:\n")
    );
    // A binding declaring none has none.
    let (definition, _) = read(
        "name = \"w\"\n\n[instances.next]\nnode_type = \"sink\"\nbindings = { hint = \"next\" }\n",
    )
    .expect("it reads");
    assert_eq!(definition.instances[0].bindings[0].first, None);

    // A first context that is no table, holds no text, holds a text that is
    // no string, or holds a key besides it, is refused where it is written.
    let refused = |bindings: &str| {
        let fault = read(&format!(
            "name = \"w\"\n\n[instances.next]\nnode_type = \"sink\"\nbindings = {bindings}\n"
        ))
        .expect_err("refused");
        (fault.line(), fault.column(), fault.kind().clone())
    };
    let at = |last: &[&str]| key(&[&["instances", "next", "bindings", "hint"][..], last].concat());
    assert_eq!(
        refused("{ hint = { from = \"next\", first = \"\" } }"),
        (
            5,
            46,
            FaultKind::WrongType {
                key: at(&["first"]),
                expected: "table",
                found: "string"
            }
        )
    );
    assert_eq!(
        refused("{ hint = { from = \"next\", first = {} } }"),
        (
            5,
            46,
            FaultKind::MissingKey {
                key: at(&["first", "text"])
            }
        )
    );
    assert_eq!(
        refused("{ hint = { from = \"next\", first = { text = 1 } } }"),
        (
            5,
            55,
            FaultKind::WrongType {
                key: at(&["first", "text"]),
                expected: "string",
                found: "integer"
            }
        )
    );
    assert_eq!(
        refused("{ hint = { from = \"next\", first = { text = \"\", file = \"x\" } } }"),
        (
            5,
            59,
            FaultKind::UnknownKey {
                key: at(&["first", "file"])
            }
        )
    );
}

#[test]
fn each_read() {
    let key = |parts: &[&str]| {
        parts
            .iter()
            .map(|&part| part.to_owned())
            .collect::<Vec<_>>()
    };
    let read = |text: &str| read_workflow("w.toml", text, &catalogue());

    // Taken part by part, with no input; on a router's input; said false; and
    // a binding by name alone: each read as written.
    let text = "name = \"w\"\n\n[instances.next]\nnode_type = \"sink\"\nbindings = { input = { from = \"split\", each = true }, hint = { from = \"router\", input = \"draft\", each = true }, more = { from = \"other\", each = false }, plain = \"writer\" }\n";
    let (definition, _) = read(text).expect("it reads");
    let bindings: Vec<(&str, &str, Option<&str>, bool)> = definition.instances[0]
        .bindings
        .iter()
        .map(|b| {
            (
                b.parameter.as_str(),
                b.source.as_str(),
                b.input.as_deref(),
                b.each,
            )
        })
        .collect();
    assert_eq!(
        bindings,
        [
            ("input", "split", None, true),
            ("hint", "router", Some("draft"), true),
            ("more", "other", None, false),
            ("plain", "writer", None, false),
        ]
    );
    let tables = "name = \"w\"\n\n[instances.next]\nnode_type = \"sink\"\n\n[instances.next.bindings.input]\nfrom = \"split\"\neach = true\n";
    let (definition, _) = read(tables).expect("it reads");
    assert!(definition.instances[0].bindings[0].each);
    assert_eq!(definition.instances[0].bindings[0].input, None);
    // Beside a first context the reader reads both; whether they may stand
    // together is the validator's to say.
    let (definition, _) = read(
        "name = \"w\"\n\n[instances.next]\nnode_type = \"sink\"\nbindings = { input = { from = \"next\", first = { text = \"\" }, each = true } }\n",
    )
    .expect("it reads");
    let binding = &definition.instances[0].bindings[0];
    assert_eq!(
        (
            binding.input.as_deref(),
            binding.first.as_deref(),
            binding.each
        ),
        (None, Some(""), true)
    );

    // `each` other than a boolean is refused where it is written, and a table
    // with neither `each` nor `first` still needs its input.
    let refused = |bindings: &str| {
        let fault = read(&format!(
            "name = \"w\"\n\n[instances.next]\nnode_type = \"sink\"\nbindings = {bindings}\n"
        ))
        .expect_err("refused");
        (fault.line(), fault.column(), fault.kind().clone())
    };
    assert_eq!(
        refused("{ input = { from = \"split\", each = \"yes\" } }"),
        (
            5,
            47,
            FaultKind::WrongType {
                key: key(&["instances", "next", "bindings", "input", "each"]),
                expected: "boolean",
                found: "string"
            }
        )
    );
    assert_eq!(
        refused("{ input = { from = \"split\" } }"),
        (
            5,
            22,
            FaultKind::MissingKey {
                key: key(&["instances", "next", "bindings", "input", "input"])
            }
        )
    );
}

#[test]
fn failed_read() {
    let key = |parts: &[&str]| {
        parts
            .iter()
            .map(|&part| part.to_owned())
            .collect::<Vec<_>>()
    };
    let document = |bindings: &str| {
        format!("name = \"w\"\n\n[instances.next]\nnode_type = \"sink\"\nbindings = {bindings}\n")
    };
    let read = |bindings: &str| read_workflow("w.toml", &document(bindings), &catalogue());

    // Beside each, as an inline table and as a table of its own; a binding taken part by part
    // without it says nothing of a failed part.
    let (definition, _) =
        read("{ input = { from = \"split\", each = true, failed = \"lost\" }, more = { from = \"other\", each = true } }")
            .expect("it reads");
    let failed: Vec<Option<&str>> = definition.instances[0]
        .bindings
        .iter()
        .map(|binding| binding.failed.as_ref().map(ContextType::as_str))
        .collect();
    assert_eq!(failed, [Some("lost"), None]);
    let tables = "name = \"w\"\n\n[instances.next]\nnode_type = \"sink\"\n\n[instances.next.bindings.input]\nfrom = \"split\"\neach = true\nfailed = \"lost\"\n";
    let (definition, _) = read_workflow("w.toml", tables, &catalogue()).expect("it reads");
    assert_eq!(
        definition.instances[0].bindings[0]
            .failed
            .as_ref()
            .map(ContextType::as_str),
        Some("lost")
    );

    // Refused at the key without each, said false or left out, before an input is asked for;
    // and a name that is no context type refused where it is written.
    let refused = |bindings: &str| {
        let fault = read(bindings).expect_err("refused");
        (fault.line(), fault.column(), fault.kind().clone())
    };
    let at = |bindings: &str, needle: &str| 12 + bindings.find(needle).expect("written");
    let without = key(&["instances", "next", "bindings", "input", "failed"]);
    for bindings in [
        "{ input = { from = \"split\", failed = \"lost\" } }",
        "{ input = { from = \"split\", each = false, failed = \"lost\" } }",
        "{ input = { from = \"router\", input = \"draft\", failed = \"lost\" } }",
    ] {
        assert_eq!(
            refused(bindings),
            (
                5,
                at(bindings, "failed"),
                FaultKind::FailedWithoutEach {
                    key: without.clone()
                }
            ),
            "{bindings}"
        );
    }
    let bindings = "{ input = { from = \"split\", each = true, failed = \"\" } }";
    let (line, column, kind) = refused(bindings);
    assert_eq!((line, column), (5, at(bindings, "\"\" }")));
    assert!(
        matches!(&kind, FaultKind::InvalidContextType { key, .. } if *key == without),
        "{kind:?}"
    );
    let bindings = "{ input = { from = \"split\", each = true, failed = 3 } }";
    assert_eq!(
        refused(bindings).2,
        FaultKind::WrongType {
            key: without.clone(),
            expected: "string",
            found: "integer"
        }
    );
    assert_eq!(
        FaultKind::FailedWithoutEach {
            key: without.clone()
        }
        .to_string(),
        "'instances.next.bindings.input.failed' says what a failed part is, and only a binding taking its source part by part, with each = true, has parts"
    );
}

#[test]
fn otherwise_read() {
    let read = |bindings: &str| {
        let text = format!(
            "name = \"w\"\n\n[instances.next]\nnode_type = \"sink\"\nbindings = {bindings}\n"
        );
        read_workflow("w.toml", &text, &catalogue())
    };
    // Beside an output, a router's input, an ending and several sources, with a first context and
    // without: each read as written, and none where none is declared.
    let (definition, _) = read(
        "{ a = { from = \"x\", otherwise = { text = \"none\\n\" } }, b = { from = \"r\", input = \"draft\", first = { text = \"go\" }, otherwise = { text = \"\" } }, c = { from = \"x\", ending = \"well\", otherwise = { text = \"badly\" } }, d = { either = [\"x\", \"y\"], otherwise = { text = \"neither\" } }, e = { from = \"x\", first = { text = \"go\" } } }",
    )
    .expect("it reads");
    let texts: Vec<(&str, Option<&str>, Option<&str>)> = definition.instances[0]
        .bindings
        .iter()
        .map(|binding| {
            (
                binding.parameter.as_str(),
                binding.first.as_deref(),
                binding.otherwise.as_deref(),
            )
        })
        .collect();
    assert_eq!(
        texts,
        [
            ("a", None, Some("none\n")),
            ("b", Some("go"), Some("")),
            ("c", None, Some("badly")),
            ("d", None, Some("neither")),
            ("e", Some("go"), None),
        ]
    );
    assert_eq!(definition.instances[0].bindings[0].input, None);

    // One that is no table, holds no text, or stands beside a failure, refused where it is written.
    let refused = |bindings: &str| read(bindings).expect_err("refused").to_string();
    assert_eq!(
        refused("{ a = { from = \"x\", otherwise = \"none\" } }"),
        "w.toml:5:44: 'instances.next.bindings.a.otherwise' is of type string, where type table is expected"
    );
    assert_eq!(
        refused("{ a = { from = \"x\", otherwise = {} } }"),
        "w.toml:5:44: 'instances.next.bindings.a.otherwise.text' is missing"
    );
    assert_eq!(
        refused("{ a = { failure = \"x\", otherwise = { text = \"\" } } }"),
        "w.toml:5:35: 'instances.next.bindings.a.otherwise' is not a key this table holds"
    );
}

#[test]
fn either_read() {
    let key = |parts: &[&str]| {
        parts
            .iter()
            .map(|&part| part.to_owned())
            .collect::<Vec<_>>()
    };
    let read = |text: &str| read_workflow("w.toml", text, &catalogue());
    let sources = |binding: &Binding| -> Vec<(String, Option<String>)> {
        binding
            .sources()
            .into_iter()
            .map(|(source, input, _, _)| (source.to_owned(), input.map(str::to_owned)))
            .collect()
    };

    // Names and a router's input mixed, in an inline table and in a table of
    // its own: each source read in order, the first as the binding's own.
    let inline = "name = \"w\"\n\n[instances.next]\nnode_type = \"sink\"\nbindings = { input = { either = [\"a\", { from = \"r\", input = \"draft\" }, \"b\"] } }\n";
    let tables = "name = \"w\"\n\n[instances.next]\nnode_type = \"sink\"\n\n[instances.next.bindings.input]\neither = [\"a\", { from = \"r\", input = \"draft\" }, \"b\"]\n";
    for text in [inline, tables] {
        let (definition, _) = read(text).expect("it reads");
        let binding = &definition.instances[0].bindings[0];
        assert_eq!(
            sources(binding),
            [
                ("a".to_owned(), None),
                ("r".to_owned(), Some("draft".to_owned())),
                ("b".to_owned(), None),
            ]
        );
        assert_eq!((binding.first.as_deref(), binding.each), (None, false));
    }

    // A first context beside them, as beside `from`.
    let text = "name = \"w\"\n\n[instances.next]\nnode_type = \"sink\"\nbindings = { input = { either = [\"a\", { from = \"r\", input = \"draft\" }], first = { text = \"go\\n\" } } }\n";
    let (definition, _) = read(text).expect("it reads");
    let binding = &definition.instances[0].bindings[0];
    assert_eq!(binding.first.as_deref(), Some("go\n"));
    assert_eq!(sources(binding).len(), 2);

    // Each fault refused where it is written: any other key beside `either`,
    // `each` among them, named; fewer than two sources; an entry neither a name nor a
    // table of `from` and `input`, or lacking one of them.
    let refused = |bindings: &str| {
        let fault = read(&format!(
            "name = \"w\"\n\n[instances.next]\nnode_type = \"sink\"\nbindings = {bindings}\n"
        ))
        .expect_err("refused");
        (fault.line(), fault.column(), fault.kind().clone())
    };
    let at = |parts: &[&str]| key(&[&["instances", "next", "bindings", "input"], parts].concat());
    assert_eq!(
        refused("{ input = { either = [\"a\", \"b\"], each = true } }"),
        (5, 45, FaultKind::UnknownKey { key: at(&["each"]) })
    );
    assert_eq!(
        refused("{ input = { either = [\"a\", \"b\"], first = \"go\" } }"),
        (
            5,
            53,
            FaultKind::WrongType {
                key: at(&["first"]),
                expected: "table",
                found: "string"
            }
        )
    );
    assert_eq!(
        refused("{ input = { from = \"a\", either = [\"a\", \"b\"] } }"),
        (5, 24, FaultKind::UnknownKey { key: at(&["from"]) })
    );
    for few in ["[\"a\"]", "[]"] {
        assert_eq!(
            refused(&format!("{{ input = {{ either = {few} }} }}")),
            (
                5,
                33,
                FaultKind::FewerThanTwoSources {
                    key: at(&["either"])
                }
            )
        );
    }
    assert_eq!(
        refused("{ input = { either = \"a\" } }"),
        (
            5,
            33,
            FaultKind::WrongType {
                key: at(&["either"]),
                expected: "array",
                found: "string"
            }
        )
    );
    assert_eq!(
        refused("{ input = { either = [\"a\", 5] } }"),
        (
            5,
            39,
            FaultKind::WrongType {
                key: at(&["either"]),
                expected: "string or table",
                found: "integer"
            }
        )
    );
    assert_eq!(
        refused("{ input = { either = [\"a\", { from = \"r\" }] } }"),
        (
            5,
            39,
            FaultKind::MissingKey {
                key: at(&["either", "input"])
            }
        )
    );
    assert_eq!(
        refused("{ input = { either = [\"a\", { from = \"r\", input = \"x\", each = true }] } }"),
        (
            5,
            66,
            FaultKind::UnknownKey {
                key: at(&["either", "each"])
            }
        )
    );
    assert_eq!(
        refused("{ input = { either = [\"a\", { from = 5, input = \"x\" }] } }"),
        (
            5,
            48,
            FaultKind::WrongType {
                key: at(&["either", "from"]),
                expected: "string",
                found: "integer"
            }
        )
    );
    let fault = read("name = \"w\"\n\n[instances.next]\nnode_type = \"sink\"\nbindings = { input = { either = [\"a\"] } }\n")
        .expect_err("refused");
    assert_eq!(
        fault.to_string(),
        "w.toml:5:33: 'instances.next.bindings.input.either' names fewer than two sources, and a binding naming one is written as that source, without either"
    );
}

#[test]
fn standing_refused() {
    let key = |parts: &[&str]| parts.iter().map(|&part| part.to_owned()).collect();
    // True, false and a value of the wrong kind alike: the key is refused
    // where it is written, whatever it holds.
    for (text, column) in [
        ("[types.brief]\noutput = \"note\"\nstanding = true\n", 1),
        ("[types.brief]\noutput = \"note\"\nstanding = false\n", 1),
        (
            "[types.brief]\noutput = \"note\"\n  standing = \"yes\"\n",
            3,
        ),
    ] {
        let fault = read_node_types("types.toml", text).expect_err(text);
        assert_eq!(
            (fault.line(), fault.column(), fault.kind()),
            (
                3,
                column,
                &FaultKind::StandingDeclared {
                    key: key(&["types", "brief", "standing"])
                }
            ),
            "{text}"
        );
        assert!(fault.to_string().contains("remove the key"), "{fault}");
    }

    // The control: the same type without the key reads.
    let read =
        read_node_types("types.toml", "[types.brief]\noutput = \"note\"\n").expect("it reads");
    assert_eq!(read.node_types(), [node_type("brief", &[], "note")]);
}

#[test]
fn optional_parameters_refused() {
    let key = |parts: &[&str]| parts.iter().map(|&part| part.to_owned()).collect();
    let cases = [
        // Inline, after the required list.
        (
            "inline.toml",
            "[types.review]\noutput = \"note\"\nrequired = { input = \"note\" }\noptional = { hint = \"note\" }\n",
            (4, 1),
        ),
        // As a header table, and empty: an empty list is still refused.
        (
            "header.toml",
            "[types.review]\noutput = \"note\"\n\n[types.review.optional]\n",
            (4, 15),
        ),
    ];

    for (document, text, (line, column)) in cases {
        let fault = read_node_types(document, text).expect_err("it is refused");
        assert_eq!(
            (fault.document(), fault.line(), fault.column(), fault.kind()),
            (
                document,
                line,
                column,
                &FaultKind::OptionalParameters {
                    key: key(&["types", "review", "optional"])
                }
            ),
            "{fault}"
        );
    }

    // The control: the same parameters, all required, read.
    let read = read_node_types(
        "required.toml",
        "[types.review]\noutput = \"note\"\nrequired = { input = \"note\", hint = \"note\" }\n",
    )
    .expect("every parameter required reads");
    assert_eq!(
        read.node_types(),
        [node_type(
            "review",
            &[("input", "note"), ("hint", "note")],
            "note"
        )]
    );
}

#[cfg(test)]
proptest! {
    /// Documents naming types only some of which the catalogue declares,
    /// binding parameters and sources only some of which exist, and designating
    /// an output that may be no instance at all, read as written.
    #[test]
    fn reading_resolves_nothing(written in any_written(Pools {
        types: &["source", "sink", "not-declared"],
        parameters: &["input", "nonesuch"],
        strangers: &["deleted", "nowhere"],
    })) {
        let catalogue = catalogue();
        let read = read_workflow("unresolved.toml", &written.text(), &catalogue);
        prop_assert_eq!(
            read.map(|(definition, _)| definition),
            Ok(written.definition(&catalogue))
        );
    }
}

#[test]
fn calls_read_in_order() {
    // Three calls, one listed twice, on one instance; none on another; and a
    // calls key on a node type document. The workflow's calls name a type the
    // catalogue lacks as well.
    let types = read_node_types(
        "types.toml",
        "[types.lookup]\noutput = \"note\"\ncalls = [\"sink\"]\ndescription = \" Looks a term up. \"\n\n[types.bare]\noutput = \"note\"\n",
    )
    .expect("a node type with an unread key reads");
    // The description as written, spaces and all; none is empty.
    assert_eq!(
        types.node_types(),
        &[
            node_type("lookup", &[], "note").described(" Looks a term up. "),
            node_type("bare", &[], "note"),
        ]
    );

    let text = r#"name = "w"
output = "b"

[instances.a]
node_type = "source"
calls = ["sink", "lookup", "sink", "nowhere"]

[instances.b]
node_type = "sink"
bindings = { input = "a" }
"#;
    let (definition, _) = read_workflow("w.toml", text, &catalogue()).expect("it reads");

    assert_eq!(
        definition.instances[0].calls,
        ["sink", "lookup", "sink", "nowhere"],
        "in the order written, the repeat kept"
    );
    assert!(definition.instances[1].calls.is_empty(), "no key, no calls");
}

#[test]
fn malformed_calls_located() {
    // Each is a fault at the value that is wrong - a calls key that is not an
    // array, and an array holding something other than a string - rather than
    // an instance read as calling nothing.
    let cases = [
        ("calls = \"sink\"", (4, 9), "array", "string"),
        ("calls = [\"sink\", 7]", (4, 18), "string", "integer"),
        ("calls = { sink = true }", (4, 9), "array", "inline table"),
    ];

    for (line, place, expected, found) in cases {
        let text = format!("name = \"w\"\n\n[instances.a]\n{line}\nnode_type = \"source\"\n");
        let fault = read_workflow("calls.toml", &text, &catalogue())
            .expect_err("a malformed calls key is refused");
        assert_eq!(
            (fault.document(), fault.line(), fault.column()),
            ("calls.toml", place.0, place.1),
            "{fault}"
        );
        assert_eq!(
            fault.kind(),
            &FaultKind::WrongType {
                key: vec!["instances".to_owned(), "a".to_owned(), "calls".to_owned()],
                expected,
                found,
            },
            "{line}"
        );
    }

    // A call to a node type nobody declares is not a fault in the text.
    let text = "name = \"w\"\n[instances.a]\nnode_type = \"source\"\ncalls = [\"nowhere\"]\n";
    assert!(read_workflow("calls.toml", text, &catalogue()).is_ok());
}

#[test]
fn pass_failure_read() {
    let key = |parts: &[&str]| {
        parts
            .iter()
            .map(|&part| part.to_owned())
            .collect::<Vec<_>>()
    };
    let read = |text: &str| read_workflow("w.toml", text, &catalogue());
    let text = "name = \"w\"\n\n[instances.w]\nnode_type = \"sink\"\nfailed = \"lost\"\n\n[instances.m]\nnode_type = \"sink\"\nbindings = { input = { failure = \"w\" } }\n\n[instances.b]\nnode_type = \"sink\"\nbindings = { input = { either = [\"w\", { failure = \"w\" }] } }\n";
    let (definition, _) = read(text).expect("it reads");
    let failed: Vec<Option<&str>> = definition
        .instances
        .iter()
        .map(|instance| instance.failed.as_ref().map(ContextType::as_str))
        .collect();
    assert_eq!(failed, [Some("lost"), None, None]);
    let taken = &definition.instances[1].bindings[0];
    assert_eq!((taken.source.as_str(), taken.failure), ("w", true));
    assert!(taken.alternatives.is_empty() && taken.input.is_none());
    assert_eq!(
        definition.instances[2].bindings[0].sources(),
        [("w", None, false, None), ("w", None, true, None)]
    );

    // Each wrong shape refused at its key.
    let refused = |text: &str| read(text).expect_err("refused").kind().clone();
    let instance =
        |extra: &str| format!("name = \"w\"\n\n[instances.w]\nnode_type = \"sink\"\n{extra}\n");
    assert_eq!(
        refused(&instance("failed = 3")),
        FaultKind::WrongType {
            key: key(&["instances", "w", "failed"]),
            expected: "string",
            found: "integer"
        }
    );
    assert_eq!(
        refused(&instance("bindings = { input = { failure = 3 } }")),
        FaultKind::WrongType {
            key: key(&["instances", "w", "bindings", "input", "failure"]),
            expected: "string",
            found: "integer"
        }
    );
    assert_eq!(
        refused(&instance(
            "bindings = { input = { failure = \"x\", from = \"y\" } }"
        )),
        FaultKind::UnknownKey {
            key: key(&["instances", "w", "bindings", "input", "from"]),
        }
    );
    assert_eq!(
        refused(&instance(
            "bindings = { input = { either = [\"x\", { failure = \"y\", input = \"z\" }] } }"
        )),
        FaultKind::UnknownKey {
            key: key(&["instances", "w", "bindings", "input", "either", "input"]),
        }
    );
}

#[test]
fn label_read() {
    let key = |parts: &[&str]| {
        parts
            .iter()
            .map(|&part| part.to_owned())
            .collect::<Vec<_>>()
    };
    let read = |text: &str| read_workflow("w.toml", text, &catalogue());

    // On the instance, and on a binding in each of its table forms, a label is read as written;
    // a table of `from` and `label` alone is the plain binding it labels, with no input needed.
    let text = "name = \"w\"\n\n[instances.next]\nnode_type = \"sink\"\nlabel = \"STEP_NEXT\"\nbindings = { input = { from = \"a\", label = \"plain\" }, hint = { from = \"r\", input = \"draft\", label = \"routed\" }, more = { from = \"next\", first = { text = \"\" }, label = \"back\" }, part = { from = \"s\", each = true, label = \"each\" }, one = { either = [\"x\", \"y\"], label = \"either\" }, fail = { failure = \"z\", label = \"failure\" }, bare = \"b\" }\n";
    let (definition, _) = read(text).expect("it reads");
    let instance = &definition.instances[0];
    assert_eq!(instance.label.as_deref(), Some("STEP_NEXT"));
    let labels: Vec<(&str, &str, Option<&str>, Option<&str>)> = instance
        .bindings
        .iter()
        .map(|b| {
            (
                b.parameter.as_str(),
                b.source.as_str(),
                b.input.as_deref(),
                b.label.as_deref(),
            )
        })
        .collect();
    assert_eq!(
        labels,
        [
            ("input", "a", None, Some("plain")),
            ("hint", "r", Some("draft"), Some("routed")),
            ("more", "next", None, Some("back")),
            ("part", "s", None, Some("each")),
            ("one", "x", None, Some("either")),
            ("fail", "z", None, Some("failure")),
            ("bare", "b", None, None),
        ]
    );
    assert!(instance.bindings[3].each && instance.bindings[5].failure);
    assert_eq!(instance.bindings[2].first.as_deref(), Some(""));

    // A key the engine does not read is still passed over beside a label, kept for whoever wrote it.
    let (definition, _) = read(
        "name = \"w\"\n\n[instances.next]\nnode_type = \"sink\"\nnote = \"for an editor\"\nlabel = \"L\"\n",
    )
    .expect("it reads");
    assert_eq!(definition.instances[0].label.as_deref(), Some("L"));

    // A label other than a text is refused where it is written; a table holding a label and no
    // source still needs its `from`, and one with `from` alone still needs its input.
    let refused = |instance: &str| {
        let fault = read(&format!(
            "name = \"w\"\n\n[instances.next]\nnode_type = \"sink\"\n{instance}\n"
        ))
        .expect_err("refused");
        (fault.line(), fault.kind().clone())
    };
    assert_eq!(
        refused("label = 3"),
        (
            5,
            FaultKind::WrongType {
                key: key(&["instances", "next", "label"]),
                expected: "string",
                found: "integer"
            }
        )
    );
    assert_eq!(
        refused("bindings = { input = { from = \"a\", label = [\"x\"] } }"),
        (
            5,
            FaultKind::WrongType {
                key: key(&["instances", "next", "bindings", "input", "label"]),
                expected: "string",
                found: "array"
            }
        )
    );
    assert_eq!(
        refused("bindings = { input = { label = \"x\" } }").1,
        FaultKind::MissingKey {
            key: key(&["instances", "next", "bindings", "input", "from"])
        }
    );
    assert_eq!(
        refused("bindings = { input = { from = \"a\" } }").1,
        FaultKind::MissingKey {
            key: key(&["instances", "next", "bindings", "input", "input"])
        }
    );
}

#[test]
fn sections_read() {
    let key = |parts: &[&str]| {
        parts
            .iter()
            .map(|&part| part.to_owned())
            .collect::<Vec<_>>()
    };
    // Nested three deep, titled and labelled, each instance naming its own; the definition a run
    // follows reads the same document and passes the sections over.
    let text = "name = \"w\"\n\n[sections.plan]\ntitle = \"2 · Plan\"\nlabel = \"PART_PLAN\"\n\n[sections.each]\nwithin = \"plan\"\n\n[sections.inner]\nwithin = \"each\"\n\n[instances.decide]\nnode_type = \"sink\"\nsection = \"plan\"\n\n[instances.try]\nnode_type = \"source\"\nsection = \"inner\"\n\n[instances.loose]\nnode_type = \"source\"\n";
    let read = read_sections("w.toml", text).expect("it reads");
    assert_eq!(
        read.sections,
        [
            Section {
                name: "plan".to_owned(),
                title: Some("2 · Plan".to_owned()),
                within: None,
                label: Some("PART_PLAN".to_owned())
            },
            Section {
                name: "each".to_owned(),
                title: None,
                within: Some("plan".to_owned()),
                label: None
            },
            Section {
                name: "inner".to_owned(),
                title: None,
                within: Some("each".to_owned()),
                label: None
            },
        ]
    );
    assert_eq!(
        read.placed,
        [
            ("decide".to_owned(), "plan".to_owned()),
            ("try".to_owned(), "inner".to_owned())
        ]
    );
    let (definition, _) = read_workflow("w.toml", text, &catalogue()).expect("it reads");
    assert_eq!(definition.instances.len(), 3);
    assert_eq!(
        read_sections("w.toml", "name = \"w\"\n").expect("it reads"),
        Sections::default()
    );

    // A key a section's table does not take, and values of the wrong kind, refused where written.
    let refused = |text: &str| {
        let fault = read_sections("w.toml", text).expect_err("refused");
        (fault.line(), fault.kind().clone())
    };
    assert_eq!(
        refused("[sections.plan]\nlayer = 2\n"),
        (
            2,
            FaultKind::UnknownKey {
                key: key(&["sections", "plan", "layer"])
            }
        )
    );
    assert_eq!(
        refused("[sections.plan]\nwithin = 3\n"),
        (
            2,
            FaultKind::WrongType {
                key: key(&["sections", "plan", "within"]),
                expected: "string",
                found: "integer"
            }
        )
    );
    assert_eq!(
        refused("sections = 3\n"),
        (
            1,
            FaultKind::WrongType {
                key: key(&["sections"]),
                expected: "table",
                found: "integer"
            }
        )
    );
    assert_eq!(
        refused("[instances.a]\nnode_type = \"sink\"\nsection = [\"plan\"]\n"),
        (
            3,
            FaultKind::WrongType {
                key: key(&["instances", "a", "section"]),
                expected: "string",
                found: "array"
            }
        )
    );
}

#[test]
fn default_read() {
    // A person's router's default is read as the branch it names; whether that branch exists, and
    // whether a person answers the router, is the check's to say.
    let text = "name = \"w\"\n\n[instances.ask]\nnode_type = \"sink\"\ndefault = \"stop\"\nbranches = { stop = [], again = [\"ask\"] }\n";
    let (definition, _) = read_workflow("w.toml", text, &catalogue()).expect("it reads");
    assert_eq!(definition.instances[0].default.as_deref(), Some("stop"));
    let (definition, _) = read_workflow(
        "w.toml",
        "name = \"w\"\n\n[instances.ask]\nnode_type = \"sink\"\n",
        &catalogue(),
    )
    .expect("it reads");
    assert_eq!(definition.instances[0].default, None);
    let fault = read_workflow(
        "w.toml",
        "name = \"w\"\n\n[instances.ask]\nnode_type = \"sink\"\ndefault = [\"stop\"]\n",
        &catalogue(),
    )
    .expect_err("refused");
    assert_eq!(
        (fault.line(), fault.kind().clone()),
        (
            5,
            FaultKind::WrongType {
                key: vec![
                    "instances".to_owned(),
                    "ask".to_owned(),
                    "default".to_owned()
                ],
                expected: "string",
                found: "array"
            }
        )
    );
}

#[test]
fn after_read() {
    let key = |parts: &[&str]| {
        parts
            .iter()
            .map(|&part| part.to_owned())
            .collect::<Vec<_>>()
    };
    let read = |text: &str| read_workflow("w.toml", text, &catalogue());
    let order = |instance: &str, label: Option<&str>| After {
        instance: instance.to_owned(),
        ending: None,
        label: label.map(str::to_owned),
    };

    // Names and labelled tables in the order written, apart from the bindings; whether each names
    // an instance is the validator's to say.
    let text = "name = \"w\"\n\n[instances.repro]\nnode_type = \"sink\"\nbindings = { input = \"a\" }\nafter = [\"baseline\", { from = \"loop\", label = \"FLOW_LOOP_TO_REPRO\" }, \"ghost\"]\n";
    let (definition, _) = read(text).expect("it reads");
    let instance = &definition.instances[0];
    assert_eq!(
        instance.after,
        [
            order("baseline", None),
            order("loop", Some("FLOW_LOOP_TO_REPRO")),
            order("ghost", None)
        ]
    );
    assert_eq!(instance.bindings.len(), 1);
    let (definition, _) =
        read("name = \"w\"\n\n[instances.a]\nnode_type = \"sink\"\n").expect("it reads");
    assert_eq!(definition.instances[0].after, []);

    // Anything else refused where it is written.
    let refused = |after: &str| {
        let fault = read(&format!(
            "name = \"w\"\n\n[instances.next]\nnode_type = \"sink\"\n{after}\n"
        ))
        .expect_err("refused");
        (fault.line(), fault.kind().clone())
    };
    let at = key(&["instances", "next", "after"]);
    assert_eq!(
        refused("after = \"a\""),
        (
            5,
            FaultKind::WrongType {
                key: at.clone(),
                expected: "array",
                found: "string"
            }
        )
    );
    assert_eq!(
        refused("after = [3]").1,
        FaultKind::WrongType {
            key: at.clone(),
            expected: "string or table",
            found: "integer"
        }
    );
    assert_eq!(
        refused("after = [{ label = \"L\" }]").1,
        FaultKind::MissingKey {
            key: key(&["instances", "next", "after", "from"])
        }
    );
    assert_eq!(
        refused("after = [{ from = \"a\", input = \"x\" }]").1,
        FaultKind::UnknownKey {
            key: key(&["instances", "next", "after", "input"])
        }
    );
    assert_eq!(
        refused("after = [{ from = 3 }]").1,
        FaultKind::WrongType {
            key: key(&["instances", "next", "after", "from"]),
            expected: "string",
            found: "integer"
        }
    );
    assert_eq!(
        refused("after = [{ from = \"a\", label = 3 }]").1,
        FaultKind::WrongType {
            key: key(&["instances", "next", "after", "label"]),
            expected: "string",
            found: "integer"
        }
    );
}

#[test]
fn rounds_read() {
    let key = |parts: &[&str]| {
        parts
            .iter()
            .map(|&part| part.to_owned())
            .collect::<Vec<_>>()
    };
    let read = |binding: &str| {
        read_workflow(
            "w.toml",
            &format!(
                "name = \"w\"\n\n[instances.look]\nnode_type = \"sink\"\nbindings = {{ input = {binding} }}\n"
            ),
            &catalogue(),
        )
    };

    // Beside each, the most rounds is read and no input needed; a binding without it has none.
    let (definition, _) = read("{ from = \"list\", each = true, rounds = 3 }").expect("it reads");
    assert_eq!(definition.instances[0].bindings[0].rounds, Some(3));
    assert!(definition.instances[0].bindings[0].each);
    let (definition, _) = read("{ from = \"list\", each = true }").expect("it reads");
    assert_eq!(definition.instances[0].bindings[0].rounds, None);

    // Without each, from 0 down, and of another kind: refused at the key.
    let at = key(&["instances", "look", "bindings", "input", "rounds"]);
    let refused = |binding: &str| read(binding).expect_err("refused").kind().clone();
    assert_eq!(
        refused("{ from = \"list\", rounds = 3 }"),
        FaultKind::RoundsWithoutEach { key: at.clone() }
    );
    for cap in ["0", "-1"] {
        assert_eq!(
            refused(&format!(
                "{{ from = \"list\", each = true, rounds = {cap} }}"
            )),
            FaultKind::RoundsNotPositive { key: at.clone() },
            "{cap}"
        );
    }
    assert_eq!(
        refused("{ from = \"list\", each = true, rounds = \"3\" }"),
        FaultKind::WrongType {
            key: at.clone(),
            expected: "integer",
            found: "string"
        }
    );
    let said = |binding: &str| read(binding).expect_err("refused").kind().to_string();
    assert_eq!(
        said("{ from = \"list\", rounds = 3 }"),
        "'instances.look.bindings.input.rounds' takes a list in rounds, and only a binding taking its source part by part, with each = true, takes a list"
    );
    assert_eq!(
        said("{ from = \"list\", each = true, rounds = 0 }"),
        "'instances.look.bindings.input.rounds' is below 1, and the most rounds there may be is a whole number from 1 up"
    );
}

#[test]
fn endings_read() {
    let read = |top: &str| {
        read_workflow(
            "w.toml",
            &format!(
                "name = \"w\"\n{top}\n\n[instances.a]\nnode_type = \"source\"\n\n[instances.b]\nnode_type = \"sink\"\nbindings = {{ input = \"a\" }}\n"
            ),
            &catalogue(),
        )
    };
    let ending = |name: &str, instance: &str, label: Option<&str>| Ending {
        name: name.to_owned(),
        instance: instance.to_owned(),
        ending: None,
        branch: None,
        input: None,
        label: label.map(str::to_owned),
    };

    // Inline, and as a table of their own, in the order written, a label kept; no output.
    for top in [
        "endings = { done = \"b\", early = { from = \"a\", label = \"MARK_EARLY\" } }",
        "\n[endings]\ndone = \"b\"\nearly = { from = \"a\", label = \"MARK_EARLY\" }",
    ] {
        let (definition, _) = read(top).expect("it reads");
        assert_eq!(
            definition.endings,
            [
                ending("done", "b", None),
                ending("early", "a", Some("MARK_EARLY"))
            ],
            "{top}"
        );
        assert!(definition.designated_outputs.is_empty());
    }
    let (definition, _) = read("output = \"b\"").expect("it reads");
    assert!(definition.endings.is_empty());

    // Beside an output, refused at `output`; an entry of another kind, or a table without
    // `from` or holding another key, refused where it is written.
    let refused = |top: &str| read(top).expect_err("refused");
    let fault = refused("output = \"b\"\nendings = { done = \"b\" }");
    assert_eq!(
        fault.kind(),
        &FaultKind::EndingsBesideOutput {
            key: vec!["output".to_owned()]
        }
    );
    assert_eq!(
        fault.kind().to_string(),
        "'output' names the workflow's one output beside 'endings', which name the ways it ends in its place; remove one of them"
    );
    assert!(matches!(
        refused("endings = { done = 3 }").kind(),
        FaultKind::WrongType {
            expected: "string or table",
            ..
        }
    ));
    assert!(matches!(
        refused("endings = { done = { label = \"x\" } }").kind(),
        FaultKind::MissingKey { .. }
    ));
    assert!(matches!(
        refused("endings = { done = { from = \"b\", each = true } }").kind(),
        FaultKind::UnknownKey { .. }
    ));
    assert!(matches!(
        refused("endings = \"b\"").kind(),
        FaultKind::WrongType { .. }
    ));
}

#[test]
fn globals_read() {
    let read = |top: &str| {
        read_workflow(
            "w.toml",
            &format!(
                "name = \"w\"\noutput = \"a\"\n{top}\n\n[instances.a]\nnode_type = \"source\"\n"
            ),
            &catalogue(),
        )
    };
    let supplied = |global: &str, instance: &str| GlobalSource {
        context_type: context_type(global),
        instance: instance.to_owned(),
    };

    // Inline, and as a table of its own, in the order written and looked up nowhere.
    for top in [
        "globals = { policy = \"a\", brief = \"nowhere\" }",
        "\n[globals]\npolicy = \"a\"\nbrief = \"nowhere\"",
    ] {
        let (definition, _) = read(top).expect("it reads");
        assert_eq!(
            definition.globals,
            [supplied("policy", "a"), supplied("brief", "nowhere")],
            "{top}"
        );
    }
    let (definition, _) = read("").expect("it reads");
    assert!(definition.globals.is_empty());

    // Refused where it is written, and named as a sentence.
    let refused = |top: &str| {
        let fault = read(top).expect_err("refused");
        (fault.line(), fault.column(), fault.kind().to_string())
    };
    assert_eq!(
        refused("globals = \"a\""),
        (
            3,
            11,
            "'globals' is of type string, where type table is expected".to_owned()
        )
    );
    assert_eq!(
        refused("\n[globals]\npolicy = { from = \"a\" }"),
        (
            5,
            10,
            "'globals.policy' is of type inline table, where type string is expected".to_owned()
        )
    );
    assert_eq!(
        refused("\n[globals]\n\"\" = \"a\""),
        (
            5,
            1,
            "'globals.' is not a context type: a context type name must not be empty".to_owned()
        )
    );
}

#[test]
fn node_endings_read() {
    // A node type's endings in the order written; none without the key.
    let text = "[types.check]\nrequired = { input = \"note\" }\noutput = \"note\"\nendings = [\"pass\", \"fail\"]\n\n[types.plain]\noutput = \"note\"\n";
    let read = read_node_types("types.toml", text).expect("it reads");
    let endings: Vec<(&str, Vec<&str>)> = read
        .node_types()
        .iter()
        .map(|declared| {
            (
                declared.name.as_str(),
                declared.endings.iter().map(String::as_str).collect(),
            )
        })
        .collect();
    assert_eq!(
        endings,
        [("check", vec!["pass", "fail"]), ("plain", vec![])]
    );

    // On a router's type, and one named twice, refused at the key, read as sentences.
    let refused = |text: &str| read_node_types("types.toml", text).expect_err("refused");
    let router = refused("[types.route]\nroutes = true\nendings = [\"a\"]\n");
    assert_eq!(
        router.kind(),
        &FaultKind::EndingsOnARouter {
            key: vec!["types".to_owned(), "route".to_owned(), "endings".to_owned()]
        }
    );
    assert_eq!(
        router.kind().to_string(),
        "'types.route.endings' names endings for a router's type, and a router makes no output to end with"
    );
    let twice = refused("[types.check]\noutput = \"note\"\nendings = [\"a\", \"a\"]\n");
    assert_eq!(
        twice.kind().to_string(),
        "'types.check.endings' names the ending 'a' twice"
    );
    assert!(matches!(
        refused("[types.check]\noutput = \"note\"\nendings = \"a\"\n").kind(),
        FaultKind::WrongType { .. }
    ));

    // A binding naming the ending it takes, an alternative naming one, and a workflow ending
    // passing one on.
    let (definition, _) = read_workflow(
        "w.toml",
        "name = \"w\"\nendings = { fine = \"b\", broken = { from = \"a\", ending = \"fail\" } }\n\n[instances.a]\nnode_type = \"source\"\n\n[instances.b]\nnode_type = \"sink\"\nbindings = { input = { from = \"a\", ending = \"pass\" } }\n\n[instances.c]\nnode_type = \"sink\"\nbindings = { input = { either = [{ from = \"a\", ending = \"fail\" }, \"b\"] } }\n",
        &catalogue(),
    )
    .expect("it reads");
    assert_eq!(
        definition.instances[1].bindings[0].ending.as_deref(),
        Some("pass")
    );
    assert_eq!(definition.instances[1].bindings[0].input, None);
    assert_eq!(
        definition.instances[2].bindings[0].sources(),
        [("a", None, false, Some("fail")), ("b", None, false, None)]
    );
    assert_eq!(definition.endings[1].ending.as_deref(), Some("fail"));

    // An input taken where its step ended at one of them, alone, beside a first and an alternative's.
    let (definition, _) = read_workflow(
        "w.toml",
        "name = \"w\"\n\n[instances.b]\nnode_type = \"sink\"\nbindings = { input = { from = \"a\", input = \"x\", ending = \"pass\", first = { text = \"t\" } } }\n\n[instances.c]\nnode_type = \"sink\"\nbindings = { input = { either = [{ from = \"a\", ending = \"fail\", input = \"x\" }, { from = \"a\", input = \"y\" }] } }\n",
        &catalogue(),
    )
    .expect("it reads");
    let bindings = |at: usize| &definition.instances[at].bindings[0];
    assert_eq!(
        bindings(0).sources(),
        [("a", Some("x"), false, Some("pass"))]
    );
    assert_eq!(bindings(0).first.as_deref(), Some("t"));
    assert_eq!(
        bindings(1).sources(),
        [
            ("a", Some("x"), false, Some("fail")),
            ("a", Some("y"), false, None)
        ]
    );
}

#[test]
fn ending_input_read() {
    // An ending giving an input of its instance, alone, where it ended at one, and labelled; one
    // on a branch keeps its own.
    let read = |endings: &str| {
        read_workflow(
            "w.toml",
            &format!("name = \"w\"\nendings = {{ {endings} }}\n"),
            &catalogue(),
        )
    };
    let (definition, _) = read(
        "proven = { from = \"p\", ending = \"yes\", input = \"case\" }, given = { from = \"g\", input = \"x\", label = \"L\" }, stop = { from = \"ask\", branch = \"stop\", input = \"why\" }, done = \"d\"",
    )
    .expect("it reads");
    let read_as: Vec<(Option<&str>, Option<&str>, bool)> = definition
        .endings
        .iter()
        .map(|own| {
            (
                own.input.as_deref(),
                own.ending.as_deref(),
                own.branch.is_some(),
            )
        })
        .collect();
    assert_eq!(
        read_as,
        [
            (Some("case"), Some("yes"), false),
            (Some("x"), None, false),
            (None, None, true),
            (None, None, false)
        ]
    );
    let fault = read("given = { from = \"g\", input = 3 }").expect_err("refused");
    assert_eq!(
        fault.kind().to_string(),
        "'endings.given.input' is of type integer, where type string is expected"
    );
}

#[test]
fn order_ending_read() {
    // An order's table naming an ending, alone and beside a label, and one naming neither.
    let read = |after: &str| {
        read_workflow(
            "w.toml",
            &format!("name = \"w\"\n\n[instances.next]\nnode_type = \"sink\"\nafter = {after}\n"),
            &catalogue(),
        )
    };
    let (definition, _) = read(
        "[{ from = \"a\", ending = \"none\" }, { from = \"b\", ending = \"kept\", label = \"L\" }, \"c\"]",
    )
    .expect("it reads");
    let orders: Vec<(&str, Option<&str>, Option<&str>)> = definition.instances[0]
        .after
        .iter()
        .map(|after| {
            (
                after.instance.as_str(),
                after.ending.as_deref(),
                after.label.as_deref(),
            )
        })
        .collect();
    assert_eq!(
        orders,
        [
            ("a", Some("none"), None),
            ("b", Some("kept"), Some("L")),
            ("c", None, None)
        ]
    );

    // An ending of another kind refused where it is written, and one without `from`.
    let fault = read("[{ from = \"a\", ending = 3 }]").expect_err("refused");
    assert_eq!(
        fault.kind().to_string(),
        "'instances.next.after.ending' is of type integer, where type string is expected"
    );
    let fault = read("[{ ending = \"none\" }]").expect_err("refused");
    assert_eq!(
        fault.kind().to_string(),
        "'instances.next.after.from' is missing"
    );
}

#[test]
fn ending_branch_read() {
    // An ending on a router's branch, with the input that is the result, alone and labelled; an
    // ending passed on and one by name have no branch.
    let read = |endings: &str| {
        read_workflow(
            "w.toml",
            &format!("name = \"w\"\nendings = {{ {endings} }}\n"),
            &catalogue(),
        )
    };
    let on = |branch: &str, input: &str| {
        Some(EndingBranch {
            branch: branch.to_owned(),
            input: input.to_owned(),
        })
    };
    let (definition, _) = read(
        "stop = { from = \"ask\", branch = \"stop\", input = \"failed\" }, skip = { from = \"ask\", branch = \"no\", input = \"q\", label = \"L\" }, bad = { from = \"c\", ending = \"fail\" }, done = \"d\"",
    )
    .expect("it reads");
    let read_as: Vec<_> = definition
        .endings
        .iter()
        .map(|ending| {
            (
                ending.instance.as_str(),
                ending.branch.clone(),
                ending.ending.as_deref(),
                ending.label.as_deref(),
            )
        })
        .collect();
    assert_eq!(
        read_as,
        [
            ("ask", on("stop", "failed"), None, None),
            ("ask", on("no", "q"), None, Some("L")),
            ("c", None, Some("fail"), None),
            ("d", None, None, None)
        ]
    );

    // A branch without its input, one of another kind, and an ending passed on beside a branch:
    // each refused where it is written, read as a sentence.
    for (ending, said) in [
        (
            "stop = { from = \"ask\", branch = \"stop\" }",
            "'endings.stop.input' is missing",
        ),
        (
            "stop = { from = \"ask\", branch = \"stop\", input = 3 }",
            "'endings.stop.input' is of type integer, where type string is expected",
        ),
        (
            "stop = { from = \"ask\", branch = \"stop\", input = \"q\", ending = \"no\" }",
            "'endings.stop.ending' names an ending passed on beside 'branch', and a router ends in no named way; remove one of them",
        ),
    ] {
        let fault = read(ending).expect_err("refused");
        assert_eq!(fault.kind().to_string(), said);
        assert_eq!(fault.line(), 2);
    }
}

#[test]
fn goes_on_read() {
    // The endings a list goes on at, in the order written, beside each and rounds; none without
    // the key.
    let read = |binding: &str| {
        read_workflow(
            "w.toml",
            &format!(
                "name = \"w\"\n\n[instances.judge]\nnode_type = \"sink\"\nbindings = {{ input = {binding} }}\n"
            ),
            &catalogue(),
        )
    };
    let (definition, _) =
        read("{ from = \"list\", each = true, goes_on = [\"kept\", \"asked\"], rounds = 3 }")
            .expect("it reads");
    let binding = &definition.instances[0].bindings[0];
    assert_eq!(binding.goes_on, ["kept", "asked"]);
    assert_eq!((binding.each, binding.rounds), (true, Some(3)));
    let (definition, _) = read("{ from = \"list\", each = true }").expect("it reads");
    assert!(definition.instances[0].bindings[0].goes_on.is_empty());

    // Without each, naming none, one twice, or a value of another kind: each refused where it is
    // written, read as a sentence.
    let key = "'instances.judge.bindings.input.goes_on'";
    for (binding, said) in [
        (
            "{ from = \"list\", goes_on = [\"kept\"], ending = \"x\" }",
            "names endings a list goes on at, and only a binding taking its source part by part, with each = true, takes a list",
        ),
        (
            "{ from = \"list\", each = true, goes_on = [] }",
            "names no ending the list goes on at; name one, or leave the key out where every ending but the first stops the list",
        ),
        (
            "{ from = \"list\", each = true, goes_on = [\"kept\", \"kept\"] }",
            "names the ending 'kept' twice",
        ),
        (
            "{ from = \"list\", each = true, goes_on = \"kept\" }",
            "is of type string, where type array is expected",
        ),
        (
            "{ from = \"list\", each = true, goes_on = [3] }",
            "is of type integer, where type string is expected",
        ),
    ] {
        let fault = read(binding).expect_err("refused");
        assert_eq!(fault.kind().to_string(), format!("{key} {said}"));
        assert_eq!(fault.line(), 5);
    }
}

#[test]
fn most_read() {
    // The most parts taken of a list, beside each and what else it takes; none without the key.
    let read = |binding: &str| {
        read_workflow(
            "w.toml",
            &format!(
                "name = \"w\"\n\n[instances.file]\nnode_type = \"sink\"\nbindings = {{ input = {binding} }}\n"
            ),
            &catalogue(),
        )
    };
    let most = |binding: &str| read(binding).expect("it reads").0.instances[0].bindings[0].most;
    assert_eq!(
        most("{ from = \"list\", each = true, most = 3, goes_on = [\"kept\"] }"),
        Some(3)
    );
    assert_eq!(most("{ from = \"list\", each = true }"), None);

    // Without each, beside rounds, below 1 and of another kind: each refused where it is written,
    // read as a sentence.
    let key = "'instances.file.bindings.input.most'";
    for (binding, at, said) in [
        (
            "{ from = \"list\", input = \"x\", most = 3 }",
            "most",
            "names the most parts of a list, and only a binding taking its source part by part, with each = true, takes a list",
        ),
        (
            "{ from = \"list\", each = true, most = 3, rounds = 2 }",
            "most",
            "names the most parts of a list taken in 'rounds', and what a round left would be listed by no later one; remove one of them",
        ),
        (
            "{ from = \"list\", each = true, most = 0 }",
            "0 }",
            "is below 1, and the most parts taken of a list is a whole number from 1 up",
        ),
        (
            "{ from = \"list\", each = true, most = -1 }",
            "-1 }",
            "is below 1, and the most parts taken of a list is a whole number from 1 up",
        ),
        (
            "{ from = \"list\", each = true, most = \"3\" }",
            "\"3\"",
            "is of type string, where type integer is expected",
        ),
    ] {
        let fault = read(binding).expect_err("refused");
        assert_eq!(fault.kind().to_string(), format!("{key} {said}"));
        let line = format!("bindings = {{ input = {binding} }}");
        let column = line.find(at).expect("written in the line") + 1;
        assert_eq!((fault.line(), fault.column()), (5, column), "{binding}");
    }
}

#[test]
fn uses_read_in_order() {
    let text = "name = \"w\"\noutput = \"b\"\n\n[instances.a]\nnode_type = \"source\"\nuses = [\"sink\", \"lookup\", \"sink\", \"nowhere\"]\ncalls = [\"lookup\"]\n\n[instances.b]\nnode_type = \"sink\"\nbindings = { input = \"a\" }\ncalls = [\"sink\"]\n";
    let (definition, _) = read_workflow("w.toml", text, &catalogue()).expect("it reads");
    let [a, b] = definition.instances.as_slice() else {
        panic!("two instances: {definition:?}")
    };
    assert_eq!(a.uses, ["sink", "lookup", "sink", "nowhere"]);
    assert_eq!(a.calls, ["lookup"], "apart from what its model may call");
    assert!(b.uses.is_empty(), "no key, none used");

    for (line, place, expected, found) in [
        ("uses = \"sink\"", (4, 8), "array", "string"),
        ("uses = [\"sink\", 7]", (4, 17), "string", "integer"),
    ] {
        let text = format!("name = \"w\"\n\n[instances.a]\n{line}\nnode_type = \"source\"\n");
        let fault = read_workflow("w.toml", &text, &catalogue()).expect_err("refused");
        assert_eq!((fault.line(), fault.column()), place, "{fault}");
        assert_eq!(
            fault.kind(),
            &FaultKind::WrongType {
                key: vec!["instances".to_owned(), "a".to_owned(), "uses".to_owned()],
                expected,
                found,
            }
        );
    }
}

#[test]
fn argument_read() {
    let read = |binding: &str| {
        let text = format!(
            "name = \"w\"\n\n[instances.next]\nnode_type = \"sink\"\nbindings = {{ input = {binding} }}\n"
        );
        read_workflow("w.toml", &text, &catalogue()).map(|(definition, _)| {
            let next = definition.instances.into_iter().next();
            next.expect("one instance").bindings.remove(0)
        })
    };
    // With all that goes beside parts, and with nothing: no source, and its parameter unbound.
    let whole = read(
        "{ argument = true, each = true, failed = \"lost\", goes_on = [\"broken\"], most = 3, label = \"FLOW\" }",
    )
    .expect("it reads");
    assert!(whole.argument && whole.each);
    assert_eq!(whole.sources(), []);
    assert_eq!(whole.failed.as_ref().map(ContextType::as_str), Some("lost"));
    assert_eq!((whole.goes_on.len(), whole.most), (1, Some(3)));
    assert_eq!(whole.label.as_deref(), Some("FLOW"));
    let bare = read("{ argument = true }").expect("it reads");
    assert!(bare.argument && !bare.each && bare.label.is_none());
    assert!(
        !read("{ from = \"a\", each = true }")
            .expect("it reads")
            .argument
    );

    // Refused where it is written: what goes with a source, an argument that is none, and what
    // goes with parts alone.
    let refused = |binding: &str| read(binding).expect_err("refused").to_string();
    for (binding, column, told) in [
        (
            "{ argument = true, from = \"a\" }",
            41,
            "'instances.next.bindings.input.from' is not a key this table holds",
        ),
        (
            "{ argument = true, first = { text = \"\" } }",
            41,
            "'instances.next.bindings.input.first' is not a key this table holds",
        ),
        (
            "{ argument = true, otherwise = { text = \"\" } }",
            41,
            "'instances.next.bindings.input.otherwise' is not a key this table holds",
        ),
        (
            "{ argument = true, each = true, rounds = 2 }",
            54,
            "'instances.next.bindings.input.rounds' is not a key this table holds",
        ),
        (
            "{ argument = false, each = true }",
            35,
            "'instances.next.bindings.input.argument' is false, where a binding that takes no argument of the workflow names its source with 'from'",
        ),
        (
            "{ argument = \"go\" }",
            35,
            "'instances.next.bindings.input.argument' is of type string, where type boolean is expected",
        ),
        (
            "{ argument = true, most = 3 }",
            41,
            "'instances.next.bindings.input.most'",
        ),
        (
            "{ argument = true, failed = \"lost\" }",
            41,
            "'instances.next.bindings.input.failed' says what a failed part is",
        ),
    ] {
        let said = refused(binding);
        assert!(
            said.starts_with(&format!("w.toml:5:{column}: {told}")),
            "{said}"
        );
    }
}
