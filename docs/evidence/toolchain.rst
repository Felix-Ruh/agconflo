============================
Evidence about the toolchain
============================

Measurements the decisions beside these rest on, and the ones later decisions
will. Each says how it was obtained, so it can be re-run rather than believed,
and each is dated because evidence goes stale when the pin moves. The first four
date from the ubc 0.31.2b1 pin; every later one names the version it was taken
against.

.. evd:: ubc covers the documentation stack natively
   :id: EVD_UBC_REPLACES_STACK
   :concerns: TOOL_UBC
   :evd_kind: vendor_doc
   :observed_on: 2026-08-16
   :observation: ubc provides the needs model, schema validation, code links and diagram rendering with no Python packages.

   Read from the tool's own documentation and changelog rather than run, which is
   why this is the weakest of the first four and labelled as such. It replaces the
   build engine, the needs model, schema validation, the code-link extractor and
   diagram rendering, the last of those without a Java runtime.

   One capability has no equivalent and the decision beside this one accepts it:
   there is nothing corresponding to the test-report importer, so bringing test
   results into the graph will need a small tool written here.

.. evd:: The formatter skips Markdown
   :id: EVD_FORMATTER_RST_ONLY
   :concerns: TOOL_UBC
   :evd_kind: measurement
   :observed_on: 2026-08-18
   :observation: ubc format processed the six reStructuredText files of this project and skipped a Markdown file in the same source set.

   To re-run it: widen the source include pattern to cover Markdown as well, put a
   Markdown file beside the requirements, and run the formatter in check mode.

   Dated later than the decision it supports, deliberately. The markup choice was
   made on exactly this basis, but the method was never written down, so this is
   the first time it has actually been run here. An observation is dated when it
   was made rather than when it would be convenient for the arrow to point the
   other way.

.. evd:: A need's body is invisible to schema validation
   :id: EVD_CONTENT_INVISIBLE
   :concerns: TOOL_UBC
   :evd_kind: measurement
   :observed_on: 2026-08-17
   :observation: An impossible pattern required of every decision's body matched nothing and reported nothing.

   Method: add a rule demanding a pattern that cannot occur in the body of every
   need of one type, then check the project. Six decisions, all of which have
   bodies, produced no violation whatsoever. The only sign that anything was wrong
   was a configuration note saying the property was not found in the field
   resolver.

.. evd:: A wrongly shaped rule is ignored rather than rejected
   :id: EVD_SILENT_RULE_DROP
   :concerns: TOOL_UBC
   :evd_kind: measurement
   :observed_on: 2026-08-17
   :observation: A not keyword directly under validate.local reported nothing, where the same keyword inside allOf reported six violations.

   The sharpest of the first four, because it is an exact A and B. The rule forbade
   every decision from having an identifier beginning with its own prefix, which
   all six of them violate. Placed one way it found nothing; wrapped in a
   composition keyword it found all six.

   One wrapper is the entire difference between a rule that enforces and a rule
   that is decoration, and nothing reports the difference. This is the failure the
   fixture harness exists to catch.

.. evd:: Two misshapen rule forms still pass silently on 0.35.0
   :id: EVD_UBC035_RULE_SHAPES
   :concerns: TOOL_UBC
   :evd_kind: measurement
   :observed_on: 2026-09-19
   :observation: On ubc 0.35.0 a misspelled keyword and a keyword of the wrong kind still pass silently, while a composite keyword under validate.local now fails the check.

   Taken when the pin moved from 0.31.2b1 to 0.35.0, as an A and B: the same
   probe rules against both binaries, each appended alone to the real rules and
   checked over the real project, with a control rule that fired on all twelve
   decisions under both versions.

   A misspelled keyword and a keyword of the wrong kind for the field - a
   minimum on a string - pass silently on both, exit 0 and nothing printed. A
   composite keyword placed directly under ``validate.local``, silent on
   0.31.2b1, is now reported as an unknown key that fails the check, and with it
   ubc stops applying every rule in the file: the control placed beside it fired
   on nothing. A rule about a need's body matches nothing on either version and
   is reported on both as a configuration warning that fails the check.

   That last result corrects the observation of ``EVD_CONTENT_INVISIBLE``, which
   says such a rule reported nothing. It reported no violation, and the body is
   still invisible to validation, so the decision resting on it stands - but the
   gate did not stay green.

   The fixture harness is still needed for the two shapes that pass silently,
   and for any rule of the right shape that matches the wrong thing.

.. evd:: nextest names a unit test by its full module path
   :id: EVD_NEXTEST_TEST_PATHS
   :concerns: TOOL_NEXTEST
   :evd_kind: measurement
   :observed_on: 2026-09-19
   :observation: cargo-nextest 0.9.145 names a unit test by its module path, including any tests module, and an integration test by its function alone, with the file in classname.

   Taken in a throwaway workspace shaped like the planned ``agconflo-core``,
   with JUnit output switched on in ``.config/nextest.toml``. The file lands at
   ``target/nextest/default/junit.xml``, one ``testsuite`` per test binary:

   - inside ``mod tests`` in ``src/id.rs``: classname ``agconflo-core``, name
     ``id::tests::never_repeats``;
   - a bare ``#[test]`` in ``src/context/mod.rs``: classname ``agconflo-core``,
     name ``context::text_round_trips``;
   - in ``tests/lineage.rs``: classname ``agconflo-core::lineage``, name
     ``reaches_each_once``.

   So the test case ids written for Context hold only if their tests are bare
   test functions in the ``id``, ``context`` and ``lineage`` modules, or if the
   importer drops a ``tests`` segment. A ``tests`` module is otherwise part of
   the path.

   Three attributes change on every run - the run's ``uuid``, and every
   ``timestamp`` and ``time`` - and a failure's ``message`` carries the thread
   number and a platform-specific source path. None of them can be recorded in a
   file that should change only when an outcome does.

   A deliberately failing property was shrunk and reported in the failure's text
   as ``minimal failing input: n = 10``, and its seed was written to
   ``proptest-regressions/context/render.txt`` beside the crate, mirroring the
   module path. The run exited 100.

   The download named ``windows-x86`` is a 32-bit build; ``windows`` is the
   64-bit one, and it is what this was taken with.

.. evd:: nextest does not run doctests
   :id: EVD_NEXTEST_NO_DOCTESTS
   :concerns: TOOL_NEXTEST
   :evd_kind: vendor_doc
   :observed_on: 2026-09-19
   :observation: The nextest documentation states that doctests are not supported by nextest and must be run separately with cargo test --doc.

   Read in the limitations section of its documentation rather than run, hence
   the weaker kind. It matters because a test that nextest never runs produces
   no result for the importer to read: a compile-time refusal written as a
   ``compile_fail`` doctest could never be shown to pass.

.. evd:: proptest adds seconds, not minutes, to a cold build
   :id: EVD_PROPTEST_COLD_BUILD
   :concerns: TOOL_CARGO
   :evd_kind: measurement
   :observed_on: 2026-09-19
   :observation: With proptest 1.11.0 in a one-crate workspace, a cold clippy took 4.8 s and a cold nextest build 6.9 s; after a one-line change, 0.2 s and 0.8 s.

   Taken on the development machine with cargo 1.96.0 and nextest 0.9.145,
   emptying the target directory before each cold run and fetching the
   dependencies beforehand so the network was not counted. The timer was checked
   against a one-second sleep, which read 1.0 s. A first attempt read 0.0 s for
   everything because the arithmetic tool it relied on is not installed here,
   and was discarded rather than reported.

   The pre-commit hook runs both, so its worst case with ``proptest`` in the tree
   is about twelve seconds.

.. evd:: A codelinks include glob is not relative to src_dir
   :id: EVD_CODELINKS_INCLUDE
   :concerns: TOOL_UBC
   :evd_kind: measurement
   :observed_on: 2026-09-19
   :observation: On ubc 0.35.0 a codelinks include glob agconflo-core/**/*.rs matched no file under src_dir ../crates, while **/agconflo-core/src/**/*.rs matched exactly that crate.

   Taken with three marked Rust files under ``crates/``: one in
   ``agconflo-core/src``, one in the importer crate, one under a crate-local
   ``target/``. An empty ``include``, or ``**/*.rs``, collected all three - so a
   stray build directory and the importer would both be traced. A pattern
   written relative to ``src_dir``, or relative to the project, collected
   nothing, and nothing said so: the check stayed green with no code traced at
   all. Only a pattern beginning ``**/`` scoped correctly.

   A marker naming a requirement that does not exist was reported by the check
   run without a path argument, as ``needs.dead_link`` located twice: at the
   ``src-trace`` directive, and in the Rust file by an absolute Windows path.
   Naming an unrelated document as the path argument dropped it and exited 0.

.. evd:: A code marker can populate a custom link
   :id: EVD_CODELINKS_CUSTOM_LINK
   :concerns: TOOL_UBC
   :evd_kind: measurement
   :observed_on: 2026-09-19
   :observation: On ubc 0.35.0 a oneline marker whose last field is declared as a custom list link produced an implements relationship to the comp_req it named.

   ``needs_fields`` declared as title, id, type and ``implements`` - a
   ``list[str]`` in the place of the default ``links``. The marker
   ``@Probe in core,IMPL_PROBE_CORE,impl,[CREQ_SOURCE_NO_REPEAT]`` became an
   ``impl`` need with an ``implements`` relationship to that component
   requirement, queryable in Cypher; the built-in ``links`` carried nothing.

.. evd:: A code location filled in by codelinks is visible to schema rules
   :id: EVD_CODELINKS_URL_VISIBLE
   :concerns: TOOL_UBC
   :evd_kind: measurement
   :observed_on: 2026-09-19
   :observation: On ubc 0.35.0 an implementation produced from a code marker satisfied a rule requiring code_url while set_local_url filled it, and failed the same rule once set_local_url was off.

   Taken in a two-file project - one document and one Rust file, inside the
   unlicensed free tier - with ``local_url_field`` naming ``code_url``. A
   hand-written implementation with no ``code_url`` failed the rule under both
   settings, which shows the rule was live. A second rule requiring a field no
   implementation had fired on the code-derived one under both settings, which
   shows rules reach needs produced from code at all.

   It matters because a need's body is invisible to the same validation
   (``EVD_CONTENT_INVISIBLE``). Had a filled-in location been invisible too, a
   rule requiring it would have failed every real implementation.

.. evd:: A remote code URL pairs the checked-out commit with the working tree
   :id: EVD_CODELINKS_REMOTE_URL
   :concerns: TOOL_UBC
   :evd_kind: measurement
   :observed_on: 2026-09-19
   :observation: On ubc 0.35.0 a remote_url_pattern of blob/{commit}/{path}#L{line} gave HEAD's full commit, the path from the git root and the marker's line in the working tree, so an uncommitted edit moved the line against an unchanged commit.

   Taken in a scratch git repository shaped like this one, with the URL
   revealed by a rule designed to fail and print it. A marker on line 3 of a
   committed file gave that file's path from the repository root and ``#L3``.
   After two lines were added above it without committing, the same commit was
   paired with ``#L5``, which on the host names a different line; a new,
   untracked file was given a link into a commit that does not contain it.

   In CI the checkout is the commit itself, so the two agree, and the value is
   recomputed at every index and never committed.

.. evd:: Traced Rust files do not count toward the unlicensed tier
   :id: EVD_CODELINKS_FREE_TIER
   :concerns: TOOL_UBC
   :evd_kind: measurement
   :observed_on: 2026-09-19
   :observation: On ubc 0.35.0 a project with four documents and six traced Rust files checked without a licence, six documents with the same Rust files did not, and a project extending the configuration indexed no code needs without a src-trace directive.

   Taken outside this repository, where the open-source grant does not apply.
   The refusal named six files to index, which is the documents alone. The
   extending project was one fixture checked the way ``docs-selftest`` checks
   each of its own: it exited 0 and printed nothing, since only a src-trace
   directive brings code needs into a project.

.. evd:: Need-id references keep only the first call site
   :id: EVD_NEED_ID_REFS_KEEP_FIRST
   :concerns: TOOL_UBC
   :evd_kind: measurement
   :observed_on: 2026-09-19
   :observation: On ubc 0.35.0 two need-id references to one requirement, in two Rust files, gave it the location of the first alone, with no diagnostic about the second.

   The location was written to the requirement's URL field and revealed by a
   rule designed to fail and print it. As a control, removing the first reference
   gave the second file's location, so the second had been read and dropped
   rather than never found.

   A one-line marker makes a need of its own for each place instead, so two
   places are two needs, each with its location.

.. evd:: An empty external needs file is legal and a missing one is not
   :id: EVD_EXTERNAL_ZERO_NEEDS
   :concerns: TOOL_UBC
   :evd_kind: measurement
   :observed_on: 2026-09-19
   :observation: On ubc 0.35.0 an external needs file holding zero needs checked clean, and a missing one failed the check; a test_case imported from one linked into the graph.

   Wired as one ``[[needs.external_needs]]`` entry with a ``base_url``. The
   envelope is the one ``ubc build needs`` writes: ``current_version``, then
   ``versions``, then the needs keyed by id. With no needs in it, the check
   passed with nothing printed. With one ``test_case`` verifying a real
   component requirement, the case appeared in Cypher with its ``verifies``
   relationship across the boundary. With the file absent, the check failed
   with ``needs.external``, saying the source contributed no needs.

   So an import can be wired before the first test has run, but its file has to
   exist from then on.

   How loudly it has to exist is sharpened by ``EVD_EXTERNAL_MISSING_WARNS``,
   taken later against the same version: the diagnostic is a warning rather
   than an error, so the deny level decides whether it stops anything.

.. evd:: A missing external needs file is a warning, not an error
   :id: EVD_EXTERNAL_MISSING_WARNS
   :concerns: TOOL_UBC
   :evd_kind: measurement
   :observed_on: 2026-09-19
   :observation: On ubc 0.35.0 a wired external needs file that was deleted produced one needs.external warning: the check exited 1 by default and under --deny warning, and exited 0 under --deny error.

   Taken by deleting ``docs/test-runs.json`` from the wired project and running
   the check at each deny level in turn, then restoring it. The message says the
   file could not be opened and that the source contributed no needs.

   It matters because every gate here passes ``--deny warning``, so the file is
   effectively mandatory - but that is the gates' doing rather than the tool's,
   and a project checking at ``--deny error`` would import nothing and say so
   only in passing. The decision to commit the file rests on this being loud
   where it is read, not on it being an error.

.. evd:: Stable cargo test cannot write a JUnit report
   :id: EVD_STABLE_NO_JUNIT
   :concerns: TOOL_CARGO, TOOL_NEXTEST
   :evd_kind: measurement
   :observed_on: 2026-09-19
   :observation: On cargo 1.96.0 stable, cargo test refused the junit output format as accepted only on the nightly compiler with unstable options, and ran no test.

   Run in this workspace as ``cargo test --lib -- --format junit``. It exited
   101 before running anything, with the error that the format "is only
   accepted on the nightly compiler with -Z unstable-options". Test results
   reach the requirements graph through a report of this kind, so on stable
   Rust the built-in runner cannot supply them.

.. evd:: nextest fails a test that never finishes
   :id: EVD_NEXTEST_TIMEOUT
   :concerns: TOOL_NEXTEST
   :evd_kind: measurement
   :observed_on: 2026-09-19
   :observation: Under a slow-timeout of 10 s terminating after two periods, nextest 0.9.145 killed a test that could not finish at 20.0 s, exited 100, and recorded a failure of type test timeout in its JUnit report.

   Taken with the configuration in ``.config/nextest.toml``, after disabling the
   lineage walker's record of contexts already visited, so that the stack of 64
   diamonds is walked along every one of its two to the 64 paths. Without a
   limit that case never ends; the same walk run outside nextest was still
   running when it was killed after 45 s.

   With ``fail-fast`` off, the rest of the run was still reported: 16 passed and
   2 failed, the other two lineage cases catching the same defect as repeated
   ancestors.

.. evd:: nextest writes no test case for an ignored test
   :id: EVD_NEXTEST_IGNORED_ABSENT
   :concerns: TOOL_NEXTEST
   :evd_kind: measurement
   :observed_on: 2026-09-19
   :observation: cargo-nextest 0.9.145 counted an ignored test as skipped in its run summary and wrote no testcase element for it in the JUnit report, whose own skipped count was zero.

   Taken in a throwaway workspace whose one crate held a passing test, a failing
   one, an ignored one, a ``should_panic`` test that did not panic, a test
   inside a ``tests`` module, an integration test and a test in a binary
   target. Both failures were written as ``failure``; neither was an ``error``.

   So a run read from this report was never skipped: a test that did not run is
   absent from the report rather than recorded as not having run. An importer
   therefore has two outcomes to record, not three.

   The binary target's test was named with ``classname``
   ``<crate>::bin/<binary>``, which carries a slash - a character no identifier
   in this project may hold. The two naming rules of
   ``EVD_NEXTEST_TEST_PATHS`` held again: the test in the ``tests`` module kept
   that segment, and the integration test was named by its file.

.. evd:: The version in an external needs file is not checked
   :id: EVD_EXTERNAL_VERSION_FREE
   :concerns: TOOL_UBC
   :evd_kind: measurement
   :observed_on: 2026-09-19
   :observation: On ubc 0.35.0 an external needs file imported the same need under a current_version of 0.0.0, 9.9.9 or the empty string, and a file with no current_version key failed the check.

   Wired as in ``EVD_EXTERNAL_ZERO_NEEDS``, with one ``test_case`` verifying a
   real component requirement, and this project's own version being 0.0.0. Under
   each of the first three the case appeared in Cypher with its ``verifies``
   relationship. Without the key the check failed with ``needs.external``,
   saying the file is not valid needs JSON and that the source contributed no
   needs.

   So a file written by a tool can carry one fixed version instead of following
   the project's, which would otherwise change the file on every release.

.. evd:: Schema rules reach needs imported from a file
   :id: EVD_RULES_REACH_IMPORTED_RUNS
   :concerns: TOOL_UBC
   :evd_kind: measurement
   :observed_on: 2026-09-19
   :observation: On ubc 0.35.0 three rules written for test runs fired on runs imported from JSON: a missing outcome, an id without its prefix, and a run executing a component requirement rather than a test case.

   Taken with the importer's own output for this workspace's 19 tests, wired as
   an external source with a ``base_url`` and then altered by hand in three
   places. Unaltered, the same file checked clean, which is what makes the three
   failures mean something.

   It matters because every fixture in ``docs-selftest/`` is a document, while
   every real run arrives as JSON. Without this, the rules would be known to
   hold only for needs nobody will write by hand.

.. evd:: The source's comments, counted
   :id: EVD_SOURCE_COMMENTS_COUNTED
   :evd_kind: measurement
   :observed_on: 2026-09-25
   :observation: At 5ad676a the Rust source held 19,371 lines, 3,552 of them comments, in 1,174 blocks; 672 blocks ran over a line, 3,050 lines together, and 187 of those named a need id in prose. 74 lines were code markers.

   A block is a run of consecutive lines starting ``//``, ``///`` or ``//!``,
   one kind at a time, code markers left out. Of the blocks over a line, 329
   were outside tests (1,952 lines, 163 naming an id) and 343 in them (1,098
   lines, 24 naming an id). By crate: 469 in ``agconflo-core``, 180 in
   ``agconflo-lua`` and 23 in ``junit-to-needs``. An id is any word starting
   with one of this project's need prefixes.

.. evd:: A code marker can carry a second list link
   :id: EVD_CODELINKS_SECOND_LIST
   :concerns: TOOL_UBC
   :evd_kind: measurement
   :observed_on: 2026-09-25
   :observation: On ubc 0.35.0 a oneline marker with a second list field after implements gave both links, [] left the first empty, a trailing list could be left out, and a dead id in the second list failed the check.

   Taken in a scratch clone with ``follows`` declared as a link and as a fifth
   ``list[str]`` field of both crates' ``needs_fields``. The marker
   ``@Both lists given,IMPL_PROBE_BOTH,impl,[CREQ_ROSTER_ROLE_TO_MODEL],[DEC_WINDOW_IS_A_CONTEXT]``
   had an ``implements`` and a ``follows`` relationship in Cypher, and a list of
   two decisions gave two ``follows``. A marker naming ``DEC_NOT_THERE`` in the
   second list was ``needs.dead_link``, which fails at ``--deny warning``. A
   marker naming only a decision was refused by the existing rule that an
   implementation implements a component requirement.

.. evd:: A code marker can make a need of a second type
   :id: EVD_CODELINKS_SECOND_TYPE
   :concerns: TOOL_UBC
   :evd_kind: measurement
   :observed_on: 2026-09-25
   :observation: On ubc 0.35.0 a oneline marker naming a second declared need type in its type field became a need of that type with its follows link; a type registered as code collided with a built-in directive.

   Same clone. With a type registered under the directive ``code``, the marker
   ``@Only a decision,CODE_PROBE_DEC_ONLY,code,[],[DEC_WINDOW_IS_A_CONTEXT]``
   gave a need with a ``follows`` relationship and nothing else. The check also
   reported ``config.conflicting_content_model``: the registration was ignored
   for documents, since ``code`` is a built-in directive, and at
   ``--deny warning`` that fails.

.. evd:: A code marker with a comma in its title vanishes
   :id: EVD_CODELINKS_COMMA_DROPS_MARKER
   :concerns: TOOL_UBC
   :evd_kind: measurement
   :observed_on: 2026-09-25
   :observation: On ubc 0.35.0 a oneline marker whose title held a comma produced no need and no diagnostic, while a marker written in a /// doc comment produced its need.

   Same clone. ``@A title, with a comma,IMPL_PROBE_COMMA,impl,[...]`` matched
   no need by its id, and no need whose title began ``A title``; the check was
   clean. The comma splits the title into two fields, so every field after it
   moves one place and the marker is no longer one. Nothing reports that, so a
   marker's shape can be held only by something that reads the source itself.

.. evd:: A need written inside a comment is not read
   :id: EVD_CODELINKS_MARKED_RST_INERT
   :concerns: TOOL_UBC
   :evd_kind: measurement
   :observed_on: 2026-09-25
   :observation: On ubc 0.35.0 a need directive between marked-rst sequences in a Rust comment never reached the graph, in // lines or a block comment, with or without oneline markers; 0.35.0 was the newest release offered.

   Same clone, with ``get_rst = true``. ``ubc config`` showed the option and the
   sequences taken. Tried with the default ``@rst`` and ``@endrst``, which the
   check warns overlap the oneline marker's ``@``, and with ``<rst>`` and
   ``</rst>``, which it accepts silently; as ``//`` lines and inside
   ``/* */``; with oneline markers on and off. The need's id matched nothing in
   Cypher each time, and the check was otherwise clean. ``ubc agent-skill``
   documents no such feature.

   The download server gave 200 for 0.35.0 and 403 for 0.35.1, 0.35.2, 0.36.0,
   0.36.1, 0.37.0, 0.38.0, 0.40.0 and 1.0.0, so no newer release was there to
   try.

.. evd:: A query of the graph tells a link from a mention, and joins in one line what the files need a script for
   :id: EVD_GRAPH_TELLS_LINK_FROM_MENTION
   :concerns: TOOL_UBC
   :evd_kind: measurement
   :observed_on: 2026-09-26
   :observation: Of six lines naming DEC_STEP_USER_NEVER_ROOT, one query found the one link among five prose mentions, and one query gave the 19 cases of the sandbox's 15 requirements with outcomes, as a 26-line script over three sets of files did.

   Taken at ``e7980c0`` against ubc 0.35.0. ``grep -rIn`` over ``docs`` and
   ``crates`` found the id on three lines of ``decisions/tools``, two of
   ``decisions/changes`` and one of ``features/environment``, and without
   ``-I`` it also reported matches in the binary index under
   ``docs/.ub_cache``. ``MATCH (a)-[r]->(d) WHERE d.id = ... RETURN a.id,
   type(r)`` returned one row: ``DEC_STEP_USER_ROOT_INCLUDED``, ``supersedes``.
   The other five are prose naming it, which no query follows and grep cannot
   tell from a link.

   The second question was which test cases verify a requirement allocated to
   ``COMP_SANDBOX``, and how each last ran. One query, from ``test_run``
   through ``executes``, ``verifies`` and ``allocated_to``, returned 19 rows
   over 15 requirements, all passed. A script reading ``components/*.rst``
   for the requirements, ``tests/*.rst`` for their cases and
   ``test-runs.json`` for the outcomes gave the same 19 rows, compared with
   ``diff``.

   A third question, which code follows a superseded decision, was answered
   by a query with no rows. That answer was believed only once two controls
   returned rows: 9 decisions superseded, as ``grep`` of ``dec_status`` also
   counted, and 213 links following accepted ones.

.. evd:: A Cypher query naming what the graph lacks answers nothing and succeeds unless strict
   :id: EVD_CYPHER_EMPTY_UNLESS_STRICT
   :concerns: TOOL_UBC
   :evd_kind: measurement
   :observed_on: 2026-09-26
   :observation: ubc query cypher gave [] and exit 0 for a label the graph lacks, with a warning on stderr, and exit 1 under --strict, while a well-formed query matching nothing gave [] and exit 0 either way.

   ubc 0.35.0, run from the repository root with ``--project docs -f json``.
   The label was ``not_a_real_type``; ubc wrote "unknown label" to standard
   error in both runs. The well-formed query asked for a decision of an id
   that does not exist. So ``--strict`` tells a query that could never match
   from one that did not, and nothing tells an empty answer from a wrong one
   but a control that should return rows.

.. evd:: A need's content in the graph is its body as written
   :id: EVD_CONTENT_IS_THE_BODY
   :concerns: TOOL_UBC
   :evd_kind: measurement
   :observed_on: 2026-09-26
   :observation: For all 926 needs written in docs, the graph's content was their body exactly as written, markup included, the longest at 4506 characters, while implementations, traces and test runs had none.

   ubc 0.35.0, one query returning every need's id, type and ``content``,
   compared with each directive's body in the ``.rst`` files: the lines after
   its options, indented three spaces, dedented and stripped of blank lines
   at either end. All 926 were equal, all 926 non-empty, among them
   ``DEC_CHANGE_MODEL_WINDOW`` at 4506 characters and bodies of bullet
   lists, bold text and literals, which came back as reStructuredText and
   not rendered. The 310 test runs, 116 implementations and 70 traces come
   from the test report and the code's markers and carry no body. A body
   edited on disk was in the next query's answer with nothing rebuilt.

.. evd:: A regular expression over a need's content stops at a line break unless told otherwise
   :id: EVD_REGEX_STOPS_AT_A_LINE_BREAK
   :concerns: TOOL_UBC
   :evd_kind: measurement
   :observed_on: 2026-09-26
   :observation: n.content =~ ".*nobody.*" matched no need and exited 0 under --strict, where "(?s).*nobody.*" and CONTAINS "nobody" matched the 45 needs whose text a search of the files found, and CONTAINS matched case as written.

   ubc 0.35.0 with ``--strict``. Every body runs over more than one line, and
   ``.`` in ubc's regular expressions does not match a line break, so a
   pattern that must cross one matches nothing; ``(?s)`` lets it. The 45
   were compared with the needs whose directive block names ``nobody`` in the
   ``.rst`` files, and were the same. ``CONTAINS "Nobody"`` matched none,
   ``toLower(n.content) CONTAINS "nobody"`` and ``=~ "(?is).*NOBODY.*"`` the
   45. For ``setuid``, ``content`` alone matched one need and the files two:
   the other names it in its observation, and ``any(f IN [n.title,
   n.statement, n.observation, n.content] WHERE f CONTAINS "setuid")``
   matched both.

.. evd:: A unit-test binary runs from outside deps/ since cargo 1.100
   :id: EVD_TEST_BINARY_OUTSIDE_DEPS
   :concerns: TOOL_CARGO
   :evd_kind: measurement
   :observed_on: 2026-12-04
   :observation: With cargo 1.100.1 the agconflo-core unit-test binary ran from target/debug/build/agconflo-core/<hash>/out/, where cargo 1.96.0 ran it from target/debug/deps/.

   Taken on the development machine with both toolchains installed side by
   side, each building into a target directory of its own. On 1.96.0 the
   compile-fail cases passed; on 1.100.1 the three test functions holding
   them failed, each because the test binary's path held no ``deps``
   directory. CI, which takes the runner image's ``stable``, failed the same
   three with the same message on a branch that changed only ``CLAUDE.md``.
   Cargo's documentation calls the build directory's layout internal and
   subject to change, and dates this change to 1.100.0. The target directory
   is a field of ``cargo metadata``'s output, which it documents.

.. evd:: A snippet project with no lock file resolves apart from the repository's
   :id: EVD_SNIPPET_PROJECT_RESOLVED_AFRESH
   :concerns: TOOL_CARGO
   :evd_kind: measurement
   :observed_on: 2026-12-12
   :observation: With no lock file of its own, a compile-fail case's project was built with equivalent 1.0.3 where the repository pins 1.0.2, and with the pinned serde_core 1.0.229 yanked its check stopped with "version 1.0.229 is yanked".

   CI passed on ``main`` on 2026-12-04 and failed those three functions on
   2026-12-12 on a branch that changed only documents (run 48984773549: 413
   run, 410 passed, 3 failed). crates.io gives 2026-12-08 as the day
   ``serde_core 1.0.229`` was yanked. The workspace itself still built: a
   version a lock file pins may be a yanked one, and a fresh resolution may
   not choose it.

   Taken again on the development machine. With a target directory holding no
   earlier snippet project and a cargo home filled that day by ``cargo fetch
   --locked``, the three functions failed with CI's message. With the
   machine's usual cargo home, whose index was older than the yank, they
   passed, and the lock file cargo had written for a snippet's project named
   ``equivalent 1.0.3``.

   With the repository's lock file written into each project before its
   check, all three passed in both, and the project's lock file named
   ``equivalent 1.0.2``. ``cargo check --offline --locked`` on such a project
   stopped with "cannot update the lock file ... because --locked was passed".

.. evd:: A check given a path filters what it reports
   :id: EVD_CHECK_PATH_ONLY_FILTERS
   :concerns: TOOL_UBC
   :evd_kind: measurement
   :observed_on: 2026-12-12
   :observation: With a decision lacking its fields planted in docs/decisions, ubc check --deny warning stakeholder/context.rst printed No errors found. and exited 0, where the same check without a path reported the planted need and exited 1.

   Measured on ubc 0.35.0 from inside ``docs/``, the planted need removed
   afterwards. With a path, ubc printed "``ubc check`` now resolves the whole
   project; pass ``--per-file`` for the previous per-file behaviour" before
   its verdict: the whole project is resolved, and what lies outside the path
   is left out of the report. That notice is the only sign.

.. evd:: A source.include override resolves from the current directory
   :id: EVD_INCLUDE_RESOLVES_FROM_THE_CWD
   :concerns: TOOL_UBC
   :evd_kind: measurement
   :observed_on: 2026-12-12
   :observation: A query of docs-selftest with -c source.include naming one fixture counted 0 needs run from the repository root and 13 run from inside docs-selftest, exit 0 both times.

   Measured on ubc 0.35.0 with ``fixtures/ok_knowledge.rst``, which holds 13
   needs. The override is resolved against the directory the command runs in,
   not against ``--project``, so from anywhere else it names no file, and a
   query over no needs answers as a clean result.

.. evd:: A Cypher regular expression matches the whole value
   :id: EVD_CYPHER_REGEX_WHOLE_VALUE
   :concerns: TOOL_UBC
   :evd_kind: measurement
   :observed_on: 2026-12-12
   :observation: Of 43 stakeholder requirements, statement =~ "shall" matched 0 and ".*shall.*" matched 43, and id =~ ".*\bSELF.*" matched 0 needs where ".*SELF.*" matched 3.

   Measured on ubc 0.35.0 against ``docs/``. ``=~`` holds a pattern to the
   whole value, unlike the patterns of ``schemas.json``, which search; and
   ``\b`` matches nothing, most likely because a Cypher string reads it as a
   backspace before the pattern sees it. A gate written with either mistake
   passes by matching nothing.

.. evd:: A stray key in the configuration is dropped without a word
   :id: EVD_STRAY_CONFIG_KEY_DROPPED
   :concerns: TOOL_UBC
   :evd_kind: measurement
   :observed_on: 2026-12-12
   :observation: A key ubc does not know, added under [needs] in docs/ubproject.toml, left ubc check --deny warning at No errors found. and exit 0, and did not appear in the output of ubc config.

   Measured on ubc 0.35.0, the key removed afterwards. Only ``ubc config``
   shows whether a setting took: a misspelt or misplaced key - a bare key
   appended at the end of a TOML file belongs to the table before it - is
   indistinguishable from a correct one by the check.

.. evd:: An absent property is null on both sides of a test
   :id: EVD_ABSENT_PROPERTY_IS_NULL
   :concerns: TOOL_UBC
   :evd_kind: measurement
   :observed_on: 2026-12-12
   :observation: Of 43 stakeholder requirements, none with an observation field, observation =~ ".*" matched 0 and NOT observation =~ ".*" matched 0 as well.

   Measured on ubc 0.35.0 against ``docs/``. A property a need lacks compares
   as null, neither true nor false, so the need drops out of a test and of its
   negation alike: a Cypher gate cannot find a missing field, only a wrong
   one. A missing field is a ``required`` rule of ``schemas.json``.

.. evd:: contains passes a list holding one right target among wrong ones
   :id: EVD_CONTAINS_MISSES_A_MIXED_LIST
   :concerns: TOOL_UBC
   :evd_kind: measurement
   :observed_on: 2026-12-12
   :observation: A rule whose during list named an activity and a tool was reported once, by the items half of its network rule, while the contains half passed it for holding one target of the right type.

   Seen on ubc 0.35.0 in ``docs-selftest/fixtures/rule_knowledge_links.rst``,
   whose ``RULE_KL_MIXED_ACTIVITY`` is reported in its expected output only as
   ``local_fail`` of ``rule-must-apply-during-an-activity``, where the rule
   applying during nothing, ``RULE_KL_NO_ACTIVITY``, is reported as
   ``contains_too_few``. Each half catches what the other passes: presence by
   ``contains`` with ``minContains``, the type of every target by ``items``.

.. evd:: ubc grants no licence in a linked worktree
   :id: EVD_UBC_NO_GRANT_IN_A_WORKTREE
   :concerns: TOOL_UBC, TOOL_GIT
   :evd_kind: measurement
   :observed_on: 2026-12-12
   :observation: In a linked git worktree of the repository's clone, ubc check refused with Not determined to be an open source project and Requires active license, the 122 files over the free tier of 5.

   Measured with ubc 0.35.0 on the host, the worktree removed afterwards; the
   clone it was made from checked clean. ``EVD_UBC_REFUSES_A_WORKTREE`` is the
   same refusal inside a container.

.. evd:: ubc grants no licence in a clone whose origin is a local path
   :id: EVD_UBC_NO_GRANT_FOR_A_LOCAL_ORIGIN
   :concerns: TOOL_UBC, TOOL_GIT
   :evd_kind: measurement
   :observed_on: 2026-12-12
   :observation: In a fresh clone of a local clone, ubc check exited 1 with Not determined to be an open source project; after git remote set-url origin to the GitHub URL it exited 0 with No errors found.

   Measured with ubc 0.35.0 on the host at ``b05d11f``: ``git clone`` of the
   working clone, whose ``origin`` is then that clone's path, and
   ``docs/.ub_cache`` removed before each run so no earlier grant answered.
   Set back to the local path, it refused again. Seen first as a confound in
   ``EVD_TRUST_FILE_MOUNTS_READ_ONLY``.

.. evd:: git does not show a setuid bit set on a tracked file
   :id: EVD_GIT_BLIND_TO_SETUID
   :concerns: TOOL_GIT
   :evd_kind: measurement
   :observed_on: 2026-12-12
   :observation: After chmod 4755 of a tracked file committed as 755, git diff printed nothing and git status listed nothing, while find -perm -4000 listed the file.

   Measured on the host in a scratch repository. On a file committed as
   644 the same chmod showed in ``git diff`` only as ``new mode 100755``:
   git records the execute bit of a file and no other mode bit.

.. evd:: ubc does not enforce a type's prefix
   :id: EVD_UBC_PREFIX_NOT_ENFORCED
   :concerns: TOOL_UBC
   :evd_kind: measurement
   :observed_on: 2026-08-17
   :observation: A feat_req given the id STKH_MISPLACED passed every check ubc makes of its own, the prefix declared for its type notwithstanding.

   Recorded in the comment on the types of ``docs/ubproject.toml`` from
   ``e53ac7c`` and moved here on 2026-12-13. A schema rule per type holds the
   prefix instead, proved by the fixture ``rule_id_prefix``.

.. evd:: ubc generates an id for a need written without one
   :id: EVD_UBC_ID_GENERATED_BY_DEFAULT
   :concerns: TOOL_UBC
   :evd_kind: measurement
   :observed_on: 2026-08-16
   :observation: With id_required left at ubc's default of false, a need written with no id was accepted and given an id generated from its content.

   Recorded in ``docs/ubproject.toml`` from ``dc8e8b7`` and moved here on
   2026-12-13. The fixture ``id_required`` holds the refusal the setting
   turns on.

.. evd:: ubc's default id pattern is anchored only at its start
   :id: EVD_UBC_DEFAULT_ID_REGEX_UNANCHORED
   :concerns: TOOL_UBC
   :evd_kind: vendor_doc
   :observed_on: 2026-08-16
   :observation: ubc's default id_regex is ^[A-Z0-9_]{5,}, anchored at its start alone, so an id followed by any other text, as STKH_FOO benign-looking-typo, matches it.

   Recorded in ``docs/ubproject.toml`` from ``dc8e8b7`` and moved here on
   2026-12-13. The fixture ``id_regex`` holds the project's own pattern.

.. evd:: A field value wrapped onto a second line keeps the newline
   :id: EVD_UBC_FIELD_VALUE_KEEPS_NEWLINE
   :concerns: TOOL_UBC
   :evd_kind: measurement
   :observed_on: 2026-08-17
   :observation: A statement wrapped onto a second line kept a literal newline in its value, and so failed every anchored grammar rule, with a message naming the grammar rather than the break.

   Recorded in ``docs/ubproject.toml`` from ``e53ac7c`` and moved here on
   2026-12-13.

.. evd:: Two link keys in one network_back rule must both hold
   :id: EVD_UBC_NETWORK_BACK_IS_AND
   :concerns: TOOL_UBC
   :evd_kind: measurement
   :observed_on: 2026-08-17
   :observation: A validate.network_back holding two link keys required both of them, so no single rule could accept one link type or the other.

   Recorded in ``docs/ubproject.toml`` from ``e53ac7c`` and moved here on
   2026-12-13.

.. evd:: An enum's message names two values and counts the rest
   :id: EVD_UBC_ENUM_MESSAGE_TRUNCATES
   :concerns: TOOL_UBC
   :evd_kind: measurement
   :observed_on: 2026-12-13
   :observation: A value outside an enum of seven was reported as not one of the first two values or 5 other candidates, so a fixture's expected output pins two values and the count.

   Read in ``docs-selftest/expected/rule_usage.txt``, whose ``written_in``
   value ``readme`` is reported against ``"manifest", "models" or 5 other
   candidates``. A changed value set still moves a fixture's expected output
   through the count.

.. evd:: A needs key written after the types lands in the last of them
   :id: EVD_UBC_BARE_KEY_LANDS_IN_THE_LAST_TABLE
   :concerns: TOOL_UBC
   :evd_kind: measurement
   :observed_on: 2026-08-17
   :observation: A key meant for the needs table, written at the end of ubproject.toml, belonged by TOML's rules to the last needs.types entry and was ignored: the project ran with no schema rules and checked clean.

   Recorded in ``docs/ubproject.toml`` from ``e53ac7c`` and moved here on
   2026-12-13. ``EVD_STRAY_CONFIG_KEY_DROPPED`` is the same silence for a key
   ubc does not know, and ``RULE_CONFIG_CHANGE_SEEN_IN_UBC_CONFIG`` the check
   that catches both.

.. evd:: A project extending the configuration inherits its rules
   :id: EVD_SELFTEST_EXTENDS_THE_CONFIGURATION
   :concerns: TOOL_UBC
   :evd_kind: measurement
   :observed_on: 2026-08-17
   :observation: A project whose ubproject.toml extends docs/ubproject.toml inherited its need types, links, fields, id settings and schema rules, with relative paths resolved against the extended file.

   Recorded in ``docs-selftest/ubproject.toml`` from ``e53ac7c`` and moved
   here on 2026-12-13. Its codelinks configuration is inherited too, and
   harmlessly (``EVD_CODELINKS_FREE_TIER``).

.. evd:: The imported test runs must be cleared for the fixtures
   :id: EVD_SELFTEST_EXTERNAL_NEEDS_CLEARED
   :concerns: TOOL_UBC
   :evd_kind: measurement
   :observed_on: 2026-09-20
   :observation: Inherited, the test runs' external needs loaded into every fixture and added 38 errors and 19 warnings of dead links named by an absolute path; an empty external_needs list cleared them.

   Recorded in ``docs-selftest/ubproject.toml`` from ``ff9f83b`` and moved
   here on 2026-12-13; ``ubc config`` then reported no external source, and
   removing the empty list turned every fixture red.

.. evd:: The runner's Docker tests take 10 to 18 s under load, two were killed at 20 s
   :id: EVD_DOCKER_TESTS_NEAR_THE_LIMIT
   :concerns: TOOL_NEXTEST, TOOL_DOCKER
   :evd_kind: measurement
   :observed_on: 2026-12-18
   :observation: Ten runs of agconflo-runner's tests beside a run of the issue workflow: sandbox::engines_named_apart took 13.3 to 18.1 s, copy_view 10.5 to 13.1 s; once two were killed at 20 s, as engines_named_apart was in a commit hook's run.

   On the development machine, the issue workflow running its stages beside
   the tests. ``performer::text_kept_exactly``, killed at 20 s on CI once
   (Felix-Ruh/agconflo-issues#14), took 2.8 to 5.8 s. The round with the two
   kills ran alongside a commit hook's whole run, which killed
   ``sandbox::engines_named_apart`` at 20 s itself; that hook's next run
   passed, its slowest tests ``engines_named_apart`` at 15.8 s and, of
   ``agconflo-cli``, ``command::killed_tool_step_performed_alone`` at 10.6
   s. The issue workflow's run on Felix-Ruh/agconflo-issues#41, its baseline
   the whole commit hook in a tool step while those rounds ran, had
   ``command::tool_kept_to_its_grant`` of ``agconflo-cli`` and
   ``sandbox::confined_to_grants`` killed at 20 s, and ended with status 4
   before any change. Of the crates' tests only those of
   ``agconflo-runner`` and ``agconflo-cli`` start containers.
   ``.config/nextest.toml`` says the slowest test takes under a second; the
   tests starting containers and engines take seconds to tens of seconds,
   by how loaded the machine's Docker is.

.. evd:: A test that takes seconds ran past a minute on CI, stalled
   :id: EVD_TEXT_KEPT_EXACTLY_STALLS
   :concerns: TOOL_NEXTEST, TOOL_DOCKER
   :evd_kind: measurement
   :observed_on: 2026-12-18
   :observation: On CI at 93821b5, performer::text_kept_exactly ran past 60 s and was killed, printing nothing, where it had taken 1.1 to 1.9 s on CI and 2.8 to 5.8 s on the development machine under load.

   Felix-Ruh/agconflo-issues#14's test, on the first CI run giving
   ``agconflo-runner`` a minute (``DEC_CONTAINER_TESTS_GIVEN_A_MINUTE``); the
   runs before and after it, at ``d06500f`` and ``554178a``, passed. It
   writes and reads eight texts, each step a ``docker exec -i`` under the
   wrapper's own ``timeout``, so a command stalled inside the container
   would have ended; what waits without a bound is the ``docker`` command
   itself or the making of the container. A run of it killed at 20 s on the
   development machine that morning left its container running for seven
   hours (Felix-Ruh/agconflo-issues#50). A stall is not slowness, and no
   limit cures it; which of the kills in ``EVD_DOCKER_TESTS_NEAR_THE_LIMIT``
   were stalls is not known.

.. evd:: Git hands a commit hook the repository by absolute paths, from a plain clone too
   :id: EVD_GIT_HANDS_A_HOOK_THE_REPOSITORY
   :concerns: TOOL_GIT
   :evd_kind: measurement
   :observed_on: 2026-12-22
   :observation: Git 2.55.0 gave a commit hook GIT_DIR and GIT_INDEX_FILE as absolute paths in a linked worktree, and in the main checkout an absolute GIT_INDEX_FILE for commit -a and commit -- path, .git/index for a plain commit.

   A hook printing its environment, in a repository made for it. The index
   named is a temporary one, ``index.lock`` for ``commit -a`` and
   ``next-index-<pid>.lock`` for ``commit -- path``, and is what the commit is
   then made from. ``git rebase --exec`` and an alias running a shell command
   were given ``GIT_DIR`` in a linked worktree too, and not in the main
   checkout.

.. evd:: The tests of a commit from a linked worktree rewrote its repository
   :id: EVD_HOOK_TESTS_REWROTE_THE_REPOSITORY
   :concerns: TOOL_GIT, TOOL_CARGO, TOOL_NEXTEST
   :evd_kind: measurement
   :observed_on: 2026-12-22
   :observation: At 5d9ae17 an empty commit from a linked worktree set core.bare to true, moved its branch to a commit named base with 2 of 741 files, and made refs/issue/base; all 1027 tests passed.

   In a throwaway clone with no remote, its config, refs and indexes compared
   before and after. The commit itself ended in "cannot lock ref 'HEAD'". The
   test is ``guard_read_from_the_base_commit`` of ``workflow-edit``, the one
   Rust test that builds a repository with plain git commands. With the
   variables unset before cargo, the same commit landed, empty, and nothing
   else differed.

.. evd:: The tests of commit -a wrote their files into the commit
   :id: EVD_COMMIT_ALL_TOOK_THE_TESTS_FILES
   :concerns: TOOL_GIT, TOOL_CARGO, TOOL_NEXTEST
   :evd_kind: measurement
   :observed_on: 2026-12-22
   :observation: At 5d9ae17 git commit -a in a main checkout failed on an invalid object of the tests; where the tests of a commit from a worktree had left that object before, it landed with 2 files of 741 and exit status 0.

   In the same throwaway clone, one line of ``rustfmt.toml`` changed. The
   tests' ``git add -A`` wrote their two files over the index the commit was
   being made from (``EVD_GIT_HANDS_A_HOOK_THE_REPOSITORY``). The objects of
   those files lay in the tests' own repository, so the commit was refused;
   once the tests of a commit from a worktree had written the same objects
   into this one, it landed. With the variables unset before cargo, the
   commit held the one changed line and all 741 files.

.. evd:: Git runs no commit hook for a merge, a rebase or a cherry-pick
   :id: EVD_COMMIT_HOOK_NOT_RUN_FOR_A_MERGE
   :concerns: TOOL_GIT
   :evd_kind: measurement
   :observed_on: 2026-12-23
   :observation: Git 2.55.0 ran the pre-commit hook for git commit and git commit --amend, and not for the commits git merge, git rebase and git cherry-pick made; git push ran the pre-push hook once for three branches.

   A throwaway repository whose two hooks write their names into a file, one
   of each command, none of them stopping on a conflict.

.. evd:: The command did not compile for Windows, for what signal-hook leaves out there
   :id: EVD_NO_SIGNAL_ITERATOR_ON_WINDOWS
   :concerns: TOOL_CARGO
   :evd_kind: measurement
   :observed_on: 2026-12-23
   :observation: At 6dc50e0 cargo check for x86_64-pc-windows-gnu refused agconflo-cli for two names of signal-hook 0.4.6 that crate leaves out on Windows, SIGHUP and the module iterator, and passed the crates it is built from.

   Both came with ``PR_149`` on 2026-12-18, and every check since was green: they
   compile for Linux alone. Two tools that run in Linux containers alone,
   ``workflow-edit`` and ``workflow-stub``, were refused for ``std::os::unix``,
   and so was one helper of the command line's tests. With the libraries built,
   the check of the rest took 5 s here; from nothing, 49 s for the command alone.

   What signal-hook has on Windows is ``flag`` and ``low_level``, over the
   signals of the C library there, SIGINT and SIGTERM among them.

.. evd:: On Windows the command is built, starts, and stops waiting on a signal
   :id: EVD_COMMAND_BUILT_ON_WINDOWS
   :concerns: TOOL_CARGO
   :evd_kind: measurement
   :observed_on: 2026-12-23
   :observation: At 38c0190 a GitHub runner with Windows Server 2025 built the command for x86_64-pc-windows-msvc with Rust 1.100.1 and started it, and the tests of its waiting side passed, a SIGINT and a SIGTERM raised there ending the wait.

   Run once, from a branch of its own deleted again, in 4 min. All 417 tests of
   ``agconflo-core`` passed and 178 of 180 of ``agconflo-lua``: two looked for
   "Connection refused", which is Linux's way to say it, and look for "refused"
   since. The tests of the runner and of the binary start Linux containers and
   were not run. Nobody pressed Ctrl-C in a console.
