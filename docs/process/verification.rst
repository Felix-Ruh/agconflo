=====================================
Rules of gathering facts and checking
=====================================

How an agent finds out how things are, and how it tells a true result from
one that only looks true. They apply while gathering facts and wherever a
result is checked: testing, reviewing.

.. rule:: Facts come from the repository, not from memory
   :id: RULE_FACTS_FROM_THE_REPOSITORY
   :during: ACT_GATHER, ACT_PLAN
   :derived_from: STKH_SELF_HOSTING, STKH_GRAPH_QUERIED_FIRST
   :ears_pattern: ubiquitous
   :audience: all
   :authority: never
   :checked: review
   :statement: An agent shall plan from what the graph, the files and experiments show and never from a remembered account of how something works.

   Gathering is what reveals that a change has a different shape than its
   request implied. A remembered account - an earlier session's, a summary's,
   one's own - says what someone believed then.

.. rule:: A rule or declaration is read as it stands
   :id: RULE_READ_THE_METAMODEL_AS_IT_STANDS
   :during: ACT_GATHER, ACT_CHANGE_METAMODEL, ACT_AUTHOR_NEED
   :derived_from: STKH_SELF_HOSTING
   :refines: RULE_FACTS_FROM_THE_REPOSITORY
   :concerns: TOOL_UBC
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: review
   :statement: An agent shall read a rule in schemas.json and a declaration in ubproject.toml as they stand before relying on either.

   What a rule checks and which fields and links exist change, and a rule is
   held to its shape, not to what its id suggests.

.. rule:: A thing is probed before it is asserted about
   :id: RULE_PROBE_BEFORE_ASSERTING
   :during: ACT_GATHER, ACT_TEST
   :derived_from: STKH_SELF_HOSTING
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: review
   :statement: An agent shall run a thing over a spread of inputs and read what happens before writing an assertion about it.

   Reasoning alone produces confident wrong answers.

.. rule:: A clean result is suspected first
   :id: RULE_SUSPECT_A_CLEAN_RESULT
   :during: ACT_GATHER, ACT_TEST, ACT_REVIEW
   :derived_from: STKH_SELF_HOSTING
   :ears_pattern: event
   :audience: all
   :authority: do
   :checked: review
   :statement: When a result comes back clean, An agent shall check that something ran before believing it.

   Zero rows, zero diagnostics and exit 0 are what "nothing is wrong" and
   "nothing ran" both look like. Count the rows.

.. rule:: A negative result needs a positive control
   :id: RULE_POSITIVE_CONTROL
   :during: ACT_GATHER, ACT_TEST, ACT_REVIEW
   :derived_from: STKH_SELF_HOSTING
   :refines: RULE_SUSPECT_A_CLEAN_RESULT
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: review
   :statement: An agent shall take a negative result as credible only once a case that should fire has been seen to fire.

   "No diagnostic appeared" means something only after a case that should
   produce one did. ``RULE_CONTROL_BEFORE_AN_EMPTY_ANSWER`` is this rule for a
   query of the graph.

.. rule:: The stimulus is seen to fire
   :id: RULE_STIMULUS_FIRED
   :during: ACT_GATHER, ACT_TEST
   :derived_from: STKH_SELF_HOSTING
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: review
   :statement: An agent shall verify that an experiment's stimulus fired as well as reading its outcome.

   "Nothing was sent" and "it was sent and was harmless" read alike. Better
   still, a stimulus nobody controls is replaced by one the agent does.

.. rule:: A corrected method invalidates its conclusions
   :id: RULE_CORRECTION_INVALIDATES_CONCLUSIONS
   :during: ACT_GATHER, ACT_TEST
   :derived_from: STKH_SELF_HOSTING
   :ears_pattern: event
   :audience: all
   :authority: do
   :checked: review
   :statement: When a method is found to be wrong, An agent shall run again every conclusion that method produced.

   A timing, control or fixture problem found in one result was there for
   every result of that run, not only the one that looked odd.

.. rule:: The failing layer is found before the cause
   :id: RULE_ISOLATE_THE_LAYER
   :during: ACT_GATHER, ACT_TEST
   :derived_from: STKH_SELF_HOSTING
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: review
   :statement: An agent shall establish which layer reported a failure before explaining why it failed.

.. rule:: A recorded measurement is measured again before use
   :id: RULE_MEASURE_AGAIN_BEFORE_BUILDING
   :during: ACT_GATHER, ACT_PLAN
   :derived_from: STKH_SELF_HOSTING
   :refines: RULE_FACTS_FROM_THE_REPOSITORY
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: review
   :statement: An agent shall measure again a recorded measurement it builds on, over wider shapes than the record's.

   A recorded measurement says what somebody looked at, not what is true, and
   one lucky sample is not a property. The five traps of ubc recorded on
   2026-12-12 were measured again before they were written as evidence.

.. rule:: A faster version gives the same answers first
   :id: RULE_SAME_ANSWERS_BEFORE_SPEED
   :during: ACT_TEST
   :derived_from: STKH_SELF_HOSTING
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: review
   :statement: An agent shall check that a version made for speed gives the same answers as the one it replaces before timing it.

.. rule:: Whether the test or the code was wrong is said at once
   :id: RULE_SAY_WHICH_WAS_WRONG
   :during: ACT_TEST, ACT_REPORT
   :derived_from: STKH_SELF_HOSTING
   :ears_pattern: event
   :audience: all
   :authority: do
   :checked: review
   :statement: When a test fails, An agent shall say whether the test or the code was wrong before changing either.
