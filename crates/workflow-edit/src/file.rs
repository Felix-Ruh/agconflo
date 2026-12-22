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

/// Applies an edit given as the block a model writes, `FILE: path`, then the lines to find and those
/// replacing them between their marks; `NONE` changes nothing. As [`apply`] says and refuses it.
// @An edit read from the block it was written as,TRACE_FILE_BLOCK,trace,[],[DEC_EDIT_BLOCK_READ_BY_THE_RUST_TOOL]
pub fn apply_block(root: &Path, block: &[u8], refused: Option<&str>) -> Result<String, String> {
    if block.trim_ascii() == b"NONE" {
        return Ok("applied: nothing, for no file was to be changed".into());
    }
    let (path, find, put) = parts(block).ok_or(
        "the edit is not written as FILE, <<<<<<< FIND, =======, >>>>>>> END, each mark a line of its own and once",
    )?;
    let path = std::str::from_utf8(path).map_err(|_| "the path is not UTF-8")?;
    apply(root, path.trim(), find, put, refused)
}

/// The path, the text to find and the text replacing it of an edit's block, or nothing where a mark is
/// missing or stands twice.
fn parts(block: &[u8]) -> Option<(&[u8], &[u8], &[u8])> {
    const FIND: &[u8] = b"\n<<<<<<< FIND\n";
    const PUT: &[u8] = b"\n=======\n";
    const END: &[u8] = b"\n>>>>>>> END";
    let path = block.trim_ascii_start().strip_prefix(b"FILE:")?;
    let opened = position(path, FIND)?;
    // A mark's own line end is the next one's too, where nothing stands between them.
    let body = &path[opened + FIND.len() - 1..];
    let closed = position(body, END)?;
    let inside = &body[..=closed];
    let middle = position(inside, PUT)?;
    let put = &inside[middle + PUT.len() - 1..];
    let once = position(&body[closed + 1..], FIND).is_none()
        && position(put, PUT).is_none()
        && !path[..opened].contains(&b'\n');
    once.then(|| (&path[..opened], between(&inside[..=middle]), between(put)))
}

/// The lines between two marks, `held` beginning with the first's line end and ending with the last
/// line's own.
fn between(held: &[u8]) -> &[u8] {
    if held.len() < 2 {
        return b"";
    }
    &held[1..held.len() - 1]
}

/// Refuses a path leaving `root`, one of git's own, or one under the folder `refused`, each by its name
/// or through a link.
// @A path kept inside the project and out of the graph's folder and git's,TRACE_FILE_INSIDE,trace,[],[DEC_ISSUE_WORKFLOW_GRAPH_FILES_REFUSED, DEC_EDIT_LEAVES_GIT_ALONE]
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
    // Whether a path as it resolves goes through git's folder below the project's own.
    let of_git = |at: &Path| at.components().any(|part| part.as_os_str() == ".git");
    let resolved = existing(&root.join(path));
    let below = |at: &Path| match root.canonicalize() {
        Ok(top) if at.starts_with(&top) => at.strip_prefix(top).is_ok_and(of_git),
        _ => of_git(at),
    };
    if of_git(given) || resolved.as_deref().is_some_and(below) {
        return Err(format!(
            "{path} is git's own, which an edit does not change"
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

    /// The block of an edit, as the workflow's scripts write it.
    fn block(path: &str, find: &str, put: &str) -> Vec<u8> {
        format!("FILE: {path}\n<<<<<<< FIND\n{find}\n=======\n{put}\n>>>>>>> END").into_bytes()
    }

    #[test]
    fn a_block_is_applied_as_its_parts_are() {
        let dir = folder();
        let made = apply_block(&dir, &block("a.md", "", "Title\n==========\n\ntext"), None);
        assert_eq!(made, Ok("applied: created a.md".into()));
        let changed = apply_block(
            &dir,
            &block("a.md", "Title\n==========", "Name\n===="),
            None,
        );
        assert_eq!(changed, Ok("applied: changed a.md".into()));
        assert_eq!(fs::read(dir.join("a.md")).unwrap(), b"Name\n====\n\ntext\n");
        let none = b"FILE: a.md\n<<<<<<< FIND\ntext\n=======\n>>>>>>> END\n";
        assert_eq!(
            apply_block(&dir, none, None),
            Ok("applied: changed a.md".into())
        );
        assert_eq!(fs::read(dir.join("a.md")).unwrap(), b"Name\n====\n\n");
        let empty = b"FILE: b.md\n<<<<<<< FIND\n=======\nnew\n>>>>>>> END";
        assert_eq!(
            apply_block(&dir, empty, None),
            Ok("applied: created b.md".into())
        );
        let nothing = apply_block(&dir, b" NONE\n", None).expect("nothing to do");
        assert!(nothing.contains("nothing"), "{nothing:?}");
    }

    #[test]
    fn a_block_not_whole_or_ambiguous_changes_nothing() {
        let dir = folder();
        fs::write(dir.join("f"), b"x\n").unwrap();
        let blocks: [&[u8]; 8] = [
            b"",
            b"f\n<<<<<<< FIND\nx\n=======\ny\n>>>>>>> END",
            b"FILE: f\nx\n=======\ny\n>>>>>>> END",
            b"FILE: f\n<<<<<<< FIND\nx\ny\n>>>>>>> END",
            b"FILE: f\n<<<<<<< FIND\nx\n=======\ny",
            b"FILE: f\n<<<<<<< FIND\nx\n=======\ny\n=======\nz\n>>>>>>> END",
            b"FILE: f\n<<<<<<< FIND\nx\n=======\ny\n>>>>>>> END\nFILE: g\n<<<<<<< FIND\n\n=======\nz\n>>>>>>> END",
            b"FILE: f\nand more\n<<<<<<< FIND\nx\n=======\ny\n>>>>>>> END",
        ];
        for block in blocks {
            let said = apply_block(&dir, block, None).expect_err("refused");
            assert!(said.contains("is not written as"), "{said:?}");
        }
        let hidden = apply_block(&dir, &block("docs/a", "", "n"), Some("docs"));
        assert!(hidden.is_err_and(|said| said.contains("requirements graph")));
        assert_eq!(fs::read(dir.join("f")).unwrap(), b"x\n");
        assert!(!dir.join("g").exists() && !dir.join("docs").exists());
    }

    proptest! {
        #[test]
        fn a_block_gives_back_what_it_was_written_from(find in "[a=\\n<> ]{0,30}", put in "[a=\\n<> ]{0,30}") {
            let marks = ["\n=======\n", "\n>>>>>>> END", "\n<<<<<<< FIND\n"];
            let whole = |text: &str| marks.iter().all(|mark| !format!("\n{text}\n").contains(mark));
            prop_assume!(whole(&find) && whole(&put));
            let written = block("f", &find, &put);
            prop_assert_eq!(parts(&written), Some((&b" f"[..], find.as_bytes(), put.as_bytes())));
        }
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
    fn git_s_own_folder_refused_by_name_and_by_link() {
        let dir = folder();
        fs::create_dir_all(dir.join(".git/hooks")).unwrap();
        fs::create_dir_all(dir.join("sub/.git")).unwrap();
        fs::write(dir.join(".git/config"), b"[core]\n").unwrap();
        symlink(".git", dir.join("alias")).unwrap();
        symlink(".git/config", dir.join("link")).unwrap();
        let paths = [
            (".git/config", "[core]"),
            ("./.git/hooks/post-commit", ""),
            ("sub/.git/config", ""),
            ("new/.git/config", ""),
            ("alias/hooks/pre-commit", ""),
            ("link", "[core]"),
        ];
        for (path, find) in paths {
            let said = apply(&dir, path, find.as_bytes(), b"x", None).expect_err(path);
            assert!(said.contains("is git's own"), "{said:?}");
        }
        assert_eq!(fs::read(dir.join(".git/config")).unwrap(), b"[core]\n");
        let beside = apply(&dir, ".gitignore", b"", b"target", None);
        assert_eq!(beside, Ok("applied: created .gitignore".into()));
    }

    #[test]
    fn a_project_below_a_folder_named_as_git_s_is_edited() {
        let dir = folder();
        let project = dir.join(".git/worktrees/one");
        fs::create_dir_all(project.join(".git")).unwrap();
        assert_eq!(
            apply(&project, "a", b"", b"x", None),
            Ok("applied: created a".into())
        );
        assert!(apply(&project, ".git/a", b"", b"x", None).is_err());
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
