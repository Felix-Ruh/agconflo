===============
Calling a model
===============

A node's script calling a language model: which model answers, what it is
shown, what comes back, and what bounds it. Every requirement here derives from
a goal in ``stakeholder/execution`` or ``stakeholder/context``, and each is
written against the decisions in ``decisions/models``.

What a call does not do here is what keeps this a slice. It sends one message
and no system prompt, offers no tools, streams nothing, and is not recorded
anywhere but in the contexts it takes and gives. A call is something a script
does during its activation, so everything already true of an activation - the
fresh state, the environment, the limits, the run's refusal of its output -
holds unchanged.

Each requirement was checked by hand against the question no rule can ask:
could this be false while its parent is true? The body of each says how.
Three statements are ``ubiquitous`` - which model answers, what it is shown and
what comes back are true of every call - and two ``unwanted``; of the two
added for what calls cost, one of each, and of the two added for what steps
cost, one of each.

The feature's architecture follows them. It realises those five requirements
and names the components they are divided between, which are defined in
``components/models``. The two bounding calls by what they cost have an
architecture of their own, ``ARCH_MODEL_COST``, and so have the two bounding
steps, ``ARCH_STEP_COST``.

.. feat_req:: A script's call goes to the model its caller chose for the role
   :id: FEAT_MODEL_BY_ROLE
   :derived_from: STKH_PROVIDER_CHOICE
   :ears_pattern: ubiquitous
   :verification_method: test
   :statement: Agconflo shall send each model call a script makes to the model its caller mapped the call's role to when starting the run.

   The parent asks that one workflow run against different providers. A script
   is part of the workflow, so what a script names cannot be a provider's model
   (``DEC_MODELS_BY_ROLE``): it names a role, and the caller says which model
   plays it.

   It can be false while the parent holds. A workflow whose scripts name
   ``openai::gpt-something`` does run against a different provider - once every
   script naming it has been edited - and the parent, read loosely, is met. What
   this adds is that the change happens where the run starts, and nowhere in
   the workflow.

   The test is the parent's claim made concrete: the same workflow and the same
   scripts, run twice with two mappings, reach two providers' formats.

.. feat_req:: A model is shown exactly the contexts its call is made with
   :id: FEAT_MODEL_WINDOW_IS_THE_PROMPT
   :derived_from: STKH_EXPLICIT_CONTEXT
   :ears_pattern: ubiquitous
   :verification_method: test
   :statement: Agconflo shall send a model exactly the contexts a call to it is made with.

   The parent gives a node exactly the contexts wired to it. A model call is the
   moment those contexts, assembled, become a window, and this says the window
   is exactly the contexts assembled and nothing the engine chose to add.

   It can be false while the parent holds. A node given exactly what was wired to
   it can still have its call prefixed with a system prompt the engine wrote,
   decorated with instructions, or trimmed to fit - and the question "what was in
   this call's window?" then has an answer nobody wired. Measured, ``genai``
   adds parameters and no text (``EVD_GENAI_TWO_FORMATS_EXACT``), so what
   remains to hold is the engine's own restraint.

   Taking the prompt as a context rather than a string is what makes the window
   nameable afterwards (``DEC_PROMPT_IS_A_CONTEXT``).

   Revised under ``DEC_CHANGE_MODEL_WINDOW``. It had said "the rendering of the
   prompt context a script passes it as the call's only content", which also
   said how many contexts a call is made with, who passes them, and that they
   go as one rendering. Those are the decision's choices; the parent asks none
   of them.

.. feat_req:: A model's answer is a context of its own
   :id: FEAT_MODEL_ANSWER_IS_A_CONTEXT
   :derived_from: STKH_PROVENANCE
   :ears_pattern: ubiquitous
   :verification_method: test
   :statement: Agconflo shall give a script a model's answer as a new context.

   The parent records which context each byte of a node's input came from. A
   model's answer is the first bytes in this project that no node wrote, and
   the ones whose origin matters most.

   It can be false while the parent holds. A host returning the answer as a Lua
   string meets the parent for every node downstream - they receive contexts -
   while the node that called the model splices the answer into its output
   indistinguishably from its own text. As a context the answer has an
   identifier, and a script composing it into its output holds it by reference,
   so the model's bytes stay the model's (``DEC_PROMPT_IS_A_CONTEXT``).

.. feat_req:: A script's model calls are bounded
   :id: FEAT_MODEL_CALLS_LIMITED
   :derived_from: STKH_STEP_BUDGET
   :ears_pattern: unwanted
   :verification_method: test
   :statement: If a node's script makes more calls to models given no price than its limit allows, then Agconflo shall fail that activation.

   The parent stops a run that exceeds its step budget, because a runaway loop
   through a model spends real money. A step is an activation, and one
   activation was measured making 2000 calls (``EVD_MODEL_CALLS_UNLIMITED``).

   It can be false while the parent holds, exactly as measured: the run stopped
   at its budget every time, having counted 2000 calls as one step. With calls
   limited per activation (``DEC_CALLS_BOUNDED_BY_PRICE_OR_COUNT``), the budget
   and the limit together bound what a run can spend. A model with a price is
   bounded by what its calls cost instead (``FEAT_PRICED_CALLS_BOUNDED``), and
   one priced at nothing by neither; revised under
   ``DEC_CHANGE_MODEL_CALLS_LIMITED``.

.. feat_req:: A failed model call says which failure it was
   :id: FEAT_MODEL_FAILURE_CARRIED
   :derived_from: STKH_TYPED_FAILURE
   :ears_pattern: unwanted
   :verification_method: test
   :statement: If a model call fails, then Agconflo shall fail that activation carrying the call's role and what the provider answered.

   The parent reports which failure occurred when a node fails, and a model
   call fails for reasons its caller acts on differently: a key that has
   expired, a provider that is overloaded, a role nobody mapped.

   It can be false while the parent holds. A failure reported as the script's
   own error, carrying ``genai``'s message, has said a failure occurred and made
   its caller read prose to learn which - where the status was a value all
   along (``EVD_GENAI_ERROR_STATUS``). And a failure that does not name the role
   leaves a caller mapping several not knowing which mapping to fix.

   A call to a role mapped to nothing is among these, and fails without reaching
   any provider.

.. feat_arch:: Calling a model splits into a model roster and the script host
   :id: ARCH_MODELS
   :realises: FEAT_MODEL_BY_ROLE, FEAT_MODEL_WINDOW_IS_THE_PROMPT, FEAT_MODEL_ANSWER_IS_A_CONTEXT, FEAT_MODEL_CALLS_LIMITED, FEAT_MODEL_FAILURE_CARRIED
   :uses: COMP_MODEL_ROSTER, COMP_SCRIPT_HOST
   :statement: Agconflo shall allocate calling a model to the model roster and the script host.

   Two components, each answerable for what the other cannot guarantee:

   - The model roster answers for a call: which model a role reaches, what goes
     on the wire, and what a provider's failure becomes. It knows nothing of
     scripts or activations, and a call made through it is the same call
     whoever made it.
   - The script host answers for what a script may do with calls: that its
     prompt is a context, that its answer comes back as one, how many calls an
     activation may make, and that a failed call ends the activation. Each of
     those is a statement about one activation, which is the host's unit.

   ``FEAT_MODEL_FAILURE_CARRIED`` is the requirement split across both, and the
   split is the division: the roster says what failed and how, and the host says
   that a failure ends the activation.

   The decisions this is built against are named here rather than linked:

   - ``DEC_DECISIONS_THROUGH_THEIR_ENDPOINT``: the roster calls chat models
     through ``genai``, superseding ``DEC_MODELS_THROUGH_GENAI``.
   - ``DEC_MODELS_IN_LUA_CRATE``: both live in ``agconflo-lua``.
   - ``DEC_MODELS_BY_ROLE``: a script names a role; the caller's roster maps it.
   - ``DEC_BEHAVIOUR_ASYNC``: a call is awaited, so the host runs scripts
     asynchronously.
   - ``DEC_HOOK_ON_THE_THREAD``: the instruction limit is set on the thread a
     script runs in, since the state's hook does not reach it there.
   - ``DEC_CALLS_BOUNDED_BY_PRICE_OR_COUNT``: calls to a model given no price
     are counted per activation.
   - ``DEC_PROMPT_IS_A_CONTEXT``: a prompt is a context and its rendering is all
     that is sent.

.. feat_req:: A priced model's calls stop at the run's spending limit
   :id: FEAT_PRICED_CALLS_BOUNDED
   :derived_from: STKH_CALLS_BOUNDED_BY_COST, STKH_STEP_BUDGET
   :ears_pattern: unwanted
   :verification_method: test
   :statement: If a run has spent its spending limit on model calls, then Agconflo shall make no further call in it to a model priced above nothing.

   What a run spends is what its calls cost at the prices the person gave,
   counted from the tokens each call's provider reported, the calls of an
   earlier start or resume of the same run included. A run is stopped where
   the money is, not where a count of calls guessed it would be.

   It can be false while the parents hold: a run counting calls is bounded
   and has met ``STKH_STEP_BUDGET``, and a mapping naming prices that nothing
   reads gives the prices and bounds nothing by them.

.. feat_req:: A model priced at nothing is called without a bound
   :id: FEAT_FREE_CALLS_UNBOUNDED
   :derived_from: STKH_CALLS_BOUNDED_BY_COST
   :ears_pattern: ubiquitous
   :verification_method: test
   :statement: Agconflo shall bound by neither their number nor their cost the calls of a model its person prices at nothing.

   The second half of the parent, which the maintainer ruled in so many words:
   "the local model costs nothing". A step on such a model works as long as
   its question needs.

   It can be false while the first half of the parent holds, which is the
   case it was written for: a bound by cost alongside a count kept for every
   model.

.. feat_arch:: Bounding calls by cost splits across the mapping, the roster, the host, the record and the runner
   :id: ARCH_MODEL_COST
   :realises: FEAT_PRICED_CALLS_BOUNDED, FEAT_FREE_CALLS_UNBOUNDED
   :uses: COMP_MODEL_MAP, COMP_MODEL_ROSTER, COMP_SCRIPT_HOST, COMP_RUN_RECORD, COMP_RUNNER
   :statement: Agconflo shall allocate bounding model calls by their cost to the model map, the model roster, the script host, the run record and the runner.

   - The model map reads each role's price and the run's spending limit, and
     refuses a priced role with no limit.
   - The model roster reports each call's tokens, holds the prices, and keeps
     what the run has spent.
   - The script host refuses a priced call once the limit is spent, adds each
     call's cost, fails a priced call whose tokens are unknown, and counts
     only unpriced calls.
   - The run record keeps each exchange's role and tokens.
   - The runner counts what a resumed or answered run's record says it spent.

   The decisions it is built against: ``DEC_PRICES_IN_THE_MAPPING``,
   ``DEC_SPEND_LIMIT_PER_RUN``, ``DEC_RECORD_HOLDS_TOKENS`` and
   ``DEC_CALLS_BOUNDED_BY_PRICE_OR_COUNT``.

.. feat_req:: A run whose models all have a price is held to no count of steps
   :id: FEAT_PRICED_RUN_NOT_COUNTED
   :derived_from: STKH_STEPS_BOUNDED_BY_COST
   :ears_pattern: ubiquitous
   :verification_method: test
   :statement: Agconflo shall hold to no step budget a run that can call no model without a price.

   The parent's second half, and the maintainer's ruling: "the local model
   is still free and shouldn't be limited in calls". A run whose models all
   have a price spends what ``FEAT_PRICED_CALLS_BOUNDED`` lets it, and one
   whose models cost nothing spends nothing, so a count of its steps bounds
   no money. A run with no model at all is such a run.

   It can be false while the parent's first half holds, which is the case
   it was written for: a run bounded by what it spends and still stopped at
   a count of steps that cost nothing.

.. feat_req:: A run that can call a model without a price needs a step budget
   :id: FEAT_UNPRICED_RUN_NEEDS_A_BUDGET
   :derived_from: STKH_STEPS_BOUNDED_BY_COST, STKH_STEP_BUDGET
   :ears_pattern: unwanted
   :verification_method: test
   :statement: If a run can call a model without a price and a workflow it runs gives no step budget, then Agconflo shall refuse the run before any node in it runs and say which workflow and which model.

   What such a model costs nobody can compute, so a count of steps is the
   only bound on it, as ``STKH_STEP_BUDGET`` has it. Every workflow the run
   may invoke is held to the same, since a budget missing below is found
   otherwise only when the step that invokes it is reached.

   It can be false while ``STKH_STEP_BUDGET`` holds: that goal stops a run
   at the budget it was given, and says nothing of a workflow that gives
   none.

.. feat_arch:: Bounding steps by cost splits across the mapping, the project reader, the runner, the run and the record
   :id: ARCH_STEP_COST
   :realises: FEAT_PRICED_RUN_NOT_COUNTED, FEAT_UNPRICED_RUN_NEEDS_A_BUDGET
   :uses: COMP_MODEL_MAP, COMP_PROJECT_READER, COMP_RUNNER, COMP_WORKFLOW_RUN, COMP_RUN_RECORD
   :statement: Agconflo shall allocate bounding a run's steps by its models' cost to the model map, the project reader, the runner, the workflow run and the run record.

   - The model map says which role it gives no price, if any.
   - The project reader reads a manifest with a budget or without one.
   - The runner holds a run, and every run it invokes, to their manifests'
     budgets where the mapping has a role without a price, refuses a manifest
     giving none then, and holds them to none otherwise.
   - The workflow run, started with no budget, is ended by no count.
   - The run record holds a run's budget where it has one, and none where
     not.

   The decisions it is built against: ``DEC_STEPS_BOUNDED_BY_PRICE_OR_COUNT``,
   ``DEC_ONE_BUDGET_OR_NONE_FOR_AN_INVOCATION`` and ``DEC_NO_BUDGET_RECORDED``.
