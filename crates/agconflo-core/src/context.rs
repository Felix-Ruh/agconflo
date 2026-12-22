//! The context value: identified, typed, and unchangeable once created.

use std::borrow::Cow;
use std::collections::HashMap;
use std::fmt;
use std::sync::Arc;

use crate::id::{ContextId, IdSource, SourceExhausted};

/// The type a context was declared with: two types are the same exactly when
/// their names are, and a name is checked when it is made, before any context
/// can be declared with it.
// @A nominal type checked when named,TRACE_CONTEXT_TYPE,trace,[],[DEC_CONTEXT_TYPING]
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub struct ContextType(Arc<str>);

impl ContextType {
    /// A type named `name`, refusing only an empty name.
    // @A declared type that refuses an empty name,IMPL_CONTEXT_TYPE,impl,[CREQ_VALUE_DECLARED_TYPE]
    pub fn new(name: &str) -> Result<Self, InvalidTypeName> {
        if name.is_empty() {
            return Err(InvalidTypeName::Empty);
        }
        Ok(Self(Arc::from(name)))
    }

    /// The name, exactly as it was declared.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// A type name that cannot declare a context.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[non_exhaustive]
pub enum InvalidTypeName {
    /// The name was empty.
    Empty,
}

impl fmt::Display for InvalidTypeName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => f.write_str("a context type name must not be empty"),
        }
    }
}

impl std::error::Error for InvalidTypeName {}

/// An immutable piece of context: its identifier, its declared type, and its
/// content, which is reached only through [`Context::render`] and
/// [`Context::parts`].
///
/// A handle: cloning one shares the same value, identifier included, rather
/// than copying it. Nothing here can change once the value exists, and a
/// context carries no metadata.
// @An immutable shared value without metadata,TRACE_CONTEXT_VALUE,trace,[],[DEC_COMPOSITION_BY_REFERENCE, NOTE_CONTEXT_NO_METADATA]
#[derive(Clone)]
pub struct Context(Arc<Node>);

/// The value a handle shares.
struct Node {
    id: ContextId,
    declared_type: ContextType,
    content: Content,
}

/// What a context holds: text, or other contexts and the separator that joins
/// them - never a flattened copy of their text.
enum Content {
    Text(Box<str>),
    Composed {
        parts: Vec<Context>,
        separator: Box<str>,
    },
}

impl Context {
    /// A context holding `text` exactly as given, with an identifier issued by
    /// `source`.
    ///
    /// Refused only when the source has run out, and then nothing is created.
    // @Text held byte for byte,IMPL_CONTEXT_TEXT,impl,[CREQ_VALUE_TEXT_EXACT]
    pub fn text(
        source: &mut IdSource,
        declared_type: ContextType,
        text: impl Into<String>,
    ) -> Result<Self, SourceExhausted> {
        let text = Content::Text(text.into().into_boxed_str());
        Ok(Self::new(source.issue()?, declared_type, text))
    }

    /// A context composed of `parts` in the order given, rendered as their
    /// content joined by `separator`.
    ///
    /// Each part is held as the context itself, not as a copy of its text, so
    /// it stays addressable and keeps its own identifier. The same part may be
    /// given more than once, parts may be of any declared type, and there may
    /// be none at all. The composition's type is `declared_type`, whatever the
    /// parts' types are. Refused only when the source has run out, and then
    /// nothing is created.
    // @Composing by reference under a declared type,IMPL_CONTEXT_COMPOSE,impl,[CREQ_VALUE_PARTS_BY_REFERENCE, CREQ_VALUE_DECLARED_TYPE]
    pub fn compose<'a>(
        source: &mut IdSource,
        declared_type: ContextType,
        parts: impl IntoIterator<Item = &'a Context>,
        separator: &str,
    ) -> Result<Self, SourceExhausted> {
        let id = source.issue()?;
        let parts = parts.into_iter().cloned().collect();
        let composed = Content::Composed {
            parts,
            separator: separator.into(),
        };
        Ok(Self::new(id, declared_type, composed))
    }

    /// This context made anew for the run `source` issues for: its type and content as they are,
    /// its parts at any depth made anew too, one held at two places once. Refused, giving back
    /// nothing, when the source runs out on the way.
    // @A context made anew with its parts from another source,IMPL_CONTEXT_MADE_ANEW,impl,[CREQ_VALUE_MADE_ANEW],[DEC_PARTS_ACROSS_AN_INVOCATION, NOTE_CONTEXT_NO_RECURSION]
    pub fn made_anew(&self, source: &mut IdSource) -> Result<Self, SourceExhausted> {
        let mut made: HashMap<*const Node, Context> = HashMap::new();
        let mut pending = vec![(self, false)];
        while let Some((context, parts_made)) = pending.pop() {
            let place = Arc::as_ptr(&context.0);
            if made.contains_key(&place) {
                continue;
            }
            let declared = context.declared_type().clone();
            let anew = match &context.0.content {
                Content::Text(text) => Self::text(source, declared, &**text)?,
                Content::Composed { parts, .. } if !parts_made => {
                    pending.push((context, true));
                    pending.extend(parts.iter().rev().map(|part| (part, false)));
                    continue;
                }
                Content::Composed { parts, separator } => {
                    let parts = parts.iter().map(|part| &made[&Arc::as_ptr(&part.0)]);
                    Self::compose(source, declared, parts, separator)?
                }
            };
            made.insert(place, anew);
        }
        Ok(made[&Arc::as_ptr(&self.0)].clone())
    }

    /// A text context read back from a run's record, under the identifier it
    /// was recorded with. The run record is the one caller.
    pub(crate) fn resumed_text(id: ContextId, declared_type: ContextType, text: String) -> Self {
        Self::new(id, declared_type, Content::Text(text.into_boxed_str()))
    }

    /// A composed context read back from a run's record, holding `parts` - each
    /// the one value the record resumed under that part's identifier.
    pub(crate) fn resumed_composed(
        id: ContextId,
        declared_type: ContextType,
        parts: Vec<Context>,
        separator: &str,
    ) -> Self {
        let composed = Content::Composed {
            parts,
            separator: separator.into(),
        };
        Self::new(id, declared_type, composed)
    }

    /// The separator a composed context joins its parts with, or `None` for a
    /// text context - which, with [`Context::parts`] and [`Context::render`], is
    /// everything a run's record writes of it.
    pub(crate) fn separator(&self) -> Option<&str> {
        match &self.0.content {
            Content::Text(_) => None,
            Content::Composed { separator, .. } => Some(separator),
        }
    }

    fn new(id: ContextId, declared_type: ContextType, content: Content) -> Self {
        Self(Arc::new(Node {
            id,
            declared_type,
            content,
        }))
    }

    /// Whether `other` is this very context - the same value reached through
    /// another handle - rather than one that merely carries the same identifier.
    // @The same context told from one sharing its identifier,TRACE_CONTEXT_IS,trace,[],[DEC_NO_CONTENT_ADDRESSING, DEC_IDENTIFIER_NAMES_ONE_CONTEXT]
    pub(crate) fn is(&self, other: &Context) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }

    /// The identifier, which no other context in the run shares.
    pub fn id(&self) -> ContextId {
        self.0.id
    }

    /// The type this context was declared with.
    pub fn declared_type(&self) -> &ContextType {
        &self.0.declared_type
    }

    /// The parts of a composed context, in the order they were given, each the
    /// context itself. A text context has none.
    // @Parts returned as the originals,IMPL_CONTEXT_PARTS,impl,[CREQ_VALUE_PARTS_BY_REFERENCE]
    pub fn parts(&self) -> &[Context] {
        match &self.0.content {
            Content::Text(_) => &[],
            Content::Composed { parts, .. } => parts,
        }
    }

    /// The content, identical on every read.
    ///
    /// Text comes back byte for byte - no line endings converted, nothing
    /// trimmed, no Unicode normalisation - and borrowed rather than copied. A
    /// composition comes back as its parts' content in order, joined by its
    /// separator, computed on each read, which is why this is a `Cow`.
    // @Text rendered exactly and parts joined,IMPL_CONTEXT_RENDER,impl,[CREQ_VALUE_TEXT_EXACT, CREQ_VALUE_RENDER_JOINED]
    pub fn render(&self) -> Cow<'_, str> {
        match &self.0.content {
            Content::Text(text) => Cow::Borrowed(text),
            Content::Composed { .. } => Cow::Owned(self.render_composed()),
        }
    }

    /// Walks the composition with a stack of its own rather than the call stack.
    // @A render that spends no frame per level,TRACE_CONTEXT_RENDER_FLAT,trace,[],[NOTE_CONTEXT_NO_RECURSION]
    fn render_composed(&self) -> String {
        enum Step<'a> {
            Part(&'a Context),
            Separator(&'a str),
        }

        let mut rendered = String::new();
        let mut steps = vec![Step::Part(self)];
        while let Some(step) = steps.pop() {
            match step {
                Step::Separator(separator) => rendered.push_str(separator),
                Step::Part(context) => match &context.0.content {
                    Content::Text(text) => rendered.push_str(text),
                    Content::Composed { parts, separator } => {
                        // Pushed last first, so that they come off in order.
                        for (index, part) in parts.iter().enumerate().rev() {
                            steps.push(Step::Part(part));
                            if index > 0 {
                                steps.push(Step::Separator(separator));
                            }
                        }
                    }
                },
            }
        }
        rendered
    }
}

/// A context with its parts shown by identifier.
// @Debug without recursion,TRACE_CONTEXT_DEBUG,trace,[],[NOTE_CONTEXT_NO_RECURSION]
impl fmt::Debug for Context {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut debug = f.debug_struct("Context");
        debug
            .field("id", &self.0.id)
            .field("declared_type", &self.0.declared_type.as_str());
        match &self.0.content {
            Content::Text(text) => debug.field("text", text),
            Content::Composed { parts, separator } => {
                let parts: Vec<ContextId> = parts.iter().map(Context::id).collect();
                debug.field("parts", &parts).field("separator", separator)
            }
        };
        debug.finish()
    }
}

/// Releases a composition's parts from a worklist rather than by recursion,
/// taking a part apart only when this was its last holder.
// @A deep chain released without recursion,IMPL_CONTEXT_RELEASE,impl,[CREQ_VALUE_PARTS_BY_REFERENCE],[NOTE_CONTEXT_NO_RECURSION]
impl Drop for Node {
    fn drop(&mut self) {
        let Content::Composed { parts, .. } = &mut self.content else {
            return;
        };
        let mut released = std::mem::take(parts);
        while let Some(part) = released.pop() {
            if let Some(mut node) = Arc::into_inner(part.0) {
                if let Content::Composed { parts, .. } = &mut node.content {
                    released.append(parts);
                }
                // `node` is dropped here with no parts left, so its own drop
                // returns at once instead of recursing.
            }
        }
    }
}

// --- tests -------------------------------------------------------------------
// Bare functions named after their test cases.

#[cfg(test)]
use proptest::collection::vec;
#[cfg(test)]
use proptest::prelude::*;
#[cfg(test)]
use proptest::sample::Index;

/// Deep enough to exhaust any default stack under recursion: measured, a
/// recursive render, drop or walk overflowed an 8 MiB stack at this depth.
#[cfg(test)]
const DEPTH: usize = 100_000;

/// Any text at all, CR, LF and NUL included, which `any::<String>()` never
/// generates.
#[cfg(test)]
fn any_text() -> impl Strategy<Value = String> {
    vec(any::<char>(), 0..64).prop_map(String::from_iter)
}

#[cfg(test)]
fn any_type_name() -> impl Strategy<Value = String> {
    vec(any::<char>(), 1..12).prop_map(String::from_iter)
}

#[cfg(test)]
fn note() -> ContextType {
    ContextType::new("note").expect("a non-empty name is accepted")
}

/// A context as the test describes it, so that what it should render as is
/// worked out from the texts alone rather than by the code under test.
#[cfg(test)]
#[derive(Clone, Debug)]
enum Tree {
    Text(String),
    Composed(Vec<Tree>, String),
}

#[cfg(test)]
impl Tree {
    /// The context described. Recursive, which is safe here only because the
    /// generated trees are a few levels deep.
    fn build(&self, source: &mut IdSource) -> Context {
        match self {
            Tree::Text(text) => Context::text(source, note(), text.as_str()).unwrap(),
            Tree::Composed(parts, separator) => {
                let parts: Vec<Context> = parts.iter().map(|part| part.build(source)).collect();
                Context::compose(source, note(), &parts, separator).unwrap()
            }
        }
    }

    fn expected(&self) -> String {
        match self {
            Tree::Text(text) => text.clone(),
            Tree::Composed(parts, separator) => {
                let parts: Vec<String> = parts.iter().map(Tree::expected).collect();
                parts.join(separator)
            }
        }
    }
}

/// Texts and compositions of them, nested up to four deep, each composition
/// with a separator of its own - empty included.
#[cfg(test)]
fn any_tree() -> impl Strategy<Value = Tree> {
    let separator = vec(any::<char>(), 0..3).prop_map(String::from_iter);
    any_text()
        .prop_map(Tree::Text)
        .prop_recursive(4, 32, 4, move |inner| {
            (vec(inner, 0..4), separator.clone())
                .prop_map(|(parts, separator)| Tree::Composed(parts, separator))
        })
}

#[cfg(test)]
fn compose_notes(source: &mut IdSource, parts: &[&Context], separator: &str) -> Context {
    Context::compose(source, note(), parts.iter().copied(), separator).unwrap()
}

/// What a pool of contexts is made of: for each its type, its text or separator, and which
/// earlier ones it is composed of.
#[cfg(test)]
type Pool = Vec<(String, String, Vec<Index>)>;

#[cfg(test)]
fn any_pool() -> impl Strategy<Value = Pool> {
    vec(
        (any_type_name(), any_text(), vec(any::<Index>(), 0..3)),
        1..6,
    )
}

/// The contexts `pool` describes, each a text or a composition of earlier ones.
#[cfg(test)]
fn pooled(source: &mut IdSource, pool: &Pool) -> Vec<Context> {
    let mut contexts: Vec<Context> = Vec::new();
    for (entry, (name, text, picks)) in pool.iter().enumerate() {
        let declared = ContextType::new(name).unwrap();
        let context = if entry == 0 || picks.is_empty() {
            Context::text(source, declared, text.as_str()).unwrap()
        } else {
            let parts = picks.iter().map(|pick| &contexts[pick.index(entry)]);
            Context::compose(source, declared, parts, text).unwrap()
        };
        contexts.push(context);
    }
    contexts
}

#[cfg(test)]
proptest! {
    #[test]
    fn text_round_trips(text in any_text()) {
        let context = Context::text(&mut IdSource::new(), note(), text.clone()).unwrap();
        let rendered = context.render();
        prop_assert_eq!(rendered.as_bytes(), text.as_bytes());
    }

    #[test]
    fn reads_are_identical(tree in any_tree()) {
        let context = tree.build(&mut IdSource::new());
        let first = context.render().into_owned();
        let second = context.render();
        prop_assert_eq!(second.as_bytes(), first.as_bytes());
    }

    #[test]
    fn render_is_joined_parts(tree in any_tree()) {
        let context = tree.build(&mut IdSource::new());
        let rendered = context.render();
        let expected = tree.expected();
        prop_assert_eq!(rendered.as_bytes(), expected.as_bytes());
    }

    #[test]
    fn parts_are_originals(
        pool in any_pool(),
        picks in vec(any::<Index>(), 0..12),
    ) {
        let mut source = IdSource::new();
        let contexts = pooled(&mut source, &pool);
        let given: Vec<&Context> = picks.iter().map(|pick| pick.get(&contexts)).collect();

        let composed = compose_notes(&mut source, &given, ", ");
        let expected: Vec<ContextId> = given.iter().map(|part| part.id()).collect();
        let actual: Vec<ContextId> = composed.parts().iter().map(Context::id).collect();
        prop_assert_eq!(actual, expected);
    }

    #[test]
    fn made_anew_alike(pool in any_pool(), pick in any::<Index>()) {
        const FIRST: u64 = 1_000;
        let contexts = pooled(&mut IdSource::new(), &pool);
        let context = pick.get(&contexts);
        let mut source = IdSource::resumed_at(Some(FIRST));
        let anew = context.made_anew(&mut source).unwrap();
        let again = context.made_anew(&mut IdSource::resumed_at(Some(FIRST))).unwrap();
        prop_assert_eq!(anew.render(), context.render());

        // Compared place by place: one context stands for each of the original's.
        let mut stands_for: HashMap<ContextId, ContextId> = HashMap::new();
        let mut pending = vec![(context, &anew, &again)];
        while let Some((was, now, repeated)) = pending.pop() {
            prop_assert!(!was.is(now));
            prop_assert_eq!(now.declared_type(), was.declared_type());
            prop_assert_eq!(now.separator(), was.separator());
            prop_assert_eq!(now.parts().len(), was.parts().len());
            if was.separator().is_none() {
                prop_assert_eq!(now.render(), was.render());
            }
            prop_assert_eq!(*stands_for.entry(was.id()).or_insert(now.id()), now.id());
            prop_assert_eq!(repeated.id(), now.id());
            let both = now.parts().iter().zip(repeated.parts());
            pending.extend(was.parts().iter().zip(both).map(|(was, (now, repeated))| (was, now, repeated)));
        }
        let mut issued: Vec<u64> = stands_for.values().map(|id| id.value()).collect();
        issued.sort_unstable();
        let after = FIRST + stands_for.len() as u64;
        prop_assert_eq!(issued, (FIRST..after).collect::<Vec<_>>());
        prop_assert_eq!(source.position(), Some(after));
    }

    #[test]
    fn type_is_declared(
        declared in any_type_name(),
        // `true` declares a part with the composition's own name: never in the
        // first branch, mixed in the second.
        shares_name in prop_oneof![vec(Just(false), 1..6), vec(any::<bool>(), 0..6)],
    ) {
        let mut source = IdSource::new();
        let declared_type = ContextType::new(&declared).unwrap();
        let parts: Vec<Context> = shares_name
            .iter()
            .enumerate()
            .map(|(index, &shares)| {
                // Suffixed, so it differs from the declared name by construction.
                let name = if shares { declared.clone() } else { format!("{declared}~{index}") };
                Context::text(&mut source, ContextType::new(&name).unwrap(), "part").unwrap()
            })
            .collect();

        let composed = Context::compose(&mut source, declared_type, &parts, "").unwrap();
        prop_assert_eq!(composed.declared_type().as_str(), declared.as_str());
    }
}

#[test]
fn text_edge_cases() {
    let cases = [
        ("empty text", ""),
        ("CRLF", "one\r\ntwo\r\n"),
        ("a lone CR", "one\rtwo"),
        ("leading and trailing whitespace", " \t padded \n "),
        ("a letter and a combining accent", "e\u{301}"),
        ("an embedded NUL", "before\0after"),
    ];
    let mut source = IdSource::new();
    for (name, text) in cases {
        let context = Context::text(&mut source, note(), text).unwrap();
        assert_eq!(context.render().as_bytes(), text.as_bytes(), "{name}");
    }
}

#[test]
fn render_edge_cases() {
    let mut source = IdSource::new();
    let a = Context::text(&mut source, note(), "a").unwrap();
    let b = Context::text(&mut source, note(), "b").unwrap();

    let none = compose_notes(&mut source, &[], ", ");
    assert_eq!(none.render(), "", "no parts");
    let one = compose_notes(&mut source, &[&a], ", ");
    assert_eq!(one.render(), "a", "one part");
    let concatenated = compose_notes(&mut source, &[&a, &b], "");
    assert_eq!(concatenated.render(), "ab", "an empty separator");
    let twice = compose_notes(&mut source, &[&a, &a], "+");
    assert_eq!(twice.render(), "a+a", "a part given twice");
}

#[test]
fn deep_nesting_renders() {
    // Every level puts the deeper level first and the one shared leaf second,
    // so the content is the leaf DEPTH + 1 times, joined by commas.
    let mut source = IdSource::new();
    let leaf = Context::text(&mut source, note(), "x").unwrap();
    let mut context = leaf.clone();
    for _ in 0..DEPTH {
        context = compose_notes(&mut source, &[&context, &leaf], ",");
    }
    assert_eq!(context.render(), vec!["x"; DEPTH + 1].join(","));

    // Leaked, so that this case is about rendering alone; releasing the chain
    // is `deep_nesting_drops`'s.
    std::mem::forget(context);
}

#[test]
fn parts_edge_cases() {
    let mut source = IdSource::new();

    let none = compose_notes(&mut source, &[], ", ");
    assert!(none.parts().is_empty(), "no parts");

    let part = Context::text(&mut source, note(), "twice").unwrap();
    let twice = compose_notes(&mut source, &[&part, &part], ", ");
    let ids: Vec<ContextId> = twice.parts().iter().map(Context::id).collect();
    assert_eq!(ids, [part.id(), part.id()], "a context given twice");

    let summary_type = ContextType::new("summary").unwrap();
    let summary = Context::text(&mut source, summary_type, "summary").unwrap();
    let transcript_type = ContextType::new("transcript").unwrap();
    let transcript = Context::text(&mut source, transcript_type, "transcript").unwrap();
    let mixed = compose_notes(&mut source, &[&summary, &transcript], ", ");
    let types: Vec<&str> = mixed
        .parts()
        .iter()
        .map(|p| p.declared_type().as_str())
        .collect();
    assert_eq!(
        types,
        ["summary", "transcript"],
        "parts of different declared types"
    );
}

#[test]
fn deep_nesting_drops() {
    let mut source = IdSource::new();
    let bottom = Context::text(&mut source, note(), "bottom").unwrap();
    // Not merely "it did not abort": a drop that leaked the chain would pass
    // that, so the bottom has to be seen to go.
    let bottom_alive = Arc::downgrade(&bottom.0);
    let mut context = bottom;
    for _ in 0..DEPTH {
        context = compose_notes(&mut source, &[&context], "");
    }
    drop(context);
    assert!(
        bottom_alive.upgrade().is_none(),
        "the chain was not released"
    );
}

#[test]
fn made_anew_once_each() {
    // Each level holds the one below twice: DEPTH + 1 contexts, reached along two to the DEPTH
    // paths, a level for each frame a recursive walk would spend.
    let mut source = IdSource::new();
    let mut context = Context::text(&mut source, note(), "bottom").unwrap();
    for _ in 0..DEPTH {
        context = compose_notes(&mut source, &[&context, &context], "");
    }
    let mut other = IdSource::new();
    let anew = context.made_anew(&mut other).unwrap();
    assert_eq!(other.position(), Some(DEPTH as u64 + 1));

    let mut level = &anew;
    let mut levels = 0;
    while let [one, two] = level.parts() {
        assert!(one.is(two), "one context held twice");
        level = one;
        levels += 1;
    }
    assert_eq!((levels, level.render().as_ref()), (DEPTH, "bottom"));
}

#[test]
fn made_anew_edge_cases() {
    let mut source = IdSource::new();
    let none = compose_notes(&mut source, &[], ", ");
    let anew = none.made_anew(&mut IdSource::new()).unwrap();
    assert_eq!(anew.separator(), Some(", "), "no parts is no text");

    // Two contexts of two sources under one identifier.
    let mut source = IdSource::new();
    let one = Context::text(&mut source, note(), "one").unwrap();
    let other = Context::text(&mut IdSource::new(), note(), "other").unwrap();
    assert_eq!(one.id(), other.id());
    let both = compose_notes(&mut source, &[&one, &other], " ");

    let anew = both.made_anew(&mut IdSource::new()).unwrap();
    assert_eq!(anew.render(), "one other");
    assert_ne!(anew.parts()[0].id(), anew.parts()[1].id());
}

#[test]
fn made_anew_source_runs_out() {
    let mut source = IdSource::new();
    let one = Context::text(&mut source, note(), "one").unwrap();
    let two = Context::text(&mut source, note(), "two").unwrap();
    let both = compose_notes(&mut source, &[&one, &two], " ");

    // Room for the two parts and not for the composition, then for all three.
    let mut short = IdSource::resumed_at(Some(u64::MAX - 1));
    let refused = both.made_anew(&mut short);
    assert_eq!(refused.map(|context| context.id()), Err(SourceExhausted));
    assert_eq!(short.position(), None, "it stays exhausted");
    assert_eq!(both.render(), "one two");
    let made = both.made_anew(&mut IdSource::resumed_at(Some(u64::MAX - 2)));
    assert_eq!(
        made.expect("three identifiers are left").render(),
        "one two"
    );
}

#[test]
fn empty_type_refused() {
    assert_eq!(ContextType::new(""), Err(InvalidTypeName::Empty));

    let mut source = IdSource::new();
    let summary = ContextType::new("summary").expect("a non-empty name is accepted");
    let context = Context::text(&mut source, summary, "text").expect("the source is fresh");
    assert_eq!(context.declared_type().as_str(), "summary");
    assert_eq!(context.render(), "text");
}
