# Disclaimer: This project is 100% vibe-coded. If you don't like this, please don't waste your time and don't use it.

**Working on Agconflo, as a person or an agent:** everything about it is in its requirements graph under `docs/`, asked with `tools/ubc query cypher --project docs --strict '<query>'` once `sh scripts/get-ubc.sh` has installed `ubc`. Ask first how to record what you learn, `MATCH (r:rule)-[:during]->(a:activity {id: "ACT_RECORD"}) RETURN r.id, r.statement`, then for the rules of each activity as you reach it: `MATCH (a:activity) RETURN a.id, a.title` lists them.

# Agconflo

***Ag**ent **con**text **flo**w* — a workflow engine for AI pipelines whose single organising concern
is **context management**.

Nodes are wired into a graph. Each node consumes zero or more immutable `Context` values and produces
exactly one output: a context, or, for a router, the branch its run goes on to. Context is a
first-class, immutable, addressable value, and **a node sees exactly what was wired to it — nothing
else**.

That is the deliberate opposite of frameworks where state is one mutable shared blob and what actually
lands in an LLM's context window is emergent. Here, *"what was in this call's context window, and
where did every byte come from?"* has an exact answer.

## How it is built

Agconflo is built by running its own development workflows on itself and giving the engine what
they turn out to need. **That loop is what this repository is for, and all it is for**
(`STKH_ENGINE_FROM_WORKFLOW_NEEDS`):

1. A development workflow is written the way its work wants to be done: every step as small as
   it goes, every list split, every choice a branch of the graph.
2. Where the engine cannot express that, or cannot run it, the gap is written down as a
   requirement of the engine, in terms that hold for any workflow.
3. The requirement is built, by the rules of work in the requirements graph.
4. The workflow is rewritten to use it and run again, and shows the next gap.

So a limit of the engine is never something a workflow is designed around. A script beside a
workflow doing what its graph should say, a step that hides a choice in its code, a run cut into
several because one cannot hold it: each stands where a requirement has not been written yet. A
stopgap may keep a workflow running until the engine catches up, and it says that it is one. The
engine has no list of features of its own to work through; what it is given next is what its
workflows were last shown to lack.

## Status

**Pre-alpha. Nodes run as scripts, call models or wait for a person, a model can call another node
type, a router chooses where a run goes and a loop repeats part of it, a run survives an
interruption, a person runs a workflow from its documents with the `agconflo` command, a node
type can be a tool — reading a file, writing one, running a command — kept in a container to what
that person granted, and a node type can be another workflow** — no MCP yet. What exists is the
development process around it and the first slices of code through it: a requirements project
under `docs/` with a validated metamodel behind it, a commit gate, continuous integration, three
library crates and a command.

`agconflo-core` implements the `Context` value itself — identity, composition by reference, and
lineage — the static side of a workflow, and a run over one. The static side is checking its wiring
before anything runs, and reading it from TOML documents and writing it back without losing what the
reader did not understand. The run decides which node may activate and what it is given, refuses an
output that contradicts its declaration, holds it to a budget, and ends in exactly one of four ways;
**its caller performs the activation**, so the core reaches no provider and owns no runtime. A run can
be written down as text at any point and resumed from that text in another process, holding the
contexts it held under the identifiers they had; the core stores nothing, and where the text is kept
is its caller's.

`agconflo-lua` is such a caller. It performs each activation by running a Lua 5.5 script supplied
for the node type, in a state made for that one activation, with nothing to reach but its inputs and
the context API, and under a limit on instructions, memory and model calls. A script calls a model
by a role - `host.complete('drafting', prompt)` - and the caller maps each role to a provider's model
through [`genai`](https://github.com/jeremychone/rust-genai), so the same workflow runs against
another provider by changing that mapping. What a model is shown is contexts and nothing else, and
its answer comes back as a context of its own. A model may call the node types its instance
declares, offered to it as tools: each call runs as a step of the run - counted against the budget,
performed by that node type's own script or by a person - and the model goes on with its output. A
call that is refused - to a node type not offered, or with arguments that do not fill its
parameters with text - is answered with why and what the step may call, and the model goes on: the
refusal is a context in its window and its run's record like any output. A
scripted run hands its caller a record when it starts, after every output and after every answer,
so a run interrupted mid-call is resumed without asking again for any answer its record holds. A
node type can instead be performed by a person: the run stops at that step and hands it to
its caller, who answers later - from the run's record, in another process if need be - with text that
becomes the step's output, or, for a router's step, with the instances the run goes on to.

`agconflo-runner` is the caller a person does not have to write. It reads a manifest naming a
workflow's documents and scripts, and a model mapping naming the model each role is played by,
and starts, resumes, answers or checks a run from them, keeping its record in a file that one run
at a time holds. A node type the manifest names as a tool it performs itself, in a locked-down
container holding only the folders a grants file allows. `agconflo-cli` is its command line, `agconflo`, described below. Each crate is
traced from its requirements to the code and back from the tests that check it.

Expect the public API to change without warning. Breaking changes, yes; force-pushes to `main`, no —
those are blocked outright, along with direct pushes to it.

## Running a workflow

A workflow is its documents: a workflow document, its node type documents and a Lua script for
each node type a script performs. A **manifest** names them, each by a path relative to the
manifest itself:

```toml
workflow = "flow.toml"
types = ["types.toml"]
budget = 10                 # the most activations a run may make
persons = ["review"]        # node types a person performs

[scripts]
draft = "draft.lua"

[modules]                   # code the scripts share, by the name they require
help = "lib/help.lua"

[limits]                    # optional, each of the three
model_calls = 2
```

A script reaches a **module** with `local help = require('help')` and gets what the module's file
returned - usually a table of functions - run once in its activation and kept for it. A module
runs under the script's limits and is given nothing but its name: a helper that needs the host
functions is handed `host` by the script calling it. `require` is not Lua's: it reaches the modules
the manifest names and nothing else, no file and no library, and a name the manifest does not give
fails the activation naming it. Every module is compiled before a run starts, whether a script
requires it or not, and one that does not compile refuses the run.

Which model plays each role is the machine's, so it is in a **model mapping** of its own. A model
is always named with its provider, and a key is only ever taken from the variable the mapping
names; nothing reads `ANTHROPIC_API_KEY` or its like by default:

```toml
[roles]
drafting = "anthropic::claude-sonnet-5"
asking = { model = "openai::qwen3.8-27b-ridge", endpoint = "http://localhost:1234/v1/", key_env = "LM_API_TOKEN" }
routing = { decisions = "~typesafe/jev-latest", endpoint = "https://openrouter.ai/api/alpha/", key_env = "OPEN_ROUTER_API_KEY" }
```

A role may instead be played by a **decisions model**, which chooses among named options rather
than writing text: its entry names it under `decisions`, with an endpoint ending in `/`, to which
`decisions` is joined, and a key variable, both required. A script asks it with
`host.decide(role, state, questions, type)`, where each question is
`{ instructions = "...", options = { accept = "...", revise = "..." } }` with two options or more.
It returns the answer as a context of the type named, and a table giving each question's `choice`
and `confidence` by its name, so a router's script branches on `chosen.verdict.choice`. A decision
is a model call: it counts against the limit, is recorded and replayed, and fails as a call does. It
may be asked only by an instance that declares no calls.

A provider can serve the part of a call that repeats an earlier one from its **cache**, for a
fraction of the price. Some do it by themselves: DeepSeek through OpenRouter served 16,512 of 16,749
prompt tokens of a second call from its cache with nothing asked. Others cache only what a request
marks - Anthropic's models, and OpenAI's from `gpt-5.6`. On every turn of a model that may call node
types, Agconflo marks where the turn ends and where the turn before ended, so the next turn reads
the conversation so far from the cache; nothing in a workflow says anything about it. Two limits:

- The marks reach Anthropic only through its own adapter, a model named `anthropic::claude-...`.
  Named through OpenRouter, the model runs uncached.
- For OpenAI's models, genai keeps a mark on the prompt and drops one on a call's result, so from
  the third turn on a request carries none.

What calls share from their first byte is what a cache can reuse across them, so a script that puts
what stays the same - its instructions - before what changes gets the most from a provider that
caches by itself. Marking where a prompt's instructions end, for a cache that needs marks, is not
done yet.

```
agconflo check  manifest.toml --models models.toml
agconflo run    manifest.toml --record run.toml --models models.toml --arg subject brief "a lighthouse"
agconflo answer manifest.toml --record run.toml --models models.toml --instance reviewed --text "Approved."
agconflo resume manifest.toml --record run.toml --models models.toml
```

`run` refuses a record file that already exists, and `run`, `resume` and `answer` each hold the
record file for as long as they run, so two people cannot answer one step at once. A completed run's result, or the
step a run awaits, is all that goes to standard output. The exit status says how the run stopped:
0 completed, 2 a command line it cannot read, 3 awaiting a person, 4 refused before anything ran,
5 a node failed, 6 the budget ran out, 7 no node can make further progress, and 8 the record could
not be kept, whatever else happened.

### Routers

A node type declaring `routes = true` is a **router**: its script decides which of the branches
after it the run takes, with `host.route({"drafter"})`, and makes no context of its own. Its node
type declares no `output`, its script returns nothing, and an edge out of it carries one of the
contexts it was given, bound by naming the router and the input:
`draft = { from = "router", input = "draft" }`. Whatever comes after a router reads what came
before it, made by the node that made it.

```toml
[types.route]
required = { draft = "note", review = "note" }
routes = true                # and no output
```

A router's script has no `host.output` to type a model's answer by, so it names the type:
`host.complete('judging', prompt, 'verdict')`. A verdict the steps after it should read is a
node's output, made before the router and passed on by it.

The router's instance declares its **branches**, each naming the instances a route taking it goes
on to, and a route names the instances of one branch, in any order, or none at all:

```toml
[instances.router]
node_type = "route"
bindings = { draft = "drafter", review = "reviewer" }
branches = { again = ["drafter"], done = ["finisher"] }
```

Every instance an edge out of the router enters is in a branch, and no two branches name the same
instances; a workflow breaking either is refused before anything runs, and so is one binding a
router's output, designating a router as its output or declaring a call to one. A router a person
performs is answered with `--route` once for each instance of the branch and no text, `--route ""`
for none; a route that is no branch is refused, naming the branches, and so is text, so that it can
be answered again.

### Repetition

A workflow repeats part of itself by an edge going back: the drafter above reads the draft the
router sends back. Each pass of a loop is started by what comes back round, so the binding says
what comes before it, its **first** context - a text, of the type its parameter is declared for -
which the drafter reads on its first pass and the router's on every pass after:

```toml
[instances.drafter]
node_type = "draft"
bindings = { brief = "brief", previous = { from = "router", input = "draft", first = { text = "" } } }
```

`first` goes beside `from` for an instance's output just the same, with no `input`. A first
context is the workflow's, not the run's: `--arg` gives only parameters nothing binds, and one for
a bound parameter is refused.

What each node is given is worked out from the wiring before the run starts. A node runs once for
each pass of what feeds it, and is given every input from the pass it is on: a node on a branch
reading the loop's draft is given the draft of the pass the branch was taken on, and a brief made
once reaches every pass. A node whose inputs share no pass - one joining two branches no route
takes together, or a loop's own node reading what a branch of it makes on some passes alone - has
nothing it could be given, and a loop no binding on it declares a first context for can never run:
each is a defect of the workflow, which `agconflo check` reports and a run refuses before anything
runs, naming the node and where each of its inputs comes from, or the loop's nodes. A repetition no
router ends is stopped by the budget.

### Tools

A node type can be a **tool**: it reads a file, writes one, or runs a command, in a Docker container
holding only what the person running the workflow granted. The manifest says which node types are
tools and what each does, beside its scripts and persons. Each action takes parameters of fixed
names, which the node type declares: `read` takes `path`, `write` takes `path` and `text`, and
`run` takes `command`. A model calls a tool as it calls any node type its instance declares.

```toml
[tools]
read_file = "read"
write_file = "write"
run_tests = { action = "run", image = "python@sha256:cea0e6040540fb2b965b6e7fb5ffa00871e632eef63719f0ea54bca189ce14a6", container = "py" }
```

A tool may name the **image** it runs in, by digest, and the **container** it runs in, by name. Tools
naming one container share it, and what a step leaves outside the granted folders - in `/tmp`, in
its home - the next step there sees, within one `run`, `resume` or `answer`; a tool naming another
container sees none of it. A tool naming neither runs in the grants' image, in a container every such
tool shares, `tools`. A container has one image, so a tool naming its own image needs a container of
its own too.

What the tools may do is the person's to say, in a **grants file** of its own, given with `--grants`
to every command, `check` included:

```toml
image = "alpine@sha256:294b683cb724975bec92580e1e685676bd4b50bda910ddb8c51d4cabeaec77e6"
images = ["python@sha256:cea0e6040540fb2b965b6e7fb5ffa00871e632eef63719f0ea54bca189ce14a6"]
actions = ["read", "write", "run"]   # none unless named
network = false                      # the default
trust = "ca.pem"                     # certificates a step trusts, if any

[folders.project]                    # mounted at /work/project
path = "../work"                     # from this file's directory
writable = true                      # read-only unless true

[limits]                             # each optional
seconds = 60                         # the time a command may run
output = 16384                       # the bytes a step gives back
tmp = 268435456                      # the bytes /tmp may hold
```

The grants' `image` is where a tool naming none runs, and `images` lists the others a tool may
name; a tool naming an image outside both is refused. Every image is named by its digest or an image
id and **never pulled**: pull it yourself, and a run whose image is absent is refused. A path a tool is given names a granted folder and a place in it,
`project/src/main.c`, and a command runs in `/work`, where each folder sits under its name; an
absolute path, or one naming a parent folder, is refused. What goes wrong in a tool — a file not
there, a command exiting 1 — is the step's output, for the model to act on. Each step runs with no
capabilities, as your user on Linux, root included, and as 1000 elsewhere, with `/tmp` as its home,
under the time limit, with everything it started killed after it, and output past the limit keeps
its start and its end. `/tmp` holds no more than `tmp`, and a step that fills it is told its output
may have been lost. Each container is named `agconflo-<run>-<name>`, where `docker ps` shows it, and
removed when the `run`, `resume` or `answer` that made it stops. The container keeps a mistaken
command from what was not granted; it is no defence against code built to escape one.

A network where outgoing TLS is intercepted, as a proxy with its own certificate authority does,
refuses a container's connections unless it trusts that authority. `trust` names a file of
certificates, read from the grants file's directory, and a file that cannot be read refuses the
grants. It is mounted read-only in each container at `/etc/agconflo/trust.pem`, and every step is
told of it through `SSL_CERT_FILE`, which `ubc` was measured reading. Nothing else is mounted but the
granted folders.

**Grant a git worktree, not your checkout.** Inside a writable folder a tool may change anything,
mistakes included. `git worktree add ../work -b tool-run` gives it a copy whose every change
`git diff` shows, and `git worktree remove` discards. Run as root, what a tool writes is root's, a
setuid bit it sets included, which `git diff` does not show and `find ../work -perm -4000` does.
A tool that runs `ubc` needs a clone instead, `git clone . ../work`: ubc refused a worktree in a
container even with the git directory it names mounted.

A run whose manifest names a tool is refused before anything runs when its grants are missing,
cannot be read or do not cover a tool, or an image it needs is absent. If Docker cannot be reached,
or fails while a step is performed, the run stops awaiting the tool step it reached, exit status 3,
with the reason on standard error: `agconflo resume` performs it again once Docker is back, and
`agconflo answer` supplies its output at once. `agconflo check` reports Docker out of reach.

```
agconflo run manifest.toml --record run.toml --models models.toml --grants grants.toml --arg-file given brief task.txt
```

### A workflow as a node

A node type can be performed by another workflow. The manifest names it in a `workflows` table,
beside its scripts, persons and tools, by the path of that workflow's manifest:

```toml
[workflows]
check = "stages/check/manifest.toml"
```

A step of `check` then runs that workflow and goes on with its result as the step's output. Each
parameter the node type declares names the instance of the invoked workflow it fills, which must
have exactly one parameter nothing binds, of the same type; every parameter nothing binds in the
invoked workflow must be filled so; and the node type's output is of the type of the invoked
workflow's designated output. `agconflo check` names every way an invocation does not match, and a
run of a manifest with one is refused before anything runs. Every manifest a `workflows` table
reaches is read once, so a workflow may invoke itself.

What crosses is text: each input's rendering becomes the argument, and the invoked run's result's
rendering becomes the step's output. The invoked run is a run of its own with a record file of its
own, `run.toml.invoked/4-check.toml` for the step that was the fourth activation of the run
recorded in `run.toml`, of the instance `check`; the step's recorded answer names that file, and a
run it invokes in turn has a folder beside its own record. One budget holds them all: an invoked
run is given what its invoking run has left, or its own manifest's budget when smaller, and what it
spent is counted against the run that invoked it. A model may call such a node type as any other.

How the invoked run ends settles the step. Its result answers it; a failed node, a run that can go
no further or one stopped at its own budget fails the step, saying how; one that ran out of the
budget it was handed ends the invoking run over its budget. A step it awaits - a person's, or a
tool step the engine could not perform - is the run's to await: it is printed by its path, the
instance of each invoking step and then its own, `check/experiment`, and answered by that path:

```
agconflo answer manifest.toml --record run.toml --models models.toml --instance check/experiment --text "..."
```

Its tools run within the run's one grants file, in the same containers by name, and its models
through the run's one model mapping.

## Planned shape

- **Rust**, as a Cargo workspace. `agconflo-core` is a normal Rust crate with a deliberately strict
  public API; frontends are separate crates that depend on it. The command line is the first; a
  viewer and an MCP server are planned.
- **Provider-agnostic LLM access** via [`genai`](https://github.com/jeremychone/rust-genai), now
  running, and MCP via [`rmcp`](https://github.com/modelcontextprotocol/rust-sdk). The agent loop is
  ours — that is the layer this project exists to own.
- **Node behaviour in Lua** (`mlua`), now running: a script is given the context API and nothing
  else, which is what leaves a second backend, such as WASM, possible later.
- **Workflow topology as declarative data**, not script — so it can be statically validated,
  round-tripped through a visual editor, and edited by a machine.
- **An MCP server whose tools actually edit workflows and node types**, so agents can help build
  agents.

## Development

### Prerequisites

- **Git.** On Windows, [Git for Windows](https://git-scm.com/download/win) — it supplies the POSIX
  `sh`, `curl`, `unzip` and `sha256sum` that the setup scripts and the commit hook need, so nothing
  else has to be installed for them.
- **Rust**, via [rustup](https://rustup.rs). `rust-toolchain.toml` pins the exact Rust release and
  its components, so the right ones are installed on first use. `agconflo-lua` builds Lua from its C
  source, so it needs the C compiler Rust's own toolchain already relies on — the MSVC build tools
  on Windows — and no Lua installed anywhere.
- **Docker**, running, for the tests of a tool's container, with the two images they pin present:
  `docker pull alpine@sha256:294b683cb724975bec92580e1e685676bd4b50bda910ddb8c51d4cabeaec77e6` and
  `docker pull python@sha256:cea0e6040540fb2b965b6e7fb5ffa00871e632eef63719f0ea54bca189ce14a6`.
  Those tests fail, naming what is missing, rather than skip.

The documentation toolchain is [ubCode](https://ubcode.useblocks.com/) (`ubc`) and nothing else — no
Python, no Sphinx, no Java. The tests run under [cargo-nextest](https://nexte.st/), because it writes
the JUnit report that stable `cargo test` cannot. Setup fetches both.

### Setup

Three steps, once per clone, in any order:

```
sh scripts/get-ubc.sh
sh scripts/get-nextest.sh
git config core.hooksPath .githooks
```

Each script downloads one pinned version into `tools/` — `ubc` (~90 MB) and `cargo-nextest` — verifies
its SHA-256, and refuses to install anything that does not match. `tools/` is gitignored, and is
deliberately *not* added to `PATH`: both are always invoked by path. Re-running a script is free — an
already-correct binary is left alone — and `--force` reinstalls anyway.

`core.hooksPath` is local configuration and so cannot be committed, which is why every clone sets it
for itself. Until it is set, the hook does not run at all.

The order really does not matter: with the hook enabled but `ubc` not yet installed, the
documentation gate skips itself and tells you the command to fix that, and without nextest the tests
run under `cargo test` instead, with a message saying so.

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
