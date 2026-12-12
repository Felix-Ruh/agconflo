===============================
Rules of changing the metamodel
===============================

How an agent changes the need types, fields, links, schema rules and Cypher
gates the graph is checked against, so that a check it adds is seen to work
and one it changes keeps working. Why the metamodel changes at all is
``STKH_METAMODEL_FROM_NEEDS`` and ``RULE_EXTEND_THE_METAMODEL``.

.. rule:: Every check has a fixture that fails without it
   :id: RULE_EVERY_CHECK_HAS_A_FIXTURE
   :during: ACT_CHANGE_METAMODEL, ACT_TEST
   :derived_from: STKH_METAMODEL_FROM_NEEDS
   :follows: DEC_FIXTURE_PER_RULE
   :supported_by: EVD_SILENT_RULE_DROP, EVD_UBC035_RULE_SHAPES
   :concerns: TOOL_UBC
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: gate
   :statement: An agent shall give every schema rule, field constraint and Cypher gate it adds a fixture that fails without it.

   A wrongly shaped rule is ignored without a word and the project stays
   green, so a rule never seen to fail cannot be assumed to work.
   ``docs-selftest/fixtures/`` holds one need breaking each rule and
   ``docs-selftest/expected/`` the diagnostics it must produce; ``sh
   scripts/docs-selftest.sh`` refuses a rule of ``schemas.json`` that no
   expected output mentions.

.. rule:: A schema rule is proved by neutering its select
   :id: RULE_PROVE_A_RULE_BY_ITS_SELECT
   :during: ACT_CHANGE_METAMODEL, ACT_TEST
   :derived_from: STKH_METAMODEL_FROM_NEEDS
   :refines: RULE_EVERY_CHECK_HAS_A_FIXTURE
   :concerns: TOOL_UBC
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: review
   :statement: An agent shall prove a schema rule by making its select match nothing and never by deleting the rule.

   A rule's place in the array is part of every message it produces, so
   deleting one moves the messages of every rule after it and the proof
   measures that instead.

.. rule:: A new schema rule is appended
   :id: RULE_APPEND_NEW_SCHEMA_RULES
   :during: ACT_CHANGE_METAMODEL
   :derived_from: STKH_METAMODEL_FROM_NEEDS
   :concerns: TOOL_UBC
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: review
   :statement: An agent shall add a schema rule at the end of schemas.json and insert none before existing rules.

   Inserting one re-numbers every rule after it and moves the expected output
   of every fixture they report, for nothing.

.. rule:: A composite keyword is wrapped in allOf
   :id: RULE_WRAP_COMPOSITES_IN_ALLOF
   :during: ACT_CHANGE_METAMODEL
   :derived_from: STKH_METAMODEL_FROM_NEEDS
   :supported_by: EVD_SILENT_RULE_DROP, EVD_UBC035_RULE_SHAPES
   :concerns: TOOL_UBC
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: gate
   :statement: An agent shall wrap every composite keyword of a rule's local validation in allOf.

   Directly under ``validate.local``, ``not`` was once ignored without a word
   and is now refused, taking every other rule in the file down with it;
   inside ``allOf`` it works. A misspelt keyword, and one of the wrong kind
   for its field, are still ignored silently, which only the fixture shows.

.. rule:: A required link is checked for presence and purity
   :id: RULE_PRESENCE_AND_PURITY
   :during: ACT_CHANGE_METAMODEL
   :derived_from: STKH_METAMODEL_FROM_NEEDS
   :supported_by: EVD_CONTAINS_MISSES_A_MIXED_LIST
   :concerns: TOOL_UBC
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: review
   :statement: An agent shall check a required link with contains and minContains for its presence and with items for the type of every target.

   An optional link is typed with ``items`` alone, which never fires on an
   absent link. Several allowed target types are an ``enum`` of types in a
   ``$defs`` entry, which names the types in its message.

.. rule:: A field's enum is a rule
   :id: RULE_ENUM_IS_A_RULE
   :during: ACT_CHANGE_METAMODEL
   :derived_from: STKH_METAMODEL_FROM_NEEDS
   :refines: RULE_EVERY_CHECK_HAS_A_FIXTURE
   :concerns: TOOL_UBC
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: review
   :statement: An agent shall give each enum it declares or changes in ubproject.toml a fixture breaking it.

   A value outside the enum is reported as ``needs.invalid_field_value``, a
   warning, which fails every gate here, since each passes ``--deny warning``.

.. rule:: A configuration change is found in ubc config
   :id: RULE_CONFIG_CHANGE_SEEN_IN_UBC_CONFIG
   :during: ACT_CHANGE_METAMODEL
   :derived_from: STKH_METAMODEL_FROM_NEEDS
   :supported_by: EVD_STRAY_CONFIG_KEY_DROPPED
   :concerns: TOOL_UBC
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: review
   :statement: An agent shall verify a change to ubproject.toml by finding it in the output of ubc config.

   A key ubc does not know, or one landing in the wrong table, passes the
   check unseen.

.. rule:: A Cypher gate returns its offenders and is proved on a fixture
   :id: RULE_GATE_PROVED_ON_A_FIXTURE
   :during: ACT_CHANGE_METAMODEL
   :derived_from: STKH_METAMODEL_FROM_NEEDS
   :refines: RULE_EVERY_CHECK_HAS_A_FIXTURE
   :concerns: TOOL_UBC
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: gate
   :statement: An agent shall write a Cypher gate as a query returning an offender column, with a fixture holding planted offenders and controls.

   A check comparing two needs, which no schema rule can, goes in
   ``scripts/gates/<name>.cypher`` with ``docs-selftest/fixtures/gate_<name>.rst``.
   ``sh scripts/cypher-gates.sh`` proves the gate on its fixture before
   trusting it on ``docs/``: every need whose id contains ``_BAD_`` must be
   reported, and no other may be. The controls matter as much as the
   offenders: the first version of the subject-agreement gate reported five
   valid requirements and missed one wrong one.

.. rule:: A question sometimes answered yes is a report
   :id: RULE_SOMETIMES_YES_IS_A_REPORT
   :during: ACT_CHANGE_METAMODEL
   :derived_from: STKH_METAMODEL_FROM_NEEDS
   :refines: RULE_GATE_PROVED_ON_A_FIXTURE
   :concerns: TOOL_UBC
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: review
   :statement: An agent shall write a check whose honest answer is sometimes yes as a report and not as a gate.

   ``scripts/reports/<name>.cypher`` with a fixture ``report_<name>.rst``,
   proved the same way, its rows printed for a person by ``sh
   scripts/cypher-gates.sh --report``, which CI runs and the commit hook does
   not.

.. rule:: A changed expected output is read before it is kept
   :id: RULE_READ_THE_BLESSED_DIFF
   :during: ACT_CHANGE_METAMODEL, ACT_REVIEW
   :derived_from: STKH_METAMODEL_FROM_NEEDS
   :concerns: TOOL_UBC
   :ears_pattern: ubiquitous
   :audience: all
   :authority: never
   :checked: review
   :statement: An agent shall keep no expected output rewritten by a blessing without reading every line it changed.

   ``sh scripts/docs-selftest.sh --bless`` rewrites every expected output, and
   ``git diff`` is the review. Blessing unread turns a broken rule into an
   expectation, the one way this harness fails while staying green.

.. rule:: An unpredicted change of expected output is asked about
   :id: RULE_ASK_WHEN_EXPECTED_OUTPUT_MOVES
   :during: ACT_CHANGE_METAMODEL
   :derived_from: STKH_METAMODEL_FROM_NEEDS
   :refines: RULE_READ_THE_BLESSED_DIFF
   :ears_pattern: unwanted
   :audience: all
   :authority: ask
   :checked: review
   :statement: If a fixture's expected output moves in a way nobody predicted, then An agent shall stop and ask before keeping it.

.. rule:: No rule is weakened for one's own material
   :id: RULE_NO_RULE_WEAKENED_FOR_OWN_MATERIAL
   :during: ACT_CHANGE_METAMODEL, ACT_AUTHOR_NEED
   :derived_from: STKH_METAMODEL_FROM_NEEDS
   :ears_pattern: ubiquitous
   :audience: all
   :authority: never
   :checked: review
   :statement: An agent shall weaken no rule to let material it wrote pass.

.. rule:: No coverage rule
   :id: RULE_NO_COVERAGE_RULE
   :during: ACT_CHANGE_METAMODEL
   :derived_from: STKH_METAMODEL_FROM_NEEDS
   :ears_pattern: ubiquitous
   :audience: all
   :authority: never
   :checked: review
   :statement: An agent shall add no rule requiring a need to be covered by another before it can be committed.

   It fires on everything not yet built and blocks the first step of writing
   a need down. Coverage is a question for the reports - unimplemented,
   untested, unrun - which gate nothing.

.. rule:: No test kind for a defect-catching test
   :id: RULE_NO_DEFECT_CATCHING_TEST_KIND
   :during: ACT_CHANGE_METAMODEL, ACT_TEST
   :derived_from: STKH_METAMODEL_FROM_NEEDS
   :ears_pattern: ubiquitous
   :audience: all
   :authority: never
   :checked: review
   :statement: An agent shall add no test_kind value for a test that catches a defect.

   Catching a defect is a proof that a test fails against the code before the
   change, not a kind of test; ``test_kind`` declares the positive and the
   error-path kinds, and a property-based test.
