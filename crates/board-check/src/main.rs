//! `normalize` prints a board's snapshot; `compare` each difference from its needs, `built` each from the
//! workflow built as, `taken` each need no run of it took. Exit status: 0 none; 1 differences; 2 a malformed
//! command or input.

#![allow(clippy::print_stderr)]

use board_check::built::taken::{Run, compare_taken};
use std::process::ExitCode;

const USAGE: &str = "usage: board-check normalize EXPORT
       board-check compare SNAPSHOT|EXPORT NEEDS
       board-check built NEEDS STRUCTURE [--complete] [--root DIR]
       board-check taken NEEDS STRUCTURE RECORD...";

/// A JSON file read, an empty one as nothing.
fn json(path: &str) -> Result<serde_json::Value, String> {
    let text = read(path)?;
    if text.trim().is_empty() {
        return Ok(serde_json::Value::Null);
    }
    serde_json::from_str(&text).map_err(|error| format!("{path}: {error}"))
}

/// Each refusal of the built workflow printed, then each phase waiting for its section; `flags`
/// `--complete`, and `--root` the top manifest's folder its scripts are read from.
fn built(needs: &str, structure: &str, flags: &[&str]) -> Result<bool, String> {
    let (mut complete, mut root) = (false, std::path::PathBuf::from("."));
    let mut flags = flags.iter();
    while let Some(flag) = flags.next() {
        match *flag {
            "--complete" => complete = true,
            "--root" => root = flags.next().ok_or(USAGE)?.into(),
            _ => return Err(USAGE.to_owned()),
        }
    }
    let script = |path: &str| std::fs::read_to_string(root.join(path)).ok();
    let report =
        board_check::built::compare_built(&json(needs)?, &json(structure)?, complete, &script)?;
    for line in report.refused.iter().chain(&report.waiting) {
        println!("{line}");
    }
    Ok(report.refused.is_empty())
}

/// The run whose record is at `path`, and each it invoked, kept as `N-INSTANCE.toml` in the folder of the
/// record's name with `.invoked` added.
// @A run read with every run it invoked,TRACE_MAIN_RUNS,trace,[],[DEC_RUNS_HELD_TO_THE_BOARD, DEC_INVOKED_RECORD_BESIDE_ITS_STEP]
fn run(path: &std::path::Path) -> Result<Run, String> {
    let place = path.display().to_string();
    let mut folder = path.as_os_str().to_owned();
    folder.push(".invoked");
    let mut invoked = Vec::new();
    for entry in std::fs::read_dir(folder).into_iter().flatten().flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        let Some(name) = name.strip_suffix(".toml") else {
            continue;
        };
        let (_, instance) = name.split_once('-').ok_or(format!(
            "{}: no invoked run's record",
            entry.path().display()
        ))?;
        invoked.push((instance.to_owned(), run(&entry.path())?));
    }
    Ok(Run {
        record: read(&place)?,
        place,
        invoked,
    })
}

fn read(path: &str) -> Result<String, String> {
    std::fs::read_to_string(path).map_err(|error| format!("{path}: {error}"))
}

/// A snapshot read whole, or else an export normalized, as a fresh export from the board is.
fn board(path: &str) -> Result<serde_json::Value, String> {
    let text = read(path)?;
    match serde_json::from_str::<serde_json::Value>(&text) {
        Ok(snapshot) if snapshot.get("elements").is_some() => Ok(snapshot),
        _ => board_check::normalize(&text),
    }
}

// @A snapshot printed or compared and the outcome told by its status,TRACE_MAIN_COMMANDS,trace,[],[DEC_BOARD_CHECKED_BY_A_WORKSPACE_TOOL, DEC_BOARD_SNAPSHOT_KEPT, DEC_BUILT_CHECKED_BY_THE_BOARD_TOOL]
fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    let outcome = match words.as_slice() {
        ["normalize", export] => read(export)
            .and_then(|text| board_check::normalize(&text))
            .and_then(|snapshot| {
                serde_json::to_string_pretty(&snapshot).map_err(|error| error.to_string())
            })
            .map(|text| {
                println!("{text}");
                true
            }),
        ["compare", snapshot, needs] => board(snapshot).and_then(|snapshot| {
            let query =
                serde_json::from_str(&read(needs)?).map_err(|error| format!("{needs}: {error}"))?;
            let said = board_check::compare(&snapshot, &query)?;
            for line in &said {
                println!("{line}");
            }
            Ok(said.is_empty())
        }),
        ["built", needs, structure, flags @ ..] => built(needs, structure, flags),
        ["taken", needs, structure, records @ ..] if !records.is_empty() => records
            .iter()
            .map(|record| run(std::path::Path::new(record)))
            .collect::<Result<Vec<Run>, String>>()
            .and_then(|runs| compare_taken(&json(needs)?, &json(structure)?, &runs))
            .map(|said| {
                for line in &said {
                    println!("{line}");
                }
                said.is_empty()
            }),
        _ => Err(USAGE.to_owned()),
    };
    match outcome {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::from(1),
        Err(problem) => {
            eprintln!("board-check: {problem}");
            ExitCode::from(2)
        }
    }
}
