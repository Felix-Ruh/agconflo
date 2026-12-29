//! The command line: what each command prints and the status it exits with.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Folder {
        let dir =
            std::env::temp_dir().join(format!("workflow-edit-cli-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("docs")).unwrap();
        fs::write(
            dir.join("docs/needs.rst"),
            ".. dec:: A decision\n   :id: DEC_A\n   :statement: Agconflo shall.\n",
        )
        .unwrap();
        fs::write(dir.join("code.txt"), "one two\n").unwrap();
        Folder(dir)
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn run(dir: &Path, args: &[&str]) -> (Option<i32>, String, String) {
    let Output {
        status,
        stdout,
        stderr,
    } = Command::new(env!("CARGO_BIN_EXE_workflow-edit"))
        .current_dir(dir)
        .args(args)
        .output()
        .unwrap();
    (
        status.code(),
        String::from_utf8(stdout).unwrap(),
        String::from_utf8(stderr).unwrap(),
    )
}

#[test]
fn edits_said_with_status_0() {
    let dir = Folder::new("done");
    let (code, out, _) = run(dir.path(), &["file", "code.txt", "two", "three"]);
    assert_eq!(
        (code, out.as_str()),
        (Some(0), "applied: changed code.txt\n")
    );
    let (code, out, _) = run(
        dir.path(),
        &["set", "docs", "DEC_A", "statement", "Agconflo shall do it."],
    );
    assert_eq!(code, Some(0));
    assert!(
        out.starts_with(
            "changed docs/needs.rst: set the statement of DEC_A\n.. dec:: A decision\n"
        ),
        "{out}"
    );
    let (code, out, _) = run(
        dir.path(),
        &["link", "docs", "DEC_A", "supported_by", "EVD_B"],
    );
    assert_eq!(code, Some(0));
    assert!(out.contains("   :supported_by: EVD_B"), "{out}");
    let (code, out, _) = run(
        dir.path(),
        &["link", "docs", "DEC_A", "supported_by", "EVD_B"],
    );
    assert_eq!(
        (code, out.as_str()),
        (
            Some(0),
            "unchanged: DEC_A links EVD_B by supported_by already\n"
        )
    );
    let (code, out, _) = run(
        dir.path(),
        &["insert", "docs", "DEC_A", "dec", "DEC_B", "Another"],
    );
    assert_eq!(code, Some(0));
    assert!(out.ends_with(".. dec:: Another\n   :id: DEC_B\n"), "{out}");
}

#[test]
fn refusals_said_with_status_3() {
    let dir = Folder::new("refused");
    let before = fs::read_to_string(dir.path().join("docs/needs.rst")).unwrap();
    let refused: [&[&str]; 4] = [
        &[
            "file",
            "--refuse",
            "docs",
            "docs/needs.rst",
            "Agconflo",
            "X",
        ],
        &["file", "code.txt", "absent", "x"],
        &["set", "docs", "DEC_NONE", "statement", "x"],
        &["set", "docs", "DEC_A", "statement", "two\nlines"],
    ];
    for args in refused {
        let (code, out, _) = run(dir.path(), args);
        assert_eq!(code, Some(3), "{args:?}: {out}");
        assert!(out.starts_with("refused: "), "{args:?}: {out}");
    }
    assert_eq!(
        fs::read_to_string(dir.path().join("docs/needs.rst")).unwrap(),
        before
    );
    assert_eq!(
        fs::read_to_string(dir.path().join("code.txt")).unwrap(),
        "one two\n"
    );
}

#[test]
fn malformed_lines_exit_2() {
    let dir = Folder::new("malformed");
    let malformed: [&[&str]; 8] = [
        &[],
        &["remove", "docs", "DEC_A"],
        &["file", "code.txt", "one"],
        &["set", "docs", "DEC_A", "statement"],
        &["insert", "docs", "DEC_A", "dec", "DEC_B"],
        &["set", "--base", "HEAD", "docs", "DEC_A", "statement", "x"],
        &[
            "delete", "--keep", "dec", "--base", "HEAD", "--status", "", "docs", "DEC_A",
        ],
        &[
            "insert", "--base", "HEAD", "--keep", "", "--status", "", "docs", "DEC_A", "dec",
            "DEC_B", "B",
        ],
    ];
    for args in malformed {
        let (code, out, err) = run(dir.path(), args);
        assert_eq!((code, out.as_str()), (Some(2), ""), "{args:?}");
        assert!(err.contains("usage: workflow-edit"), "{args:?}: {err}");
    }
}

fn git(dir: &Path, args: &[&str]) {
    let done = Command::new("git")
        .current_dir(dir)
        .args(args)
        .output()
        .unwrap();
    assert!(
        done.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&done.stderr)
    );
}

#[test]
fn guard_read_from_the_base_commit() {
    let dir = Folder::new("guard");
    git(dir.path(), &["init", "-q"]);
    git(dir.path(), &["add", "-A"]);
    let who = [
        "-c",
        "user.name=t",
        "-c",
        "user.email=t@t",
        "-c",
        "commit.gpgsign=false",
    ];
    git(
        dir.path(),
        &[&who[..], &["commit", "-q", "-m", "base"]].concat(),
    );
    git(dir.path(), &["update-ref", "refs/issue/base", "HEAD"]);
    let guard = [
        "--base",
        "refs/issue/base",
        "--keep",
        "dec evd",
        "--status",
        "dec_status:proposed:superseded",
    ];
    let set_statement = [
        &["set"][..],
        &guard,
        &["docs", "DEC_A", "statement", "Agconflo shall not."],
    ]
    .concat();
    let (code, out, _) = run(dir.path(), &set_statement);
    assert_eq!(code, Some(3), "{out}");
    assert!(
        out.contains("DEC_A is a dec that stood before this run"),
        "{out}"
    );
    let set_status = [
        &["set"][..],
        &guard,
        &["docs", "DEC_A", "dec_status", "superseded"],
    ]
    .concat();
    assert_eq!(run(dir.path(), &set_status).0, Some(0));
    assert_eq!(
        run(
            dir.path(),
            &["insert", "docs", "DEC_A", "dec", "DEC_NEW", "New"]
        )
        .0,
        Some(0)
    );
    for refused in [
        ["set", "docs", "DEC_NEW", "dec_status", "accepted"],
        ["link", "docs", "DEC_NEW", "dec_status", "accepted"],
    ] {
        let (code, out, _) = run(
            dir.path(),
            &[&refused[..1], &guard[..], &refused[1..]].concat(),
        );
        assert_eq!(code, Some(3), "{out}");
    }
    let half_a_status = [
        "set",
        "--base",
        "refs/issue/base",
        "--keep",
        "dec",
        "--status",
        "dec_status",
        "docs",
        "DEC_NEW",
        "title",
        "T",
    ];
    let (code, _, said) = run(dir.path(), &half_a_status);
    assert_eq!(code, Some(2), "{said}");
    assert!(
        said.contains("a status is FIELD:OWN:STOOD, not dec_status"),
        "{said}"
    );
    let delete_new = [&["delete"][..], &guard, &["docs", "DEC_NEW"]].concat();
    let (code, out, _) = run(dir.path(), &delete_new);
    assert_eq!(
        (code, out.as_str()),
        (Some(0), "changed docs/needs.rst: deleted DEC_NEW\n")
    );
    let delete_old = [&["delete"][..], &guard, &["docs", "DEC_A"]].concat();
    assert_eq!(run(dir.path(), &delete_old).0, Some(3));
    let missing_base = [
        "set",
        "--base",
        "refs/none",
        "--keep",
        "dec",
        "--status",
        "",
        "docs",
        "DEC_A",
        "title",
        "T",
    ];
    let (code, out, _) = run(dir.path(), &missing_base);
    assert_eq!(code, Some(3), "{out}");
    assert!(
        out.contains("the needs that stood at refs/none cannot be read"),
        "{out}"
    );
    let text = fs::read_to_string(dir.path().join("docs/needs.rst")).unwrap();
    assert_eq!(
        text,
        ".. dec:: A decision\n   :id: DEC_A\n   :statement: Agconflo shall.\n   :dec_status: superseded\n"
    );
}
