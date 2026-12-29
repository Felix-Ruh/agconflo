//! `workflow-edit file|edit|set|insert|link|delete <values>...` makes one edit to a file or a need of
//! a requirements graph, or with `edit` each edit of a block, and prints what it did. Exit status: 0 done or nothing to do; 3 refused,
//! every file left as it was; 2 a malformed command line.

#![allow(clippy::print_stderr)]

mod file;
mod needs;
#[cfg(test)]
mod scratch;

use std::collections::HashSet;
use std::ffi::OsString;
use std::os::unix::ffi::OsStrExt;
use std::path::Path;
use std::process::{Command, ExitCode};

const USAGE: &str = "usage: workflow-edit file [--refuse FOLDER] PATH FIND PUT
       workflow-edit edit [--refuse FOLDER] BLOCK
       workflow-edit set [GUARD] FOLDER ID PROPERTY VALUE
       workflow-edit insert FOLDER AFTER TYPE ID TITLE
       workflow-edit link [GUARD] FOLDER ID LINK TARGET
       workflow-edit delete [GUARD] FOLDER ID
GUARD: --base REF, where the needs that stood are read, then --keep TYPES and --status STATUSES,
each a list split by blanks; a status is FIELD:OWN:STOOD, the value a run gives a need of its own
and the one it gives a need that stood";

// @One edit made and said or refused,TRACE_MAIN_ONE_EDIT,trace,[],[DEC_NEED_NODES_EDIT_BY_A_RUST_TOOL, DEC_EDIT_APPLIED_BY_ITS_STATUS]
fn main() -> ExitCode {
    let args: Vec<OsString> = std::env::args_os().skip(1).collect();
    let here = Path::new(".");
    let result = match run(here, &args) {
        Ok(result) => result,
        Err(problem) => {
            eprintln!("workflow-edit: {problem}\n{USAGE}");
            return ExitCode::from(2);
        }
    };
    match result {
        Ok(said) => {
            println!("{said}");
            ExitCode::SUCCESS
        }
        Err(why) => {
            println!("refused: {why}");
            ExitCode::from(3)
        }
    }
}

/// The edit `args` ask for, made under `root`: what it did or why it was refused, or a usage fault.
fn run(root: &Path, args: &[OsString]) -> Result<Result<String, String>, String> {
    let (command, rest) = args.split_first().ok_or("no command given")?;
    let mut values = Vec::with_capacity(rest.len());
    for (at, value) in rest.iter().enumerate() {
        if matches!(command.to_str(), Some("file" | "edit")) {
            break;
        }
        let text = value
            .to_str()
            .ok_or_else(|| format!("argument {} is not UTF-8", at + 2))?;
        values.push(text);
    }
    match command.to_str() {
        Some("file") => {
            let (refused, values) = refusing(rest)?;
            let [path, find, put] = values else {
                return Err(format!(
                    "file takes PATH, FIND and PUT, not {} values",
                    values.len()
                ));
            };
            let path = path.to_str().ok_or("the path is not UTF-8")?;
            Ok(file::apply(
                root,
                path,
                find.as_bytes(),
                put.as_bytes(),
                refused,
            ))
        }
        Some("edit") => {
            let (refused, values) = refusing(rest)?;
            let [block] = values else {
                return Err(format!("edit takes one BLOCK, not {} values", values.len()));
            };
            Ok(file::apply_block(root, block.as_bytes(), refused))
        }
        Some(name @ ("set" | "insert" | "link" | "delete")) => {
            let (base, kept, status, values) = guarded(&values)?;
            if base.is_some() && name == "insert" {
                return Err("insert takes no guard".into());
            }
            let wanted = match name {
                "insert" => 5,
                "delete" => 2,
                _ => 4,
            };
            if values.len() != wanted {
                return Err(format!(
                    "{name} takes {wanted} values, not {}",
                    values.len()
                ));
            }
            let folder = root.join(values[0]);
            let guard = match base {
                Some(base) => match stood(root, base, values[0]) {
                    Ok(ids) => needs::Guard {
                        stood: Some(ids),
                        kept,
                        status,
                    },
                    Err(why) => return Ok(Err(why)),
                },
                None => needs::Guard::default(),
            };
            let done = match name {
                "set" => needs::set(&folder, &guard, values[1], values[2], values[3]),
                "insert" => needs::insert(&folder, values[1], values[2], values[3], values[4]),
                "delete" => needs::delete(&folder, &guard, values[1]),
                _ => needs::link(&folder, &guard, values[1], values[2], values[3]),
            };
            Ok(done.map(said))
        }
        _ => Err(format!("no command {}", command.to_string_lossy())),
    }
}

/// The folder `--refuse` leading `values` names, and the values after it.
fn refusing(values: &[OsString]) -> Result<(Option<&str>, &[OsString]), String> {
    match values {
        [flag, folder, rest @ ..] if flag == "--refuse" => {
            let folder = folder.to_str().ok_or("the folder is not UTF-8")?;
            Ok((Some(folder), rest))
        }
        _ => Ok((None, values)),
    }
}

type Guarded<'a> = (
    Option<&'a str>,
    Vec<String>,
    Vec<needs::Status>,
    &'a [&'a str],
);

/// The guard's options leading `values`, in their order, and the values after them.
fn guarded<'a>(values: &'a [&'a str]) -> Result<Guarded<'a>, String> {
    let list = |text: &str| {
        text.split_whitespace()
            .map(str::to_owned)
            .collect::<Vec<_>>()
    };
    match values {
        [
            "--base",
            base,
            "--keep",
            kept,
            "--status",
            status,
            rest @ ..,
        ] => {
            let statuses = status
                .split_whitespace()
                .map(|each| {
                    needs::Status::read(each)
                        .ok_or_else(|| format!("a status is FIELD:OWN:STOOD, not {each}"))
                })
                .collect::<Result<_, _>>()?;
            Ok((Some(*base), list(kept), statuses, rest))
        }
        [first, ..] if first.starts_with("--") => Err(
            "a guard is --base REF --keep TYPES --status STATUSES, all three in that order".into(),
        ),
        _ => Ok((None, Vec::new(), Vec::new(), values)),
    }
}

/// The ids of the needs under `folder` at the commit `base`, read with git in `root`.
// @The needs that stood read from the run's start,TRACE_MAIN_STOOD,trace,[],[DEC_NEED_NODES_GUARD_WHAT_STOOD, DEC_NEED_NODES_DELETE_ONLY_THEIR_OWN]
fn stood(root: &Path, base: &str, folder: &str) -> Result<HashSet<String>, String> {
    let answer = Command::new("git")
        .current_dir(root)
        .args([
            "grep",
            "-h",
            "-o",
            "-E",
            r"^[[:space:]]*:id:[[:space:]]*[A-Za-z0-9_-]+",
            base,
            "--",
            folder,
        ])
        .output()
        .map_err(|error| {
            format!("git cannot be run to read the needs that stood at {base}: {error}")
        })?;
    if !matches!(answer.status.code(), Some(0 | 1)) {
        let said = String::from_utf8_lossy(&answer.stderr);
        return Err(format!(
            "the needs that stood at {base} cannot be read: {}",
            said.trim()
        ));
    }
    Ok(String::from_utf8_lossy(&answer.stdout)
        .lines()
        .filter_map(|line| {
            line.trim()
                .strip_prefix(":id:")
                .map(|id| id.trim().to_owned())
        })
        .collect())
}

/// What a need edit did, as the lines a model reads.
fn said(outcome: needs::Outcome) -> String {
    match outcome {
        needs::Outcome::Changed {
            path,
            summary,
            shown,
        } => {
            let path = path.strip_prefix(".").unwrap_or(&path);
            let shown = if shown.is_empty() {
                String::new()
            } else {
                format!("\n{shown}")
            };
            format!("changed {}: {summary}{shown}", path.display())
        }
        needs::Outcome::Unchanged { summary } => format!("unchanged: {summary}"),
    }
}
