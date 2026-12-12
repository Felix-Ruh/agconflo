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
   that added it. CLAUDE.md had 120 lines. The session notes were one file
   written by a chat agent through one working day, last at 20:57, to carry
   rulings, measurements and plans across compactions of its context.

   Each of the three was one document an agent read whole, and each grew by
   being appended to: the notes file to about 30 KB in a day, AGENTS.md to
   more than twice its first length.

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
