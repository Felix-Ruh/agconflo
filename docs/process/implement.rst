=====================
Rules of implementing
=====================

How an agent writes the code of a change, and the comments and markers that
tie it to the graph (``STKH_REASONS_IN_THE_GRAPH``).

.. rule:: A change is implemented as commits each verifiable alone
   :id: RULE_COMMITS_EACH_VERIFIABLE
   :during: ACT_IMPLEMENT, ACT_COMMIT
   :derived_from: STKH_SELF_HOSTING
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: review
   :statement: An agent shall implement a change as a series of commits each verifiable on its own, with the gates green between them.

   Two commits are right when the plan said two: one commit per change means
   not the five it took to build it, not never two deliberate pieces.

.. rule:: One commit at a time
   :id: RULE_ONE_COMMIT_AT_A_TIME
   :during: ACT_IMPLEMENT
   :derived_from: STKH_SELF_HOSTING
   :refines: RULE_COMMITS_EACH_VERIFIABLE
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: review
   :statement: An agent shall make one commit of a plan at a time, exactly as its brief says, and verify it before starting the next.

   Running ahead into the next commit because it looks small is how two
   unverified changes end up in one.

.. rule:: A comment says what its code is
   :id: RULE_COMMENT_SAYS_WHAT
   :during: ACT_IMPLEMENT, ACT_TEST, ACT_REVIEW
   :derived_from: STKH_REASONS_IN_THE_GRAPH
   :follows: DEC_COMMENT_BLOCKS_AT_MOST_THREE_LINES
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: review
   :statement: An agent shall write in a comment or docstring what its item is, takes, gives back and how it fails, and never why it is so.

   Judged sentence by sentence:

   - what an item does, takes, gives back, how it fails: its docstring;
   - what a step inside a body does: a comment on it, usually one line;
   - why the code is this way, a choice or a measurement behind it: a
     ``dec`` with its ``evd``, which the code's marker ``follows``;
   - which requirement the code meets: the marker's ``implements``;
   - an explanation this code alone needs: a ``code_note`` in
     ``docs/code/<crate>.rst``, which the marker ``follows``;
   - how this code relates to other code, a requirement or a decision: the
     body of the need that owns the relation;
   - how an item does what it does: nowhere in its docstring.

   How long a docstring may be is ``RULE_COMMENT_AT_MOST_THREE_LINES``'s.

.. rule:: A comment block is at most three lines
   :id: RULE_COMMENT_AT_MOST_THREE_LINES
   :during: ACT_IMPLEMENT, ACT_REVIEW, ACT_WORKFLOW
   :derived_from: STKH_NOTHING_DOCUMENTED_OUTSIDE_THE_GRAPH
   :follows: DEC_COMMENT_BLOCKS_AT_MOST_THREE_LINES
   :refines: RULE_NO_EXPLANATION_OUTSIDE_THE_GRAPH
   :ears_pattern: ubiquitous
   :audience: all
   :authority: never
   :checked: gate
   :statement: An agent shall write no comment or docstring block of more than three lines.

   A block is a run of lines starting with the file's comment mark, a marker
   line apart. ``scripts/comment-length.sh`` refuses one a change writes a
   line of (``DEC_COMMENT_BLOCKS_RATCHETED``) and lists the rest; a long
   block a change touches is brought under the limit in that change.

.. rule:: A reason disguised as a description is moved out
   :id: RULE_REASON_DISGUISED_AS_DESCRIPTION
   :during: ACT_IMPLEMENT, ACT_REVIEW
   :derived_from: STKH_REASONS_IN_THE_GRAPH
   :refines: RULE_COMMENT_SAYS_WHAT
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: review
   :statement: An agent shall move a reason written as a description out of a comment and into the need it belongs to.

   No machine sees one. The tells: so that, because, otherwise, rather than,
   measured, was the alternative, without this - each usually starts a
   sentence that belongs to a decision.

.. rule:: Code is tied to the graph by a marker on the line above it
   :id: RULE_MARKER_ABOVE_THE_ITEM
   :during: ACT_IMPLEMENT
   :derived_from: STKH_REASONS_IN_THE_GRAPH
   :follows: DEC_IMPL_FROM_MARKERS, DEC_TRACE_MARKERS, DEC_CODE_FOLLOWS_BY_MARKER
   :concerns: TOOL_UBC
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: review
   :statement: An agent shall mark code meeting a component requirement or following a decision with a one-line marker on the line above it, after its docstring.

   ``// @<title>,<IMPL id>,impl,[<component requirements>],[<decisions or notes>]``
   for code meeting a requirement, and
   ``// @<title>,<TRACE id>,trace,[],[<decisions or notes>]`` for code that
   follows a decision and meets none. ubc reads each as a need with a
   permalink to its line. A crate's markers count only once it has a
   codelinks project in ``docs/ubproject.toml`` and a
   ``docs/code/<crate>.rst``; without them they are ignored without a word.

.. rule:: A marker's title holds no comma
   :id: RULE_NO_COMMA_IN_A_MARKER_TITLE
   :during: ACT_IMPLEMENT
   :derived_from: STKH_REASONS_IN_THE_GRAPH
   :supported_by: EVD_CODELINKS_COMMA_DROPS_MARKER
   :refines: RULE_MARKER_ABOVE_THE_ITEM
   :concerns: TOOL_UBC
   :ears_pattern: ubiquitous
   :audience: all
   :authority: never
   :checked: gate
   :statement: An agent shall put no comma in the title of a code marker.

   A comma drops the marker without a word from ubc. ``scripts/comment-rules.sh``
   refuses one.

.. rule:: A need is named in code only by a marker
   :id: RULE_NO_NEED_ID_IN_A_RUST_COMMENT
   :during: ACT_IMPLEMENT
   :derived_from: STKH_REASONS_IN_THE_GRAPH
   :follows: DEC_COMMENT_CHECKS
   :concerns: TOOL_UBC
   :ears_pattern: ubiquitous
   :audience: all
   :authority: never
   :checked: gate
   :statement: An agent shall name a need in Rust code only in a marker and never in a comment's prose.

   An id in prose is a relation no query can follow. ``scripts/comment-rules.sh``
   refuses one. An example of an id's format is an id too to the gate and to
   a reader: write the format, ``TEST_`` followed by the path.

.. rule:: A comment is deleted only once a need holds it
   :id: RULE_COMMENT_MOVED_ONLY_WHEN_HELD
   :during: ACT_IMPLEMENT
   :derived_from: STKH_REASONS_IN_THE_GRAPH
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: review
   :statement: An agent shall delete an existing comment only once what it says is held by a need, in the same commit.

   A comment that restated a decision loses the restatement and gains the
   marker's link; a reason no need holds becomes a decision first.
   ``sh scripts/comment-rules.sh --report`` lists the long blocks, and
   ``--crate <name>`` shows what a crate would be refused for before it is
   held.

.. rule:: A change to what an author writes changes its usage
   :id: RULE_USAGE_CHANGES_WITH_THE_ENGINE
   :during: ACT_IMPLEMENT, ACT_REVIEW
   :derived_from: STKH_KNOWLEDGE_IN_THE_GRAPH
   :follows: DEC_USAGE_IS_A_NEED_TYPE
   :supported_by: EVD_REVIEWED_COMMITS_MISSED_THE_WHOLE
   :ears_pattern: event
   :audience: all
   :authority: do
   :checked: review
   :statement: When a change alters what an author writes or types to run a workflow, An agent shall change the usage needs showing it in the same commit.

   A new key, option or host function gets a usage of its own or a line in
   the one it belongs to, and a changed one its example; a usage's
   ``specified_by`` links name the requirements to look at. The README of
   #72 told a person what the command line never printed, because nothing
   tied it to the change. ``MATCH (u:usage)-[:specified_by]->(r) WHERE r.id
   IN [...] RETURN u.id`` finds the usages of the requirements a change
   touches.
