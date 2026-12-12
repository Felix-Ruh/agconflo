# Claude Code notes for Agconflo

**Read [AGENTS.md](AGENTS.md) first.** It is the working mode and applies here in full: the cycle,
the plan format, the two stages of a behaviour change, the diff review before every commit, the
three kinds of test, commits and branches, reporting, and what to stop and ask about. The README is
the mechanical reference — setup, gates, branch protection, the metamodel.

**Before anything else, know what the work is for** (`STKH_ENGINE_FROM_WORKFLOW_NEEDS`): the
engine is given what its own development workflows are shown to need, and that loop is all this
repository does. A limit of the engine met while writing or running a workflow is a requirement
to write down and build, never something to design the workflow around.

This file covers only what is specific to running as Claude Code here.

## Recording what you learn

What you learn or are told goes into the requirements graph as needs, never into a file or a
memory. Its rules are needs too, being moved there with the rest of this file:

    tools/ubc query cypher --project docs --strict 'MATCH (r:rule)-[:during]->(a:activity {id: "ACT_RECORD"}) RETURN r.id, r.statement'

## Resuming after a compaction

A compaction summary is one agent's lossy account of a session, written under pressure. It is a
pointer, never the record. Rebuild context in this order, and the order matters: reading the
transcript first inherits the previous agent's framing, its mistakes included.

1. **The repository.** `README.md`, then `AGENTS.md`, then the files the next task touches — whole
   files, not greps.
2. **Current state.** `git status`, `git log --oneline -5`,
   `git rev-list --left-right --count origin/main...main`, and the gates if anything looks unclear.
3. **The transcript, last.**

### Reading the transcript

It lives at `~/.claude/projects/<project-slug>/<session-uuid>.jsonl`, and the current session's
uuid is in the environment variable `CLAUDE_CODE_SESSION_ID` — not in the scratchpad path any
more, and no guessing from modification times. It keeps everything the terminal no longer renders,
because compaction drops rows from the model's context, not from the file.

**Where the `claude-history` command is installed, use it** (`claude-history --help` answers). It
is a standard-library Python script with its own README and a self-check against the raw logs, it
knows every trap listed below, and it never prints a tool result:

```sh
claude-history --current --user  -o <scratchpad>/user.md    # every human message, in full
claude-history --current --tails -o <scratchpad>/tails.md   # per response, its last words
```

Read `user.md` whole: it holds the messages typed during a turn and the answers to questions too,
and at the top how far back the log goes and whether it is complete. Read `tails.md` from the end:
the assistant's text after each response's last tool call, in full for the newest compaction
segments and shortened the older they are. Go into a turn in detail (`--turn N -d`) only where a
human message points at it.

Without the command, extract yourself. These make a naive extraction wrong, all of them measured:

- **Filter per content block, not per row.** Prose written before a tool call sits in the *same*
  assistant row as the `tool_use` block.
- **A `user` row carrying `toolUseResult` is a tool result**, not something a person typed. A row
  with `isCompactSummary` is the summary, not their words either. `isSidechain: true` is subagent
  traffic.
- **A message sent while a turn is running is not a `user` row at all.** It arrives as
  `type: "attachment"` with `attachment.type == "queued_command"`, its text under
  `attachment.prompt`, and `attachment.origin.kind == "human"`. Roughly half of everything said
  arrives this way and it carries real instructions, so an extraction that misses it looks complete
  while lacking whole requirements. Dedupe on `source_uuid`: one queued message is re-surfaced
  beside several tool results.
- **The file can hold the same rows twice.** Whole stretches are re-appended with identical
  `uuid`s, which makes counts of messages and of compaction boundaries alike come out wrong. Keep a
  set of seen `uuid`s and skip repeats.
- **An answer given through the question tool is a tool result**: the `toolUseResult` of the
  `AskUserQuestion` call, its `answers` keyed by question. Skipping every tool result drops these
  decisions, approvals included.
- **A subagent's report is in the subagent's own log**,
  `<session-uuid>/subagents/agent-<id>.jsonl`: a `SubagentHandback` call's `input.message`, or,
  without one, the text of its last message when that message ended the turn (`stop_reason`
  `end_turn` or `stop_sequence`, no tool call after it). Both forms occur, about half each.

Extract everything to the scratchpad and read selectively from there: every human message in full,
used as an index into the rest, and the assistant's own prose only for the last few turns — the
last direction set, the last plan approved, the last report. Set `PYTHONIOENCODING=utf-8` when
extracting with Python; the prose is full of dashes and arrows.

Then report how far back the transcript goes and whether it is complete, and correct anything the
repository asserts that the files contradict.

## Working with the person asking

- **Anything requiring action on their part goes in the final message, or in a question.** Text
  written between tool calls is not read.
- **Use the question tool only for what is genuinely theirs to decide** — merging; a value only
  they have; a confirmation to click; a preference this repository does not record. Pushing your
  own branch and opening its pull request are yours (`RULE_CHAT_AGENT_PUSHES_ITS_BRANCH`). A choice the files, a query or an experiment can settle is yours to settle and report,
  and putting it to them instead hands back the work you were asked to do.
- **Do not start background pollers or scheduled wake-ups** to wait on something long. Hand it
  over, say what to look for, and stop.
- **Long or expensive commands get interrupted.** Consider the cost before running one.

## Shell and tooling

- The shell rules — POSIX `sh` for the hook and the scripts, `ubc` invoked by path — are in the
  README, under "Prerequisites", and in `RULE_GATES_RUN_BY_THE_HOOK`. They apply unchanged.
- In a Claude Code cloud session, `.claude/hooks/session-start.sh` does the README's setup, starts
  the Docker daemon, pulls the images the tool tests pin and builds the workspace before the session
  begins. What it could not do it names on standard error. In every session, local ones included,
  it first prints the README's line pointing at the requirements graph.
- **Exit 126 from a binary is group policy, not a bad download.** `[ -x ]` returns true for a
  blocked binary, so probe by running it — and ask rather than working around a block.
- **Never put multi-line text in a shell command: no heredoc, no here-string, no multi-line
  `python -c`.** Write the text with the Write tool to a file in the scratchpad and hand the
  shell the file: `git commit -F <file>` for a commit message, `python <file>` for a script, the
  Write or Edit tool for anything going into the repository. Measured in one session: every
  Bash heredoc carrying prose or code - a commit message, a script, an `.rst` section - failed
  with `unexpected EOF while looking for matching '` before anything ran, and `\\n` inside a
  quoted Python string arrived as a real newline, so a replacement silently matched nothing. A
  PowerShell here-string mangles a commit's subject line. Do not try a heredoc first.
- Keep throwaway scripts, probes and scratch clones in the scratchpad, never in the repository.
- Files here are LF, pinned in `.gitattributes`. Writing from Windows tooling can produce CRLF, so
  check with `git ls-files --eol` before committing.
- Independent tool calls go in one message, in parallel.
