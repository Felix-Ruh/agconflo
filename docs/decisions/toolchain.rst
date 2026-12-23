==========================================
Decisions about the requirements toolchain
==========================================

How the requirements project itself is built and validated, and how code and
test results reach it. Two of these look like metamodel decisions rather than
tooling ones, and they are filed here because both were forced by measured tool
behaviour: the obligation moved out of the body because the tool cannot see a
body, and every rule needs a fixture because the tool ignores a malformed one.

.. dec:: The toolchain is ubc alone
   :id: DEC_NO_PYTHON
   :dec_status: superseded
   :decided_on: 2026-08-16
   :decided_in: PR_2
   :supported_by: EVD_UBC_REPLACES_STACK
   :statement: Agconflo's requirements project shall be built with ubc alone and no Python toolchain.

   The configuration format is sphinx-needs' own, so nothing is invented and the
   data stays portable. That is the whole mitigation for depending on a single
   closed-source pre-release tool for the entire process layer: re-adding the
   Python stack later would be an install rather than a rewrite.

   The known cost is accepted rather than hidden. There is no equivalent of the
   test-report importer, so importing test results will mean writing one.

.. dec:: The repository holds no Python and needs none
   :id: DEC_NO_PYTHON_IN_THE_REPOSITORY
   :concerns: TOOL_UBC, TOOL_CARGO, TOOL_SH
   :dec_status: accepted
   :decided_on: 2026-10-06
   :decided_in: PR_79
   :supersedes: DEC_NO_PYTHON
   :supported_by: EVD_UBC_REPLACES_STACK
   :statement: Agconflo's repository shall hold no Python and need none to build, check, run or change anything it holds.

   The maintainer's decision of 2026-10-06. ``DEC_NO_PYTHON`` covered the
   requirements project alone, and #71 read that as leaving room for a Python
   generator of a workflow's documents and a Python script reading a run's
   record. The repository's toolchain is Rust, ``ubc`` and POSIX ``sh``; a
   fourth is one more thing every clone installs and every contributor
   knows, for work the three already do.

   What ``DEC_NO_PYTHON`` said of the requirements project still holds and
   moves here: it is built with ``ubc`` alone, its configuration format is
   sphinx-needs' own, and the test-report importer it said would have to be
   written is ``crates/junit-to-needs``.

   It is about what the repository holds and needs. An image a test runs a
   command in may carry Python, as ``python:3.14-slim`` does for the tool
   tests, and a throwaway probe an agent writes outside the repository is the
   agent's own. Neither is anything a clone needs Python for.

   Code a workflow's scripts share is reached through modules
   (``DEC_MODULES_REQUIRED_BY_NAME``), which is what a generator stood in
   for.

.. dec:: Requirements are authored in reStructuredText
   :id: DEC_MARKUP_RST
   :concerns: TOOL_UBC
   :dec_status: accepted
   :decided_on: 2026-08-16
   :decided_in: PR_2
   :supported_by: EVD_FORMATTER_RST_ONLY
   :statement: Agconflo's requirements project shall be authored in reStructuredText.

   The formatter and the RST linter are a gate that Markdown would forfeit
   entirely. The cost is that these documents are more verbose to write than the
   equivalent Markdown, which is a real cost and a small one.

   Not one-way: mixed projects are supported, so a later Markdown section would be
   a change rather than a migration.

.. dec:: The obligation lived in the need's body
   :id: DEC_OBLIGATION_IN_CONTENT
   :dec_status: superseded
   :decided_on: 2026-08-14
   :decided_in: PR_2
   :statement: Agconflo's requirements project shall carry a requirement's obligation in the need's body.

   Kept rather than deleted, and marked rather than edited into its replacement. It
   was a reasonable design: the body is a field anyway, it is the main attraction
   of a need, and it is where a reader looks first.

   What it did not survive was measurement. It is recorded here so that anyone
   arriving at the same reasonable idea finds out that it was tried.

.. dec:: The obligation lives in a declared field
   :id: DEC_OBLIGATION_IN_STATEMENT
   :concerns: TOOL_UBC
   :dec_status: accepted
   :decided_on: 2026-08-17
   :decided_in: PR_2
   :supported_by: EVD_CONTENT_INVISIBLE
   :supersedes: DEC_OBLIGATION_IN_CONTENT
   :statement: Agconflo's requirements project shall carry a requirement's obligation in a declared statement field.

   Forced rather than chosen, which is why the decision it replaces is worth
   keeping. A body cannot be validated at all, so every wording rule written
   against one would have matched nothing while appearing to work - the worst
   available outcome, since the checks would have looked green.

   The body keeps a real job: rationale and derivation, the prose a person writes
   around a requirement, and it remains readable from a query. Only the obligation
   moved.

.. dec:: Every rule is guarded by a fixture
   :id: DEC_FIXTURE_PER_RULE
   :concerns: TOOL_UBC
   :dec_status: accepted
   :decided_on: 2026-08-17
   :decided_in: PR_2
   :supported_by: EVD_SILENT_RULE_DROP
   :statement: Agconflo's requirements project shall guard every validation rule with a fixture that fails without it.

   The most load-bearing decision in this file. A rule that has never been seen to
   fail cannot be assumed to run, because a malformed rule is ignored rather than
   rejected and the project goes green either way.

   So every rule gets a document that violates it and a golden file recording the
   exact diagnostics that violation must produce, and the harness refuses to pass
   a rule that no golden file mentions. The cost is real and worth naming: changing
   a rule means re-blessing golden files and reading the resulting diff carefully,
   because blessing without reading turns a broken rule into an expectation.

   The fixtures are a project of their own, ``docs-selftest/``, beside
   ``docs/`` rather than in it, where the real project's recursive source
   patterns would sweep every planted defect into the graph; ``ubc check``
   run there reports them all, as it should. Its configuration extends the
   real one, so the fixtures test the rules themselves and not a copy
   (``EVD_SELFTEST_EXTENDS_THE_CONFIGURATION``); the fixtures ``id_required``,
   ``ok_minimal`` and ``id_regex`` fail if that stops. It clears the imported
   test runs, which no fixture holds the cases of
   (``EVD_SELFTEST_EXTERNAL_NEEDS_CLEARED``).

   A Cypher gate or report has a fixture too, ``gate_<name>`` or
   ``report_<name>``, valid by every schema rule so that its expected output
   records no diagnostics; ``scripts/cypher-gates.sh`` runs the query on it,
   and every need whose id holds ``_BAD_`` must be reported and no other.

.. dec:: Tests run under nextest
   :id: DEC_TESTS_UNDER_NEXTEST
   :concerns: TOOL_NEXTEST
   :dec_status: accepted
   :decided_on: 2026-09-19
   :decided_in: PR_8
   :supported_by: EVD_STABLE_NO_JUNIT, EVD_NEXTEST_TEST_PATHS, EVD_NEXTEST_TIMEOUT
   :statement: Agconflo's tests shall run under one pinned version of cargo-nextest in both the commit hook and continuous integration.

   The ascending half of the V needs every test's outcome in the graph, and a
   runner's report is where outcomes come from. Stable ``cargo test`` will not
   write one. nextest writes JUnit naming each test by its module path, which is
   what lets a test case's identifier be its test's path with no annotation to
   drift.

   Its time limit is part of the decision rather than a setting beside it. A
   defect that makes a test never finish would otherwise hang the run instead
   of failing it, and one test case here can only fail that way.

   Two costs are accepted. nextest does not run documentation tests
   (``EVD_NEXTEST_NO_DOCTESTS``), so a compile-time refusal is an ordinary test
   and no rustdoc example is written as a test. And the runner is one more
   pinned download, fetched and verified by ``scripts/get-nextest.sh`` as ubc is
   by its own script.

   Where nextest is not installed, the commit hook runs the tests under
   ``cargo test`` instead and says so, as it stands down for a missing ubc: the
   hook is a convenience and must not block a clone that has not run setup. CI
   has no such fallback, and CI is the authority.

.. dec:: Code is traced by one-line markers
   :id: DEC_IMPL_FROM_MARKERS
   :concerns: TOOL_UBC
   :dec_status: accepted
   :decided_on: 2026-09-19
   :decided_in: PR_9
   :supported_by: EVD_NEED_ID_REFS_KEEP_FIRST, EVD_CODELINKS_CUSTOM_LINK
   :statement: Agconflo's requirements project shall produce every implementation need from a one-line marker in the Rust source.

   A one-line marker makes a need of its own for each place that meets a
   requirement, so a requirement met in two places has two implementations,
   each with its own location. The alternative, a reference in the source to a
   need written in a document, gives that need the first place alone and says
   nothing about the second. A trace that silently loses a place is worse than
   none, because it looks complete.

   The marker fills a link of its own, ``implements``, where ubc's default is
   ``links``: that one belongs to no level here, and a marker was measured
   able to fill another.

   Two costs are accepted. A marker is a comment, which the compiler never
   reads: it can stay behind when the code beneath it moves, and only review
   catches that. And its identifier is typed by hand to a convention - the
   module, then what the code does there - that nothing enforces beyond its
   prefix.

   A requirement with no marker naming it is not an error, since code is
   written after its requirement. Which ones have none is a review report,
   ``scripts/reports/unimplemented.cypher``, and never a gate: a gate there
   would refuse every commit from the one that writes a requirement to the one
   that writes its code.

   Only a fixture of ``docs-selftest/`` writes an ``impl`` by hand: a
   diagnostic raised on a marker carries the source's absolute path, which no
   expected output could hold on two machines.

.. dec:: Test results are committed, and verified rather than rewritten
   :id: DEC_RUNS_COMMITTED
   :concerns: TOOL_UBC, TOOL_NEXTEST
   :dec_status: accepted
   :decided_on: 2026-09-19
   :decided_in: PR_10
   :supported_by: EVD_EXTERNAL_ZERO_NEEDS, EVD_EXTERNAL_MISSING_WARNS
   :statement: Agconflo's requirements project shall keep its test results in a file committed to the repository.

   Forced rather than preferred. A wired external needs file that is absent is
   reported, and every gate here checks at a level that makes that report fail
   the build, so results produced only when the project is checked would leave
   a fresh clone unable to check its documentation until it had built and run
   the tests. An empty file is legal, which is what let the import be wired
   before there was anything to import.

   The cost is a file that must be kept current, and it is paid by a gate that
   compares and never writes: ``scripts/import-test-runs.sh --check`` runs in
   the commit hook and in continuous integration, and a stale file fails both.
   Rewriting is a person's command, and the diff is read like the golden files
   are, for the same reason - a gate that repaired its own subject would report
   success over something nobody had looked at.

   What keeps this bearable is that the file changes only when an outcome or an
   identity changes, which is the decision below.

   ``docs/ubproject.toml`` imports the file as external needs, with a
   ``base_url`` pointing at the file itself, since a run has no page of its
   own, and without which the check warns. The sources are ``*.rst`` alone,
   so the file is read through that entry and nowhere else.

.. dec:: Only the latest run of each test case is kept
   :id: DEC_LATEST_RUN_ONLY
   :concerns: TOOL_NEXTEST
   :dec_status: accepted
   :decided_on: 2026-09-19
   :decided_in: PR_10
   :supported_by: EVD_NEXTEST_TEST_PATHS, EVD_NEXTEST_IGNORED_ABSENT
   :statement: Agconflo's requirements project shall record the latest run of each test case and no earlier one.

   The graph answers "does this requirement's test pass", which is a question
   about now. A history would answer it too, and at a price: a report carries a
   run identifier, a timestamp per test and a duration per test, all different
   between two runs of the same tests, so a file recording them would change on
   every commit and its diff would say nothing. Git already holds the history,
   with better tooling than a needs file could offer.

   So one run per test case, rewritten in place, holding only the case it ran
   and the outcome. The metamodel enforces the shape - a run executes at most
   one test case - and the importer emits nothing else.

   A test that did not run has no run at all rather than one saying so, because
   the runner writes nothing for a test it skipped. A renamed test is louder:
   its run names a test case that does not exist, and the check fails on that
   dead link until the case is renamed to match. A deleted test is quieter - its
   case simply has no run - which is a question for a query rather than an
   error, for the same reason coverage is never gated here.

   A run ``executes`` its case, a link of its own: a run checks nothing, and
   sharing ``verifies`` with the test case that checks a requirement would
   make the two indistinguishable in a query.

.. dec:: Code names the decisions it follows in its marker
   :id: DEC_CODE_FOLLOWS_BY_MARKER
   :concerns: TOOL_UBC
   :dec_status: accepted
   :decided_on: 2026-09-25
   :decided_in: PR_37
   :supported_by: EVD_CODELINKS_SECOND_LIST, EVD_NEED_ID_REFS_KEEP_FIRST
   :statement: Agconflo's requirements project shall link code to each decision or note it follows by a list in that code's one-line marker.

   ``STKH_REASONS_IN_THE_GRAPH`` puts the reason for code in the graph, and a
   link is what makes the code findable from the reason. The link is
   ``follows``, the marker's fifth field, after ``implements``:
   ``// @<title>,<id>,<type>,[<requirements>],[<decisions or notes>]``. Measured,
   both lists fill their own links, ``[]`` leaves the first empty, a trailing
   list may be left out, and a dead id fails the check
   (``EVD_CODELINKS_SECOND_LIST``).

   A need-id reference was the alternative, and keeps only the first place that
   names a need (``EVD_NEED_ID_REFS_KEEP_FIRST``). An id written in a comment's
   prose was the state of things, and no query reaches it.

.. dec:: Code that implements no requirement is traced by a trace marker
   :id: DEC_TRACE_MARKERS
   :concerns: TOOL_UBC
   :dec_status: accepted
   :decided_on: 2026-09-25
   :decided_in: PR_37
   :supported_by: EVD_CODELINKS_SECOND_TYPE
   :statement: Agconflo's requirements project shall produce a trace need from a one-line marker for code that follows a decision or a note and implements no component requirement.

   Code shaped by a decision is not always where a requirement is met: a test
   helper, a parser's error path, a pinned constant. An implementation must
   implement a component requirement, and loosening that rule to a requirement
   or a decision would be a shape of rule never measured here. A second type
   leaves the implementation's rule as it is and gives the new one its own:
   ``trace``, prefix ``TRACE_``, following at least one decision or note.
   Measured, a marker can make a need of any declared type
   (``EVD_CODELINKS_SECOND_TYPE``); the name ``code`` collides with a built-in
   directive, which is why it is not the name.

.. dec:: An explanation local to code is a note in its crate's code document
   :id: DEC_NOTES_BESIDE_THE_CRATE
   :concerns: TOOL_UBC
   :dec_status: accepted
   :decided_on: 2026-09-25
   :decided_in: PR_37
   :supported_by: EVD_CODELINKS_MARKED_RST_INERT
   :statement: Agconflo's requirements project shall hold an explanation local to one piece of code as a note need in that crate's code document.

   Some code needs more explaining than a comment should hold, and the
   explanation belongs to that code alone: no decision chose it and no
   requirement asks for it. The place meant for it is a need written inside
   the comment, next to the code, and on the newest ubc such a need is never
   read (``EVD_CODELINKS_MARKED_RST_INERT``). So the note is written in
   ``docs/code/<crate>.rst``, the document that already brings the crate's code
   into the graph, and the code names it in the ``follows`` list of its marker.
   The note, its links and its body would move into the source unchanged once
   ubc reads needs there. Its directive is ``code_note``: ``note`` is
   reStructuredText's own admonition, and a need type registered under it lost
   its title in the metamodel's self-test.

   An explanation of how code relates to something else is not a note: it
   belongs to the need that owns the relation, a decision's or a requirement's
   body. A choice between alternatives is not a note either, but a decision.

.. dec:: Comments and docstrings say what the code does
   :id: DEC_COMMENTS_SAY_WHAT
   :dec_status: superseded
   :decided_on: 2026-09-25
   :decided_in: PR_37
   :supported_by: EVD_SOURCE_COMMENTS_COUNTED
   :statement: Agconflo's comments and docstrings shall describe what its code does, and not why it does so or which needs it relates to.

   The split ``STKH_REASONS_IN_THE_GRAPH`` draws, applied to each comment. A
   docstring says what its item does, what it takes, what it gives back and how
   it fails, and may take several lines to; it says nothing of how the item
   does it, which is what the item hides, nor why, which is the graph's. A
   comment inside a body clarifies the code at that point, in a line or two.

   It is judged case by case, against ``RULE_COMMENT_SAYS_WHAT``, because
   whether a sentence is a what or a why is not something text shows. A length
   limit was the alternative, and the stakeholder turned it down: an argument
   list is long for a good reason.

.. dec:: The commit gate refuses a need id in a comment and a malformed marker
   :id: DEC_COMMENT_CHECKS
   :concerns: TOOL_UBC, TOOL_SH
   :dec_status: accepted
   :decided_on: 2026-09-25
   :decided_in: PR_37
   :supported_by: EVD_CODELINKS_COMMA_DROPS_MARKER, EVD_SOURCE_COMMENTS_COUNTED
   :statement: Agconflo's commit gate shall refuse a need id in a Rust comment that is not a code marker, and a code marker line that does not have the marker's shape.

   The two parts of ``DEC_COMMENTS_SAY_WHAT`` a machine can hold without a
   false alarm. A need id in a comment is a relation written as prose, which is
   what the marker's lists exist for, so it is never right. A marker that is
   not of the marker's shape is dropped by ubc without a word
   (``EVD_CODELINKS_COMMA_DROPS_MARKER``), so only a check reading the source
   itself can see it.

   The length of a comment is ``DEC_COMMENT_BLOCKS_RATCHETED``'s. Each crate
   is held to these two checks once its comments have been brought to the
   decisions above, so the gate is green on every commit of the way there.

.. dec:: A comment says what its item is in at most three lines
   :id: DEC_COMMENT_BLOCKS_AT_MOST_THREE_LINES
   :dec_status: accepted
   :decided_on: 2026-12-12
   :decided_in: PR_99
   :supersedes: DEC_COMMENTS_SAY_WHAT
   :supported_by: EVD_EXPLANATIONS_IN_COMMENTS_COUNTED, EVD_CODELINKS_READS_SHELL_AND_YAML
   :statement: Agconflo's comments and docstrings shall say what their item is in blocks of at most three lines and leave every explanation to a need they name.

   The maintainer's words of 2026-12-12: "nothing should have any long
   explanations and those places should instead link to where they can
   actually be found in the docs", and "go" to a plan setting the limit at
   three lines in every language (Felix-Ruh/agconflo-issues#13). Told on
   2026-12-13 that the limit overrides their earlier refusal of one, for an
   argument list's sake, and offered to change it, the maintainer kept it:
   "dont".

   What ``DEC_COMMENTS_SAY_WHAT`` held still holds: a docstring says what its
   item does, takes, gives back and how it fails, never why. It held no
   length, because an argument list is long for a good reason; one longer
   than three lines now goes to the need the item names. The need is named by
   a codelinks marker where ubc reads one - Rust, a shell script, ``ci.yml``
   (``EVD_CODELINKS_READS_SHELL_AND_YAML``) - by its id in a comment line in
   TOML, Cypher, Lua and the commit hook, and by its id in a schema rule's
   message, JSON holding no comments. Two lines were the
   alternative, and leave a docstring too little to say what a function
   takes and gives back.

.. dec:: The commit gate refuses a long comment block a change writes
   :id: DEC_COMMENT_BLOCKS_RATCHETED
   :dec_status: accepted
   :decided_on: 2026-12-12
   :decided_in: PR_99
   :supported_by: EVD_EXPLANATIONS_IN_COMMENTS_COUNTED
   :concerns: TOOL_SH, TOOL_GIT
   :statement: Agconflo's commit gate shall refuse a comment block of more than three lines wherever a change writes a line of it.

   301 blocks stood over the limit when it was set
   (``EVD_EXPLANATIONS_IN_COMMENTS_COUNTED``), and moving each needs its
   explanation found in the graph or written there first. So the commit hook
   (``--staged``) and CI against the merge base (``--since``) refuse a long
   block only where a change adds or rewrites a line of it, and a change that
   deletes lines from one passes: the count can only fall. CI lists the
   rest; once none is left it fails on any (``--strict``).

   Gating every block at once was the alternative, and would refuse every
   commit until all were moved; a listing alone was the other, and would let
   a new long block in while the old ones were being moved.

.. dec:: The test results file carries an empty version
   :id: DEC_RUNS_FILE_VERSION_EMPTY
   :concerns: TOOL_UBC
   :dec_status: accepted
   :decided_on: 2026-09-25
   :decided_in: PR_38
   :supported_by: EVD_EXTERNAL_VERSION_FREE
   :statement: Agconflo's test result importer shall write its needs file with an empty version.

   ``DEC_RUNS_COMMITTED`` commits the file and ``DEC_LATEST_RUN_ONLY`` keeps it
   changing only when an outcome does. A version following the project's would
   change it on every release whatever the tests did. ubc imports the needs
   under any version, the empty one included, and refuses a file with none
   (``EVD_EXTERNAL_VERSION_FREE``), so the version is written, and empty.

.. dec:: A report is imported whole or refused
   :id: DEC_IMPORT_WHOLE_OR_REFUSED
   :dec_status: accepted
   :decided_on: 2026-09-25
   :decided_in: PR_38
   :supported_by: EVD_NEXTEST_TEST_PATHS, EVD_NEXTEST_IGNORED_ABSENT
   :statement: Agconflo's test result importer shall import every run of the crates it is given from a report, or import none and say why.

   A file holding some of a report's runs reads exactly like one holding all of
   them, so an importer that skipped what it could not read would commit a
   file that looks complete and is not. Each way a report falls short is
   therefore a refusal of the whole of it, naming the test:

   - A test with no classname has no crate.
   - A test whose path is not ASCII letters, digits and underscores makes no
     id, such as a binary target's ``bin/<name>`` (``EVD_NEXTEST_IGNORED_ABSENT``)
     or a hyphenated file. An id built from it would fail the graph's id
     pattern naming only the id, where the refusal names the test.
   - Two tests making one id, a skipped test, and a retried one each leave
     which run counts undecided.
   - A crate named with no test in the report is refused, so a misspelt name
     cannot import an empty file that looks clean.

   Only the named crates' tests are read. nextest writes one report for the
   whole workspace, and a crate whose tests trace to no test case, the importer
   among them, would contribute runs of cases that do not exist. A crate name
   is matched whole, so ``agconflo-core-extra`` is not ``agconflo-core``, and a
   name holding ``::`` is a test binary's id rather than a crate
   (``EVD_NEXTEST_TEST_PATHS``). Taken for a crate, it would match that binary
   and drop the file from every id made from it: ``TEST_REACHES_EACH_ONCE`` for
   a test whose case is ``TEST_LINEAGE_REACHES_EACH_ONCE``, wrong and looking
   right. Matched as nothing, it is refused as a crate with no tests.

.. dec:: An agent asks the graph through ubc's Cypher, strictly and counting rows, before searching the files
   :id: DEC_GRAPH_ASKED_THROUGH_UBC
   :concerns: TOOL_UBC
   :dec_status: accepted
   :decided_on: 2026-09-26
   :decided_in: PR_53
   :supported_by: EVD_GRAPH_TELLS_LINK_FROM_MENTION, EVD_CYPHER_EMPTY_UNLESS_STRICT, EVD_CONTENT_IS_THE_BODY, EVD_REGEX_STOPS_AT_A_LINE_BREAK
   :statement: Agconflo's agents shall ask a question the requirements graph can answer as a ubc Cypher query run with --strict, and count its rows, before searching the files the graph is built from.

   How ``STKH_GRAPH_QUERIED_FIRST`` is met today. ``ubc query cypher`` is how
   the toolchain's gates and reports already ask the graph, ubc being the
   whole toolchain (``DEC_NO_PYTHON_IN_THE_REPOSITORY``), and of ubc's three
   query commands the one that follows links from need to need. A query
   follows links, which the files show only as text: of six lines naming one
   decision, one was a link, and which cases verify a component's
   requirements, and how each last ran, was one query where the files needed
   a script (``EVD_GRAPH_TELLS_LINK_FROM_MENTION``).

   Reading a need and finding needs are questions too. A need's body is its
   ``content``, exactly as written (``EVD_CONTENT_IS_THE_BODY``), so a need is
   read by a query returning its statement and content, and found by one
   searching its text fields. A search is ``CONTAINS``, or a regular
   expression opened with ``(?s)``: every body spans lines, and a pattern
   crossing a line break without it matches nothing and still succeeds
   (``EVD_REGEX_STOPS_AT_A_LINE_BREAK``).

   ``--strict`` and a count of the rows, because an empty answer is what both
   a question nothing matches and a query that could never match look like,
   and only ``--strict`` refuses the second (``EVD_CYPHER_EMPTY_UNLESS_STRICT``).
   An empty answer is believed once a control that should return rows has
   returned them. The rules of asking the graph give the command, the graph's
   labels and links, and the traps a query falls into (``ACT_QUERY_GRAPH``).

   Searching the files stays right for what the graph does not hold: the body
   of a function, the text of a file that is not a need. When ubc cannot run,
   as when its licence grant cannot be reached, the agent says so and searches
   the files.

   Searching the documents first was the alternative: it finds a mention and
   a link alike, and a relation across three levels is joined by hand. ubc's
   other two query commands were others. ``query filter`` evaluates an
   expression over one need's own fields, its outgoing links among them: it
   reads a need and finds needs by their content, but a question two links
   deep takes one filter per link, joined by hand. ``query search`` searches
   what a document can reference, and says it does not search what a need
   says. A script wrapping the command was the last; the command is one line,
   and a wrapper is one more thing whose output would have to be trusted.

.. dec:: Tests that start containers are killed after a minute, the others after 20 s
   :id: DEC_CONTAINER_TESTS_GIVEN_A_MINUTE
   :dec_status: accepted
   :decided_on: 2026-12-18
   :decided_in: PR_144
   :supported_by: EVD_DOCKER_TESTS_NEAR_THE_LIMIT, EVD_NEXTEST_TIMEOUT
   :statement: Agconflo's test runs shall kill a test of agconflo-runner or agconflo-cli still running after 60 seconds and any other test after 20.

   The tests of those two crates start containers and Docker engines; the
   runner's took up to 18 s with the machine's Docker busy, two of them
   killed at 20 s, and the command line's up to 10.6 s
   (``EVD_DOCKER_TESTS_NEAR_THE_LIMIT``). A minute is three times the worst
   seen. The other crates start no container, and their limit stays what
   ``TEST_LINEAGE_DIAMONDS_ARE_LINEAR`` of ``agconflo-core`` relies on to
   fail a walk that never ends rather than hang. A test that stalls, as
   ``performer::text_kept_exactly`` did on CI past the minute
   (``EVD_TEXT_KEPT_EXACTLY_STALLS``), is not the limit's to cure: it stays
   Felix-Ruh/agconflo-issues#14's.

   Lost: 20 s for all, which fails the hook and CI on a busy Docker; a
   minute for all, which lets a hung test of the other crates hold a run
   three times as long; the runner's Docker tests run fewer at a time,
   which makes every run longer to spare a rare kill.

   Approved by the maintainer on 2026-12-18 with the plan of ``PR_144``:
   "ok, approve".

.. dec:: The commit hook's tests start without the variables naming its repository
   :id: DEC_HOOK_TESTS_WITHOUT_THE_REPOSITORY
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_181
   :supported_by: EVD_GIT_HANDS_A_HOOK_THE_REPOSITORY, EVD_HOOK_TESTS_REWROTE_THE_REPOSITORY, EVD_COMMIT_ALL_TOOK_THE_TESTS_FILES
   :concerns: TOOL_GIT, TOOL_SH, TOOL_CARGO, TOOL_NEXTEST
   :statement: Agconflo's commit hook shall unset every variable git rev-parse --local-env-vars names once its last check of what is staged has run and before it starts cargo for the Rust gates.

   A test that builds a repository with plain git commands works on whichever
   one these variables name. Unset once, they reach none of what the rest of
   the hook starts: fmt, clippy, the tests under nextest or ``cargo test``,
   and the importer of their report, none of which reads what is staged. The
   checks before it do, through the index git names: unset at the top of the
   hook, a commit of named paths landed with a comment the staged check
   refuses. The shell self-tests that build repositories run among those
   checks, so each unsets the variables itself.

   ``scripts/worktree-selftest.sh`` holds this on a throwaway repository, with
   this hook and a stand-in for cargo whose tests build a repository as
   ``workflow-edit``'s do. Commits from a linked worktree, under ``cargo
   test`` and under nextest, and ``commit -a`` from the main checkout land as
   staged and change no other ref, nor the config; a commit of named paths is
   refused by the staged check; and the self-tests of
   ``scripts/comment-rules.sh`` and ``scripts/change-records.sh`` leave the
   repository alone, run for a commit from the worktree and by hand with the
   variables set. It took 7 s on the development machine, so the hook runs it
   only when the hook, one of those two scripts or it is staged, and CI every
   time.

   Lost: each test unsetting them itself, which the next test that runs git
   has to remember and nothing would check; ``env -u`` at each command, which
   the next command has to remember. A Rust test started by hand with the
   variables set, as ``git rebase --exec`` does in a linked worktree, still
   works on the repository they name: work happens in a clone
   (``RULE_WORK_IN_A_CLONE``), where it sets none.

   Accepted by the maintainer on 2026-12-22 with ``PR_181``, asked for an ok
   for ``main``: "you got my ok".

.. dec:: Commits are held to a signature and a chosen address before they are published
   :id: DEC_PUBLISHED_COMMITS_CHECKED
   :dec_status: accepted
   :decided_on: 2026-12-23
   :decided_in: PR_185
   :supported_by: EVD_CLONES_COMMITTED_UNDER_ANOTHER_ADDRESS, EVD_UNSIGNED_COMMITS_BLOCK_THE_MERGE, EVD_COMMIT_HOOK_NOT_RUN_FOR_A_MERGE
   :concerns: TOOL_GIT, TOOL_SH
   :statement: Agconflo shall refuse a push that would publish a commit without a signature, or with an address that neither the repository's own configuration sets nor main has.

   What is published stays readable by its hash whatever becomes of the
   branch, so the push is where it has to stop. ``.githooks/pre-push`` hands
   the pushed refs to ``scripts/published-commits.sh``, which reads each
   commit no branch known of a remote holds: whether it has a signature, and
   its author's and its committer's address. Whose signature it is, is
   ``main``'s to say (``DEC_MAIN_IS_PROTECTED``).

   An address set in the repository's own configuration was chosen for this
   repository, the machine's was not. Those ``main`` has are published
   already, so somebody whose machine has the right one sets nothing. None
   is named in the code, and a refusal names the commit and not the address.
   Another person's commit is published on purpose with ``git push
   --no-verify``, which is a person's to say (``RULE_NEVER_NO_VERIFY``).

   The alternatives lose:

   - **The commit hook refusing where** ``commit.gpgsign`` **is off.** Git
     runs it for no merge, rebase or cherry-pick
     (``EVD_COMMIT_HOOK_NOT_RUN_FOR_A_MERGE``), it reads a setting and not the
     commit, and it would have to tell a commit from the hook run by hand,
     as a workflow's gate does in a clone that is never pushed.
   - **The check in continuous integration.** By then it is published.
   - **The allowed addresses in a file.** They would be published by the
     check that guards them.

   ``--selftest`` pushes from a throwaway repository to another, with a
   stand-in for gpg, as a workflow's tool image has neither that nor
   ``ssh-keygen``. It takes under a second, so the commit hook runs it each
   time; ``scripts/worktree-selftest.sh`` holds that it leaves the repository
   being committed to alone.

   Accepted on 2026-12-23 with ``PR_185``, by the maintainer's word for the
   chat it was made in: "I also allow you again to push and merge anything you
   want in this chat if you think it's good enough".

.. dec:: The macros that panic where standard error fails are refused by clippy
   :id: DEC_PANICKING_PRINT_REFUSED
   :dec_status: accepted
   :decided_on: 2026-12-23
   :decided_in: PR_186
   :supported_by: EVD_PRINTING_PANICS_BY_THE_LIBRARY
   :concerns: TOOL_CARGO
   :statement: Agconflo's workspace shall refuse eprint! and eprintln! through clippy's print_stderr in every crate but the tools of its development.

   The command line and the model roster said what they had to say through these
   macros, at 24 places. The next message would be written with the macro
   everybody knows and bring a panic's status back
   (``DEC_MESSAGE_LOST_NOT_THE_RUN``) with every test green, since a test knows
   only the messages that are there. ``unsafe`` is refused in the same table.

   ``board-check``, ``junit-to-needs``, ``workflow-edit`` and ``workflow-stub``
   allow it, each by one line: they are run for one answer by a script that
   reads it, and hold no run.

   Lost: a line in each crate of the binary, which a new crate would be without;
   a test that searches the sources for the macros, which clippy does already;
   and the four tools changed as well, which nobody has seen fail.

   Accepted on 2026-12-23 with ``PR_186``, by the maintainer's word for the
   chat it was made in: "I also allow you again to push and merge anything you
   want in this chat if you think it's good enough".

.. dec:: What runs on Windows is compiled for it before a merge
   :id: DEC_WINDOWS_COMPILED_BEFORE_A_MERGE
   :dec_status: accepted
   :decided_on: 2026-12-23
   :decided_in: PR_194
   :supported_by: EVD_NO_SIGNAL_ITERATOR_ON_WINDOWS
   :concerns: TOOL_CARGO
   :statement: Agconflo's rust check shall compile the workspace and its tests for Windows, but for the tools that run in Linux containers alone.

   The README names Windows as a platform to develop on, and the command stood
   uncompilable for it on ``main`` for five days without a word. It is a step of
   the ``rust`` check, which ``main`` demands (``DEC_MAIN_IS_PROTECTED``) and
   which ends before the ``commands`` check does. The target is
   ``x86_64-pc-windows-gnu``, as Lua's C sources need no more for it than a
   package of the runner. A crate added later is in it by itself; the two left
   out are named.

   It says nothing of how the command behaves there.

   Lost:

   - **A job on a runner with Windows.** It would say more, but ``main`` demands
     no check of that name, and most tests start Linux containers, which such a
     runner has not (``DEC_TESTS_NEED_DOCKER``).
   - **The commit hook as well.** Every commit would wait for it, and every
     machine need a C compiler for Windows.

   Accepted on 2026-12-23 with ``PR_194``, by the maintainer's word for the
   chat it was made in: "I also allow you again to push and merge anything you
   want in this chat if you think it's good enough".
