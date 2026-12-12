=================================
Evidence on how knowledge is kept
=================================

Measurements behind ``decisions/knowledge``: how much knowledge an agent
working on Agconflo kept outside the graph, what of it the repository already
held, and whether the metamodel takes the types and links that hold it.

.. evd:: The agent files measured on the day they were ruled out
   :id: EVD_AGENT_FILES_MEASURED
   :evd_kind: measurement
   :observed_on: 2026-12-12
   :observation: The project's agent memory held 22 files of 322568 bytes, AGENTS.md had grown from 275 lines at its first commit to 582 over 13 commits, and one day's session notes reached 30223 bytes.

   Measured on 2026-12-12, the day the maintainer ruled these files out
   (``STKH_KNOWLEDGE_IN_THE_GRAPH``). The memory is the folder Claude Code keeps
   for this project outside the repository, an index and 21 notes, its size
   the sum of their bytes. AGENTS.md's history is ``git log -- AGENTS.md``:
   13 commits since it was added on 2026-09-17, and 275 lines in the commit
   that added it. CLAUDE.md had grown from 81 lines, added the same day, to
   120 over 6 commits. The session notes were one file written by a chat
   agent through one working day, last at 20:57, to carry rulings,
   measurements and plans across compactions of its context.

   Each was a document an agent read whole, and each grew by being appended
   to: the notes file to about 30 KB in a day, AGENTS.md to more than twice
   its first length, CLAUDE.md by half.

.. evd:: What the agent files held, fact by fact
   :id: EVD_KNOWLEDGE_INVENTORIED
   :evd_kind: measurement
   :observed_on: 2026-12-12
   :observation: An inventory of the agent memory, AGENTS.md, CLAUDE.md and one day's session notes found 769 facts: 362 already in the repository, 263 to move into it, 72 obsolete, 44 stale, 14 private and 14 undecided.

   One agent went through every file of the memory, AGENTS.md, CLAUDE.md and
   the session notes of 2026-12-12, cut each into single facts and looked each
   one up in the graph and the files of the repository, with two more agents
   taking the two largest notes on the same brief.

   Of the 263 facts to move, 143 came from AGENTS.md and CLAUDE.md, 25 of them
   applying to an agent in a chat alone; 102 from the memory, most of them
   measurements of ``ubc`` that only ever lived there; and 18 from the session
   notes. The 14 private facts are about the maintainer or the maintainer's machine and stay
   out of a public repository.

   The facts to move asked ten kinds of question of whoever reads them, and
   the metamodel's design answers to these: which rules apply to the activity
   an agent is in; which apply to an agent in a chat, which to a step of a
   workflow, which to both; when a rule applies; what an agent may decide
   alone, must ask about, or must never do; what a tool does wrong; why a rule
   exists - its goal, its measurement, its decision; whether a rule narrows or
   makes an exception to another; in what order the steps of a procedure come;
   what a machine checks and what only a reader can; and everything about one
   tool.

   The inventory also found ten places where the sources contradicted each
   other or the repository, among them AGENTS.md naming a model server this
   machine no longer runs and a workflow of the repository reading AGENTS.md
   for its rules.

.. evd:: New need types and links are queryable at once
   :id: EVD_NEW_TYPES_QUERYABLE
   :evd_kind: prototype
   :observed_on: 2026-12-12
   :observation: Need types rule, activity and tool and links during, after, refines and concerns added to ubproject.toml were queried as labels and relationships at once, an after chain followed by a variable-length path, ubc check clean.

   Tried with ubc 0.35.0 in a clone of the repository: the three types and
   four links declared in ``docs/ubproject.toml`` with an enum field
   ``audience``, a document of five needs using them listed in the toctree,
   then ``ubc check --deny warning`` and six queries, and everything reverted.

   - ``MATCH (r:rule)-[:during]->(a:activity)`` with a filter on the
     activity's id returned both rules applying during it, each with its
     ``audience``.
   - A rule's ``supported_by`` evidence and its ``concerns`` tool were joined
     in one query.
   - ``MATCH p = (r:rule)-[:after*1..8]->(s)`` returned the chain of two
     rules as a list of ids: a link named ``after`` is not taken for a keyword.
   - ``after`` between two activities, ``refines`` between two rules,
     ``audience IN [...]`` and a pattern predicate ``NOT (r)-[:supported_by]->()``
     each returned the one row expected.

   No schema rule selected on the new types. The rules selecting on a field
   ran on the probe's statements - the grammar of the ubiquitous pattern among
   them - and passed; what the check showed beyond that is that the
   declarations load and the project stays valid.

.. evd:: A date copied from a note reached a queryable field
   :id: EVD_DATE_COPIED_FROM_A_NOTE
   :evd_kind: measurement
   :observed_on: 2026-08-18
   :observation: Four claims and nine fixture values were dated 2026-08-20, two days after the commits making them, one of them a measurement's observed_on, and the field's date pattern accepted every one.

   Found and corrected in ``665a17e`` on 2026-08-18. Two sessions had written
   a whole phase's work under a date that came from a note rather than from
   git or the clock, and the date spread by being copied: into
   ``EVD_FORMATTER_RST_ONLY``'s ``observed_on``, a queryable claim that a
   measurement was taken in the future, into the commit hook, the self-test
   driver and the installer, and into nine fixture values.

   Nothing in the toolchain could have caught it. A fabricated date is well
   formed, so the field's pattern accepts it, and a gate comparing an
   observation's date with its decision's would have passed too, since the
   invented date was later than the decision. Only a comparison with the
   world outside the notes finds it.

.. evd:: The languages codelinks reads markers from
   :id: EVD_CODELINKS_LANGUAGES
   :evd_kind: vendor_doc
   :observed_on: 2026-12-12
   :concerns: TOOL_UBC
   :observation: ubc 0.35.0 lists C++, Python, Rust, C#, YAML, Go and Bash or POSIX shell as the languages codelinks extracts markers from, and TOML, JSON and Cypher are not among them.

   Read from the pinned binary's own description of its configuration, under
   "Supported programming languages for code links extraction", where
   ``comment_type`` in a codelinks project's ``source_discover`` takes one of
   them. Only Rust has been tried here (``DEC_IMPL_FROM_MARKERS``); a marker in
   a shell script or in ``ci.yml`` is untried, and whether one of the listed
   comment styles reads a TOML or Cypher file is unmeasured.
