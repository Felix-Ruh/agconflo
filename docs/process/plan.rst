=================
Rules of planning
=================

How an agent plans a change: what a plan holds, in what order, and what it
decides itself rather than asking.

.. rule:: A change is planned before it is implemented
   :id: RULE_PLAN_BEFORE_IMPLEMENTING
   :during: ACT_PLAN, ACT_IMPLEMENT
   :derived_from: STKH_SELF_HOSTING
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: review
   :statement: An agent shall present a plan for a change before implementing it.

.. rule:: A chat agent waits for the plan's approval
   :id: RULE_WAIT_FOR_APPROVAL
   :during: ACT_PLAN, ACT_IMPLEMENT
   :derived_from: STKH_SELF_HOSTING
   :after: RULE_PLAN_BEFORE_IMPLEMENTING
   :ears_pattern: ubiquitous
   :audience: chat
   :authority: ask
   :checked: review
   :statement: An agent working in a chat shall wait for the maintainer's approval of a plan before implementing it.

   The same holds for a defect or a change of behaviour: its analysis comes
   first, and the code only after the analysis is approved.

.. rule:: A workflow step decides where a chat agent would ask
   :id: RULE_WORKFLOW_STEP_DECIDES_ALONE
   :during: ACT_SETUP, ACT_GATHER, ACT_QUERY_GRAPH, ACT_PLAN, ACT_AUTHOR_NEED, ACT_CHANGE_METAMODEL, ACT_IMPLEMENT, ACT_TEST, ACT_REVIEW, ACT_COMMIT, ACT_REPORT, ACT_RECORD, ACT_WORKFLOW
   :derived_from: STKH_SELF_HOSTING
   :excepts: RULE_WAIT_FOR_APPROVAL, RULE_ASK_WHAT_NOTHING_SETTLES, RULE_ASK_WHEN_A_CORRECT_STATEMENT_IS_REFUSED
   :ears_pattern: ubiquitous
   :audience: workflow
   :authority: do
   :checked: review
   :statement: An agent working as a step of a workflow shall decide by itself what a rule it excepts has an agent ask the maintainer, unless a person step of its workflow holds that decision.

   A step has nobody to ask, and Agconflo's development is to run without
   the maintainer (``STKH_SELF_HOSTING``). Where a rule this one excepts would
   have it ask, it decides and its run keeps the reasons: a decision nothing
   in the repository or a measurement settles, and a statement a wording rule
   refuses, which it rewords. The rules whose question stays the
   maintainer's are ``RULE_WORKFLOW_STEP_STOPS_FOR_THE_MAINTAINER``'s.

   The maintainer's words of 2026-12-12, of a proposal sorting the rules an
   agent asks by into those a step decides and those it stops at: "ok, yea I
   like your proposal for that".

.. rule:: A workflow step stops where only the maintainer may decide
   :id: RULE_WORKFLOW_STEP_STOPS_FOR_THE_MAINTAINER
   :during: ACT_SETUP, ACT_PLAN, ACT_AUTHOR_NEED, ACT_CHANGE_METAMODEL, ACT_TEST
   :derived_from: STKH_SELF_HOSTING
   :excepts: RULE_ASK_WHEN_EXPECTED_OUTPUT_MOVES, RULE_ASK_WHEN_GOALS_CONFLICT, RULE_GOAL_CHANGES_AT_ITS_STAKEHOLDERS_WORD, RULE_NO_INVENTED_GOAL, RULE_EXIT_126_IS_POLICY
   :ears_pattern: ubiquitous
   :audience: workflow
   :authority: do
   :checked: review
   :statement: An agent working as a step of a workflow shall end its run saying why where a rule it excepts has an agent ask the maintainer, unless a person step of its workflow holds that decision.

   The maintainer's words of 2026-12-12, of a proposal sorting the rules an
   agent asks by into those a step decides and those it stops at: "ok, yea I
   like your proposal for that". Nothing waits on the maintainer: the run
   ends, and the chat agent reviewing it sees why.

   - An expected output that moved as nobody predicted: kept silently, it
     turns a broken check into a passing one.
   - Two requirements that cannot both hold, a goal to change, a requirement
     needing a goal nobody stated: each settles a goal of the maintainer's.
     A need a development workflow was shown to have is the exception, which
     ``RULE_WORKFLOW_NEED_IS_A_GOAL`` has a step write as a goal.
   - A binary blocked by policy: a step does not work around a security
     block.

.. rule:: One recommendation per decision
   :id: RULE_ONE_RECOMMENDATION_PER_DECISION
   :during: ACT_PLAN
   :derived_from: STKH_SELF_HOSTING
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: review
   :statement: An agent shall give each decision of a plan one recommendation with the alternatives and concretely why each of them lost.

   A plan that ends in a list of open questions hands back the work it
   existed to do. "An enum change needs its own fixture" is a reason; "that
   seemed worse" is not.

.. rule:: What can be measured is decided, not asked
   :id: RULE_DECIDE_WHAT_CAN_BE_MEASURED
   :during: ACT_PLAN, ACT_GATHER
   :derived_from: STKH_SELF_HOSTING
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: review
   :statement: An agent shall settle by reading, querying or experimenting each decision a measurement can settle, and present the decision with its evidence.

   Nearly every choice here is settled by reading a file, running a query or
   running an experiment, and doing that is the work. Asking about one spends
   a round trip to arrive where the measurement already was.

.. rule:: What nothing can settle is asked
   :id: RULE_ASK_WHAT_NOTHING_SETTLES
   :during: ACT_PLAN, ACT_IMPLEMENT
   :derived_from: STKH_SELF_HOSTING
   :refines: RULE_DECIDE_WHAT_CAN_BE_MEASURED
   :ears_pattern: unwanted
   :audience: all
   :authority: ask
   :checked: review
   :statement: If the work needs a decision that the repository and a measurement cannot settle, then An agent shall stop and ask the maintainer.

   Not as a bullet list at the end of a plan: as the one question it is.

.. rule:: An uncertain detail is settled by an experiment
   :id: RULE_EXPERIMENT_WHILE_PLANNING
   :during: ACT_PLAN, ACT_GATHER
   :derived_from: STKH_SELF_HOSTING
   :refines: RULE_DECIDE_WHAT_CAN_BE_MEASURED
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: review
   :statement: An agent shall settle an uncertain detail of a plan by an experiment it rolls back afterwards.

   A throwaway fixture, a query, a scratch clone. Replanning because an
   experiment contradicted the plan is the normal outcome, not a mistake to
   hide.

.. rule:: A plan leads with what changes its scope
   :id: RULE_PLAN_LEADS_WITH_SCOPE
   :during: ACT_PLAN
   :derived_from: STKH_SELF_HOSTING
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: review
   :statement: An agent shall open a plan with anything that changes its scope or might be cut from it.

   A fact found while gathering that invalidates part of the request belongs
   in the first paragraph, not an appendix.

.. rule:: A plan's decisions are a table
   :id: RULE_PLAN_DECISION_TABLE
   :during: ACT_PLAN
   :derived_from: STKH_SELF_HOSTING
   :refines: RULE_ONE_RECOMMENDATION_PER_DECISION
   :after: RULE_PLAN_LEADS_WITH_SCOPE
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: review
   :statement: An agent shall lay out a plan's decisions as a table of the decision, the recommendation and the alternatives considered.

   The table is how a plan's decisions are shown in a chat. They are kept as
   proposed decisions in the graph (``RULE_PLAN_DECISIONS_PROPOSED``), each
   with its alternatives and why each lost in its body, so the table's rows
   are what a query of them returns.

.. rule:: A plan reasons from the repository's numbers
   :id: RULE_PLAN_NUMBERS_FROM_THE_REPOSITORY
   :during: ACT_PLAN
   :derived_from: STKH_SELF_HOSTING
   :refines: RULE_FACTS_FROM_THE_REPOSITORY
   :after: RULE_PLAN_DECISION_TABLE
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: review
   :statement: An agent shall reason in a plan with numbers read out of the repository rather than recalled.

.. rule:: A plan numbers its pitfalls
   :id: RULE_PLAN_PITFALLS
   :during: ACT_PLAN
   :derived_from: STKH_SELF_HOSTING
   :after: RULE_PLAN_NUMBERS_FROM_THE_REPOSITORY
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: review
   :statement: An agent shall number a plan's pitfalls and name the concrete failure each one prevents.

.. rule:: A plan's build order is commits each verifiable alone
   :id: RULE_PLAN_BUILD_ORDER
   :during: ACT_PLAN
   :derived_from: STKH_SELF_HOSTING
   :after: RULE_PLAN_PITFALLS
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: review
   :statement: An agent shall give a plan's build order as a series of commits each verifiable on its own.

.. rule:: A plan says which tests it adds
   :id: RULE_PLAN_TESTS
   :during: ACT_PLAN, ACT_TEST
   :derived_from: STKH_SELF_HOSTING
   :after: RULE_PLAN_BUILD_ORDER
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: review
   :statement: An agent shall list a plan's tests with the positive ones briefly and the error-path ones at length, each with why it matters.

.. rule:: A plan evaluates itself
   :id: RULE_PLAN_SELF_EVALUATION
   :during: ACT_PLAN
   :derived_from: STKH_SELF_HOSTING
   :after: RULE_PLAN_TESTS
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: review
   :statement: An agent shall end a plan with what in it is most likely wrong, what cannot be verified and what is most likely to grow.

.. rule:: A chat agent's plan invites approval or a cut
   :id: RULE_PLAN_INVITES_APPROVAL
   :during: ACT_PLAN
   :derived_from: STKH_SELF_HOSTING
   :after: RULE_PLAN_SELF_EVALUATION
   :ears_pattern: ubiquitous
   :audience: chat
   :authority: ask
   :checked: review
   :statement: An agent working in a chat shall close a plan by inviting the maintainer's approval or a cut.

.. rule:: A plan and a report are tight
   :id: RULE_PLANS_AND_REPORTS_TIGHT
   :during: ACT_PLAN, ACT_REPORT
   :derived_from: STKH_SELF_HOSTING
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: review
   :statement: An agent shall write a plan or a report in tables and short paragraphs with no padding.

.. rule:: A piece of work's pull request is opened before its plan is written
   :id: RULE_PULL_REQUEST_OPENED_FIRST
   :during: ACT_PLAN
   :derived_from: STKH_KNOWLEDGE_IN_THE_GRAPH
   :ears_pattern: ubiquitous
   :audience: chat
   :authority: do
   :checked: review
   :statement: An agent shall open the pull request of a piece of work as a draft before it writes the work's plan.

   The plan is the body of the pull request's need, whose id is the pull
   request's number (``DEC_PULL_REQUEST_IS_A_NEED_TYPE``), and GitHub gives
   the number only to a pull request it has. A branch with nothing to commit
   yet gets an empty commit, which the squash merge takes away; the
   description names the need and the query for its decisions.

.. rule:: A plan is written in the need of its pull request
   :id: RULE_PLAN_IN_ITS_PULL_REQUEST
   :during: ACT_PLAN, ACT_RECORD
   :derived_from: STKH_KNOWLEDGE_IN_THE_GRAPH
   :refines: RULE_NO_NOTES_FILE
   :after: RULE_PULL_REQUEST_OPENED_FIRST
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: review
   :statement: An agent shall write a plan's scope, build order, pitfalls, tests and self-evaluation in the body of the need of the plan's pull request.

   The maintainer ruled it on 2026-12-18 (``DEC_PULL_REQUEST_IS_A_NEED_TYPE``):
   a plan written on the issue or in the pull request's description is text
   no query reaches. The need is written on the work's branch, in
   ``docs/pull-requests.rst``, and changes with the plan; the issue and the
   description name it.

.. rule:: A plan's decisions are recorded as proposed decisions
   :id: RULE_PLAN_DECISIONS_PROPOSED
   :during: ACT_PLAN, ACT_RECORD
   :derived_from: STKH_KNOWLEDGE_IN_THE_GRAPH
   :refines: RULE_RECORD_BY_KIND
   :after: RULE_PLAN_IN_ITS_PULL_REQUEST
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: review
   :statement: An agent shall record each decision of a plan as a proposed decision decided in the plan's pull request.

   Written as any decision is, its alternatives and why each lost in its
   body, before the plan is shown for approval, so that what the maintainer
   approves is what the graph holds (``DEC_DECISIONS_PROPOSED_UNTIL_APPROVED``).
   A decision the plan changes is superseded by a proposed one, as any is.

.. rule:: An approval is recorded in the decisions it approves
   :id: RULE_APPROVAL_ACCEPTS_THE_DECISIONS
   :during: ACT_PLAN, ACT_RECORD
   :derived_from: STKH_KNOWLEDGE_IN_THE_GRAPH
   :refines: RULE_RULING_IN_THE_MAINTAINERS_WORDS
   :after: RULE_PLAN_DECISIONS_PROPOSED
   :ears_pattern: event
   :audience: chat
   :authority: do
   :checked: review
   :statement: When the maintainer approves a plan, An agent shall mark each decision the plan proposed accepted, dated the day of the approval and quoting it.

   A decision the maintainer cut becomes ``rejected`` with the cut's words,
   and one the maintainer changed is rewritten before it is accepted.

.. rule:: A change of behaviour is analysed in a step that changes nothing
   :id: RULE_ANALYSE_BEFORE_CHANGING_BEHAVIOUR
   :during: ACT_PLAN, ACT_GATHER
   :derived_from: STKH_SELF_HOSTING
   :refines: RULE_PLAN_BEFORE_IMPLEMENTING
   :ears_pattern: event
   :audience: all
   :authority: do
   :checked: review
   :statement: When a defect is reported or a behaviour has to change, An agent shall analyse it in a step of its own that changes nothing.

   The facts first, several real options each with why it would or would not
   work here, one recommendation, the pitfalls, the tests to add and a
   self-evaluation - the plan's own parts, for one defect. The code comes in
   a later step, after the analysis is approved.

.. rule:: A batch of defects is analysed before any is implemented
   :id: RULE_BUNDLE_ANALYSES
   :during: ACT_PLAN, ACT_IMPLEMENT
   :derived_from: STKH_SELF_HOSTING
   :refines: RULE_ANALYSE_BEFORE_CHANGING_BEHAVIOUR
   :ears_pattern: ubiquitous
   :audience: chat
   :authority: ask
   :checked: review
   :statement: An agent working in a chat shall analyse every defect of a batch before implementing any of them, and ask for one approval covering the batch.

   No implementing the first while the second is still unapproved.

.. rule:: A plan goes past the wrong turns of earlier changes for its issue
   :id: RULE_PLAN_PAST_THE_WRONG_TURNS
   :during: ACT_PLAN
   :derived_from: STKH_SELF_HOSTING
   :after: RULE_START_PLAN_FROM_ITS_PULL_REQUEST
   :follows: DEC_WRONG_TURN_IS_A_NEED_TYPE
   :ears_pattern: event
   :audience: all
   :authority: do
   :checked: review
   :statement: When it plans a change for an issue, An agent shall read the wrong turns of earlier changes for it, as MATCH (w:wrong_turn) WHERE w.issues CONTAINS "issues#44" RETURN w.id, w.observation, w.content finds issue 44's.

   A wrong turn is a change a workflow's run made for the issue and found
   wrong, with the causes its records support. The plan says what it does
   otherwise, and a decision taken because of one names it in
   ``supported_by``. No rows means that no run got that far.
