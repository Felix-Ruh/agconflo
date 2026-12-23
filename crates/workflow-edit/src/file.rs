//! Edits to files: each the text to find, which must stand in its file exactly once, and the text to
//! put in its place; an empty find creates a file that does not exist yet. All of an answer or none.

use std::fs;
use std::path::{Component, Path, PathBuf};

/// One edit: the file's path, the text to find in it and the text to put there.
type Edit<'a> = (&'a str, &'a [u8], &'a [u8]);

/// A file the edits of an answer touch: where it is, what stood there, and what they make of it.
struct Touched {
    at: PathBuf,
    before: Option<Vec<u8>>,
    now: Option<Vec<u8>>,
}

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
    apply_all(root, &[(path, find, put)], refused)
}

/// Applies `edits` in their order, each on what those before it left, and writes the files once all
/// of them can be: a line for each, or the line saying why none was applied.
// @Every edit of an answer applied or none,TRACE_FILE_APPLY_ALL,trace,[],[DEC_CHANGE_MADE_BY_THE_EDITS_IT_TAKES]
fn apply_all(root: &Path, edits: &[Edit<'_>], refused: Option<&str>) -> Result<String, String> {
    let mut files: Vec<Touched> = Vec::new();
    let mut said = Vec::with_capacity(edits.len());
    for (number, (path, find, put)) in edits.iter().enumerate() {
        let one = inside(root, path, refused).and_then(|()| {
            let file = touched(&mut files, root.join(path));
            let (now, line) = changed(path, file, find, put)?;
            file.now = Some(now);
            Ok(line)
        });
        said.push(one.map_err(|why| match edits.len() {
            1 => why,
            all => format!("edit {} of {all}, and so none of them: {why}", number + 1),
        })?);
    }
    for at in 0..files.len() {
        if let Err(why) = written(&files[at]) {
            for file in &files[..=at] {
                put_back(file);
            }
            return Err(why);
        }
    }
    Ok(said.join("\n"))
}

/// The file at `at` among `files`, read and added to them where no edit before has touched it.
fn touched(files: &mut Vec<Touched>, at: PathBuf) -> &mut Touched {
    let at = resolved(&at);
    let place = files.iter().position(|file| file.at == at);
    let place = place.unwrap_or_else(|| {
        let before = fs::read(&at).ok();
        let now = before.clone();
        files.push(Touched { at, before, now });
        files.len() - 1
    });
    &mut files[place]
}

/// What the edit of `find` and `put` makes of `file`, named `path`, and the line saying so, or why it
/// cannot be made.
fn changed(
    path: &str,
    file: &Touched,
    find: &[u8],
    put: &[u8],
) -> Result<(Vec<u8>, String), String> {
    if find.is_empty() {
        if file.now.is_some() || file.at.exists() {
            return Err(format!(
                "the FIND part is empty, but {path} exists; to change a file, FIND the lines to replace"
            ));
        }
        let mut text = put.to_vec();
        text.push(b'\n');
        return Ok((text, format!("applied: created {path}")));
    }
    let text = (file.now.as_deref()).ok_or_else(|| format!("no such file: {path}"))?;
    let count = occurrences(text, find);
    if count != 1 {
        return Err(format!(
            "the FIND text stands {count} times in {path}; it must stand there exactly once, copied character for character"
        ));
    }
    let start = position(text, find).unwrap_or_default();
    let mut end = start + find.len();
    if put.is_empty() && text.get(end) == Some(&b'\n') {
        end += 1;
    }
    let mut changed = text[..start].to_vec();
    changed.extend_from_slice(put);
    changed.extend_from_slice(&text[end..]);
    Ok((changed, format!("applied: changed {path}")))
}

/// Writes what the edits made of `file`, its folder made where there is none.
fn written(file: &Touched) -> Result<(), String> {
    let Some(text) = &file.now else { return Ok(()) };
    if let Some(folder) = file.at.parent() {
        fs::create_dir_all(folder)
            .map_err(|_| format!("cannot make the folder {}", folder.display()))?;
    }
    fs::write(&file.at, text)
        .map_err(|error| format!("cannot write {}: {error}", file.at.display()))
}

/// Puts `file` back to what stood there, as far as that can be written.
fn put_back(file: &Touched) {
    let _ = match &file.before {
        Some(text) => fs::write(&file.at, text),
        None => fs::remove_file(&file.at),
    };
}

/// Applies the edits given as the block a model writes, for each `FILE: path`, then the lines to find
/// and those replacing them between their marks; `NONE` changes nothing. All of them or none.
// @Edits read from the block they were written as,TRACE_FILE_BLOCK,trace,[],[DEC_EDIT_BLOCK_READ_BY_THE_RUST_TOOL, DEC_CHANGE_MADE_BY_THE_EDITS_IT_TAKES]
pub fn apply_block(root: &Path, block: &[u8], refused: Option<&str>) -> Result<String, String> {
    if block.trim_ascii() == b"NONE" {
        return Ok("applied: nothing, for no file was to be changed".into());
    }
    let mut edits = Vec::new();
    let mut rest = block.trim_ascii_start();
    while edits.is_empty() || !rest.is_empty() {
        let ((path, find, put), after) = parts(rest).ok_or(
            "the edit is not written as FILE, <<<<<<< FIND, =======, >>>>>>> END, each mark a line of its own and once, and nothing between one edit and the next",
        )?;
        let path = std::str::from_utf8(path).map_err(|_| "the path is not UTF-8")?;
        edits.push((path.trim(), find, put));
        rest = after.trim_ascii_start();
    }
    apply_all(root, &edits, refused)
}

/// The path, the text to find and the text replacing it of an edit's block.
type Parts<'a> = (&'a [u8], &'a [u8], &'a [u8]);

/// The first edit of `block` and what stands after its last line, or nothing where a mark is missing
/// or stands twice.
fn parts(block: &[u8]) -> Option<(Parts<'_>, &[u8])> {
    const FIND: &[u8] = b"\n<<<<<<< FIND\n";
    const PUT: &[u8] = b"\n=======\n";
    const END: &[u8] = b"\n>>>>>>> END";
    let path = block.strip_prefix(b"FILE:")?;
    let opened = position(path, FIND)?;
    // A mark's own line end is the next one's too, where nothing stands between them.
    let body = &path[opened + FIND.len() - 1..];
    let closed = position(body, END)?;
    let inside = &body[..=closed];
    let middle = position(inside, PUT)?;
    let put = &inside[middle + PUT.len() - 1..];
    let once = position(inside, FIND).is_none()
        && position(put, PUT).is_none()
        && !path[..opened].contains(&b'\n');
    let last = &body[closed + END.len()..];
    let after = position(last, b"\n").map_or(&b""[..], |line| &last[line..]);
    once.then(|| {
        let edit = (&path[..opened], between(&inside[..=middle]), between(put));
        (edit, after)
    })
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

/// The path with the links of what exists of it followed, whether or not it exists as a whole.
fn resolved(path: &Path) -> PathBuf {
    let found = path.ancestors().find_map(|above| {
        let top = above.canonicalize().ok()?;
        Some(
            top.components()
                .chain(path.strip_prefix(above).ok()?.components())
                .collect(),
        )
    });
    found.unwrap_or_else(|| path.to_path_buf())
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
        let blocks: [&[u8]; 9] = [
            b"",
            b"f\n<<<<<<< FIND\nx\n=======\ny\n>>>>>>> END",
            b"FILE: f\nx\n=======\ny\n>>>>>>> END",
            b"FILE: f\n<<<<<<< FIND\nx\ny\n>>>>>>> END",
            b"FILE: f\n<<<<<<< FIND\nx\n=======\ny",
            b"FILE: f\n<<<<<<< FIND\nx\n=======\ny\n=======\nz\n>>>>>>> END",
            b"FILE: f\n<<<<<<< FIND\nx\n=======\ny\n>>>>>>> END\nFILE: g\n<<<<<<< FIND\n\n=======\nz",
            b"FILE: f\n<<<<<<< FIND\nx\n=======\ny\n>>>>>>> END\nand then\nFILE: g\n<<<<<<< FIND\n\n=======\nz\n>>>>>>> END",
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
            prop_assert_eq!(parts(&written), Some(((&b" f"[..], find.as_bytes(), put.as_bytes()), &b""[..])));
        }

        #[test]
        fn edits_together_are_edits_one_by_one_or_none(
            edits in proptest::collection::vec(("(\\./)?[fgh]", "[ab]{0,2}", "[ab\n]{0,3}"), 1..5),
        ) {
            let files = |dir: &Path| ["f", "g", "h"].map(|name| fs::read(dir.join(name)).ok());
            let (alone, together) = (folder(), folder());
            for dir in [&alone, &together] {
                fs::write(dir.join("f"), b"ab\n").unwrap();
                fs::write(dir.join("g"), b"bba\na\n").unwrap();
            }
            let stood = files(&together);
            let one_by_one: Result<Vec<_>, _> = (edits.iter())
                .map(|(path, find, put)| apply(&alone, path, find.as_bytes(), put.as_bytes(), None))
                .collect();
            let written: Vec<_> = (edits.iter()).map(|(path, find, put)| block(path, find, put)).collect();
            match (apply_block(&together, &written.join(&b"\n\n"[..]), None), one_by_one) {
                (Ok(said), Ok(each)) => {
                    prop_assert_eq!(said, each.join("\n"));
                    prop_assert_eq!(files(&together), files(&alone));
                }
                (Err(_), Err(_)) => prop_assert_eq!(files(&together), stood),
                (all, each) => prop_assert!(false, "{:?} beside {:?}", all, each),
            }
        }
    }

    #[test]
    fn a_later_edit_refused_leaves_every_file() {
        let dir = folder();
        fs::write(dir.join("f"), b"x\n").unwrap();
        fs::write(dir.join("g"), b"y\n").unwrap();
        let written = |last: &str| {
            [
                block("f", "x", "X"),
                block("new/h", "", "h"),
                block("g", last, "Y"),
            ]
            .join(&b"\n"[..])
        };
        let said = apply_block(&dir, &written("z"), None).expect_err("refused");
        assert!(
            said.starts_with("edit 3 of 3, and so none of them: the FIND text stands 0 times in g"),
            "{said:?}"
        );
        assert_eq!(fs::read(dir.join("f")).unwrap(), b"x\n");
        assert!(!dir.join("new").exists());
        let said = apply_block(&dir, &written("y"), None);
        assert_eq!(
            said,
            Ok("applied: changed f\napplied: created new/h\napplied: changed g".into())
        );
        assert_eq!(fs::read(dir.join("g")).unwrap(), b"Y\n");
    }

    #[test]
    fn a_new_file_named_twice_is_one_file() {
        // Once directly and once through a link to its folder: the second edit finds what the first made.
        let dir = folder();
        fs::create_dir(dir.join("src")).unwrap();
        symlink("src", dir.join("alias")).unwrap();
        let twice = |find: &str| {
            [block("src/a", "", "one"), block("alias/a", find, "two")].join(&b"\n"[..])
        };
        let said = apply_block(&dir, &twice(""), None).expect_err("refused");
        assert!(
            said.contains("the FIND part is empty, but alias/a exists"),
            "{said:?}"
        );
        assert!(!dir.join("src/a").exists());
        apply_block(&dir, &twice("one"), None).expect("applied");
        assert_eq!(fs::read(dir.join("src/a")).unwrap(), b"two\n");
    }

    #[test]
    fn a_file_that_cannot_be_written_leaves_those_before_it() {
        // The second edit's folder is a file, which is found out as it is written.
        let dir = folder();
        fs::write(dir.join("f"), b"x\n").unwrap();
        let both = [block("f", "x", "X"), block("f/under", "", "u")].join(&b"\n"[..]);
        let said = apply_block(&dir, &both, None).expect_err("refused");
        assert!(said.contains("cannot make the folder"), "{said:?}");
        assert_eq!(fs::read(dir.join("f")).unwrap(), b"x\n");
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
