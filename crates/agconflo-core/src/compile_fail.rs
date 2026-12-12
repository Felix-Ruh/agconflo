//! Compiling a snippet against this crate, for the test cases whose property is
//! that some code does not compile.
//!
//! Each snippet becomes the body of `main` in its own project under
//! `<target>/compile-fail/<case>/`, depending on this crate by path, given the
//! repository's lock file and checked with `cargo check`. A snippet that
//! compiles, a refusal with another error code, cargo not starting at all, and
//! a project built with a package version the repository's lock file does not
//! pin each fail the assertion.

use std::collections::BTreeSet;
use std::path::PathBuf;
use std::process::Command;

/// Asserts that `body` does not compile, refused with error `code` and a
/// message containing `phrase`.
// @Snippets checked in projects of their own,TRACE_COMPILE_FAIL_HARNESS,trace,[],[NOTE_COMPILE_FAIL_HARNESS]
pub(crate) fn assert_refused(case: &str, body: &str, code: &str, phrase: &str) {
    let stderr = match check(case, body) {
        Ok(()) => panic!("`{case}` compiled, and was expected to be refused with {code}"),
        Err(stderr) => stderr,
    };
    assert!(
        stderr.contains(&format!("error[{code}]")),
        "`{case}` was refused, but not with {code}:\n{stderr}"
    );
    assert!(
        stderr.contains(phrase),
        "`{case}` was refused with {code}, but no message says \"{phrase}\":\n{stderr}"
    );
}

/// Asserts that `body` compiles.
pub(crate) fn assert_compiles(case: &str, body: &str) {
    if let Err(stderr) = check(case, body) {
        panic!("`{case}` was expected to compile:\n{stderr}");
    }
}

/// `Ok` when the snippet compiles, otherwise cargo's error output.
fn check(case: &str, body: &str) -> Result<(), String> {
    let (workspace, target) = workspace();
    let root = target.join("compile-fail");
    let project = root.join(case);
    std::fs::create_dir_all(project.join("src")).expect("the case directory can be created");

    // Forward slashes, because backslashes in a TOML string are escapes and
    // Windows accepts either separator.
    let this_crate = env!("CARGO_MANIFEST_DIR").replace('\\', "/");
    // The empty `[workspace]` keeps the project out of this repository's
    // workspace, which would otherwise claim it and refuse to build it.
    let manifest = format!(
        "[package]\nname = \"compile-fail-{case}\"\nversion = \"0.0.0\"\nedition = \"2024\"\n\n\
         [dependencies]\nagconflo-core = {{ path = \"{this_crate}\" }}\n\n[workspace]\n"
    );
    std::fs::write(project.join("Cargo.toml"), manifest).expect("the manifest can be written");
    std::fs::write(
        project.join("src").join("main.rs"),
        format!("fn main() {{\n    {body}\n}}\n"),
    )
    .expect("the snippet can be written");
    // The repository's lock file, in place of the one an earlier check left.
    let locked = std::fs::read_to_string(workspace.join("Cargo.lock"))
        .expect("the repository's lock file can be read");
    std::fs::write(project.join("Cargo.lock"), &locked).expect("the lock file can be written");

    let output = Command::new(env!("CARGO"))
        .args(["check", "--offline", "--quiet", "--color", "never"])
        .current_dir(&project)
        .env("CARGO_TARGET_DIR", root.join("target"))
        .output()
        .unwrap_or_else(|error| panic!("cargo could not be started: {error}"));

    let built = std::fs::read_to_string(project.join("Cargo.lock"))
        .expect("the project's lock file can be read");
    let pinned = packages(&locked);
    for (name, version) in packages(&built) {
        assert!(
            name == format!("compile-fail-{case}")
                || pinned.contains(&(name.clone(), version.clone())),
            "`{case}` was built with {name} {version}, which the repository's lock file does not pin"
        );
    }

    if output.status.success() {
        Ok(())
    } else {
        Err(String::from_utf8_lossy(&output.stderr).into_owned())
    }
}

/// Each package a lock file names, with its version.
fn packages(lock: &str) -> BTreeSet<(String, String)> {
    let value = |line: &str, key: &str| {
        line.strip_prefix(key)
            .and_then(|rest| rest.strip_prefix(" = \""))
            .and_then(|rest| rest.strip_suffix('"'))
            .map(str::to_owned)
    };
    let mut found = BTreeSet::new();
    let mut name = None;
    for line in lock.lines() {
        if let Some(named) = value(line, "name") {
            name = Some(named);
        } else if let (Some(version), Some(named)) = (value(line, "version"), name.take()) {
            found.insert((named, version));
        }
    }
    found
}

/// The workspace's root and its target directory, as `cargo metadata` names
/// them. Panics when cargo cannot be started or fails, or its output lacks
/// either.
fn workspace() -> (PathBuf, PathBuf) {
    let output = Command::new(env!("CARGO"))
        .args([
            "metadata",
            "--format-version",
            "1",
            "--no-deps",
            "--offline",
        ])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap_or_else(|error| panic!("cargo metadata could not be started: {error}"));
    assert!(
        output.status.success(),
        "cargo metadata failed:\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let metadata: serde_json::Value =
        serde_json::from_slice(&output.stdout).expect("cargo metadata prints JSON");
    let named = |field: &str| {
        metadata[field]
            .as_str()
            .map(PathBuf::from)
            .unwrap_or_else(|| panic!("cargo metadata names no {field}"))
    };
    (named("workspace_root"), named("target_directory"))
}
