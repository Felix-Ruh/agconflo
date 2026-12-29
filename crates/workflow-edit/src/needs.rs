//! Edits to the needs of a requirements graph written as reStructuredText directives under one
//! folder: a property set, a need inserted after another, a link added, each found by its id.

use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

/// What an edit did: the document it changed with the need as it now stands, or nothing to do.
#[derive(Debug, PartialEq)]
pub enum Outcome {
    Changed {
        path: PathBuf,
        summary: String,
        shown: String,
    },
    Unchanged {
        summary: String,
    },
}

/// One document's lines, and whether it ended with a line end.
struct Document {
    path: PathBuf,
    lines: Vec<String>,
    ended: bool,
}

/// One directive of a document: its lines from `start` to before `end`, its options' spans in order.
struct Directive {
    kind: String,
    start: usize,
    indent: usize,
    inner: usize,
    options: Vec<Opt>,
    after_options: usize,
    end: usize,
}

/// One option of a directive, its continuation lines included in its span.
struct Opt {
    start: usize,
    end: usize,
    key: String,
    value: String,
}

impl Document {
    fn read(path: &Path) -> Result<Document, String> {
        let text = fs::read_to_string(path)
            .map_err(|error| format!("cannot read {}: {error}", path.display()))?;
        Ok(Document {
            path: path.to_path_buf(),
            ended: text.ends_with('\n'),
            lines: text.lines().map(str::to_owned).collect(),
        })
    }

    fn write(&self) -> Result<(), String> {
        let mut text = self.lines.join("\n");
        if self.ended {
            text.push('\n');
        }
        fs::write(&self.path, text)
            .map_err(|error| format!("cannot write {}: {error}", self.path.display()))
    }
}

fn indent_of(line: &str) -> usize {
    line.len() - line.trim_start().len()
}

/// The key and value of an option line, as `:key: value` or `:key:`.
fn option_line(text: &str) -> Option<(String, String)> {
    let rest = text.strip_prefix(':')?;
    let (key, value) = rest.split_once(':')?;
    let named = !key.is_empty()
        && key
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-');
    named.then(|| (key.to_owned(), value.trim().to_owned()))
}

/// Every directive of `lines`, with its options and where its block ends.
// @Directives read with their options and their blocks,TRACE_NEEDS_DIRECTIVES,trace,[],[DEC_NEED_NODES_EDIT_BY_A_RUST_TOOL]
fn directives(lines: &[String]) -> Vec<Directive> {
    let mut found = Vec::new();
    for (start, line) in lines.iter().enumerate() {
        let indent = indent_of(line);
        let Some(after) = line[indent..].strip_prefix(".. ") else {
            continue;
        };
        let Some((kind, _)) = after.split_once("::") else {
            continue;
        };
        if kind.is_empty()
            || !kind
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
        {
            continue;
        }
        let mut options: Vec<Opt> = Vec::new();
        let mut inner = indent + 3;
        let mut at = start + 1;
        while let Some(next) = lines.get(at) {
            let depth = indent_of(next);
            if next.trim().is_empty() || depth <= indent {
                break;
            }
            if let Some((key, value)) = option_line(next.trim_start()) {
                if options.is_empty() {
                    inner = depth;
                }
                options.push(Opt {
                    start: at,
                    end: at + 1,
                    key,
                    value,
                });
            } else if let Some(last) = options.last_mut().filter(|_| depth > inner) {
                last.end = at + 1;
                last.value = format!("{} {}", last.value, next.trim());
            } else {
                break;
            }
            at += 1;
        }
        let after_options = at;
        let mut end = at;
        while let Some(next) = lines.get(at) {
            if !next.trim().is_empty() {
                if indent_of(next) <= indent {
                    break;
                }
                end = at + 1;
            }
            at += 1;
        }
        found.push(Directive {
            kind: kind.to_owned(),
            start,
            indent,
            inner,
            options,
            after_options,
            end,
        });
    }
    found
}

impl Directive {
    fn id(&self) -> Option<&str> {
        self.options
            .iter()
            .find(|option| option.key == "id")
            .map(|option| option.value.as_str())
    }

    fn option(&self, key: &str) -> Option<&Opt> {
        self.options.iter().find(|option| option.key == key)
    }

    fn shown(&self, lines: &[String]) -> String {
        lines[self.start..self.end].join("\n")
    }
}

/// Every document under `folder`, by its path in order; refused where the folder cannot be read.
fn documents(folder: &Path) -> Result<Vec<PathBuf>, String> {
    let mut found = Vec::new();
    let mut waiting = vec![folder.to_path_buf()];
    while let Some(dir) = waiting.pop() {
        let entries = fs::read_dir(&dir)
            .map_err(|error| format!("cannot read the folder {}: {error}", dir.display()))?;
        for entry in entries.flatten() {
            let path = entry.path();
            let kind = entry
                .file_type()
                .map_err(|error| format!("cannot read {}: {error}", path.display()))?;
            if kind.is_dir() {
                waiting.push(path);
            } else if path.extension().is_some_and(|ext| ext == "rst") {
                found.push(path);
            }
        }
    }
    found.sort();
    Ok(found)
}

/// The documents and directives under `folder` whose id is `id`.
fn holding(folder: &Path, id: &str) -> Result<Vec<(PathBuf, usize)>, String> {
    let mut found = Vec::new();
    for path in documents(folder)? {
        let document = Document::read(&path)?;
        for (index, directive) in directives(&document.lines).iter().enumerate() {
            if directive.id() == Some(id) {
                found.push((path.clone(), index));
            }
        }
    }
    Ok(found)
}

/// The one need whose id is `id`, read with its document; refused where none or several are.
// @A need found once by its id or refused,TRACE_NEEDS_FIND_ONCE,trace,[],[DEC_NEED_NODES_EDIT_BY_A_RUST_TOOL]
fn find(folder: &Path, id: &str) -> Result<(Document, Directive), String> {
    let found = holding(folder, id)?;
    match found.as_slice() {
        [] => Err(format!(
            "no need under {} has the id {id}",
            folder.display()
        )),
        [(path, index)] => {
            let document = Document::read(path)?;
            let directive = directives(&document.lines).swap_remove(*index);
            Ok((document, directive))
        }
        several => {
            let paths: Vec<String> = several
                .iter()
                .map(|(path, _)| path.display().to_string())
                .collect();
            Err(format!(
                "{} needs have the id {id}, in {}",
                several.len(),
                paths.join(", ")
            ))
        }
    }
}

fn word(value: &str, what: &str) -> Result<(), String> {
    let fits = !value.is_empty()
        && value
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_alphabetic())
        && value.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
    if fits {
        Ok(())
    } else {
        Err(format!(
            "{what} {value:?} is to be a word of letters, digits and underscores"
        ))
    }
}

fn one_line(value: &str, what: &str) -> Result<(), String> {
    if value.contains(['\n', '\r']) {
        return Err(format!("{what} is one line; only content takes several"));
    }
    Ok(())
}

/// A field saying how far a need has come, with the one value a run may give it on a need the run
/// inserted and the one on a need that stood before.
#[derive(Debug, PartialEq)]
pub struct Status {
    field: String,
    own: String,
    stood: String,
}

impl Status {
    /// Reads `FIELD:OWN:STOOD`; none where it is not three words.
    pub fn read(text: &str) -> Option<Status> {
        let words: Vec<&str> = text.split(':').collect();
        let [field, own, stood] = words[..] else {
            return None;
        };
        words
            .iter()
            .all(|each| word(each, "a status").is_ok())
            .then(|| Status {
                field: field.to_owned(),
                own: own.to_owned(),
                stood: stood.to_owned(),
            })
    }
}

/// What a run may change of the graph's needs: the ids that stood before it, the types whose needs
/// then take only new links, and the fields that say how far a need has come.
#[derive(Default)]
pub struct Guard {
    pub stood: Option<HashSet<String>>,
    pub kept: Vec<String>,
    pub status: Vec<Status>,
}

impl Guard {
    fn stood(&self, id: &str) -> bool {
        self.stood.as_ref().is_some_and(|ids| ids.contains(id))
    }

    /// Refuses setting `property` of a need `id` of `kind` that stood before the run and is kept.
    // @A kept need that stood before the run takes only links and its status,TRACE_NEEDS_GUARD,trace,[],[DEC_NEED_NODES_GUARD_WHAT_STOOD]
    fn may_set(&self, id: &str, kind: &str, property: &str) -> Result<(), String> {
        if self.stood(id)
            && self.kept.iter().any(|k| k == kind)
            && !self.status.iter().any(|s| s.field == property)
        {
            let status = if self.status.is_empty() {
                String::new()
            } else {
                let fields: Vec<&str> = self.status.iter().map(|s| s.field.as_str()).collect();
                format!(" and its {}", fields.join(" or "))
            };
            return Err(format!(
                "{id} is a {kind} that stood before this run, which takes only new links{status}"
            ));
        }
        Ok(())
    }

    /// Refuses a status of the need `id` that is not a run's to give.
    // @A need's status given only the value that is a run's to give,TRACE_NEEDS_STATUS,trace,[],[DEC_STATUS_A_RUN_MAY_GIVE]
    fn may_be(&self, id: &str, property: &str, value: &str) -> Result<(), String> {
        let status = self.status.iter().find(|s| s.field == property);
        let Some(status) = status.filter(|_| self.stood.is_some()) else {
            return Ok(());
        };
        let (what, may) = if self.stood(id) {
            ("stood before this run", &status.stood)
        } else {
            ("this run inserted", &status.own)
        };
        if value.trim() == may {
            return Ok(());
        }
        Err(format!(
            "{id} {what}, and the only {property} a run gives such a need is {may}"
        ))
    }

    /// Refuses `link` where it is a field saying how far a need has come.
    fn may_link(&self, link: &str) -> Result<(), String> {
        if self.status.iter().any(|s| s.field == link) {
            return Err(format!("{link} is no link"));
        }
        Ok(())
    }
}

/// Writes `document` and shows the need `id` as it now stands.
fn changed(document: Document, id: &str, summary: String) -> Result<Outcome, String> {
    document.write()?;
    let shown = directives(&document.lines)
        .into_iter()
        .find(|directive| directive.id() == Some(id))
        .map(|directive| directive.shown(&document.lines))
        .unwrap_or_default();
    Ok(Outcome::Changed {
        path: document.path,
        summary,
        shown,
    })
}

/// Sets `property` of the need `id` to `value`: its title, its content, or an option, which an
/// empty value removes. Refuses the id itself and a line end in anything but the content.
// @A need's property set and nothing else changed,TRACE_NEEDS_SET,trace,[],[DEC_ISSUE_WORKFLOW_NEED_NODES, DEC_NEED_NODES_EDIT_BY_A_RUST_TOOL]
pub fn set(
    folder: &Path,
    guard: &Guard,
    id: &str,
    property: &str,
    value: &str,
) -> Result<Outcome, String> {
    word(property, "the property")?;
    if property == "id" {
        return Err("an id is not set: insert a need under the new id instead".into());
    }
    if property != "content" {
        one_line(value, &format!("the {property}"))?;
    }
    let (mut document, directive) = find(folder, id)?;
    guard.may_set(id, &directive.kind, property)?;
    guard.may_be(id, property, value)?;
    let before = document.lines.clone();
    let value = value.trim_end_matches(['\n', '\r']);
    match property {
        "title" => {
            if value.trim().is_empty() {
                return Err("a title is not empty".into());
            }
            let head = &document.lines[directive.start];
            let (kind, _) = head.split_once("::").unwrap_or((head, ""));
            document.lines[directive.start] = format!("{kind}:: {}", value.trim());
        }
        "content" => {
            let lines: Vec<&str> = value.lines().collect();
            let common = lines
                .iter()
                .filter(|line| !line.trim().is_empty())
                .map(|line| indent_of(line))
                .min()
                .unwrap_or(0);
            let mut body: Vec<String> = Vec::new();
            if !value.trim().is_empty() {
                body.push(String::new());
                for line in lines {
                    let text = line.get(common..).unwrap_or("").trim_end();
                    body.push(if text.is_empty() {
                        String::new()
                    } else {
                        format!("{}{text}", " ".repeat(directive.inner))
                    });
                }
            }
            document
                .lines
                .splice(directive.after_options..directive.end, body);
        }
        _ => {
            let line = format!(
                "{}:{property}: {}",
                " ".repeat(directive.inner),
                value.trim()
            );
            match directive.option(property) {
                Some(option) if value.trim().is_empty() => {
                    document.lines.drain(option.start..option.end);
                }
                Some(option) => {
                    document.lines.splice(option.start..option.end, [line]);
                }
                None if value.trim().is_empty() => {}
                None => document.lines.insert(directive.after_options, line),
            }
        }
    }
    if document.lines == before {
        return Ok(Outcome::Unchanged {
            summary: format!("the {property} of {id} is that already"),
        });
    }
    changed(document, id, format!("set the {property} of {id}"))
}

/// Inserts a need of `kind` with `id` and `title` right after the need `after`, in its document,
/// holding its id alone. Refuses an id any need under `folder` has already.
// @A need inserted after another and holding its id alone,TRACE_NEEDS_INSERT,trace,[],[DEC_ISSUE_WORKFLOW_NEED_NODES, DEC_NEED_NODES_EDIT_BY_A_RUST_TOOL]
pub fn insert(
    folder: &Path,
    after: &str,
    kind: &str,
    id: &str,
    title: &str,
) -> Result<Outcome, String> {
    word(kind, "the type")?;
    word(id, "the id")?;
    one_line(title, "the title")?;
    if title.trim().is_empty() {
        return Err("a title is not empty".into());
    }
    if let Some((path, _)) = holding(folder, id)?.first() {
        return Err(format!(
            "a need with the id {id} stands already in {}",
            path.display()
        ));
    }
    let (mut document, directive) = find(folder, after)?;
    let margin = " ".repeat(directive.indent);
    let mut lines = vec![
        String::new(),
        format!("{margin}.. {kind}:: {}", title.trim()),
        format!("{}:id: {id}", " ".repeat(directive.inner)),
    ];
    if document
        .lines
        .get(directive.end)
        .is_some_and(|next| !next.trim().is_empty())
    {
        lines.push(String::new());
    }
    document.lines.splice(directive.end..directive.end, lines);
    changed(document, id, format!("inserted {id} after {after}"))
}

/// Deletes the need `id`, which only a need inserted since the run's start may be, with the blank
/// line before it.
// @A need deleted only where the run inserted it,TRACE_NEEDS_DELETE,trace,[],[DEC_NEED_NODES_DELETE_ONLY_THEIR_OWN]
pub fn delete(folder: &Path, guard: &Guard, id: &str) -> Result<Outcome, String> {
    word(id, "the id")?;
    if guard.stood.is_none() || guard.stood(id) {
        return Err(format!(
            "{id} is no need this run inserted, and only those are deleted"
        ));
    }
    let (mut document, directive) = find(folder, id)?;
    let start = match directive.start.checked_sub(1) {
        Some(above) if document.lines[above].trim().is_empty() => above,
        _ => directive.start,
    };
    document.lines.drain(start..directive.end);
    document.write()?;
    Ok(Outcome::Changed {
        path: document.path,
        summary: format!("deleted {id}"),
        shown: String::new(),
    })
}

/// Adds `target` to the link option `link` of the need `id`, once. Refuses an option that holds anything
/// but ids, and a field saying how far the need has come.
// @A link added once to a need,TRACE_NEEDS_LINK,trace,[],[DEC_ISSUE_WORKFLOW_NEED_NODES, DEC_NEED_NODES_EDIT_BY_A_RUST_TOOL]
pub fn link(
    folder: &Path,
    guard: &Guard,
    id: &str,
    link: &str,
    target: &str,
) -> Result<Outcome, String> {
    word(link, "the link")?;
    if link == "id" {
        return Err("id is no link".into());
    }
    guard.may_link(link)?;
    word(target, "the target")?;
    let (mut document, directive) = find(folder, id)?;
    let margin = " ".repeat(directive.inner);
    match directive.option(link) {
        Some(option) => {
            let mut targets: Vec<&str> = option
                .value
                .split(',')
                .map(str::trim)
                .filter(|t| !t.is_empty())
                .collect();
            if targets.iter().any(|held| word(held, "a target").is_err()) {
                return Err(format!("{link} is no link of {id}, as it holds no ids"));
            }
            if targets.contains(&target) {
                return Ok(Outcome::Unchanged {
                    summary: format!("{id} links {target} by {link} already"),
                });
            }
            targets.push(target);
            document.lines.splice(
                option.start..option.end,
                [format!("{margin}:{link}: {}", targets.join(", "))],
            );
        }
        None => document.lines.insert(
            directive.after_options,
            format!("{margin}:{link}: {target}"),
        ),
    }
    changed(document, id, format!("linked {id} to {target} by {link}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scratch::Scratch;
    use proptest::prelude::*;

    const DECISIONS: &str = "\
=========
Decisions
=========

Prose before the needs.

.. dec:: A first decision
   :id: DEC_ONE
   :dec_status: accepted
   :supported_by: EVD_A
   :statement: Agconflo shall do one thing.

   Its body, first paragraph.

   Its body, second paragraph.

.. dec:: A second decision
   :id: DEC_TWO
   :dec_status: accepted
   :statement: Agconflo shall do another thing.
";

    const EVIDENCE: &str = "\
.. evd:: A measurement
   :id: EVD_A
   :observation: It was measured.
";

    fn graph() -> Scratch {
        let dir = Scratch::new("needs");
        fs::create_dir_all(dir.join("evidence")).unwrap();
        fs::write(dir.join("decisions.rst"), DECISIONS).unwrap();
        fs::write(dir.join("evidence/measured.rst"), EVIDENCE).unwrap();
        dir
    }

    fn text(dir: &Path) -> String {
        fs::read_to_string(dir.join("decisions.rst")).unwrap()
    }

    #[test]
    fn statement_set_and_nothing_else() {
        let dir = graph();
        let done = set(
            &dir,
            &Guard::default(),
            "DEC_ONE",
            "statement",
            "Agconflo shall do it otherwise.",
        )
        .unwrap();
        let wanted = DECISIONS.replace("shall do one thing.", "shall do it otherwise.");
        assert_eq!(text(&dir), wanted);
        assert!(
            matches!(done, Outcome::Changed { ref summary, .. } if summary == "set the statement of DEC_ONE")
        );
    }

    #[test]
    fn title_and_new_option_set() {
        let dir = graph();
        set(
            &dir,
            &Guard::default(),
            "DEC_TWO",
            "title",
            "The second decision",
        )
        .unwrap();
        set(
            &dir,
            &Guard::default(),
            "DEC_TWO",
            "decided_on",
            "2026-12-18",
        )
        .unwrap();
        let wanted = DECISIONS
            .replace(".. dec:: A second decision", ".. dec:: The second decision")
            .replace(
                "shall do another thing.\n",
                "shall do another thing.\n   :decided_on: 2026-12-18\n",
            );
        assert_eq!(text(&dir), wanted);
    }

    #[test]
    fn option_removed_by_an_empty_value() {
        let dir = graph();
        set(&dir, &Guard::default(), "DEC_ONE", "supported_by", "").unwrap();
        assert_eq!(
            text(&dir),
            DECISIONS.replace("   :supported_by: EVD_A\n", "")
        );
        let again = set(&dir, &Guard::default(), "DEC_ONE", "supported_by", "").unwrap();
        assert!(matches!(again, Outcome::Unchanged { .. }));
    }

    #[test]
    fn content_replaced_and_removed() {
        let dir = graph();
        set(
            &dir,
            &Guard::default(),
            "DEC_ONE",
            "content",
            "  A new body.\n\n    Indented more.\n",
        )
        .unwrap();
        let old_body = "\n   Its body, first paragraph.\n\n   Its body, second paragraph.\n";
        let new_body = "\n   A new body.\n\n     Indented more.\n";
        assert_eq!(text(&dir), DECISIONS.replace(old_body, new_body));
        set(
            &dir,
            &Guard::default(),
            "DEC_TWO",
            "content",
            "A body for the second.",
        )
        .unwrap();
        assert!(text(&dir).ends_with("shall do another thing.\n\n   A body for the second.\n"));
        set(&dir, &Guard::default(), "DEC_ONE", "content", "").unwrap();
        assert!(text(&dir).contains("shall do one thing.\n\n.. dec:: A second decision"));
    }

    #[test]
    fn inserted_after_its_neighbour() {
        let dir = graph();
        let done = insert(&dir, "DEC_ONE", "dec", "DEC_NEW", "A new decision").unwrap();
        let new = "   Its body, second paragraph.\n\n.. dec:: A new decision\n   :id: DEC_NEW\n\n.. dec:: A second decision";
        assert!(text(&dir).contains(new), "{}", text(&dir));
        assert!(
            matches!(done, Outcome::Changed { ref shown, .. } if shown == ".. dec:: A new decision\n   :id: DEC_NEW")
        );
        insert(&dir, "DEC_TWO", "dec", "DEC_LAST", "The last decision").unwrap();
        assert!(
            text(&dir)
                .ends_with("another thing.\n\n.. dec:: The last decision\n   :id: DEC_LAST\n")
        );
    }

    #[test]
    fn link_added_once() {
        let dir = graph();
        link(&dir, &Guard::default(), "DEC_ONE", "supported_by", "EVD_B").unwrap();
        assert!(text(&dir).contains("   :supported_by: EVD_A, EVD_B\n"));
        let again = link(&dir, &Guard::default(), "DEC_ONE", "supported_by", "EVD_B").unwrap();
        assert!(matches!(again, Outcome::Unchanged { .. }));
        link(&dir, &Guard::default(), "DEC_TWO", "supported_by", "EVD_A").unwrap();
        assert!(text(&dir).contains("another thing.\n   :supported_by: EVD_A\n"));
        assert_eq!(text(&dir).matches("EVD_B").count(), 1);
    }

    fn guarded(kept: &[&str]) -> Guard {
        Guard {
            stood: Some(["DEC_ONE", "DEC_TWO", "EVD_A"].map(String::from).into()),
            kept: kept.iter().map(|kind| kind.to_string()).collect(),
            status: vec![Status::read("dec_status:proposed:superseded").unwrap()],
        }
    }

    #[test]
    fn what_stood_takes_links_and_its_status() {
        let dir = graph();
        let guard = guarded(&["dec", "evd"]);
        let said = set(
            &dir,
            &guard,
            "DEC_ONE",
            "statement",
            "Agconflo shall differ.",
        )
        .unwrap_err();
        assert_eq!(
            said,
            "DEC_ONE is a dec that stood before this run, which takes only new links and its dec_status"
        );
        let said = set(&dir, &guard, "EVD_A", "observation", "Measured again.").unwrap_err();
        assert!(
            said.contains("EVD_A is a evd that stood before this run"),
            "{said}"
        );
        assert_eq!(text(&dir), DECISIONS);
        set(&dir, &guard, "DEC_ONE", "dec_status", "superseded").unwrap();
        link(&dir, &guard, "EVD_A", "concerns", "TOOL_X").unwrap();
        insert(&dir, "DEC_ONE", "dec", "DEC_NEW", "A new decision").unwrap();
        set(
            &dir,
            &guard,
            "DEC_NEW",
            "statement",
            "Agconflo shall be new.",
        )
        .unwrap();
        set(
            &dir,
            &guarded(&["evd"]),
            "DEC_TWO",
            "statement",
            "Agconflo shall change.",
        )
        .unwrap();
        let now = text(&dir);
        assert!(
            now.contains(":dec_status: superseded")
                && now.contains("shall be new.")
                && now.contains("shall change.")
        );
    }

    #[test]
    fn status_given_only_as_a_run_may() {
        let dir = graph();
        let guard = guarded(&["dec"]);
        insert(&dir, "DEC_TWO", "dec", "DEC_NEW", "A new decision").unwrap();
        let begun = text(&dir);
        for (id, value, said) in [
            (
                "DEC_NEW",
                "accepted",
                "DEC_NEW this run inserted, and the only dec_status a run gives such a need is proposed",
            ),
            ("DEC_NEW", "superseded", "is proposed"),
            ("DEC_NEW", "", "is proposed"),
            (
                "DEC_ONE",
                "rejected",
                "DEC_ONE stood before this run, and the only dec_status a run gives such a need is superseded",
            ),
            ("DEC_ONE", "proposed", "is superseded"),
            ("DEC_ONE", "", "is superseded"),
        ] {
            let why = set(&dir, &guard, id, "dec_status", value).unwrap_err();
            assert!(why.contains(said), "{id} as {value:?}: {why}");
            let why = link(&dir, &guard, id, "dec_status", "accepted").unwrap_err();
            assert_eq!(why, "dec_status is no link");
        }
        assert_eq!(text(&dir), begun);
        set(&dir, &guard, "DEC_NEW", "dec_status", "proposed").unwrap();
        set(&dir, &guard, "DEC_ONE", "dec_status", "superseded").unwrap();
        let now = text(&dir);
        assert!(
            now.contains(":id: DEC_NEW\n   :dec_status: proposed\n"),
            "{now}"
        );
        assert!(
            now.contains(":id: DEC_ONE\n   :dec_status: superseded\n"),
            "{now}"
        );
        // Where nobody says what stood, nothing is a run's.
        set(&dir, &Guard::default(), "DEC_NEW", "dec_status", "accepted").unwrap();
    }

    #[test]
    fn status_read_as_three_words() {
        let read = Status::read("dec_status:proposed:superseded").unwrap();
        assert_eq!(
            (read.field.as_str(), read.own.as_str(), read.stood.as_str()),
            ("dec_status", "proposed", "superseded")
        );
        for wrong in [
            "",
            "dec_status",
            "dec_status:proposed",
            "a:b:c:d",
            "a::c",
            "a:b c:d",
        ] {
            assert_eq!(Status::read(wrong), None, "{wrong:?}");
        }
    }

    #[test]
    fn only_what_the_run_inserted_is_deleted() {
        let dir = graph();
        let guard = guarded(&["dec"]);
        insert(&dir, "DEC_ONE", "dec", "DEC_NEW", "A new decision").unwrap();
        let done = delete(&dir, &guard, "DEC_NEW").unwrap();
        assert!(
            matches!(done, Outcome::Changed { ref summary, .. } if summary == "deleted DEC_NEW")
        );
        assert_eq!(text(&dir), DECISIONS);
        for (refused, guard) in [
            ("DEC_ONE", &guard),
            ("DEC_TWO", &guarded(&[])),
            ("DEC_ONE", &Guard::default()),
        ] {
            let said = delete(&dir, guard, refused).unwrap_err();
            assert!(said.contains("is no need this run inserted"), "{said}");
        }
        assert!(
            delete(&dir, &guard, "DEC_NONE")
                .unwrap_err()
                .contains("no need under")
        );
        assert_eq!(text(&dir), DECISIONS);
    }

    #[test]
    fn need_in_another_document_found() {
        let dir = graph();
        set(
            &dir,
            &Guard::default(),
            "EVD_A",
            "observation",
            "It was measured again.",
        )
        .unwrap();
        let evidence = fs::read_to_string(dir.join("evidence/measured.rst")).unwrap();
        assert_eq!(
            evidence,
            EVIDENCE.replace("It was measured.", "It was measured again.")
        );
        assert_eq!(text(&dir), DECISIONS);
    }

    #[test]
    fn refusals_change_no_document() {
        let dir = graph();
        fs::write(
            dir.join("twice.rst"),
            ".. dec:: Again\n   :id: DEC_TWICE\n\n.. dec:: Again\n   :id: DEC_TWICE\n",
        )
        .unwrap();
        let refused = [
            (
                set(
                    &dir,
                    &Guard::default(),
                    "DEC_NONE",
                    "statement",
                    "Agconflo shall.",
                ),
                "no need under",
            ),
            (
                set(
                    &dir,
                    &Guard::default(),
                    "DEC_TWICE",
                    "statement",
                    "Agconflo shall.",
                ),
                "2 needs have the id DEC_TWICE",
            ),
            (
                set(
                    &dir,
                    &Guard::default(),
                    "DEC_ONE",
                    "statement",
                    "two\nlines",
                ),
                "the statement is one line",
            ),
            (
                set(&dir, &Guard::default(), "DEC_ONE", "title", "two\rlines"),
                "the title is one line",
            ),
            (
                set(&dir, &Guard::default(), "DEC_ONE", "title", "  "),
                "a title is not empty",
            ),
            (
                set(&dir, &Guard::default(), "DEC_ONE", "id", "DEC_OTHER"),
                "an id is not set",
            ),
            (
                set(&dir, &Guard::default(), "DEC_ONE", ":statement", "x"),
                "the property",
            ),
            (
                insert(&dir, "DEC_ONE", "dec", "DEC_TWO", "Taken"),
                "stands already in",
            ),
            (
                insert(&dir, "DEC_NONE", "dec", "DEC_NEW", "After nothing"),
                "no need under",
            ),
            (
                insert(&dir, "DEC_ONE", "dec", "DEC NEW", "Spaced"),
                "the id",
            ),
            (
                insert(&dir, "DEC_ONE", "de c", "DEC_NEW", "Spaced"),
                "the type",
            ),
            (
                insert(&dir, "DEC_ONE", "dec", "DEC_NEW", "two\nlines"),
                "the title is one line",
            ),
            (
                link(
                    &dir,
                    &Guard::default(),
                    "DEC_ONE",
                    "supported_by",
                    "EVD_B, EVD_C",
                ),
                "the target",
            ),
            (
                link(&dir, &Guard::default(), "DEC_ONE", "id", "DEC_TWO"),
                "id is no link",
            ),
            (
                link(&dir, &Guard::default(), "DEC_ONE", "statement", "EVD_B"),
                "statement is no link of DEC_ONE",
            ),
            (
                link(&dir, &Guard::default(), "DEC_NONE", "supported_by", "EVD_A"),
                "no need under",
            ),
            (
                set(
                    &dir.join("missing"),
                    &Guard::default(),
                    "DEC_ONE",
                    "statement",
                    "x",
                ),
                "cannot read the folder",
            ),
        ];
        for (got, wanted) in refused {
            let said = got.expect_err(wanted);
            assert!(said.contains(wanted), "{said:?} does not say {wanted:?}");
        }
        assert_eq!(text(&dir), DECISIONS);
        assert_eq!(
            fs::read_to_string(dir.join("evidence/measured.rst")).unwrap(),
            EVIDENCE
        );
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(64))]

        #[test]
        fn any_line_set_reads_back(value in "[ -~]{1,60}") {
            prop_assume!(!value.trim().is_empty());
            let dir = graph();
            set(&dir, &Guard::default(), "DEC_TWO", "statement", &value).unwrap();
            let document = Document::read(&dir.join("decisions.rst")).unwrap();
            let found = directives(&document.lines);
            let two = found.iter().find(|d| d.id() == Some("DEC_TWO")).unwrap();
            prop_assert_eq!(two.option("statement").map(|o| o.value.as_str()), Some(value.trim()));
            set(&dir, &Guard::default(), "DEC_TWO", "statement", "Agconflo shall do another thing.").unwrap();
            prop_assert_eq!(text(&dir), DECISIONS);
        }

        #[test]
        fn linking_twice_is_linking_once(target in "[A-Z][A-Z0-9_]{0,12}") {
            let dir = graph();
            link(&dir, &Guard::default(), "DEC_ONE", "supported_by", &target).unwrap();
            let once = text(&dir);
            link(&dir, &Guard::default(), "DEC_ONE", "supported_by", &target).unwrap();
            prop_assert_eq!(text(&dir), once);
        }
    }
}
