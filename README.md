# Disclaimer: This project is 100% vibe-coded. If you don't like this, please don't waste your time and don't use it.

**Working on Agconflo, as a person or an agent:** everything about it is in its requirements graph under `docs/`, asked with `tools/ubc query cypher --project docs --strict '<query>'` (`sh scripts/get-ubc.sh` installs `ubc`), and its issues are in the private repository `Felix-Ruh/agconflo-issues`, as `gh issue view 2 -R Felix-Ruh/agconflo-issues` reads issue 2. Look in the graph before the files, starting every task with `MATCH (r:rule)-[:during]->(a:activity {id: "ACT_START"}) RETURN r.id, r.statement`: its rules show, each with an example, how to find what the task needs.

# Agconflo

***Ag**ent **con**text **flo**w* — a workflow engine for AI pipelines whose single organising concern
is **context management**: nodes are wired into a graph, each consumes immutable `Context` values and
produces exactly one output, and **a node sees exactly what was wired to it — nothing else**, so what
was in a model call's context window, and where every byte of it came from, has an exact answer.
Pre-alpha: the public API changes without warning (`DEC_API_CHANGES_WITHOUT_WARNING`).

How a workflow is written and run is in the graph as well:
`MATCH (u:usage) RETURN u.written_in, u.id, u.title` lists it.

## Development

### Prerequisites

- **Git**; on Windows [Git for Windows](https://git-scm.com/download/win), for its `sh`, `curl`,
  `unzip` and `sha256sum`.
- **Rust**, via [rustup](https://rustup.rs), with the C compiler its toolchain uses (the MSVC build
  tools on Windows).
- **Docker**, running, on the containerd image store (the default of a new install), with the three images
  the tool tests pin:
  `docker pull alpine@sha256:294b683cb724975bec92580e1e685676bd4b50bda910ddb8c51d4cabeaec77e6`,
  `docker pull python@sha256:cea0e6040540fb2b965b6e7fb5ffa00871e632eef63719f0ea54bca189ce14a6` and
  `docker pull docker@sha256:4dda1d83098d4c558ba4699e172b396c85b8c1f93e2f7bd8ad58ab266d902b34`.

### Setup

Once per clone, in any order:

```
sh scripts/get-ubc.sh
sh scripts/get-nextest.sh
git config core.hooksPath .githooks
```

`ubc` and `cargo-nextest` are installed into `tools/` and always run by their path, `tools/ubc`.

### Everything else

How work is done here - the gates and the commit hook, branch protection, the metamodel and where
each need goes, testing, reviewing, committing - is in the requirements graph, as rules of the
activity they apply during and the decisions behind them. The line at the top of this file says how
to ask it.

## Licence

Dual-licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT License ([LICENSE-MIT](LICENSE-MIT))

at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in this
work by you, as defined in the Apache-2.0 licence, shall be dual-licensed as above, without any
additional terms or conditions.
