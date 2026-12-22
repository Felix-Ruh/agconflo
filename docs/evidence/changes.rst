===============================================
Evidence about changes to existing requirements
===============================================

The impact analysis each change record in ``decisions/changes`` rests on, as it
was run: ``sh scripts/impact.sh <ID>`` for each requirement the record changes
or keeps, on the commit named. Re-running one later shows what has moved since.

.. evd:: The impact of a held identifier's refusal
   :id: EVD_IMPACT_RUN_REFUSES_HELD_IDENTIFIER
   :evd_kind: measurement
   :observed_on: 2026-09-24
   :observation: CREQ_RUN_REFUSES_HELD_IDENTIFIER answers to 2 needs, has 10 below it by link and 11 requirements sharing its component, and is named on 10 lines of prose.

   Run on ``71c060b``. Below it: ``IMPL_RUN_HOLDS``, ``IMPL_RUN_PRODUCED``, and
   four test cases with their runs -
   ``TEST_RUN_ACCEPTED_OUTPUTS_ARE_ALL_NEW``,
   ``TEST_RUN_OUTPUT_COMPOSING_ITS_INPUT_IS_ACCEPTED``,
   ``TEST_RUN_PASSED_THROUGH_ARGUMENT_IS_REFUSED`` and
   ``TEST_RUN_PASSED_THROUGH_OUTPUT_IS_REFUSED``. Beside it: every other
   requirement allocated to ``COMP_WORKFLOW_RUN``. No architecture realises a
   component requirement, so none is shared.

.. evd:: The impact of the identity feature's two placing links
   :id: EVD_IMPACT_ONE_CONTEXT_PER_IDENTIFIER_PLACED
   :evd_kind: measurement
   :observed_on: 2026-09-24
   :observation: ARCH_RUN answers to 17 needs and uses components holding 15 requirements. CREQ_RUN_REFUSED_OUTPUT_OUTSTANDING answers to 5, has 7 below it and 11 beside it. Together they are named on 7 lines of prose.

   Run on ``71c060b``. ``ARCH_RUN`` realises ten features, behind which stand
   seven stakeholder requirements, and uses the workflow run and the run
   scheduler. The component requirement has ``IMPL_RUN_PRODUCED`` below it and
   three test cases with their runs:
   ``TEST_RUN_REFUSAL_DOES_NOT_SPEND_THE_BUDGET``,
   ``TEST_RUN_REFUSED_OUTPUT_CAN_BE_FAILED`` and
   ``TEST_RUN_REFUSED_OUTPUT_KEEPS_THE_ACTIVATION``.

   The first run of the analysis on ``ARCH_RUN`` reported nothing above or
   beside it, because the script followed only ``derived_from``, which an
   architecture does not have. ``71c060b`` fixed that before these counts were
   taken.

.. evd:: The impact of the identifier source being the only issuer
   :id: EVD_IMPACT_SOURCE_SOLE_ISSUER
   :evd_kind: measurement
   :observed_on: 2026-09-24
   :observation: CREQ_SOURCE_SOLE_ISSUER answers to 2 needs, has 6 below it by link and 1 requirement sharing its component, and is named on 7 lines of prose.

   Run on ``71c060b``. Below it: ``IMPL_ID_CONTEXT_ID`` and
   ``IMPL_RECORD_SOURCE``, and ``TEST_ID_CANNOT_BE_FORGED`` and
   ``TEST_RECORD_IDENTIFIERS_ONLY_WITH_A_SOURCE`` with their runs. Beside it:
   ``CREQ_SOURCE_NO_REPEAT``. In prose: two lines of ``id.rs`` and one of
   ``record.rs``, two of ``decisions/resume`` and two of
   ``evidence/requirements``.

.. evd:: The impact of performing a script's activations by running it
   :id: EVD_IMPACT_BEHAVIOUR_FROM_SCRIPT
   :evd_kind: measurement
   :observed_on: 2026-09-24
   :observation: FEAT_BEHAVIOUR_FROM_SCRIPT has 18 needs below it, 21 requirements beside it and 6 features sharing its architecture. CREQ_HOST_RUNS_THE_SCRIPT has 9 below it and 16 beside it. Each is named on 2 lines of prose.

   Run on ``71c060b``. Both answer to ``STKH_LIVE_BEHAVIOUR``, the component
   requirement through the feature. Below the feature: two component
   requirements, ``ARCH_BEHAVIOUR``, three code markers, and six test cases with
   their runs; the component requirement's nine are a subset of those.

.. evd:: The impact of refusing a run for a node type nothing performs
   :id: EVD_IMPACT_BEHAVIOUR_REFUSED_BEFORE_START
   :evd_kind: measurement
   :observed_on: 2026-09-24
   :observation: FEAT_BEHAVIOUR_REFUSED_BEFORE_START has 24 needs below it, 2 requirements beside it and 6 features sharing its architecture. CREQ_BEHAVIOURS_REFUSE_MISSING has 8 below it and 5 beside it. They are named on 2 and 6 lines of prose.

   Run on ``71c060b``. Below the feature: four component requirements
   (``CREQ_BEHAVIOURS_EVERY_FAULT``, ``CREQ_BEHAVIOURS_NOTHING_RUN``,
   ``CREQ_BEHAVIOURS_REFUSE_MISSING``, ``CREQ_BEHAVIOURS_REFUSE_UNCOMPILABLE``),
   ``ARCH_BEHAVIOUR``, three code markers, and eight test cases with their runs.
   Beside it: ``CREQ_BEHAVIOURS_PERSON_OR_SCRIPT`` and
   ``CREQ_BEHAVIOURS_REFUSE_TWICE``, which share the behaviour set without
   deriving from it.

.. evd:: The impact of what a model call sends
   :id: EVD_IMPACT_MODEL_WINDOW
   :evd_kind: measurement
   :observed_on: 2026-09-24
   :observation: FEAT_MODEL_WINDOW_IS_THE_PROMPT answers to 1 need and has 9 below it, 20 requirements beside it and 4 features sharing its architecture. CREQ_ROSTER_ONE_MESSAGE answers to 2 and has 3 below it and 4 beside it.

   Run on ``bae081b``. Below the feature: ``CREQ_HOST_PROMPT_IS_A_CONTEXT`` and
   ``CREQ_ROSTER_ONE_MESSAGE``, ``ARCH_MODELS``, ``IMPL_HOST_COMPLETE`` and
   ``IMPL_MODELS_CALL``, and ``TEST_HOST_PROMPT_MUST_BE_A_CONTEXT`` and
   ``TEST_MODELS_PROMPT_SENT_EXACTLY`` with their runs. Beside it: the four
   other requirements of the model roster and the sixteen of the script host.
   The component requirement's three below are ``IMPL_MODELS_CALL`` and
   ``TEST_MODELS_PROMPT_SENT_EXACTLY`` with its run. No line of prose names the
   feature, and the one naming the component requirement is that marker.

   ``CREQ_HOST_PROMPT_IS_A_CONTEXT``, which does not change, was run as well:
   2 above it, 3 below, 16 beside, and 2 lines of prose, both in ``host.rs``.

.. evd:: The impact of counting a run's budget
   :id: EVD_IMPACT_RUN_STOPS_AT_BUDGET
   :evd_kind: measurement
   :observed_on: 2026-09-24
   :observation: CREQ_RUN_STOPS_AT_BUDGET answers to 2 needs, has 9 below it by link and 11 requirements sharing its component, and is named on 3 lines of prose.

   Run on ``bae081b``. Below it: ``IMPL_RUN_STEP``, and four test cases with
   their runs - ``TEST_RUN_ACTIVATIONS_NEVER_EXCEED_BUDGET``,
   ``TEST_RUN_BUDGET_STOPS_AT_THE_LIMIT``,
   ``TEST_RUN_LAST_PERMITTED_ACTIVATION_COMPLETES`` and
   ``TEST_RUN_ZERO_BUDGET_ACTIVATES_NOTHING``. Beside it: every other
   requirement of ``COMP_WORKFLOW_RUN``. In prose: two lines of ``run.rs`` and
   one of ``tests/run``.

.. evd:: The impact of checking an output's declared type
   :id: EVD_IMPACT_RUN_REFUSES_UNDECLARED_OUTPUT
   :evd_kind: measurement
   :observed_on: 2026-09-24
   :observation: CREQ_RUN_REFUSES_UNDECLARED_OUTPUT answers to 2 needs, has 7 below it by link and 11 requirements sharing its component, and is named on 6 lines of prose.

   Run on ``bae081b``. Below it: ``IMPL_RUN_PRODUCED``, and three test cases
   with their runs - ``TEST_RUN_DESIGNATED_UNDECLARED_OUTPUT_IS_REFUSED``,
   ``TEST_RUN_OUTPUT_OF_DECLARED_TYPE_IS_ACCEPTED`` and
   ``TEST_RUN_UNDECLARED_OUTPUT_IS_REFUSED``. Beside it: every other
   requirement of ``COMP_WORKFLOW_RUN``. In prose: two lines of ``run.rs``, one
   of ``scheduler.rs``, one of ``features/behaviour`` and two of ``tests/run``.

.. evd:: The impact of stating the user a tool step runs as by what it may change
   :id: EVD_IMPACT_SANDBOX_STEP_USER
   :evd_kind: measurement
   :observed_on: 2026-09-26
   :observation: CREQ_SANDBOX_STEP_USER answers to 2 needs, has 6 below it by link and 9 requirements sharing its component, and is named on 2 lines of prose.

   Run as ``sh scripts/impact.sh CREQ_SANDBOX_STEP_USER`` on ``0e8fdb1``.
   Above it: ``FEAT_TOOL_KEPT_TO_ITS_GRANT`` and ``STKH_TOOLS_CONFINED``. Below
   it: ``IMPL_SANDBOX_STEP`` and ``IMPL_SANDBOX_STEP_USER``, and
   ``TEST_SANDBOX_STEP_USER`` and ``TEST_SANDBOX_USER_FROM_STATUS`` with their
   runs. Beside it: every other requirement of ``COMP_SANDBOX``. In prose: the
   two markers, both in ``sandbox.rs``. No architecture uses a component it
   is allocated to beyond its own.

.. evd:: The impact of refusing a run for its image and not its engine
   :id: EVD_IMPACT_RUNNER_REFUSES_UNGRANTED
   :evd_kind: measurement
   :observed_on: 2026-09-26
   :observation: CREQ_RUNNER_REFUSES_UNGRANTED answers to 3 needs, has 3 below it by link and 12 requirements sharing its component, and is named on 1 line of prose.

   Run as ``sh scripts/impact.sh CREQ_RUNNER_REFUSES_UNGRANTED`` on
   ``0e8fdb1``. Above it: ``FEAT_TOOL_UNGRANTED_REFUSED``,
   ``STKH_WIRING_CHECKED`` and ``STKH_TOOLS_CONFINED``. Below it:
   ``IMPL_RUNNER_PREPARED``, and ``TEST_RUNNER_REFUSES_UNGRANTED`` with its
   run. Beside it: every other requirement of ``COMP_RUNNER``. In prose: the
   marker, in ``runner.rs``.

.. evd:: The impact of stating what a tool container mounts by what the grants name
   :id: EVD_IMPACT_SANDBOX_LOCKED_DOWN
   :evd_kind: measurement
   :observed_on: 2026-09-26
   :observation: CREQ_SANDBOX_LOCKED_DOWN answers to 2 needs, has 7 below it by link and 15 requirements sharing its component, and is named on 5 lines of prose.

   Run as ``sh scripts/impact.sh CREQ_SANDBOX_LOCKED_DOWN`` on ``db9227d``.
   Above it: ``FEAT_TOOL_KEPT_TO_ITS_GRANT`` and ``STKH_TOOLS_CONFINED``. Below
   it: ``IMPL_SANDBOX_MAKE``, and ``TEST_SANDBOX_CONFINED_TO_GRANTS``,
   ``TEST_SANDBOX_OWN_PROCESS_SURVIVES`` and
   ``TEST_SANDBOX_ROOT_STEP_CLEANED_UP`` with their runs. Beside it: every
   other requirement of ``COMP_SANDBOX``, ``CREQ_SANDBOX_TRUSTS_GRANTED``
   among them. In prose: the marker in ``sandbox.rs``, two lines of
   ``components/environment``, one of ``decisions/changes`` and one of
   ``decisions/tools``. No architecture uses a component it is allocated to
   beyond its own.

.. evd:: The impact of removing the unbound-parameter defect
   :id: EVD_IMPACT_WIRING_REQUIRED_BOUND
   :evd_kind: measurement
   :observed_on: 2026-09-26
   :observation: FEAT_WIRING_REQUIRED_BOUND answers to 1 need, has 9 below it and 22 beside it, and is named on 1 line. CREQ_VALIDATOR_REQUIRED_BOUND answers to 2, has 7 below it and 12 beside it, and is named on 1 line.

   Run as ``sh scripts/impact.sh FEAT_WIRING_REQUIRED_BOUND`` and
   ``sh scripts/impact.sh CREQ_VALIDATOR_REQUIRED_BOUND`` on ``f862e04``.
   Above them: ``STKH_WIRING_CHECKED``. Below: ``CREQ_VALIDATOR_REQUIRED_BOUND``,
   ``ARCH_WIRING``, ``IMPL_WIRING_REQUIRED_BOUND``, and
   ``TEST_WIRING_DEGENERATE_DECLARATIONS_PASS``,
   ``TEST_WIRING_EVERY_UNBOUND_REQUIRED_IS_REPORTED`` and
   ``TEST_WIRING_UNWIRED_INSTANCE_IS_REPORTED`` with their runs. Beside them:
   every other requirement of ``COMP_WIRING_VALIDATOR``, and every other
   feature ``ARCH_WIRING`` realises. In prose: one line of ``features/run``
   and the marker in ``wiring.rs``.

.. evd:: The impact of stating a run's inputs as what nothing binds
   :id: EVD_IMPACT_RUN_ENTRY_SOURCE_EXACT
   :evd_kind: measurement
   :observed_on: 2026-09-26
   :observation: FEAT_RUN_ENTRY_SOURCE_EXACT answers to 1 need, has 13 below it and 29 beside it, and is named on no line. CREQ_RUN_REFUSES_UNFILLED_SIGNATURE answers to 2, has 11 below it and 20 beside it, and is named on 1 line.

   Run as ``sh scripts/impact.sh FEAT_RUN_ENTRY_SOURCE_EXACT`` and
   ``sh scripts/impact.sh CREQ_RUN_REFUSES_UNFILLED_SIGNATURE`` on ``f862e04``.
   Above them: ``STKH_EXPLICIT_CONTEXT``. Below: the component requirement,
   ``ARCH_RUN``, ``IMPL_RUN_SIGNATURE``, and
   ``TEST_RUN_ARGUMENT_FOR_NO_PARAMETER_IS_REFUSED``,
   ``TEST_RUN_ARGUMENT_OF_WRONG_TYPE_IS_REFUSED``,
   ``TEST_RUN_ENTRY_PARAMETER_ALSO_BOUND_IS_REFUSED``,
   ``TEST_RUN_MISSING_ARGUMENT_IS_REFUSED`` and
   ``TEST_RUN_SIGNATURE_FILLED_EXACTLY_STARTS`` with their runs. Beside them:
   every other requirement of ``COMP_WORKFLOW_RUN``, and every other feature
   ``ARCH_RUN`` realises. In prose: the marker in ``run.rs``.

.. evd:: The impact of giving text for any instance's parameter
   :id: EVD_IMPACT_RUNNER_ARGUMENTS
   :evd_kind: measurement
   :observed_on: 2026-09-26
   :observation: CREQ_RUNNER_ARGUMENTS_AS_TEXT and CREQ_RUNNER_REFUSES_UNKNOWN_ARGUMENT each answer to 2 needs, have 3 below them by link and 15 requirements sharing their component, and are named on 1 line of prose.

   Run as ``sh scripts/impact.sh CREQ_RUNNER_ARGUMENTS_AS_TEXT`` and
   ``sh scripts/impact.sh CREQ_RUNNER_REFUSES_UNKNOWN_ARGUMENT`` on
   ``42acfdc``. Above them: ``FEAT_RUNNER_STARTS_FROM_DOCUMENTS`` and
   ``STKH_RUN_FROM_DOCUMENTS``. Below: ``IMPL_RUNNER_ARGUMENTS``, and
   ``TEST_RUNNER_ARGUMENTS_KEPT_EXACTLY`` and
   ``TEST_RUNNER_UNKNOWN_ARGUMENT_REFUSED`` with their runs. Beside them:
   every other requirement of ``COMP_RUNNER``, each the other among them. In
   prose: the marker in ``runner.rs``.

.. evd:: The impact of stating quiescence as its parent does
   :id: EVD_IMPACT_SCHEDULER_NONE_READY
   :evd_kind: measurement
   :observed_on: 2026-09-26
   :observation: CREQ_SCHEDULER_NONE_READY answers to 2 needs, has 5 below it by link and 5 requirements sharing its component, and is named on 4 lines.

   Run as ``sh scripts/impact.sh CREQ_SCHEDULER_NONE_READY`` on ``041a406``.
   Above it: ``FEAT_RUN_QUIESCENCE_ENDS`` and ``STKH_STUCK_RUN``. Below it:
   ``IMPL_SCHEDULER_NONE_READY``, and
   ``TEST_SCHEDULER_NONE_READY_ONLY_WHEN_NONE`` and
   ``TEST_SCHEDULER_PARTIAL_INPUTS_STILL_QUIESCENT`` with their runs. Beside
   it: every other requirement of ``COMP_RUN_SCHEDULER``. In prose: the marker
   in ``scheduler.rs``, one line of ``components/run`` and two of
   ``tests/run``.

.. evd:: The impact of repetition's architecture realising one more feature
   :id: EVD_IMPACT_ARCH_REPETITION
   :evd_kind: measurement
   :observed_on: 2026-09-26
   :observation: ARCH_REPETITION answers to 3 needs, has nothing below it by link, uses components holding 35 requirements, and is named on 1 line.

   Run as ``sh scripts/impact.sh ARCH_REPETITION`` on ``041a406``. Above it:
   ``FEAT_REPEAT_ON_NEW_CONTEXTS``, ``FEAT_STANDING_SERVES_LATER_PASSES`` and
   ``STKH_REPETITION``. Beside it: every requirement of
   ``COMP_TOPOLOGY_READER``, ``COMP_RUN_SCHEDULER`` and ``COMP_WORKFLOW_RUN``.
   In prose: one line of ``components/repetition``.

.. evd:: The impact of taking a branch's architecture realising two more features
   :id: EVD_IMPACT_ARCH_ROUTING
   :evd_kind: measurement
   :observed_on: 2026-10-04
   :observation: ARCH_ROUTING answers to 5 needs, has nothing below it by link, uses components holding 86 requirements, and is named on 1 line.

   Run as ``sh scripts/impact.sh ARCH_ROUTING`` on ``f271c79``. Above it:
   ``FEAT_ROUTE_RECORDED``, ``FEAT_ROUTE_WALKS_CHOSEN_EDGES``,
   ``STKH_ONE_OUTPUT``, ``STKH_RESUMABLE_RUN`` and ``STKH_ROUTING``. Beside
   it: every requirement of ``COMP_TOPOLOGY_READER``,
   ``COMP_WIRING_VALIDATOR``, ``COMP_SCRIPT_HOST``, ``COMP_WORKFLOW_RUN`` and
   ``COMP_RUN_RECORD``. In prose: one line of ``components/routing``.

.. evd:: The impact of a node being given one pass's contexts
   :id: EVD_IMPACT_REPEAT_ON_NEW_CONTEXTS
   :evd_kind: measurement
   :observed_on: 2026-10-04
   :observation: FEAT_REPEAT_ON_NEW_CONTEXTS answers to 1 need, has 15 below it by link, shares components with 26 requirements and an architecture with 2, and is named on 2 lines.

   Run as ``sh scripts/impact.sh FEAT_REPEAT_ON_NEW_CONTEXTS`` on
   ``2ea52d1``. Above it: ``STKH_REPETITION``. Below it:
   ``CREQ_SCHEDULER_TAKES_EARLIEST``, ``CREQ_SCHEDULER_OFFERS_AGAIN``,
   ``CREQ_RUN_WALKS_EVERY_EDGE``, ``ARCH_REPETITION``, their three markers,
   four test cases and their runs. Beside it: the run scheduler's and the
   workflow run's requirements, and ``FEAT_ARGUMENT_FIRST_ON_ITS_EDGE`` and
   ``FEAT_STANDING_SERVES_LATER_PASSES`` under ``ARCH_REPETITION``. In prose:
   two lines of the change records.

.. evd:: The impact of removing an output declared standing
   :id: EVD_IMPACT_STANDING_SERVES_LATER_PASSES
   :evd_kind: measurement
   :observed_on: 2026-10-04
   :observation: FEAT_STANDING_SERVES_LATER_PASSES answers to 1 need, has 10 below it by link, shares components with 13 requirements and an architecture with 2, and is named on 3 lines.

   Run as ``sh scripts/impact.sh FEAT_STANDING_SERVES_LATER_PASSES`` on
   ``2ea52d1``. Below it: ``CREQ_READER_READS_STANDING``,
   ``CREQ_SCHEDULER_STANDING_SERVES``, ``ARCH_REPETITION``, three markers and
   two test cases with their runs. In prose: two lines of the change records
   and one of ``tests/repetition``.

.. evd:: The impact of repetition's architecture realising passes
   :id: EVD_IMPACT_ARCH_REPETITION_PASSES
   :evd_kind: measurement
   :observed_on: 2026-10-04
   :observation: ARCH_REPETITION answers to 5 needs, has nothing below it by link, uses components holding 38 requirements, and is named on 5 lines.

   Run as ``sh scripts/impact.sh ARCH_REPETITION`` on ``2ea52d1``. Above it:
   its three features and ``STKH_REPETITION`` and
   ``STKH_RUN_FROM_ANY_PARAMETER``. Beside it: every requirement of the
   topology reader, the run scheduler and the workflow run. In prose: one
   line of ``components/repetition`` and four of the change records.

.. evd:: The impact of removing the earliest context an edge holds
   :id: EVD_IMPACT_SCHEDULER_TAKES_EARLIEST
   :evd_kind: measurement
   :observed_on: 2026-10-04
   :observation: CREQ_SCHEDULER_TAKES_EARLIEST answers to 2 needs, has 4 below it by link and 5 requirements sharing its component, and is named on 2 lines.

   Run as ``sh scripts/impact.sh CREQ_SCHEDULER_TAKES_EARLIEST`` on
   ``2ea52d1``. Below it: ``IMPL_SCHEDULER_READY``,
   ``IMPL_SCHEDULER_TAKES_EARLIEST``, ``TEST_SCHEDULER_TAKES_EARLIEST`` and its
   run. In prose: those two markers in ``scheduler.rs``.

.. evd:: The impact of offering an instance on its next pass
   :id: EVD_IMPACT_SCHEDULER_OFFERS_AGAIN
   :evd_kind: measurement
   :observed_on: 2026-10-04
   :observation: CREQ_SCHEDULER_OFFERS_AGAIN answers to 2 needs, has 3 below it by link and 5 requirements sharing its component, and is named on 6 lines.

   Run as ``sh scripts/impact.sh CREQ_SCHEDULER_OFFERS_AGAIN`` on
   ``2ea52d1``. Below it: ``IMPL_SCHEDULER_READY``,
   ``TEST_SCHEDULER_OFFERED_AGAIN_ON_SOMETHING_NEW`` and its run. In prose:
   the marker in ``scheduler.rs``, two lines of ``components/run``, one of
   ``components/yield`` and two of the change records.

.. evd:: The impact of removing a standing output serving later activations
   :id: EVD_IMPACT_SCHEDULER_STANDING_SERVES
   :evd_kind: measurement
   :observed_on: 2026-10-04
   :observation: CREQ_SCHEDULER_STANDING_SERVES answers to 2 needs, has 4 below it by link and 5 requirements sharing its component, and is named on 2 lines.

   Run as ``sh scripts/impact.sh CREQ_SCHEDULER_STANDING_SERVES`` on
   ``2ea52d1``. Below it: ``IMPL_SCHEDULER_STANDING``,
   ``IMPL_SCHEDULER_TAKES_EARLIEST``, ``TEST_SCHEDULER_STANDING_SERVES_LATER``
   and its run. In prose: those two markers in ``scheduler.rs``.

.. evd:: The impact of removing the reading of a standing declaration
   :id: EVD_IMPACT_READER_READS_STANDING
   :evd_kind: measurement
   :observed_on: 2026-10-04
   :observation: CREQ_READER_READS_STANDING answers to 2 needs, has 3 below it by link and 8 requirements sharing its component, and is named on 1 line.

   Run as ``sh scripts/impact.sh CREQ_READER_READS_STANDING`` on ``2ea52d1``.
   Below it: ``IMPL_READER_STANDING``, ``TEST_READER_STANDING_READ`` and its
   run. In prose: that marker in ``reader.rs``.

.. evd:: The impact of holding an output as its instance's next pass
   :id: EVD_IMPACT_RUN_WALKS_EVERY_EDGE
   :evd_kind: measurement
   :observed_on: 2026-10-04
   :observation: CREQ_RUN_WALKS_EVERY_EDGE answers to 2 needs, has 3 below it by link and 22 requirements sharing its component, and is named on 1 line.

   Run as ``sh scripts/impact.sh CREQ_RUN_WALKS_EVERY_EDGE`` on ``2ea52d1``.
   Below it: ``IMPL_RUN_WALKS_EVERY_EDGE``, ``TEST_RUN_OUTPUT_WALKS_EVERY_EDGE``
   and its run. In prose: that marker in ``scheduler.rs``.

.. evd:: The impact of removing a run's context for a wired parameter coming first
   :id: EVD_IMPACT_ARGUMENT_FIRST_ON_ITS_EDGE
   :evd_kind: measurement
   :observed_on: 2026-10-04
   :observation: FEAT_ARGUMENT_FIRST_ON_ITS_EDGE answers to 2 needs, has 4 below it by link, 23 requirements sharing its components and 3 features its architecture, and is named on 7 lines.

   Run as ``sh scripts/impact.sh FEAT_ARGUMENT_FIRST_ON_ITS_EDGE`` on
   ``49ab514``, its documents as committed and the scheduler's marker already
   moved to the requirement replacing it. Above it: ``STKH_REPETITION`` and
   ``STKH_RUN_FROM_ANY_PARAMETER``. Below it:
   ``CREQ_RUN_ARGUMENT_FIRST_ON_ITS_EDGE``, ``ARCH_REPETITION``,
   ``TEST_RUN_ARGUMENT_FIRST_ON_ITS_EDGE`` and its run. Beside it: every
   requirement of the workflow run, and ``FEAT_REPEAT_ON_NEW_CONTEXTS``,
   ``FEAT_ENCLOSING_PASS_SERVES`` and ``FEAT_PASSES_PAIRED_BEFORE_RUN``. In
   prose: six lines of the change records and one of their evidence.

.. evd:: The impact of removing a run holding a wired parameter's context first
   :id: EVD_IMPACT_RUN_ARGUMENT_FIRST_ON_ITS_EDGE
   :evd_kind: measurement
   :observed_on: 2026-10-04
   :observation: CREQ_RUN_ARGUMENT_FIRST_ON_ITS_EDGE answers to 3 needs, has 2 below it by link and 23 requirements sharing its component, and is named on 3 lines.

   Run as ``sh scripts/impact.sh CREQ_RUN_ARGUMENT_FIRST_ON_ITS_EDGE`` on
   ``49ab514``, as the record above was. Below it:
   ``TEST_RUN_ARGUMENT_FIRST_ON_ITS_EDGE`` and its run. Beside it: every
   requirement of the workflow run. In prose: a failure mode of
   ``CREQ_RUN_REFUSES_UNFILLED_SIGNATURE``, the review loop's test case, and
   one line of the change records.

.. evd:: The impact of repetition's architecture taking in the reader and the validator
   :id: EVD_IMPACT_ARCH_REPETITION_FIRST
   :evd_kind: measurement
   :observed_on: 2026-10-04
   :observation: ARCH_REPETITION answers to 7 needs, has nothing below it by link, uses components holding 31 requirements, and is named on 15 lines.

   Run as ``sh scripts/impact.sh ARCH_REPETITION`` on ``49ab514``, as the
   records above were. Above it: its four features and ``STKH_REPETITION``,
   ``STKH_RUN_FROM_ANY_PARAMETER`` and ``STKH_WIRING_CHECKED``. Beside it:
   every requirement of the run scheduler and the workflow run. In prose: the
   opening of ``components/repetition``, and fourteen lines of the change
   records and their evidence.

.. evd:: The impact of one output not always being a context
   :id: EVD_IMPACT_BEHAVIOUR_ONE_CONTEXT
   :evd_kind: measurement
   :observed_on: 2026-10-06
   :observation: FEAT_BEHAVIOUR_ONE_CONTEXT answers to 1 need, has 13 below it by link, 35 requirements sharing a component with it and 6 sharing its architecture, and is named on no line of prose.

   The thirteen analyses below were each run as ``sh scripts/impact.sh <ID>``
   on ``cf97326``, for the router change. Above this one:
   ``STKH_ONE_OUTPUT``. Below: ``CREQ_HOST_ONE_CONTEXT``,
   ``CREQ_HOST_OUTPUT_REFUSAL_CARRIED``, ``IMPL_HOST_ONE_CONTEXT``,
   ``IMPL_SCRIPTED_FAIL`` and four test cases with their runs. Beside it: the
   script host's requirements, and the six other features of
   ``ARCH_BEHAVIOUR``.

.. evd:: The impact of a script's return being held to its declared output
   :id: EVD_IMPACT_HOST_ONE_CONTEXT
   :evd_kind: measurement
   :observed_on: 2026-10-06
   :observation: CREQ_HOST_ONE_CONTEXT answers to 2 needs, has 3 below it by link and 36 requirements sharing its component, and is named on 1 line outside its definition.

   Above it: ``FEAT_BEHAVIOUR_ONE_CONTEXT`` and ``STKH_ONE_OUTPUT``. Below:
   ``IMPL_HOST_ONE_CONTEXT``, ``TEST_HOST_NOT_ONE_CONTEXT_FAILS`` and its
   run. Beside it: every requirement allocated to ``COMP_SCRIPT_HOST``. The
   line is the implementation's marker.

.. evd:: The impact of a person's text being the output of a step declaring one
   :id: EVD_IMPACT_PERSON_TEXT_IS_THE_OUTPUT
   :evd_kind: measurement
   :observed_on: 2026-10-06
   :observation: FEAT_PERSON_TEXT_IS_THE_OUTPUT answers to 1 need, has 11 below it by link, 36 requirements sharing a component with it and 3 sharing its architecture, and is named on 2 lines of prose.

   Above it: ``STKH_HUMAN_IN_RUN``. Below: ``CREQ_HOST_TAKES_PERSON_TEXT``,
   ``IMPL_SCRIPTED_ANSWER`` and four test cases with their runs. Beside it:
   the script host's requirements and the three other features of
   ``ARCH_PERSON``. The lines: the openings of ``features/runner`` and
   ``features/tools``.

.. evd:: The impact of the host taking a person's text for a step declaring an output
   :id: EVD_IMPACT_HOST_TAKES_PERSON_TEXT
   :evd_kind: measurement
   :observed_on: 2026-10-06
   :observation: CREQ_HOST_TAKES_PERSON_TEXT answers to 2 needs, has 5 below it by link and 36 requirements sharing its component, and is named on 2 lines outside its definition.

   Above it: ``FEAT_PERSON_TEXT_IS_THE_OUTPUT`` and ``STKH_HUMAN_IN_RUN``.
   Below: ``IMPL_SCRIPTED_ANSWER`` and two test cases with their runs. The
   lines: that implementation's marker, and the body of
   ``CREQ_HOST_TAKES_PERSON_ROUTE``.

.. evd:: The impact of the runner taking a person's text for a step declaring an output
   :id: EVD_IMPACT_RUNNER_TAKES_THE_ANSWER
   :evd_kind: measurement
   :observed_on: 2026-10-06
   :observation: FEAT_RUNNER_TAKES_THE_ANSWER answers to 2 needs, has 13 below it by link, 25 requirements sharing a component with it and 10 sharing its architecture, and is named on no line of prose.

   Above it: ``STKH_HUMAN_IN_RUN`` and ``STKH_RUN_FROM_DOCUMENTS``. Below:
   ``CREQ_COMMAND_READS_THE_COMMAND``, ``CREQ_RUNNER_ANSWERS``, their
   implementations and four test cases with their runs. Beside it: the
   runner's and the command line's requirements, and the ten other features
   of ``ARCH_RUNNER``.

.. evd:: The impact of a router's script naming its route and no output
   :id: EVD_IMPACT_HOST_ROUTE_NAMED
   :evd_kind: measurement
   :observed_on: 2026-10-06
   :observation: CREQ_HOST_ROUTE_NAMED answers to 3 needs, has 3 below it by link and 36 requirements sharing its component, and is named on 2 lines outside its definition.

   Above it: ``FEAT_ROUTE_WALKS_CHOSEN_EDGES``, ``STKH_ONE_OUTPUT`` and
   ``STKH_ROUTING``. Below: ``IMPL_HOST_ROUTE``, ``TEST_HOST_ROUTE_NAMED``
   and its run. The lines: that marker, and the body of
   ``CREQ_HOST_TAKES_PERSON_ROUTE``.

.. evd:: The impact of a person's route being a router's step's whole answer
   :id: EVD_IMPACT_HOST_TAKES_PERSON_ROUTE
   :evd_kind: measurement
   :observed_on: 2026-10-06
   :observation: CREQ_HOST_TAKES_PERSON_ROUTE answers to 3 needs, has 3 below it by link and 36 requirements sharing its component, and is named on 1 line outside its definition.

   Above it: ``FEAT_PERSON_ROUTES``, ``STKH_HUMAN_IN_RUN`` and
   ``STKH_ROUTING``. Below: ``IMPL_SCRIPTED_ANSWER``,
   ``TEST_SCRIPTED_PERSON_ROUTES`` and its run. The line is that marker.

.. evd:: The impact of refusing text for a router's step
   :id: EVD_IMPACT_HOST_REFUSES_BAD_PERSON_ROUTE
   :evd_kind: measurement
   :observed_on: 2026-10-06
   :observation: CREQ_HOST_REFUSES_BAD_PERSON_ROUTE answers to 3 needs, has 3 below it by link and 36 requirements sharing its component, and is named on 2 lines outside its definition.

   Above it: ``FEAT_PERSON_ROUTES``, ``STKH_HUMAN_IN_RUN`` and
   ``STKH_ROUTING``. Below: ``IMPL_SCRIPTED_ANSWER``,
   ``TEST_SCRIPTED_PERSON_BAD_ROUTE_REFUSED`` and its run. The lines: that
   marker, and the body of ``CREQ_HOST_REFUSES_PERSON_ROUTE_NOT_A_BRANCH``.

.. evd:: The impact of the runner taking a route without text
   :id: EVD_IMPACT_RUNNER_ANSWERS_WITH_ROUTE
   :evd_kind: measurement
   :observed_on: 2026-10-06
   :observation: CREQ_RUNNER_ANSWERS_WITH_ROUTE answers to 3 needs, has 3 below it by link and 17 requirements sharing its component, and is named on 1 line outside its definition.

   Above it: ``FEAT_PERSON_ROUTES``, ``STKH_HUMAN_IN_RUN`` and
   ``STKH_ROUTING``. Below: ``IMPL_RUNNER_ANSWER``,
   ``TEST_RUNNER_PERSON_ROUTES`` and its run. Beside it: every requirement
   allocated to ``COMP_RUNNER``. The line is that marker.

.. evd:: The impact of the record holding a router's names alone
   :id: EVD_IMPACT_RECORD_HOLDS_ROUTES
   :evd_kind: measurement
   :observed_on: 2026-10-06
   :observation: CREQ_RECORD_HOLDS_ROUTES answers to 3 needs, has 3 below it by link and 12 requirements sharing its component, and is named on 1 line outside its definition.

   Above it: ``FEAT_ROUTE_RECORDED``, ``STKH_RESUMABLE_RUN`` and
   ``STKH_ROUTING``. Below: ``IMPL_RECORD_ROUTES``,
   ``TEST_RECORD_ROUTES_KEPT`` and its run. Beside it: every requirement
   allocated to ``COMP_RUN_RECORD``. The line is that marker.

.. evd:: The impact of the run refusing an output for a router
   :id: EVD_IMPACT_RUN_REFUSES_BAD_ROUTE
   :evd_kind: measurement
   :observed_on: 2026-10-06
   :observation: CREQ_RUN_REFUSES_BAD_ROUTE answers to 3 needs, has 3 below it by link and 23 requirements sharing its component, and is named on 4 lines outside its definition.

   Above it: ``FEAT_ROUTE_WALKS_CHOSEN_EDGES``, ``STKH_ONE_OUTPUT`` and
   ``STKH_ROUTING``. Below: ``IMPL_RUN_ROUTED``,
   ``TEST_RUN_BAD_ROUTE_REFUSED`` and its run. Beside it: every requirement
   allocated to ``COMP_WORKFLOW_RUN``. The lines: that marker, the body of
   ``CREQ_RUN_REFUSES_UNDECLARED_BRANCH``, one line of an earlier record and
   one of ``features/person``.

.. evd:: The impact of a branch's refusal speaking of a route
   :id: EVD_IMPACT_RUN_REFUSES_UNDECLARED_BRANCH
   :evd_kind: measurement
   :observed_on: 2026-10-06
   :observation: CREQ_RUN_REFUSES_UNDECLARED_BRANCH answers to 3 needs, has 3 below it by link and 23 requirements sharing its component, and is named on 2 lines outside its definition.

   Above it: ``FEAT_ROUTE_IS_A_DECLARED_BRANCH``, ``STKH_REPETITION`` and
   ``STKH_ROUTING``. Below: ``IMPL_RUN_ROUTE_IS_A_BRANCH``,
   ``TEST_RUN_ROUTE_NOT_A_BRANCH_REFUSED`` and its run. The lines: that marker
   and one line of an earlier record.

.. evd:: The impact of a router's edges carrying its inputs alone
   :id: EVD_IMPACT_RUN_WALKS_ROUTED
   :evd_kind: measurement
   :observed_on: 2026-10-06
   :observation: CREQ_RUN_WALKS_ROUTED answers to 3 needs, has 4 below it by link and 23 requirements sharing its component, and is named on 4 lines outside its definition.

   Above it: ``FEAT_ROUTE_WALKS_CHOSEN_EDGES``, ``STKH_ONE_OUTPUT`` and
   ``STKH_ROUTING``. Below: ``IMPL_RUN_ROUTED``,
   ``IMPL_RUN_WALKS_EVERY_EDGE``, ``TEST_RUN_ROUTED_WALKS_CHOSEN`` and its
   run. The lines: the two markers, one line of ``features/person`` and one
   of ``tests/repetition``.

.. evd:: The impact of a resumed run performing again no recorded activation
   :id: EVD_IMPACT_RESUME_REPEATS_NO_OUTPUT
   :evd_kind: measurement
   :observed_on: 2026-10-07
   :observation: FEAT_RESUME_REPEATS_NO_OUTPUT answers to 1 need, has 13 below it by link, 12 requirements sharing a component with it and 4 sharing its architecture, and is named on 4 lines outside its definition.

   The six analyses below were each run as ``sh scripts/impact.sh <ID>`` on
   ``cda8afd``, for the requirements the router change's first thirteen
   records missed. Above this one: ``STKH_RESUMABLE_RUN``. Below:
   ``CREQ_RECORD_CONTINUES_THE_RUN``, ``ARCH_RESUME``,
   ``IMPL_RECORD_RESUME``, and five test cases with their runs -
   ``TEST_RECORD_OUTSTANDING_NOT_CHARGED_AGAIN``,
   ``TEST_RECORD_RESUMED_RUN_ENDS_ALIKE``,
   ``TEST_RECORD_RESUMES_MID_REPETITION``,
   ``TEST_RUNNER_RECORDED_TOOL_STEP_NOT_REPEATED`` and
   ``TEST_SCRIPTED_INTERRUPTED_RUN_RESUMES``. Beside it: every requirement
   allocated to ``COMP_RUN_RECORD``, and ``FEAT_RESUME_KEEPS_CONTEXTS``,
   ``FEAT_RESUME_REFUSES_ANOTHER_RUN``, ``FEAT_RUN_RECORDED`` and
   ``FEAT_SCRIPTED_RUN_RECORDED`` under ``ARCH_RESUME``. The lines: one each
   of ``features/runner``, ``features/tools``, ``features/yield`` and
   ``components/yield``.

.. evd:: The impact of a resumed run accepting every recorded report
   :id: EVD_IMPACT_RECORD_CONTINUES_THE_RUN
   :evd_kind: measurement
   :observed_on: 2026-10-07
   :observation: CREQ_RECORD_CONTINUES_THE_RUN answers to 2 needs, has 7 below it by link and 12 requirements sharing its component, and is named on 4 lines outside its definition.

   Above it: ``FEAT_RESUME_REPEATS_NO_OUTPUT`` and ``STKH_RESUMABLE_RUN``.
   Below: ``IMPL_RECORD_RESUME``, and three test cases with their runs -
   ``TEST_RECORD_OUTSTANDING_NOT_CHARGED_AGAIN``,
   ``TEST_RECORD_RESUMED_RUN_ENDS_ALIKE`` and
   ``TEST_RECORD_RESUMES_MID_REPETITION``. Beside it: every requirement
   allocated to ``COMP_RUN_RECORD``. The lines: that marker, two lines of
   ``decisions/routing`` and one of ``features/routing``.

.. evd:: The impact of the record holding each report
   :id: EVD_IMPACT_RECORD_HOLDS_THE_RUN
   :evd_kind: measurement
   :observed_on: 2026-10-07
   :observation: CREQ_RECORD_HOLDS_THE_RUN answers to 2 needs, has 4 below it by link and 12 requirements sharing its component, and is named on 9 lines outside its definition.

   Above it: ``FEAT_RUN_RECORDED`` and ``STKH_RESUMABLE_RUN``. Below:
   ``IMPL_RECORD_EVENTS``, ``IMPL_RECORD_WRITE``,
   ``TEST_RECORD_HOLDS_THE_RUN`` and its run. Beside it: every requirement
   allocated to ``COMP_RUN_RECORD``. The lines: the two markers, and seven of
   ``scripts/comment-rules.sh``, which plants its id in markers it checks the
   shape of.

.. evd:: The impact of divergence being checked for every report
   :id: EVD_IMPACT_RECORD_REFUSES_DIVERGENCE
   :evd_kind: measurement
   :observed_on: 2026-10-07
   :observation: CREQ_RECORD_REFUSES_DIVERGENCE answers to 2 needs, has 3 below it by link and 12 requirements sharing its component, and is named on 3 lines outside its definition.

   Above it: ``FEAT_RESUME_REFUSES_ANOTHER_RUN`` and ``STKH_RESUMABLE_RUN``.
   Below: ``IMPL_RECORD_RESUME``, ``TEST_RECORD_DIVERGED_RECORD_REFUSED`` and
   its run. Beside it: every requirement allocated to ``COMP_RUN_RECORD``.
   The lines: that marker, the body of ``CREQ_RECORD_HOLDS_ROUTES`` and one
   line of ``components/yield``.

.. evd:: The impact of a model's answer typed where no output is declared
   :id: EVD_IMPACT_HOST_MODEL_ANSWER
   :evd_kind: measurement
   :observed_on: 2026-10-07
   :observation: CREQ_HOST_MODEL_ANSWER answers to 2 needs, has 3 below it by link and 36 requirements sharing its component, and is named on 1 line outside its definition.

   Above it: ``FEAT_MODEL_ANSWER_IS_A_CONTEXT`` and ``STKH_PROVENANCE``.
   Below: ``IMPL_HOST_COMPLETE``, ``TEST_HOST_MODEL_ANSWER_IS_A_CONTEXT`` and
   its run. Beside it: every requirement allocated to ``COMP_SCRIPT_HOST``.
   The line is that marker.

.. evd:: The impact of a stuck run naming what never activated
   :id: EVD_IMPACT_RUN_ENDS_QUIESCENT
   :evd_kind: measurement
   :observed_on: 2026-10-07
   :observation: CREQ_RUN_ENDS_QUIESCENT answers to 2 needs, has 5 below it by link and 23 requirements sharing its component, and is named on 3 lines outside its definition.

   Above it: ``FEAT_RUN_QUIESCENCE_ENDS`` and ``STKH_STUCK_RUN``. Below:
   ``IMPL_RUN_STEP``, and two test cases with their runs -
   ``TEST_RUN_IDLE_INSTANCE_DOES_NOT_MAKE_IT_STUCK`` and
   ``TEST_RUN_QUIESCENT_NAMES_ONLY_UNPRODUCED``. Beside it: every requirement
   allocated to ``COMP_WORKFLOW_RUN``. The lines: that marker, and one line
   each of ``components/run`` and ``features/behaviour``.

.. evd:: The impact of a malformed call refused rather than failing its activation
   :id: EVD_IMPACT_HOST_REFUSES_MALFORMED_CALL
   :evd_kind: measurement
   :observed_on: 2026-10-08
   :observation: CREQ_HOST_REFUSES_MALFORMED_CALL answers to 2 needs, has 4 below it by link and 40 requirements sharing its component, and is named on 5 lines outside its definition.

   ``sh scripts/impact.sh CREQ_HOST_REFUSES_MALFORMED_CALL``, at the commit
   specifying the refusal answered. Above it: ``FEAT_YIELD_UNDECLARED_REFUSED``
   and ``STKH_MODEL_YIELDS``. Below: ``IMPL_HOST_CHECK_CALLS``,
   ``IMPL_HOST_YIELD``, and ``TEST_SCRIPTED_MALFORMED_CALL_FAILS`` with its
   run. Beside it: every other requirement allocated to
   ``COMP_SCRIPT_HOST``, the three of ``components/reflection`` among them.
   The lines: the two markers in ``host.rs``, two in ``components/yield``
   and one in ``components/reflection``.

.. evd:: The impact of a call the run refuses not failing its activation
   :id: EVD_IMPACT_HOST_CALL_REFUSAL_CARRIED
   :evd_kind: measurement
   :observed_on: 2026-10-08
   :observation: CREQ_HOST_CALL_REFUSAL_CARRIED answers to 2 needs, has 3 below it by link and 40 requirements sharing its component, and is named on 1 line outside its definition.

   ``sh scripts/impact.sh CREQ_HOST_CALL_REFUSAL_CARRIED``, at the same
   commit. Above it: as for ``EVD_IMPACT_HOST_REFUSES_MALFORMED_CALL``.
   Below: ``IMPL_SCRIPTED_YIELD``, and
   ``TEST_SCRIPTED_REFUSED_CALL_FAILS_WITH_THE_REFUSAL`` with its run.
   Beside it: every other requirement allocated to ``COMP_SCRIPT_HOST``.
   The line: the marker in ``scripted.rs``.

.. evd:: The impact of a Docker engine's readiness naming the image store
   :id: EVD_IMPACT_SANDBOX_DOCKER_READY
   :evd_kind: measurement
   :observed_on: 2026-12-13
   :observation: CREQ_SANDBOX_DOCKER_READY answers to 4 needs, has 6 below it by link and 20 requirements sharing its component, and is named on 2 lines outside its definition.

   ``sh scripts/impact.sh CREQ_SANDBOX_DOCKER_READY``, on the change over
   7ac8463. Above it: ``FEAT_TOOL_ENVIRONMENT_UNGRANTED_REFUSED`` and its
   three goals. Below: ``IMPL_SANDBOX_DOCKER_READY``,
   ``TEST_SANDBOX_DOCKER_READY`` and ``TEST_SANDBOX_CLASSIC_STORE_TOLD`` with
   their runs, and ``USE_GRANTS_IMAGES_PULLED``. Beside it: every other
   requirement allocated to ``COMP_SANDBOX``. The lines: the marker in
   ``sandbox.rs`` and the usage's ``specified_by``.

.. evd:: The impact of counting only the calls of a model given no price
   :id: EVD_IMPACT_MODEL_CALLS_LIMITED
   :evd_kind: measurement
   :observed_on: 2026-12-13
   :observation: FEAT_MODEL_CALLS_LIMITED answers to 1 need, has 15 below it by link and 43 requirements sharing a component with it or anything below it, and is named on 1 line outside its definition.

   ``sh scripts/impact.sh FEAT_MODEL_CALLS_LIMITED``, on cd6521d. Above it:
   ``STKH_STEP_BUDGET``. Below: ``CREQ_HOST_MODEL_CALL_LIMIT``,
   ``ARCH_MODELS``, five markers in ``host.rs``, three test cases with their
   runs - ``TEST_HOST_MODEL_CALL_LIMIT_HOLDS``,
   ``TEST_HOST_DECISIONS_COUNTED`` and
   ``TEST_SCRIPTED_CONTINUATION_COUNTS_AGAINST_THE_LIMIT`` - and the usages
   ``USE_MANIFEST_LIMITS`` and ``USE_SCRIPT_COMPLETE``. The line: in
   ``features/yield``.

.. evd:: The impact of the host counting only the calls of a model given no price
   :id: EVD_IMPACT_HOST_MODEL_CALL_LIMIT
   :evd_kind: measurement
   :observed_on: 2026-12-13
   :observation: CREQ_HOST_MODEL_CALL_LIMIT answers to 2 needs, has 13 below it by link and 43 requirements sharing its component, and is named on 8 lines outside its definition.

   ``sh scripts/impact.sh CREQ_HOST_MODEL_CALL_LIMIT``, on cd6521d. Above
   it: ``FEAT_MODEL_CALLS_LIMITED`` and ``STKH_STEP_BUDGET``. Below: what is
   below its parent but ``ARCH_MODELS`` and itself. The lines: five markers in
   ``host.rs``, ``components/routing``, and the ``specified_by`` of
   ``USE_MANIFEST_LIMITS`` and ``USE_SCRIPT_COMPLETE``.

.. evd:: The impact of a record holding a budget only where its run has one
   :id: EVD_IMPACT_RECORD_HOLDS_ANY_BUDGET
   :evd_kind: measurement
   :observed_on: 2026-12-13
   :observation: CREQ_RECORD_HOLDS_THE_RUN answers to 2 needs, has 4 below it by link and 16 requirements sharing its component, and is named on 14 lines outside its definition.

   ``sh scripts/impact.sh CREQ_RECORD_HOLDS_THE_RUN``, on 06a95d5. Above it:
   ``FEAT_RUN_RECORDED`` and ``STKH_RESUMABLE_RUN``. Below: the markers
   ``IMPL_RECORD_WRITE`` and ``IMPL_RECORD_EVENTS`` in ``record.rs``, and
   ``TEST_RECORD_HOLDS_THE_RUN`` with its run. Beside it: every other
   requirement allocated to ``COMP_RUN_RECORD``. The lines: the two markers,
   two in ``components/resume``, two in ``decisions/changes``, one in
   ``evidence/changes``, and seven planted markers in
   ``scripts/comment-rules.sh``.

.. evd:: The impact of a manifest's budget becoming optional
   :id: EVD_IMPACT_PROJECT_BUDGET_OPTIONAL
   :evd_kind: measurement
   :observed_on: 2026-12-13
   :observation: CREQ_PROJECT_REFUSES_MISSING_KEYS answers to 3 needs, has 4 below it by link and 10 requirements sharing its component, and is named on 3 lines outside its definition.

   ``sh scripts/impact.sh CREQ_PROJECT_REFUSES_MISSING_KEYS``, on ad3ed3d.
   Above it: ``FEAT_RUNNER_REFUSES_BEFORE_RUNNING``,
   ``STKH_RUN_FROM_DOCUMENTS`` and ``STKH_WIRING_CHECKED``. Below: the marker
   ``IMPL_PROJECT_MANIFEST``, ``TEST_PROJECT_MISSING_OR_MISTYPED_KEY_REFUSED``
   with its run, and ``USE_MANIFEST``. Beside it: every other requirement
   allocated to ``COMP_PROJECT_READER``. The lines: the marker in
   ``project.rs``, ``evidence/knowledge`` and the usage's ``specified_by``.

.. evd:: The impact of an invoked run handed no budget where its invoking run has none
   :id: EVD_IMPACT_RUNNER_HANDS_ON_NO_BUDGET
   :evd_kind: measurement
   :observed_on: 2026-12-13
   :observation: CREQ_RUNNER_HANDS_ON_THE_BUDGET answers to 3 needs, has 6 below it by link and 28 requirements sharing its component, and is named on 2 lines outside its definition.

   ``sh scripts/impact.sh CREQ_RUNNER_HANDS_ON_THE_BUDGET``, on ad3ed3d.
   Above it: ``FEAT_INVOKED_BUDGET_SHARED``, ``STKH_STEP_BUDGET`` and
   ``STKH_WORKFLOW_AS_NODE``. Below: the marker ``IMPL_RUNNER_INVOKE``,
   ``TEST_RUNNER_BUDGET_HANDED_ON`` and
   ``TEST_RUNNER_RECURSION_STOPS_AT_BUDGET`` with their runs, and
   ``USE_MANIFEST_WORKFLOWS``. Beside it: every other requirement allocated
   to ``COMP_RUNNER``. The lines: the marker in ``runner.rs`` and the usage's
   ``specified_by``.

.. evd:: The impact of a call going to a model its role is mapped to
   :id: EVD_IMPACT_MODEL_BY_ROLE
   :evd_kind: measurement
   :observed_on: 2026-12-15
   :observation: FEAT_MODEL_BY_ROLE answers to 1 need, has 9 below it by link, 14 requirements sharing its component and 4 features sharing its architecture, and is named on no line outside its definition.

   ``sh scripts/impact.sh FEAT_MODEL_BY_ROLE``, on 24be51b. Above it:
   ``STKH_PROVIDER_CHOICE``. Below: ``CREQ_ROSTER_ROLE_TO_MODEL``,
   ``ARCH_MODELS``, the markers ``IMPL_MODELS_CALL`` and
   ``IMPL_MODELS_ROSTER``, ``TEST_MODELS_ROLES_REACH_THEIR_MODELS`` and
   ``TEST_SCRIPTED_SAME_WORKFLOW_TWO_PROVIDERS`` with their runs, and
   ``USE_SCRIPT_COMPLETE``. Beside it: every other requirement allocated to
   ``COMP_MODEL_ROSTER``, and ``FEAT_MODEL_ANSWER_IS_A_CONTEXT``,
   ``FEAT_MODEL_CALLS_LIMITED``, ``FEAT_MODEL_FAILURE_CARRIED`` and
   ``FEAT_MODEL_WINDOW_IS_THE_PROMPT``, which ``ARCH_MODELS`` realises with it.

.. evd:: The impact of a run taking the models each role is played by
   :id: EVD_IMPACT_RUNNER_MODELS_APART
   :evd_kind: measurement
   :observed_on: 2026-12-15
   :observation: FEAT_RUNNER_MODELS_APART answers to 1 need, has 8 below it by link, 8 requirements sharing its component and 10 features sharing its architecture, and is named on no line outside its definition.

   ``sh scripts/impact.sh FEAT_RUNNER_MODELS_APART``, on 523f997. Above it:
   ``STKH_PROVIDER_CHOICE``. Below: ``CREQ_MODEL_MAP_ROLE_TO_MODEL``,
   ``ARCH_RUNNER``, the marker ``IMPL_MODEL_MAP_READ``,
   ``TEST_MODEL_MAP_DEFAULT_KEY_NEVER_SENT`` and
   ``TEST_MODEL_MAP_ROLES_REACH_THEIR_MODELS`` with their runs, and
   ``USE_MODEL_MAPPING``. Beside it: every other requirement allocated to
   ``COMP_MODEL_MAP``, and the ten other features ``ARCH_RUNNER`` realises.

.. evd:: The impact of a role's calls going to the models its mapping names
   :id: EVD_IMPACT_MODEL_MAP_ROLE_TO_MODEL
   :evd_kind: measurement
   :observed_on: 2026-12-15
   :observation: CREQ_MODEL_MAP_ROLE_TO_MODEL answers to 2 needs, has 6 below it by link and 8 requirements sharing its component, and is named on 2 lines outside its definition.

   ``sh scripts/impact.sh CREQ_MODEL_MAP_ROLE_TO_MODEL``, on 523f997. Above
   it: ``FEAT_RUNNER_MODELS_APART`` and ``STKH_PROVIDER_CHOICE``. Below: the
   marker ``IMPL_MODEL_MAP_READ``, ``TEST_MODEL_MAP_DEFAULT_KEY_NEVER_SENT``
   and ``TEST_MODEL_MAP_ROLES_REACH_THEIR_MODELS`` with their runs, and
   ``USE_MODEL_MAPPING``. Beside it: every other requirement allocated to
   ``COMP_MODEL_MAP``. The lines: the marker in ``model_map.rs`` and the
   usage's ``specified_by``.

.. evd:: The impact of a role reaching a model it is mapped to
   :id: EVD_IMPACT_ROSTER_ROLE_TO_MODEL
   :evd_kind: measurement
   :observed_on: 2026-12-15
   :observation: CREQ_ROSTER_ROLE_TO_MODEL answers to 2 needs, has 5 below it by link and 14 requirements sharing its component, and is named on 7 lines outside its definition.

   ``sh scripts/impact.sh CREQ_ROSTER_ROLE_TO_MODEL``, on 523f997. Above it:
   ``FEAT_MODEL_BY_ROLE`` and ``STKH_PROVIDER_CHOICE``. Below: the markers
   ``IMPL_MODELS_CALL`` and ``IMPL_MODELS_ROSTER``,
   ``TEST_MODELS_ROLES_REACH_THEIR_MODELS`` with its run, and
   ``USE_SCRIPT_COMPLETE``. Beside it: every other requirement allocated to
   ``COMP_MODEL_ROSTER``. The lines: the two markers in ``models.rs``,
   ``components/routing``, ``evidence/toolchain``, the usage's
   ``specified_by``, and the record and evidence of
   ``DEC_CHANGE_MODEL_BY_ROLE``.

.. evd:: The impact of a mapping giving each chat model's price
   :id: EVD_IMPACT_MODEL_MAP_READS_PRICES
   :evd_kind: measurement
   :observed_on: 2026-12-15
   :observation: CREQ_MODEL_MAP_READS_PRICES answers to 4 needs, has 4 below it by link and 8 requirements sharing its component, and is named on 2 lines outside its definition.

   ``sh scripts/impact.sh CREQ_MODEL_MAP_READS_PRICES``, on 523f997. Above
   it: ``FEAT_FREE_CALLS_UNBOUNDED``, ``FEAT_PRICED_CALLS_BOUNDED``,
   ``STKH_CALLS_BOUNDED_BY_COST`` and ``STKH_STEP_BUDGET``. Below: the
   marker ``IMPL_MODEL_MAP_ROLES``, ``TEST_MODEL_MAP_PRICES_READ`` with its
   run, and ``USE_MODEL_MAPPING``. Beside it: every other requirement
   allocated to ``COMP_MODEL_MAP``. The lines: the marker in
   ``model_map.rs`` and the usage's ``specified_by``.

.. evd:: The impact of a priced model without a limit being refused
   :id: EVD_IMPACT_MODEL_MAP_REFUSES_UNBOUNDED_PRICE
   :evd_kind: measurement
   :observed_on: 2026-12-15
   :observation: CREQ_MODEL_MAP_REFUSES_UNBOUNDED_PRICE answers to 6 needs, has 4 below it by link and 8 requirements sharing its component, and is named on 2 lines outside its definition.

   ``sh scripts/impact.sh CREQ_MODEL_MAP_REFUSES_UNBOUNDED_PRICE``, on
   523f997. Above it: ``FEAT_PRICED_CALLS_BOUNDED``,
   ``FEAT_RUNNER_REFUSES_BEFORE_RUNNING``, ``STKH_CALLS_BOUNDED_BY_COST``,
   ``STKH_RUN_FROM_DOCUMENTS``, ``STKH_STEP_BUDGET`` and
   ``STKH_WIRING_CHECKED``. Below: the marker ``IMPL_MODEL_MAP_ROLES``,
   ``TEST_MODEL_MAP_UNBOUNDED_PRICE_REFUSED`` with its run, and
   ``USE_MODEL_MAPPING``. Beside it: every other requirement allocated to
   ``COMP_MODEL_MAP``. The lines: the marker in ``model_map.rs`` and the
   usage's ``specified_by``.

.. evd:: The impact of the model map naming a role mapped to a model without a price
   :id: EVD_IMPACT_MODEL_MAP_NAMES_UNPRICED_ROLE
   :evd_kind: measurement
   :observed_on: 2026-12-15
   :observation: CREQ_MODEL_MAP_NAMES_UNPRICED_ROLE answers to 4 needs, has 4 below it by link and 8 requirements sharing its component, and is named on 3 lines outside its definition.

   ``sh scripts/impact.sh CREQ_MODEL_MAP_NAMES_UNPRICED_ROLE``, on 523f997.
   Above it: ``FEAT_PRICED_RUN_NOT_COUNTED``,
   ``FEAT_UNPRICED_RUN_NEEDS_A_BUDGET``, ``STKH_STEPS_BOUNDED_BY_COST`` and
   ``STKH_STEP_BUDGET``. Below: the marker ``IMPL_MODEL_MAP_UNPRICED``,
   ``TEST_MODEL_MAP_UNPRICED_ROLE_NAMED`` with its run, and
   ``USE_MODEL_MAPPING``. Beside it: every other requirement allocated to
   ``COMP_MODEL_MAP``. The lines: the marker in ``model_map.rs``,
   ``components/runner`` and the usage's ``specified_by``.

.. evd:: The impact of a run held to its budget where a role's model has no price
   :id: EVD_IMPACT_RUNNER_BUDGET_ONLY_UNPRICED
   :evd_kind: measurement
   :observed_on: 2026-12-15
   :observation: CREQ_RUNNER_BUDGET_ONLY_UNPRICED answers to 4 needs, has 5 below it by link and 30 requirements sharing its component, and is named on 4 lines outside its definition.

   ``sh scripts/impact.sh CREQ_RUNNER_BUDGET_ONLY_UNPRICED``, on 523f997.
   Above it: ``FEAT_PRICED_RUN_NOT_COUNTED``, ``FEAT_RUN_BUDGET_STOPS``,
   ``STKH_STEPS_BOUNDED_BY_COST`` and ``STKH_STEP_BUDGET``. Below: the
   markers ``IMPL_RUNNER_HELD_TO`` and ``IMPL_RUNNER_START``,
   ``TEST_RUNNER_PRICED_RUN_NOT_COUNTED`` with its run, and
   ``USE_MANIFEST``. Beside it: every other requirement allocated to
   ``COMP_RUNNER``. The lines: the two markers in ``runner.rs``, the record
   of #116 and the usage's ``specified_by``.

.. evd:: The impact of a workflow without a budget refused naming the role and its model
   :id: EVD_IMPACT_RUNNER_REFUSES_UNBUDGETED
   :evd_kind: measurement
   :observed_on: 2026-12-15
   :observation: CREQ_RUNNER_REFUSES_UNBUDGETED answers to 3 needs, has 6 below it by link and 30 requirements sharing its component, and is named on 7 lines outside its definition.

   ``sh scripts/impact.sh CREQ_RUNNER_REFUSES_UNBUDGETED``, on 523f997.
   Above it: ``FEAT_UNPRICED_RUN_NEEDS_A_BUDGET``,
   ``STKH_STEPS_BOUNDED_BY_COST`` and ``STKH_STEP_BUDGET``. Below: the
   markers ``IMPL_RUNNER_CHECK``, ``IMPL_RUNNER_READ`` and
   ``IMPL_RUNNER_UNBUDGETED``, ``TEST_RUNNER_UNBUDGETED_REFUSED`` with its
   run, and ``USE_MANIFEST``. Beside it: every other requirement allocated
   to ``COMP_RUNNER``. The lines: the three markers in ``runner.rs``,
   ``components/runner``, two in the record of #116, and the usage's
   ``specified_by``.

.. evd:: The impact of sharing an environment by name within one run
   :id: EVD_IMPACT_TOOL_ENVIRONMENT_SHARED_BY_NAME
   :evd_kind: measurement
   :observed_on: 2026-12-17
   :observation: FEAT_TOOL_ENVIRONMENT_SHARED_BY_NAME answers to 1 need, has 18 below it by link, 62 requirements sharing its components and 2 features sharing its architecture, and is named on no line outside its definition.

   ``sh scripts/impact.sh FEAT_TOOL_ENVIRONMENT_SHARED_BY_NAME``, on c026ca7.
   Above it: ``STKH_TOOL_ENVIRONMENT``. Below: ``CREQ_PROJECT_READS_TOOL_ENVIRONMENT``,
   ``CREQ_RUNNER_STEPS_IN_THEIR_ENVIRONMENT``, ``CREQ_SANDBOX_CONTAINER_PER_NAME``,
   ``ARCH_TOOL_ENVIRONMENT``, the markers ``IMPL_PROJECT_TOOL_ENVIRONMENT``,
   ``IMPL_RUNNER_TOOLS`` and ``IMPL_SANDBOX_MAKE``,
   ``TEST_PROJECT_READS_TOOL_ENVIRONMENT``,
   ``TEST_RUNNER_ENVIRONMENT_SHARED_END_TO_END``,
   ``TEST_RUNNER_STEPS_IN_THEIR_ENVIRONMENT``,
   ``TEST_SANDBOX_CONTAINER_PER_NAME`` and
   ``TEST_SANDBOX_WRAPPER_IN_ANOTHER_IMAGE`` with their runs, and
   ``USE_MANIFEST_TOOLS``. Beside it: every requirement allocated to the
   project reader, the runner and the sandbox, and
   ``FEAT_TOOL_ENVIRONMENT_UNGRANTED_REFUSED`` and
   ``FEAT_TOOL_WORKS_IN_ITS_ENVIRONMENT`` through ``ARCH_TOOL_ENVIRONMENT``.

.. evd:: The impact of leaving an invoked run's containers out of the runner's invocation requirement
   :id: EVD_IMPACT_RUNNER_INVOKED_TOOLS
   :evd_kind: measurement
   :observed_on: 2026-12-17
   :observation: CREQ_RUNNER_INVOKED_TOOLS answers to 2 needs, has 4 below it by link and 31 requirements sharing its component, and is named on 2 lines outside its definition.

   ``sh scripts/impact.sh CREQ_RUNNER_INVOKED_TOOLS``, on c026ca7. Above it:
   ``FEAT_INVOKED_PERFORMED`` and ``STKH_WORKFLOW_AS_NODE``. Below: the
   marker ``IMPL_RUNNER_TOOLS``, ``TEST_RUNNER_INVOKED_TOOL_STEPS`` with its
   run, and ``USE_MANIFEST_WORKFLOWS``. Beside it: every other requirement
   allocated to ``COMP_RUNNER``. The lines: the marker in ``runner.rs`` and
   the usage's ``specified_by``.

.. evd:: The impact of a step performed in the container of its name made for its run
   :id: EVD_IMPACT_SANDBOX_CONTAINER_PER_NAME
   :evd_kind: measurement
   :observed_on: 2026-12-17
   :observation: CREQ_SANDBOX_CONTAINER_PER_NAME answers to 3 needs, has 6 below it by link and 21 requirements sharing its component, and is named on 2 lines outside its definition.

   ``sh scripts/impact.sh CREQ_SANDBOX_CONTAINER_PER_NAME``, on c026ca7.
   Above it: ``FEAT_TOOL_ENVIRONMENT_SHARED_BY_NAME``,
   ``FEAT_TOOL_WORKS_IN_ITS_ENVIRONMENT`` and ``STKH_TOOL_ENVIRONMENT``.
   Below: the marker ``IMPL_SANDBOX_MAKE``,
   ``TEST_SANDBOX_CONTAINER_PER_NAME`` and
   ``TEST_SANDBOX_WRAPPER_IN_ANOTHER_IMAGE`` with their runs, and
   ``USE_MANIFEST_TOOLS``. Beside it: every other requirement allocated to
   ``COMP_SANDBOX``. The lines: the marker in ``sandbox.rs`` and the usage's
   ``specified_by``.

.. evd:: The impact of a tool's step answered with what the tool performer gave
   :id: EVD_IMPACT_RUNNER_PERFORMS_TOOLS
   :evd_kind: measurement
   :observed_on: 2026-12-17
   :observation: CREQ_RUNNER_PERFORMS_TOOLS answers to 4 needs, has 3 below it by link and 31 requirements sharing its component, and is named on 1 line outside its definition.

   ``sh scripts/impact.sh CREQ_RUNNER_PERFORMS_TOOLS``, on c026ca7. Above
   it: ``FEAT_TOOL_INTERRUPTED_PERFORMED_AGAIN``, ``FEAT_TOOL_PERFORMED``,
   ``STKH_RESUMABLE_RUN`` and ``STKH_TOOLS_AS_NODES``. Below: the marker
   ``IMPL_RUNNER_TOOLS``, ``TEST_RUNNER_PERFORMS_TOOL_STEPS`` with its run.
   Beside it: every other requirement allocated to ``COMP_RUNNER``. The
   line: the marker in ``runner.rs``.

.. evd:: The impact of a failure an item's binding takes not ending the run
   :id: EVD_IMPACT_RUN_FAILURE_CARRIED
   :evd_kind: measurement
   :observed_on: 2026-12-17
   :observation: FEAT_RUN_FAILURE_CARRIED answers to 1 need, has 7 below it by link, 33 requirements sharing its component and 9 feature requirements sharing its architecture, and is named on no line outside its definition.

   ``sh scripts/impact.sh FEAT_RUN_FAILURE_CARRIED``, on 8219f23 with the
   needs of Felix-Ruh/agconflo-issues#33 written. Above it:
   ``STKH_TYPED_FAILURE``. Below: ``CREQ_RUN_ENDS_ON_FAILURE``, ``ARCH_RUN``,
   the marker ``IMPL_RUN_FAILED``, ``TEST_RUN_FAILED_ACTIVATION_ENDS_THE_RUN``
   and ``TEST_RUN_FAILURE_WITH_NO_ACTIVATION_IS_REFUSED`` with their runs.
   Beside it: every requirement allocated to ``COMP_WORKFLOW_RUN``,
   ``CREQ_RUN_TAKES_ITEM_FAILURE`` among them, and the nine other feature
   requirements ``ARCH_RUN`` realises.

.. evd:: The impact of an item's failure its binding takes not ending the run, in the run
   :id: EVD_IMPACT_RUN_ENDS_ON_FAILURE
   :evd_kind: measurement
   :observed_on: 2026-12-17
   :observation: CREQ_RUN_ENDS_ON_FAILURE answers to 2 needs, has 5 below it by link and 33 requirements sharing its component, and is named on 5 lines outside its definition.

   ``sh scripts/impact.sh CREQ_RUN_ENDS_ON_FAILURE``, on 8219f23 with the
   needs of Felix-Ruh/agconflo-issues#33 written. Above it:
   ``FEAT_RUN_FAILURE_CARRIED`` and ``STKH_TYPED_FAILURE``. Below: the marker
   ``IMPL_RUN_FAILED``, ``TEST_RUN_FAILED_ACTIVATION_ENDS_THE_RUN`` and
   ``TEST_RUN_FAILURE_WITH_NO_ACTIVATION_IS_REFUSED`` with their runs. Beside
   it: every other requirement allocated to ``COMP_WORKFLOW_RUN``. The lines:
   the marker in ``run.rs``; ``CREQ_RUN_TAKES_ITEM_FAILURE``'s body;
   ``DEC_CHANGE_RUN_REFUSES_UNDECLARED_OUTPUT``'s quote of its words in
   ``decisions/changes.rst``; ``DEC_REFUSED_OUTPUT_OUTSTANDING``'s body in
   ``decisions/run.rst``; and the introduction of ``tests/run.rst``, on its
   failure modes.

.. evd:: The impact of a step answered as failed not ending the run where its item's binding takes it
   :id: EVD_IMPACT_HOST_FAILS_ANSWERED_STEP
   :evd_kind: measurement
   :observed_on: 2026-12-17
   :observation: CREQ_HOST_FAILS_ANSWERED_STEP answers to 3 needs, has 3 below it by link and 55 requirements sharing its component, and is named on 1 line outside its definition.

   ``sh scripts/impact.sh CREQ_HOST_FAILS_ANSWERED_STEP``, on the work of
   Felix-Ruh/agconflo-issues#33 with its second commit's needs written. Above
   it: ``FEAT_INVOKED_FAILURE_FAILS_STEP``, ``STKH_TYPED_FAILURE`` and
   ``STKH_WORKFLOW_AS_NODE``. Below: the marker ``IMPL_SCRIPTED_SETTLE`` and
   ``TEST_SCRIPTED_ANSWERED_FAILURE_ENDS_RUN`` with its run. Beside it: every
   requirement allocated to ``COMP_SCRIPT_HOST``,
   ``CREQ_HOST_TAKES_ITEM_FAILURE`` among them. The line: the marker in
   ``scripted.rs``.

.. evd:: The impact of a failure a step declares not ending the run
   :id: EVD_IMPACT_RUN_FAILURE_CARRIED_PASS
   :evd_kind: measurement
   :observed_on: 2026-12-17
   :observation: FEAT_RUN_FAILURE_CARRIED answers to 1 need, has 7 below it by link, 34 requirements sharing its component and 9 feature requirements sharing its architecture, and is named on 5 lines outside its definition.

   ``sh scripts/impact.sh FEAT_RUN_FAILURE_CARRIED``, on 6ad1bf7 with the
   needs of Felix-Ruh/agconflo-issues#39's second commit written. Above it:
   ``STKH_TYPED_FAILURE``. Below: ``CREQ_RUN_ENDS_ON_FAILURE``, ``ARCH_RUN``,
   the marker ``IMPL_RUN_FAILED``, ``TEST_RUN_FAILED_ACTIVATION_ENDS_THE_RUN``
   and ``TEST_RUN_FAILURE_WITH_NO_ACTIVATION_IS_REFUSED`` with their runs.
   Beside it: every requirement allocated to ``COMP_WORKFLOW_RUN``,
   ``CREQ_RUN_TAKES_PASS_FAILURE`` among them, and the nine other feature
   requirements ``ARCH_RUN`` realises. The lines: ``DEC_CHANGE_RUN_FAILURE_CARRIED``
   and ``DEC_CHANGE_RUN_ENDS_ON_FAILURE`` in ``decisions/changes.rst``, and
   the two impact analyses of Felix-Ruh/agconflo-issues#33 in
   ``evidence/changes.rst``.

.. evd:: The impact of a failure a step declares not ending the run, in the run
   :id: EVD_IMPACT_RUN_ENDS_ON_FAILURE_PASS
   :evd_kind: measurement
   :observed_on: 2026-12-17
   :observation: CREQ_RUN_ENDS_ON_FAILURE answers to 2 needs, has 5 below it by link and 34 requirements sharing its component, and is named on 11 lines outside its definition.

   ``sh scripts/impact.sh CREQ_RUN_ENDS_ON_FAILURE``, on 6ad1bf7 with the
   needs of Felix-Ruh/agconflo-issues#39's second commit written. Above it:
   ``FEAT_RUN_FAILURE_CARRIED`` and ``STKH_TYPED_FAILURE``. Below: the marker
   ``IMPL_RUN_FAILED``, ``TEST_RUN_FAILED_ACTIVATION_ENDS_THE_RUN`` and
   ``TEST_RUN_FAILURE_WITH_NO_ACTIVATION_IS_REFUSED`` with their runs. Beside
   it: every other requirement allocated to ``COMP_WORKFLOW_RUN``. The lines:
   the marker in ``run.rs``; ``CREQ_RUN_TAKES_ITEM_FAILURE``'s and
   ``CREQ_HOST_TAKES_ITEM_FAILURE``'s bodies in ``components/items.rst``;
   three lines of the change records in ``decisions/changes.rst``;
   ``DEC_REFUSED_OUTPUT_OUTSTANDING``'s body in ``decisions/run.rst``; three
   lines of the impact analyses in ``evidence/changes.rst``; and the
   introduction of ``tests/run.rst``.

.. evd:: The impact of a step answered as failed not ending the run where its instance declares the failure
   :id: EVD_IMPACT_HOST_FAILS_ANSWERED_STEP_PASS
   :evd_kind: measurement
   :observed_on: 2026-12-17
   :observation: CREQ_HOST_FAILS_ANSWERED_STEP answers to 3 needs, has 5 below it by link and 57 requirements sharing its component, and is named on 5 lines outside its definition.

   ``sh scripts/impact.sh CREQ_HOST_FAILS_ANSWERED_STEP``, on 6ad1bf7 with
   the needs of Felix-Ruh/agconflo-issues#39's second commit written. Above
   it: ``FEAT_INVOKED_FAILURE_FAILS_STEP``, ``STKH_TYPED_FAILURE`` and
   ``STKH_WORKFLOW_AS_NODE``. Below: the marker ``IMPL_SCRIPTED_SETTLE``,
   ``TEST_SCRIPTED_ANSWERED_FAILURE_ENDS_RUN`` and
   ``TEST_SCRIPTED_ITEM_FAILURE_SETTLED_ELSEWHERE`` with their runs. Beside
   it: every requirement allocated to ``COMP_SCRIPT_HOST``,
   ``CREQ_HOST_TAKES_PASS_FAILURE`` among them. The lines: the marker in
   ``scripted.rs``; ``DEC_CHANGE_HOST_FAILS_ANSWERED_STEP`` in
   ``decisions/changes.rst``; ``DEC_RUN_ENDING_FAILURE_UNRECORDED`` in
   ``decisions/invocation.rst``; and two lines of its impact analysis in
   ``evidence/changes.rst``.

.. evd:: The impact of the results of a list taken in rounds being every round's
   :id: EVD_IMPACT_EACH_RESULTS_COMPOSED_ROUNDS
   :evd_kind: measurement
   :observed_on: 2026-12-20
   :observation: FEAT_EACH_RESULTS_COMPOSED answers to 1 need, has 50 below it by link, 181 requirements sharing its component and 1 feature requirement sharing its architecture, and is named on 3 lines outside its definition.

   ``sh scripts/impact.sh FEAT_EACH_RESULTS_COMPOSED``, on 1171633 with the
   needs of Felix-Ruh/agconflo-issues#61's first build step written. Above
   it: ``STKH_EACH_ITEM``. Below: seven component requirements,
   ``CREQ_SCHEDULER_GIVES_EVERY_ROUND`` among them; ``ARCH_EACH_RESULTS``;
   nine markers, ``IMPL_SCHEDULER_ROUNDS_SO_FAR`` among them; sixteen test
   cases with their runs; and ``USE_EACH``. Beside it: every requirement
   allocated to ``COMP_RUNNER`` (54), ``COMP_SCRIPT_HOST`` (58),
   ``COMP_WORKFLOW_RUN`` (32), ``COMP_RUN_RECORD`` (23) and
   ``COMP_RUN_SCHEDULER`` (14), and ``FEAT_EACH_NOT_A_LIST_REFUSED``, which
   ``ARCH_EACH_RESULTS`` also realises. The lines:
   ``DEC_FAILED_ITEM_A_PART_OF_ITS_TYPE`` in ``decisions/items.rst``,
   ``FEAT_EACH_FAILED_ITEM_KEPT`` in ``features/items.rst`` and ``PR_159``
   in ``pull-requests.rst``.

.. evd:: The impact of a workflow with endings no longer rejected for designating no output
   :id: EVD_IMPACT_WIRING_ONE_DESIGNATED_OUTPUT_ENDINGS
   :evd_kind: measurement
   :observed_on: 2026-12-20
   :observation: FEAT_WIRING_ONE_DESIGNATED_OUTPUT answers to 1 need, has 8 below it by link, 31 requirements sharing its component and 9 feature requirements sharing its architecture, and is named on 2 lines outside its definition.

   ``sh scripts/impact.sh FEAT_WIRING_ONE_DESIGNATED_OUTPUT``, on 60b3de8
   with the needs of Felix-Ruh/agconflo-issues#62's first build step
   written. Above it: ``STKH_WORKFLOW_AS_NODE``. Below:
   ``CREQ_VALIDATOR_ONE_OUTPUT``, ``ARCH_WIRING``, the marker
   ``IMPL_WIRING_SIGNATURE``, and ``TEST_WIRING_ENDINGS_CHECKED``,
   ``TEST_WIRING_LEGAL_SIGNATURES_PASS`` and
   ``TEST_WIRING_SIGNATURE_WITHOUT_ONE_OUTPUT_IS_REPORTED``, two with their
   runs. Beside it: every requirement allocated to
   ``COMP_WIRING_VALIDATOR``, and the nine other features ``ARCH_WIRING``
   realises. The lines: ``FEAT_WIRING_OUTPUT_RESOLVES``'s body and
   ``ARCH_WIRING``'s, in ``features/wiring.rst``.

.. evd:: The impact of a definition with endings no longer reported for designating no output
   :id: EVD_IMPACT_VALIDATOR_ONE_OUTPUT_ENDINGS
   :evd_kind: measurement
   :observed_on: 2026-12-20
   :observation: CREQ_VALIDATOR_ONE_OUTPUT answers to 2 needs, has 6 below it by link and 31 requirements sharing its component, and is named on 4 lines outside its definition.

   ``sh scripts/impact.sh CREQ_VALIDATOR_ONE_OUTPUT``, on 60b3de8 with the
   same needs written. Above it: ``FEAT_WIRING_ONE_DESIGNATED_OUTPUT`` and
   ``STKH_WORKFLOW_AS_NODE``. Below: the marker ``IMPL_WIRING_SIGNATURE``
   and the three test cases, two with their runs. Beside it: every
   requirement allocated to ``COMP_WIRING_VALIDATOR``. The lines: the
   marker in ``wiring.rs``; ``CREQ_VALIDATOR_OUTPUT_RESOLVES``'s body in
   ``components/wiring.rst``; ``PR_160``; and the introduction of
   ``tests/wiring.rst``.

.. evd:: The impact of a run ending at an ending passed on only where its instance reached it
   :id: EVD_IMPACT_RUN_ENDS_AT_A_NAMED_ENDING_PASSED_ON
   :evd_kind: measurement
   :observed_on: 2026-12-20
   :observation: FEAT_RUN_ENDS_AT_A_NAMED_ENDING answers to 1 need, has 31 below it by link, 141 requirements sharing its component and no feature requirement sharing its architecture, and is named on no line outside its definition.

   ``sh scripts/impact.sh FEAT_RUN_ENDS_AT_A_NAMED_ENDING``, on 3a46e3c with
   the needs of Felix-Ruh/agconflo-issues#62's second build step written.
   Above it: ``STKH_WORKFLOW_ENDS_IN_NAMED_WAYS``. Below: its six component
   requirements, ``ARCH_ENDINGS``, eight markers,
   ``IMPL_RUN_ENDING_PASSED_ON`` among them, nine test cases with six runs,
   and ``USE_ENDINGS``. Beside it: every requirement allocated to the
   command line, the topology reader and writer, the wiring validator, the
   workflow run and the run record.

.. evd:: The impact of two endings passing on two endings of one instance being no defect
   :id: EVD_IMPACT_VALIDATOR_ENDINGS_RESOLVE_PASSED_ON
   :evd_kind: measurement
   :observed_on: 2026-12-20
   :observation: CREQ_VALIDATOR_ENDINGS_RESOLVE answers to 2 needs, has 5 below it by link and 32 requirements sharing its component, and is named on 3 lines outside its definition.

   ``sh scripts/impact.sh CREQ_VALIDATOR_ENDINGS_RESOLVE``, on 3a46e3c with
   the same needs written. Above it: ``FEAT_RUN_ENDS_AT_A_NAMED_ENDING`` and
   ``STKH_WORKFLOW_ENDS_IN_NAMED_WAYS``. Below: the marker
   ``IMPL_WIRING_ENDINGS``, ``TEST_WIRING_ENDINGS_CHECKED`` with its run,
   ``TEST_WIRING_NODE_ENDINGS_CHECKED`` and ``USE_ENDINGS``. Beside it:
   every requirement allocated to ``COMP_WIRING_VALIDATOR``. The lines: the
   marker in ``wiring.rs``; the verdicts of
   ``DEC_CHANGE_WIRING_ONE_DESIGNATED_OUTPUT_ENDINGS`` in
   ``decisions/changes.rst``; and ``USE_ENDINGS`` in
   ``usage/documents.rst``.

.. evd:: The impact of the run ending at an ending passed on only where its instance reached it
   :id: EVD_IMPACT_RUN_ENDS_AT_AN_ENDING_PASSED_ON
   :evd_kind: measurement
   :observed_on: 2026-12-20
   :observation: CREQ_RUN_ENDS_AT_AN_ENDING answers to 2 needs, has 8 below it by link and 36 requirements sharing its component, and is named on 3 lines outside its definition.

   ``sh scripts/impact.sh CREQ_RUN_ENDS_AT_AN_ENDING``, on 3a46e3c with the
   same needs written. Above it: ``FEAT_RUN_ENDS_AT_A_NAMED_ENDING`` and
   ``STKH_WORKFLOW_ENDS_IN_NAMED_WAYS``. Below: the markers
   ``IMPL_RUN_ENDS_AT_AN_ENDING`` and ``IMPL_RUN_ENDING_PASSED_ON``, three
   test cases with two runs, and ``USE_ENDINGS``. Beside it: every
   requirement allocated to ``COMP_WORKFLOW_RUN``. The lines: the two
   markers in ``run.rs``, and ``USE_ENDINGS`` in ``usage/documents.rst``.

.. evd:: The impact of a node's script returning an ending's name after its context
   :id: EVD_IMPACT_BEHAVIOUR_ONE_CONTEXT_ENDINGS
   :evd_kind: measurement
   :observed_on: 2026-12-20
   :observation: FEAT_BEHAVIOUR_ONE_CONTEXT answers to 1 need, has 15 below it by link, 58 requirements sharing its component and 6 feature requirements sharing its architecture, and is named on 3 lines outside its definition.

   ``sh scripts/impact.sh FEAT_BEHAVIOUR_ONE_CONTEXT``, on 5ce4a26 with the
   needs of Felix-Ruh/agconflo-issues#62's third build step written. Above
   it: ``STKH_ONE_OUTPUT``. Below: ``CREQ_HOST_ONE_CONTEXT``,
   ``CREQ_HOST_OUTPUT_REFUSAL_CARRIED``, ``ARCH_BEHAVIOUR``, three markers,
   four test cases with their runs, and ``USE_SCRIPT``. Beside it: every
   requirement allocated to ``COMP_SCRIPT_HOST``, and the six other
   features ``ARCH_BEHAVIOUR`` realises. The lines:
   ``DEC_CHANGE_BEHAVIOUR_ONE_CONTEXT`` in ``decisions/changes.rst``, and
   two impact analyses in ``evidence/changes.rst``.

.. evd:: The impact of the script host taking an ending's name after the one context
   :id: EVD_IMPACT_HOST_ONE_CONTEXT_ENDINGS
   :evd_kind: measurement
   :observed_on: 2026-12-20
   :observation: CREQ_HOST_ONE_CONTEXT answers to 2 needs, has 5 below it by link and 59 requirements sharing its component, and is named on 9 lines outside its definition.

   ``sh scripts/impact.sh CREQ_HOST_ONE_CONTEXT``, on 5ce4a26 with the same
   needs written. Above it: ``FEAT_BEHAVIOUR_ONE_CONTEXT`` and
   ``STKH_ONE_OUTPUT``. Below: two markers,
   ``TEST_HOST_NOT_ONE_CONTEXT_FAILS`` with its run, and ``USE_SCRIPT``.
   Beside it: every requirement allocated to ``COMP_SCRIPT_HOST``. The
   lines: two markers in ``host.rs``; ``CREQ_HOST_TAKES_THE_ENDING_RETURNED``
   in ``components/endings.rst`` and ``CREQ_HOST_ROUTE_NAMED`` in
   ``components/routing.rst``; two lines each in ``decisions/changes.rst``
   and ``evidence/changes.rst``; and ``USE_SCRIPT`` in
   ``usage/scripts.rst``.

.. evd:: The impact of rejecting a binding for a branch making none of its sources only where that branch leads to no end
   :id: EVD_IMPACT_ALTERNATIVES_CHECKED_WHERE_NO_END
   :evd_kind: measurement
   :observed_on: 2026-12-21
   :observation: FEAT_ALTERNATIVES_CHECKED answers to 2 needs, has 17 below it by link, 32 requirements sharing its component and 1 feature requirement sharing its architecture, and is named on 1 line outside its definition.

   ``sh scripts/impact.sh FEAT_ALTERNATIVES_CHECKED``, on 3dff8fc with the
   needs of Felix-Ruh/agconflo-issues#70's second build step written but its
   change records. Above it: ``STKH_BRANCHES_MEET`` and
   ``STKH_WIRING_CHECKED``. Below: ``CREQ_VALIDATOR_REPORTS_SHARED_SOURCES``,
   ``ARCH_BRANCHES_MEET``, four markers, six test cases, four of them with
   their runs, and ``USE_EITHER_INPUT``. Beside it: every requirement
   allocated to ``COMP_WIRING_VALIDATOR``, and
   ``FEAT_BINDING_TAKES_WHICHEVER``, which ``ARCH_BRANCHES_MEET`` realises
   too. The line: the plan ``PR_167`` in ``pull-requests.rst``.

.. evd:: The impact of the validator reporting a branch making none of a binding's sources only where it leads to no end
   :id: EVD_IMPACT_VALIDATOR_REPORTS_SHARED_SOURCES_WHERE_NO_END
   :evd_kind: measurement
   :observed_on: 2026-12-21
   :observation: CREQ_VALIDATOR_REPORTS_SHARED_SOURCES answers to 3 needs, has 13 below it by link and 32 requirements sharing its component, and is named on 6 lines outside its definition.

   ``sh scripts/impact.sh CREQ_VALIDATOR_REPORTS_SHARED_SOURCES``, on 3dff8fc
   with the same needs written. Above it: ``FEAT_ALTERNATIVES_CHECKED``,
   ``STKH_BRANCHES_MEET`` and ``STKH_WIRING_CHECKED``. Below: four markers,
   five test cases, three of them with their runs, and ``USE_EITHER_INPUT``.
   Beside it: every requirement allocated to ``COMP_WIRING_VALIDATOR``. The
   lines: the three markers in ``clock.rs`` and one in ``wiring.rs``; the
   plan ``PR_167``; and ``USE_EITHER_INPUT`` in ``usage/documents.rst``.

.. evd:: The impact of a step with an output for status 0 alone giving what was printed
   :id: EVD_IMPACT_TOOL_STATUS_APART
   :evd_kind: measurement
   :observed_on: 2026-12-21
   :observation: FEAT_TOOL_STATUS_APART answers to 1 need, has 35 below it by link and 125 requirements sharing its components, and is named on 3 lines outside its definition.

   ``sh scripts/impact.sh FEAT_TOOL_STATUS_APART``, on 665454d with the needs
   of Felix-Ruh/agconflo-issues#72's second build step written. Above it:
   ``STKH_COMMAND_STATUS_APART``. Below: four component requirements,
   ``ARCH_TOOL_STATUS_APART``, six markers, thirteen test cases with nine
   runs, ``USE_MANIFEST_TOOL_RESULT`` and ``USE_SCRIPT_EXIT_STATUS``. Beside
   it: every requirement allocated to ``COMP_RUNNER`` (60),
   ``COMP_SCRIPT_HOST`` (60) and ``COMP_TOOL_PERFORMER`` (5). The lines: two
   in ``features/tools.rst`` and ``PR_169`` in ``pull-requests.rst``.

.. evd:: The impact of an ending on a router's branch being no defect
   :id: EVD_IMPACT_VALIDATOR_ENDINGS_RESOLVE_BRANCH
   :evd_kind: measurement
   :observed_on: 2026-12-21
   :observation: CREQ_VALIDATOR_ENDINGS_RESOLVE answers to 4 needs, has 6 below it by link and 35 requirements sharing its component, and is named on 9 lines outside its definition.

   ``sh scripts/impact.sh CREQ_VALIDATOR_ENDINGS_RESOLVE``, on ab15f5c with
   the needs of Felix-Ruh/agconflo-issues#71's third build step written.
   Above it: ``FEAT_RUN_ENDS_AT_A_NAMED_ENDING``,
   ``FEAT_RUN_ENDS_ON_A_BRANCH``, ``STKH_WORKFLOW_ENDS_IN_NAMED_WAYS`` and
   ``STKH_ROUTING``. Below: the marker ``IMPL_WIRING_ENDINGS``,
   ``TEST_WIRING_ENDINGS_CHECKED`` and ``TEST_WIRING_NODE_ENDINGS_CHECKED``
   with their runs, and ``USE_ENDINGS``. Beside it: every requirement
   allocated to ``COMP_WIRING_VALIDATOR``. The lines: the marker in
   ``wiring.rs``; three in ``decisions/changes.rst`` and two in
   ``evidence/changes.rst``, of the changes before; two in
   ``pull-requests.rst``, of ``PR_160`` and ``PR_168``; and ``USE_ENDINGS`` in
   ``usage/documents.rst``.

.. evd:: The impact of a part stopping its list only where the list does not go on
   :id: EVD_IMPACT_PART_ENDING_ELSEWHERE_GOES_ON
   :evd_kind: measurement
   :observed_on: 2026-12-21
   :observation: FEAT_PART_ENDING_ELSEWHERE_STOPS_ITS_LIST answers to 1 need, has 13 below it by link, 47 requirements sharing its components and 1 feature requirement sharing its architecture, and is named on 1 line outside its definition.

   ``sh scripts/impact.sh FEAT_PART_ENDING_ELSEWHERE_STOPS_ITS_LIST``, on
   54b374c with the needs of Felix-Ruh/agconflo-issues#71's fourth build step
   written. Above it: ``STKH_WORKFLOW_ENDS_IN_NAMED_WAYS``. Below:
   ``CREQ_SCHEDULER_PART_ENDING_ELSEWHERE``,
   ``CREQ_RECORD_HOLDS_THE_ENDING_REACHED``, ``ARCH_NODE_ENDINGS``, three
   markers, three test cases with their runs, and ``USE_NODE_ENDINGS``. Beside
   it: every requirement allocated to the run scheduler and the run record,
   and ``FEAT_NODE_ENDS_IN_NAMED_WAYS``. The line: ``PR_168``.

.. evd:: The impact of the scheduler ending a pass only where its list does not go on
   :id: EVD_IMPACT_SCHEDULER_PART_ENDING_ELSEWHERE_GOES_ON
   :evd_kind: measurement
   :observed_on: 2026-12-21
   :observation: CREQ_SCHEDULER_PART_ENDING_ELSEWHERE answers to 2 needs, has 4 below it by link and 20 requirements sharing its component, and is named on 3 lines outside its definition.

   ``sh scripts/impact.sh CREQ_SCHEDULER_PART_ENDING_ELSEWHERE``, on 54b374c
   with the same needs written. Above it:
   ``FEAT_PART_ENDING_ELSEWHERE_STOPS_ITS_LIST`` and
   ``STKH_WORKFLOW_ENDS_IN_NAMED_WAYS``. Below: the marker
   ``IMPL_SCHEDULER_ENDING_REACHED``,
   ``TEST_RUN_A_PART_ENDING_ELSEWHERE_STOPS_ITS_LIST`` with its run, and
   ``USE_NODE_ENDINGS``. Beside it: every requirement allocated to
   ``COMP_RUN_SCHEDULER``. The lines: the marker in ``scheduler.rs``,
   ``PR_168`` and ``USE_NODE_ENDINGS`` in ``usage/documents.rst``.

.. evd:: The impact of a workflow's argument taken part by part being no defect
   :id: EVD_IMPACT_EACH_WIRING_CHECKED_ARGUMENT
   :evd_kind: measurement
   :observed_on: 2026-12-22
   :observation: FEAT_EACH_WIRING_CHECKED answers to 2 needs, has 11 below it by link and 40 requirements sharing its component, and is named on 1 line outside its definition.

   ``sh scripts/impact.sh FEAT_EACH_WIRING_CHECKED``, on ad955ca with the needs
   of Felix-Ruh/agconflo-issues#73's third build step written. Above it:
   ``STKH_EACH_ITEM`` and ``STKH_WIRING_CHECKED``. Below: three component
   requirements, ``ARCH_EACH_WIRING_CHECKED``, the marker ``IMPL_WIRING_EACH``,
   three test cases with two runs, and ``USE_EACH``. Beside it: every
   requirement allocated to ``COMP_WIRING_VALIDATOR``. The line: ``PR_174`` in
   ``pull-requests.rst``.

.. evd:: The impact of an input of an instance that does not route being no defect
   :id: EVD_IMPACT_VALIDATOR_ROUTED_INPUT
   :evd_kind: measurement
   :observed_on: 2026-12-22
   :observation: CREQ_VALIDATOR_ROUTED_INPUT answers to 6 needs, has 8 below it by link and 44 requirements sharing its component, and is named on 4 lines outside its definition.

   ``sh scripts/impact.sh CREQ_VALIDATOR_ROUTED_INPUT``, on f4261be with the
   needs of ``PR_174``'s fourth build step written. Above it:
   ``FEAT_ROUTE_WALKS_CHOSEN_EDGES`` and ``FEAT_INPUT_AMISS_REFUSED`` with their
   four goals. Below: two markers, three test cases with their two runs, and
   ``USE_ROUTED_INPUT``. Beside it: every requirement allocated to
   ``COMP_WIRING_VALIDATOR``. The lines: the two markers in ``wiring.rs``,
   ``PR_174`` and ``USE_ROUTED_INPUT``.

.. evd:: The impact of the reader reading an ending beside an input
   :id: EVD_IMPACT_READER_READS_NODE_ENDINGS
   :evd_kind: measurement
   :observed_on: 2026-12-22
   :observation: CREQ_READER_READS_NODE_ENDINGS answers to 2 needs, has 6 below it by link and 27 requirements sharing its component, and is named on 6 lines outside its definition.

   ``sh scripts/impact.sh CREQ_READER_READS_NODE_ENDINGS``, on f4261be with the
   same needs written. Above it: ``FEAT_NODE_ENDS_IN_NAMED_WAYS`` and
   ``STKH_WORKFLOW_ENDS_IN_NAMED_WAYS``. Below: three markers,
   ``TEST_READER_NODE_ENDINGS_READ`` with its run, and ``USE_NODE_ENDINGS``.
   Beside it: every requirement allocated to ``COMP_TOPOLOGY_READER``. The
   lines: the markers in ``reader.rs``, ``components/endings.rst``,
   ``components/routing.rst`` and ``USE_NODE_ENDINGS``.

.. evd:: The impact of the writer writing an ending beside an input
   :id: EVD_IMPACT_WRITER_WRITES_NODE_ENDINGS
   :evd_kind: measurement
   :observed_on: 2026-12-22
   :observation: CREQ_WRITER_WRITES_NODE_ENDINGS answers to 2 needs, has 5 below it by link and 15 requirements sharing its component, and is named on 3 lines outside its definition.

   ``sh scripts/impact.sh CREQ_WRITER_WRITES_NODE_ENDINGS``, on f4261be with the
   same needs written. Above it: the same two. Below: three markers and
   ``TEST_WRITER_NODE_ENDINGS_WRITTEN`` with its run. Beside it: every
   requirement allocated to ``COMP_TOPOLOGY_WRITER``. The lines: the markers in
   ``writer.rs``.

.. evd:: The impact of an ending with an input and no branch being no branch's
   :id: EVD_IMPACT_READER_READS_ENDING_BRANCH
   :evd_kind: measurement
   :observed_on: 2026-12-22
   :observation: CREQ_READER_READS_ENDING_BRANCH answers to 3 needs, has 4 below it by link and 27 requirements sharing its component, and is named on 3 lines outside its definition.

   ``sh scripts/impact.sh CREQ_READER_READS_ENDING_BRANCH``, on f4261be with the
   same needs written. Above it: ``FEAT_RUN_ENDS_ON_A_BRANCH``,
   ``STKH_ROUTING`` and ``STKH_WORKFLOW_ENDS_IN_NAMED_WAYS``. Below:
   ``IMPL_READER_ENDING_BRANCH``, ``TEST_READER_ENDING_BRANCH_READ`` with its
   run, and ``USE_ENDINGS``. Beside it: every requirement allocated to
   ``COMP_TOPOLOGY_READER``. The lines: the marker in ``reader.rs``,
   ``components/endings.rst`` and ``USE_ENDINGS``.

.. evd:: The impact of an ending asked of an output's binding alone
   :id: EVD_IMPACT_VALIDATOR_NODE_ENDINGS_TAKEN
   :evd_kind: measurement
   :observed_on: 2026-12-22
   :observation: CREQ_VALIDATOR_NODE_ENDINGS_TAKEN answers to 2 needs, has 13 below it by link and 44 requirements sharing its component, and is named on 8 lines outside its definition.

   ``sh scripts/impact.sh CREQ_VALIDATOR_NODE_ENDINGS_TAKEN``, on f4261be with
   the same needs written. Above it: ``FEAT_NODE_ENDS_IN_NAMED_WAYS`` and
   ``STKH_WORKFLOW_ENDS_IN_NAMED_WAYS``. Below: five markers, four test cases
   with three runs, and ``USE_NODE_ENDINGS``. Beside it: every requirement
   allocated to ``COMP_WIRING_VALIDATOR``. The lines: the markers in
   ``wiring.rs``, ``components/endings.rst``, one in ``decisions/changes.rst``
   and ``USE_NODE_ENDINGS``.

.. evd:: The impact of letting only the tools that ask start containers
   :id: EVD_IMPACT_TOOL_RUNS_CONTAINERS_WHERE_ASKED
   :evd_kind: measurement
   :observed_on: 2026-12-22
   :observation: FEAT_TOOL_RUNS_CONTAINERS answers to 1 need, has 21 below it by link, 47 requirements sharing its components and 1 feature requirement sharing its architecture, and is named on no line outside its definition.

   ``sh scripts/impact.sh FEAT_TOOL_RUNS_CONTAINERS``, on 18c3a51. Above it:
   ``STKH_TOOL_RUNS_CONTAINERS``. Below: ``CREQ_GRANTS_READS_DOCKER``,
   ``CREQ_SANDBOX_ENGINE_BESIDE``, ``CREQ_SANDBOX_ENGINE_LOADED``,
   ``ARCH_TOOL_CONTAINERS``, four markers, six test cases with their runs,
   and ``USE_GRANTS``. Beside it: the other requirements of
   ``COMP_GRANTS_READER`` and ``COMP_SANDBOX``, and
   ``FEAT_TOOL_CONTAINERS_CONFINED``, which ``ARCH_TOOL_CONTAINERS``
   realises too.

.. evd:: The impact of making an engine only beside a container that asks for one
   :id: EVD_IMPACT_SANDBOX_ENGINE_BESIDE_WHERE_ASKED
   :evd_kind: measurement
   :observed_on: 2026-12-22
   :observation: CREQ_SANDBOX_ENGINE_BESIDE answers to 4 needs, has 10 below it by link, 32 requirements sharing its component and none an architecture's, and is named on 3 lines outside its definition.

   ``sh scripts/impact.sh CREQ_SANDBOX_ENGINE_BESIDE``, on 18c3a51. Above
   it: ``FEAT_TOOL_RUNS_CONTAINERS``, ``FEAT_TOOL_CONTAINERS_CONFINED`` and
   their stakeholder requirements. Below: ``IMPL_SANDBOX_ENGINE``, four test
   cases with their runs, and ``USE_GRANTS``. Beside it: the other
   requirements of ``COMP_SANDBOX``. The lines: the marker in
   ``sandbox.rs``, one in ``changes.rst`` and the usage's links.
