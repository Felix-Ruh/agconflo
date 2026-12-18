//! One edit to one file: the text to find, which must stand in the file exactly once, and the text
//! to put in its place; an empty find creates a file that does not exist yet.

use std::fs;
use std::path::{Component, Path, PathBuf};

/// Applies `put` in place of `find` in the file at `path` under `root`, refusing one under `refused`.
/// Gives back the line saying what was done, or the line saying why nothing was.
// @A file edit applied where its text stands once,TRACE_FILE_APPLY,trace,[],[DEC_FILE_EDIT_APPLIED_BY_THE_RUST_TOOL, DEC_EDIT_APPLIED_BY_ITS_STATUS]
pub fn apply(
    root: &Path,
    path: &str,
    find: &[u8],
    put: &[u8],
    refused: Option<&str>,
) -> Result<String, String> {
    inside(root, path, refused)?;
    let at = root.join(path);
    if find.is_empty() {
        if at.exists() {
            return Err(format!(
                "the FIND part is empty, but {path} exists; to change a file, FIND the lines to replace"
            ));
        }
        if let Some(folder) = at.parent() {
            fs::create_dir_all(folder)
                .map_err(|_| format!("cannot make the folder {}", folder.display()))?;
        }
        let mut text = put.to_vec();
        text.push(b'\n');
        fs::write(&at, text).map_err(|error| format!("cannot create {path}: {error}"))?;
        return Ok(format!("applied: created {path}"));
    }
    let text = fs::read(&at).map_err(|_| format!("no such file: {path}"))?;
    let count = occurrences(&text, find);
    if count != 1 {
        return Err(format!(
            "the FIND text stands {count} times in {path}; it must stand there exactly once, copied character for character"
        ));
    }
    let start = position(&text, find).unwrap_or_default();
    let mut end = start + find.len();
    if put.is_empty() && text.get(end) == Some(&b'\n') {
        end += 1;
    }
    let mut changed = text[..start].to_vec();
    changed.extend_from_slice(put);
    changed.extend_from_slice(&text[end..]);
    fs::write(&at, changed).map_err(|error| format!("cannot write {path}: {error}"))?;
    Ok(format!("applied: changed {path}"))
}

/// Refuses a path leaving `root`, or one under the folder `refused` by its name or through a link.
// @A path kept inside the project and out of the graph's folder,TRACE_FILE_INSIDE,trace,[],[DEC_ISSUE_WORKFLOW_GRAPH_FILES_REFUSED]
fn inside(root: &Path, path: &str, refused: Option<&str>) -> Result<(), String> {
    let given = Path::new(path);
    if path.is_empty()
        || given
            .components()
            .any(|part| !matches!(part, Component::Normal(_) | Component::CurDir))
    {
        return Err(format!(
            "the path {path} is to name a file inside the project"
        ));
    }
    let Some(folder) = refused else { return Ok(()) };
    let first = given
        .components()
        .find(|part| matches!(part, Component::Normal(_)));
    let mut under = first.is_some_and(|part| part.as_os_str() == folder);
    if !under
        && let (Some(reached), Ok(graph)) =
            (existing(&root.join(path)), root.join(folder).canonicalize())
    {
        under = reached.starts_with(graph);
    }
    if under {
        return Err(format!(
            "{path} holds the requirements graph, which a file edit does not change: change it with need_set, need_insert and need_link"
        ));
    }
    Ok(())
}

/// The path as it resolves, or the nearest folder above it that exists, links followed.
fn existing(path: &Path) -> Option<PathBuf> {
    path.ancestors().find_map(|above| above.canonicalize().ok())
}

/// How often `needle` stands in `hay`, counted without overlaps from the start.
fn occurrences(hay: &[u8], needle: &[u8]) -> usize {
    let mut count = 0;
    let mut from = 0;
    while let Some(at) = position(&hay[from..], needle) {
        count += 1;
        from += at + needle.len();
    }
    count
}

/// Where `needle` first stands in `hay`.
fn position(hay: &[u8], needle: &[u8]) -> Option<usize> {
    hay.windows(needle.len())
        .position(|window| window == needle)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scratch::Scratch;
    use proptest::prelude::*;
    use std::os::unix::fs::symlink;

    fn folder() -> Scratch {
        Scratch::new("file")
    }

    #[test]
    fn creates_changes_and_deletes() {
        let dir = folder();
        assert_eq!(
            apply(&dir, "a/b.txt", b"", b"one\ntwo", None),
            Ok("applied: created a/b.txt".into())
        );
        assert_eq!(fs::read(dir.join("a/b.txt")).unwrap(), b"one\ntwo\n");
        assert_eq!(
            apply(&dir, "a/b.txt", b"one", b"ONE", None),
            Ok("applied: changed a/b.txt".into())
        );
        assert_eq!(fs::read(dir.join("a/b.txt")).unwrap(), b"ONE\ntwo\n");
        assert_eq!(
            apply(&dir, "a/b.txt", b"ONE", b"", None),
            Ok("applied: changed a/b.txt".into())
        );
        assert_eq!(fs::read(dir.join("a/b.txt")).unwrap(), b"two\n");
    }

    #[test]
    fn refusals_leave_the_file_alone() {
        let dir = folder();
        fs::write(dir.join("f.txt"), b"x y x\n").unwrap();
        let refused = [
            (
                apply(&dir, "f.txt", b"", b"new", None),
                "the FIND part is empty, but f.txt exists",
            ),
            (
                apply(&dir, "f.txt", b"x", b"z", None),
                "the FIND text stands 2 times in f.txt",
            ),
            (
                apply(&dir, "f.txt", b"q", b"z", None),
                "the FIND text stands 0 times in f.txt",
            ),
            (
                apply(&dir, "g.txt", b"x", b"z", None),
                "no such file: g.txt",
            ),
            (
                apply(&dir, "../f.txt", b"y", b"z", None),
                "the path ../f.txt is to name a file inside the project",
            ),
            (
                apply(&dir, "/etc/passwd", b"y", b"z", None),
                "is to name a file inside the project",
            ),
            (
                apply(&dir, "", b"y", b"z", None),
                "is to name a file inside the project",
            ),
        ];
        for (got, wanted) in refused {
            let said = got.expect_err("refused");
            assert!(said.contains(wanted), "{said:?} does not say {wanted:?}");
        }
        assert_eq!(fs::read(dir.join("f.txt")).unwrap(), b"x y x\n");
        assert!(!dir.join("g.txt").exists());
    }

    #[test]
    fn graph_folder_refused_by_name_and_by_link() {
        let dir = folder();
        fs::create_dir_all(dir.join("docs/b")).unwrap();
        fs::create_dir_all(dir.join("docsx")).unwrap();
        fs::write(dir.join("docs/a.rst"), b"need\n").unwrap();
        fs::write(dir.join("docsx/a.rst"), b"need\n").unwrap();
        symlink("docs/a.rst", dir.join("link.rst")).unwrap();
        symlink("docs", dir.join("alias")).unwrap();
        let paths = [
            "docs/a.rst",
            "./docs/a.rst",
            "docs/new.rst",
            "docs/b/new.rst",
            "link.rst",
            "alias/a.rst",
            "alias/new.rst",
        ];
        for path in paths {
            let find: &[u8] = if path.ends_with("new.rst") {
                b""
            } else {
                b"need"
            };
            let said = apply(&dir, path, find, b"changed", Some("docs")).expect_err(path);
            assert!(
                said.contains("holds the requirements graph"),
                "{path}: {said}"
            );
        }
        assert_eq!(fs::read(dir.join("docs/a.rst")).unwrap(), b"need\n");
        assert!(!dir.join("docs/new.rst").exists() && !dir.join("docs/b/new.rst").exists());
        let kept = apply(&dir, "docsx/a.rst", b"need", b"changed", Some("docs"));
        assert_eq!(kept, Ok("applied: changed docsx/a.rst".into()));
        let unguarded = apply(&dir, "docs/a.rst", b"need", b"changed", None);
        assert_eq!(unguarded, Ok("applied: changed docs/a.rst".into()));
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(64))]

        #[test]
        fn edit_is_the_replacement(before in "[a-c\n]{0,12}", find in "[xyz'\"$`]{1,4}", after in "[a-c\n]{0,12}", put in "[^\u{0}]{0,8}") {
            let text = format!("{before}{find}{after}");
            prop_assume!(occurrences(text.as_bytes(), find.as_bytes()) == 1);
            let dir = folder();
            fs::write(dir.join("p.txt"), &text).unwrap();
            apply(&dir, "p.txt", find.as_bytes(), put.as_bytes(), None).unwrap();
            let mut tail = after.clone();
            if put.is_empty() && tail.starts_with('\n') {
                tail.remove(0);
            }
            prop_assert_eq!(fs::read_to_string(dir.join("p.txt")).unwrap(), format!("{before}{put}{tail}"));
        }
    }
}
