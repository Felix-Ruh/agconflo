===============================
Decisions about calling a model
===============================

How a node reaches a language model, what it may send, and what bounds it.
``DEC_RUN_IS_DRIVEN`` left open how a context reaches a provider and whether
behaviour is ever asynchronous; these settle both for the Lua host, and neither
reaches into the core.

Six rest on measurements recorded in ``evidence/models``, the last taken while
implementing. The first is superseded by
``DEC_DECISIONS_THROUGH_THEIR_ENDPOINT``, which keeps it for chat models and
adds decisions models beside them. Two are judgements, and say so: where the
code lives, and that a script names a role rather than a model. The second
is argued from ``STKH_PROVIDER_CHOICE`` itself, which is the strongest footing
a judgement can have and still not a measurement.

What they do not settle is named here. Nothing below decides whether a call
carries a system prompt or several messages, whether a script may use tools,
how long a call may take, or whether the pair of prompt and answer is recorded
anywhere but in the contexts themselves - that last is the run log's, which does
not exist yet.

.. dec:: A model is reached through genai
   :id: DEC_MODELS_THROUGH_GENAI
   :dec_status: superseded
   :decided_on: 2026-09-23
   :decided_in: PR_23
   :supported_by: EVD_GENAI_TWO_FORMATS_EXACT, EVD_GENAI_ERROR_STATUS, EVD_GENAI_BUILD_COST
   :statement: Agconflo shall reach language models through genai.

   Providers differ in their wire formats, and measured, the difference is real
   rather than cosmetic: OpenAI's requests went to one path with three keys,
   Anthropic's to another with a fourth. ``genai`` put the same prompt into
   both, byte for byte (``EVD_GENAI_TWO_FORMATS_EXACT``), and handed back a
   failure's status as a value (``EVD_GENAI_ERROR_STATUS``).

   Writing an adapter per provider was the first alternative, and it is the
   work ``genai`` exists to do, done again and kept current by hand. A framework
   with an agent loop of its own was the second, and loses on the argument this
   project is built on: the loop - what goes into a call and what comes of it -
   is the layer Agconflo exists to own, and a framework's loop is one to be
   fought rather than used.

   The cost is measured and accepted: about half a minute of clean build and 201
   crates (``EVD_GENAI_BUILD_COST``). Pinned exactly, at the newest release,
   which is a pre-release.

.. dec:: Model calls live in the Lua host's crate
   :id: DEC_MODELS_IN_LUA_CRATE
   :dec_status: accepted
   :decided_on: 2026-09-23
   :decided_in: PR_23
   :statement: Agconflo shall keep model calls in agconflo-lua rather than in a crate of their own.

   A judgement. The script host is the only thing that calls a model, and a
   crate boundary with one consumer on each side decides nothing a module
   boundary does not. The core gains no dependency either way
   (``DEC_BEHAVIOUR_OWN_CRATE``); the day a second kind of caller wants models,
   the module moves.

.. dec:: A script names a role and the caller names the model
   :id: DEC_MODELS_BY_ROLE
   :dec_status: accepted
   :decided_on: 2026-09-23
   :decided_in: PR_23
   :statement: Agconflo shall let a script call a model by a role that the caller maps to a provider's model when starting the run.

   A judgement, argued from the stakeholder requirement it serves.
   ``STKH_PROVIDER_CHOICE`` asks that the same workflow run against different
   providers, and a script is part of the workflow. A script naming
   ``gpt-something`` is a workflow that has chosen its vendor, and changing
   vendor would mean editing every script that calls one.

   So a script says what the call is for - ``drafting``, ``review`` - and the
   caller starting the run says which model plays that part this time. The same
   scripts then run against another provider by changing one mapping, which is
   the stakeholder requirement stated as a mechanism.

   Naming the model in the node type's document was the alternative, and has the
   same defect one level up: the workflow still carries its vendor.

.. dec:: Node behaviour runs asynchronously
   :id: DEC_BEHAVIOUR_ASYNC
   :dec_status: accepted
   :decided_on: 2026-09-23
   :decided_in: PR_23
   :supported_by: EVD_BLOCK_ON_IN_ASYNC_PANICS, EVD_RUN_IS_SEND
   :statement: Agconflo shall run node behaviour asynchronously so that a model call is awaited rather than blocked on.

   A model call is a network call, and something has to wait for it. A
   synchronous host blocking on a runtime of its own was measured panicking the
   moment its caller was itself asynchronous (``EVD_BLOCK_ON_IN_ASYNC_PANICS``),
   which is the caller this project most expects - an editor, a server, an
   agent's tool.

   A thread per call, blocking there instead, was the other alternative. It
   survives an asynchronous caller, and it blocks one of that caller's threads
   for the length of every call, which for a model is seconds.

   Asynchronous behaviour costs the core nothing: the run was measured ``Send``
   (``EVD_RUN_IS_SEND``), so a caller can hold it across an await, as
   ``DEC_RUN_IS_DRIVEN`` argued it could. The Lua state is not, so a scripted run
   stays on one thread; that is the host's to say, and it says it.

.. dec:: A script's instruction limit is set on its thread
   :id: DEC_HOOK_ON_THE_THREAD
   :dec_status: accepted
   :decided_on: 2026-09-23
   :decided_in: PR_23
   :supported_by: EVD_LUA_HOOK_PER_THREAD
   :statement: Agconflo shall hold a script to its instruction limit through a hook on the Lua thread that runs it rather than on its state.

   Measured, and the finding is the kind that would have shipped: a hook on the
   state never ran in the coroutine an asynchronous call uses, and an endless
   loop ran until the harness killed it (``EVD_LUA_HOOK_PER_THREAD``). Every
   existing limit test used the synchronous call and would still have passed.

   A hook on the thread the script runs in stopped the same loop in six
   milliseconds, across a yield. The memory limit belongs to the state, and held
   either way.

.. dec:: A script's model calls are limited per activation
   :id: DEC_MODEL_CALLS_COUNTED
   :dec_status: superseded
   :decided_on: 2026-09-23
   :decided_in: PR_23
   :supported_by: EVD_MODEL_CALLS_UNLIMITED
   :statement: Agconflo shall limit the number of model calls one activation's script may make.

   Awaiting a model costs a script no instructions, so the instruction limit
   does not bound calls: a loop made 2000 of them in 1.6 s under a limit it
   never reached (``EVD_MODEL_CALLS_UNLIMITED``). The run's step budget counted
   that as one activation. ``STKH_STEP_BUDGET`` exists because a runaway spends
   real money, and 2000 calls is the runaway it was written for, inside one step.

   Counted per activation, like the other limits, so that the budget and this
   limit together bound a run's calls: at most one limit's worth per activation
   the budget allows. A call over the limit fails the activation without being
   made, since a call once made is spent.

   Superseded by ``DEC_CALLS_BOUNDED_BY_PRICE_OR_COUNT``, which keeps the
   count for a model given no price only.

.. dec:: A prompt is a context and nothing is added to it
   :id: DEC_PROMPT_IS_A_CONTEXT
   :dec_status: superseded
   :decided_on: 2026-09-23
   :decided_in: PR_23
   :supported_by: EVD_GENAI_TWO_FORMATS_EXACT
   :statement: Agconflo shall take a model call's prompt as a context and send that context's rendering as the call's only content.

   What was in a call's window is the question this project exists to answer
   exactly. Taking the prompt as a context makes the answer a context the run
   can name: its rendering is what was sent, and its lineage says where each part
   came from. Measured, nothing else went into the window - ``genai`` added
   parameters and no text (``EVD_GENAI_TWO_FORMATS_EXACT``).

   A prompt passed as a Lua string was the alternative. It would be text the run
   never held, assembled in a state that is discarded when the activation ends,
   and the window would be recorded nowhere.

   The answer comes back as a context of its own for the same reason: a script
   composing it into its output keeps the model's bytes addressable as the
   model's, where a string would splice them in indistinguishably from the
   script's own.

   Superseded by ``DEC_WINDOW_IS_A_CONTEXT``, which keeps the window a
   context and sends its parts as the messages they are, once a call has put
   more than a prompt in it.

.. dec:: A model's answer is the text the provider sent
   :id: DEC_ANSWER_AS_SENT
   :dec_status: accepted
   :decided_on: 2026-09-23
   :decided_in: PR_24
   :supported_by: EVD_GENAI_OPENAI_TRIMS
   :statement: Agconflo shall read a model's answer from the response the provider sent rather than from genai's reading of it, for the response formats it has measured.

   Taken after the others, while implementing: ``genai``'s OpenAI adapter
   trimmed an answer's surrounding whitespace and its Anthropic adapter did not
   (``EVD_GENAI_OPENAI_TRIMS``). The same workflow would then get different bytes
   from two providers saying the same thing, which is the difference
   ``STKH_PROVIDER_CHOICE`` wants to stop at the engine.

   Accepting the trim was the alternative, and it is the one defect this project
   is least willing to carry: text is held byte for byte everywhere else
   (``CREQ_VALUE_TEXT_EXACT``), and a model's bytes are the ones whose origin
   matters most.

   ``genai`` captures the response body on request, and the answer is read from
   it for the two formats measured. For any other format it falls back to
   ``genai``'s reading, trimmed or not, and that is the stated limit rather than
   a guess about formats nobody has tried.

.. dec:: A model's calls are bounded by its price where it has one, and counted where not
   :id: DEC_CALLS_BOUNDED_BY_PRICE_OR_COUNT
   :dec_status: accepted
   :decided_on: 2026-12-13
   :decided_in: PR_115
   :supersedes: DEC_MODEL_CALLS_COUNTED
   :supported_by: EVD_MODEL_CALLS_UNLIMITED, EVD_CALL_LIMIT_RECORDED_NOWHERE, EVD_AGCONFLO_RUN_ENDED_AT_THE_CALL_LIMIT
   :statement: Agconflo shall bound a priced model's calls by the run's spending limit, leave a model priced at nothing unbounded, and count per activation the calls of a model given no price.

   The maintainer's words of 2026-12-13: "that limit should be decided by
   what the calls actually cost, which should be specified per model in
   agconflo. the local model costs nothing." ``DEC_MODEL_CALLS_COUNTED`` held
   for a provider paid per call, and its reason still holds where nobody gave
   a price: a count is the only bound then. Where a price is given, a count
   bounds spending only as far as calls cost alike, and on a model costing
   nothing it ended working steps twice for no saving
   (``EVD_AGCONFLO_RUN_ENDED_AT_THE_CALL_LIMIT``); the count of 30 that did it
   was chosen nowhere (``EVD_CALL_LIMIT_RECORDED_NOWHERE``).

   Removing the count from the engine was the alternative, and would leave a
   model nobody priced unbounded.

.. dec:: A model's price is given in the model mapping, per million tokens
   :id: DEC_PRICES_IN_THE_MAPPING
   :dec_status: superseded
   :decided_on: 2026-12-13
   :decided_in: PR_115
   :supported_by: EVD_CALL_LIMIT_RECORDED_NOWHERE
   :statement: Agconflo shall read each chat role's price from the model mapping as an amount for a million tokens of request and one for a million of answer, in whatever currency the person keeps.

   The mapping is the person's, as the model is: it says which model plays a
   role and where its calls go, and what the person pays for them is theirs
   to say beside it. Providers price by tokens, request and answer apart,
   per million; a price per call was the alternative, and calls differ a
   thousandfold. In the manifest was the other, and its author does not know
   what the person pays. A currency is not named: the price and the limit
   are in the same one, whichever it is.

.. dec:: A run is held to one spending limit, given in the mapping
   :id: DEC_SPEND_LIMIT_PER_RUN
   :dec_status: accepted
   :decided_on: 2026-12-13
   :decided_in: PR_115
   :supported_by: EVD_CALL_LIMIT_RECORDED_NOWHERE
   :statement: Agconflo shall hold a run to the spending limit its model mapping names, counting every priced call of the run's starts, resumes and answers, and refuse a mapping that prices a role above nothing and names none.

   What a person pays is the run's, not a step's: a limit per activation was
   the alternative, and it would let a run of many steps spend many times
   what the person meant. A default amount was the other, and it is a sum of
   money nobody chose, so a paid role without a limit is refused before
   anything runs. A call answered from the record costs nothing again; what
   the record's calls cost is counted when the run is taken up. A call is
   refused once the limit is reached, so a run can overshoot it by one call.

.. dec:: An exchange is recorded with its role and the tokens it took
   :id: DEC_RECORD_HOLDS_TOKENS
   :dec_status: superseded
   :decided_on: 2026-12-13
   :decided_in: PR_115
   :supported_by: EVD_CALL_LIMIT_RECORDED_NOWHERE
   :statement: Agconflo shall record with each exchange the role it was made for and the tokens its provider reported, at a record version of its own.

   A resumed run has to count what it already spent, and only the record
   outlives the process. The tokens are kept rather than the cost: they are
   what the provider said, and the cost follows from the prices of the
   mapping given. The version goes to 7, and a record of version 6 is
   refused as another version, as every earlier change of the record was;
   reading it as holding no tokens would forget what it spent.

.. dec:: A run is held to a budget only where a model has no price
   :id: DEC_STEPS_BOUNDED_BY_PRICE_OR_COUNT
   :dec_status: accepted
   :decided_on: 2026-12-13
   :decided_in: PR_116
   :supported_by: EVD_AGCONFLO_RUN_ENDED_AT_THE_BUDGET, EVD_BUDGET_RECORDED_NOWHERE
   :statement: Agconflo shall hold a run to its manifest's budget only where its model mapping names a role without a price, hold it to no count of activations otherwise, and refuse a run held to a budget whose manifest gives none.

   The maintainer's words of 2026-12-13: "this should only be decided by the
   model price, now part of the model definition. the local model is still
   free and shouldn't be limited in calls." ``DEC_BUDGET_COUNTS_ACTIVATIONS``
   counts in activations because an activation was what costs money; it
   still says how a budget counts where one holds. But only a step's model
   calls cost money, and where every model has a price those are bounded by
   what they cost (``DEC_CALLS_BOUNDED_BY_PRICE_OR_COUNT``). A decisions
   model takes no price, so it is a role without one. A mapping naming no
   role at all calls no model, and is held to nothing.

   The manifest's budget is the author's count for a mapping that leaves
   some role without a price, and is optional, as ``model_calls`` is. Lost:
   a budget for every run, the case the maintainer ruled out; counting only
   the steps that call a model, still a count where a price says what a step
   costs; looking only at the roles a workflow uses, which a script names
   only when it runs; a budget every manifest must give and that bounds
   nothing where the models are priced; and a default budget where an
   unpriced role meets a manifest giving none, a count nobody chose.

.. dec:: A run held to no budget records none
   :id: DEC_NO_BUDGET_RECORDED
   :dec_status: accepted
   :decided_on: 2026-12-13
   :decided_in: PR_116
   :supported_by: EVD_AGCONFLO_RUN_ENDED_AT_THE_BUDGET
   :statement: Agconflo shall write no budget in the record of a run held to none, read such a record back as a run held to none, at a record version of its own.

   A resumed or answered run keeps the budget its record holds, as it always
   has, so a run started with no budget is resumed with none whatever the
   mapping says then. The version goes to 8, and a record of version 7 is
   refused as another version, as every earlier change of the record was.
   Writing the largest count the engine can hold was the alternative: a
   record showing a budget of 18446744073709551615 that nobody set.

.. dec:: A request refused for its length goes on within the call that made it
   :id: DEC_MOVE_ON_IN_THE_SAME_CALL
   :dec_status: accepted
   :decided_on: 2026-12-15
   :decided_in: PR_117
   :supported_by: EVD_STEP_OUTGREW_ITS_MODEL
   :statement: Agconflo shall send a request a model refused for its length to the next model of its role within the model call that made it, with the same window and offer, the script host choosing the model again and bounding the request by it.

   The request that did not fit is the one made right after the step's last
   tool call, so sending it on loses nothing and repeats nothing: the
   maintainer's "retry from the last toolcall" with no retry left to make.
   The refused request counts as one more request sent, as
   ``DEC_EVERY_TURN_COUNTED`` counts every request.

   Lost: failing the step and redoing it from its record, as a resume does,
   which reaches the same request through more parts and records a failure
   that was none; and moving on inside the model roster, as the plan first
   had it, where the next model may be priced and the bounds on a request
   are the script host's, since they are an activation's.

.. dec:: A request goes to the first model of its role not known too small for it
   :id: DEC_FIRST_MODEL_NOT_KNOWN_TOO_SMALL
   :dec_status: accepted
   :decided_on: 2026-12-15
   :decided_in: PR_117
   :supported_by: EVD_STEP_OUTGREW_ITS_MODEL, EVD_SERVER_SWAPS_BETWEEN_REQUESTS
   :statement: Agconflo shall send a request to the first model of its role whose context, where the mapping gives one, is larger than what is known of the request's size and which has not refused a request of the same call for its length.

   What is known of a request's size: the tokens a refusal reports, and,
   within one call, the tokens of its last request and that request's
   answer, which the next request holds and more. A model the mapping gives
   no context is tried, and passed over for the rest of the call once it
   refused. A new call starts from the first model again.

   Lost: always the first model, moving on only when it refuses, under
   which every turn of a long step is refused first and, on one server,
   swaps presets twice, each swap losing the cache
   (``EVD_SERVER_SWAPS_BETWEEN_REQUESTS``); and an estimate of a request's
   tokens, which needs a tokenizer per model and still overflows on a near
   miss.

.. dec:: A role's models are chosen by size alone until a request can need more
   :id: DEC_CHOSEN_BY_SIZE_ALONE
   :dec_status: accepted
   :decided_on: 2026-12-15
   :decided_in: PR_117
   :supported_by: EVD_STEP_OUTGREW_ITS_MODEL
   :statement: Agconflo shall choose among a role's models by what is known of a request's size alone, and give a model no other capability, until a request can need one.

   ``STKH_MODELS_IN_ORDER_OF_PREFERENCE`` names reading images as a
   capability to come. A context is text, so no request can hold an image,
   and a need no request can have would be read, kept and never met. Where
   a need is stated is for the first workflow that has one to settle: read
   off the window, as an image would be, or named by the step.

   Lost: building capabilities now, the needs named by a script at its
   call, which nothing but a test could use and which guesses where a need
   belongs before any workflow has one.

.. dec:: An answer says a request is too long by llama.cpp's error type
   :id: DEC_TOO_LONG_READ_FROM_THE_ANSWER
   :dec_status: accepted
   :decided_on: 2026-12-15
   :decided_in: PR_117
   :supported_by: EVD_STEP_OUTGREW_ITS_MODEL, EVD_SERVER_SWAPS_BETWEEN_REQUESTS
   :statement: Agconflo shall take a chat model's answer as saying a request is too long only where it has the status 400 and a body whose error type is exceed_context_size_error, and read the request's size from that error's n_prompt_tokens.

   The shape measured twice on the local model server, once in a run and
   once on purpose. Every other failure stays a failure, as
   ``CREQ_ROSTER_PROVIDER_FAILURE`` has it.

   Lost: any 400, under which a malformed request is sent again and its
   failure reported against another model; and the shapes OpenAI's and
   Anthropic's documentation give, which no run here can measure without a
   key (``RULE_NO_PROVIDER_KEY_FROM_THE_ENVIRONMENT``), so a request too
   long for one of them still fails its step.

.. dec:: Models that cannot be loaded at once share a device the mapping names
   :id: DEC_SWITCHED_PER_DEVICE
   :dec_status: accepted
   :decided_on: 2026-12-15
   :decided_in: PR_117
   :supported_by: EVD_SERVER_SWAPS_BETWEEN_REQUESTS, EVD_STEPS_PRESET_MEASURED
   :statement: Agconflo shall switch between the models naming one device only while none of their requests runs, keep the model a long step goes on with while any long step needs it, and send it every request whose role it plays and can take meanwhile.

   A step is long from its first request that goes past a model known too
   small for it until its call ends. A request for a model of the device
   other than the one serving waits for the requests to that one to end,
   and requests for that one arriving meanwhile wait with it: the
   maintainer's "pause at tool calls", since a step makes its next request
   only after its tool calls. While a long step goes on, a request whose
   role lists its model, not known too small for it, goes there rather than
   switch back; the earlier model serves again once the last long step has
   ended. A request the long step's model cannot take switches all the
   same, after the requests running: with steps run one after another, its
   only other requests are those of the long step's own callees, and one
   waiting for its caller would never end.

   Lost: other steps waiting until the long steps end, the maintainer's
   first words, under which a callee of a long step waits for its own
   caller forever, while the total speed is the same, the server having one
   slot and the maintainer ranking total speed first
   (``EVD_STEPS_PRESET_MEASURED``); going back after each long step whatever
   else is long, which alternates as soon as two overlap; staying on the
   larger model for the rest of the run, at 37.9 instead of 62.7 tok/s for
   every later step to save one swap; models on one endpoint taken as one
   device, which a hosted provider serving many models on one endpoint
   would hold apart for nothing; and a lock shared with other processes on
   the same server, which no other program honours.

.. dec:: A mapping defines models by name, and each role lists the ones it prefers
   :id: DEC_MODELS_LISTED_BY_ROLE
   :dec_status: accepted
   :decided_on: 2026-12-15
   :decided_in: PR_117
   :supersedes: DEC_DECISIONS_ROLE_IN_THE_MAP
   :supported_by: EVD_STEP_OUTGREW_ITS_MODEL
   :statement: Agconflo shall read a model mapping as a table of models, each defined under a name as a chat model or a decisions model, and a table of roles, each an array of those names with the first preferred, a decisions role naming one.

   A chat model is a model named with its provider, or a table of
   ``model``, ``endpoint``, ``key_env`` and ``price``; a decisions model a
   table of ``decisions``, ``endpoint`` and ``key_env``, as
   ``DEC_DECISIONS_ROLE_IN_THE_MAP`` read one from a role's entry. A role is
   still looked up in one place, the roles table, and a model of either kind
   in one other, which that decision's objection to a table of decisions
   models beside the roles does not reach. Defining a model once lets
   several roles share it, and a role list it beside others. A role naming
   no model, a name the mapping does not define, or models of both kinds is
   refused before anything runs; so is a decisions role naming two, since
   no decisions model's refusal of a long request has been measured.

   Lost: a ``wider`` model in each role's entry, one fallback for one
   reason, which the maintainer ruled out; preferences on a node of the
   workflow, which would name models in the workflow, the vendor choice
   ``DEC_MODELS_BY_ROLE`` keeps out of it; and today's role entry kept beside
   the lists, two ways to write one thing
   (``DEC_API_CHANGES_WITHOUT_WARNING`` lets the form change).

.. dec:: A price belongs to a model, and a role's price to the model a request goes to
   :id: DEC_PRICES_PER_MODEL
   :dec_status: accepted
   :decided_on: 2026-12-15
   :decided_in: PR_117
   :supersedes: DEC_PRICES_IN_THE_MAPPING
   :supported_by: EVD_STEP_OUTGREW_ITS_MODEL
   :statement: Agconflo shall read each chat model's price from its table in the model mapping, as an amount for a million tokens of request and one for a million of answer, and bound each request by the price of the model it goes to.

   What ``DEC_PRICES_IN_THE_MAPPING`` said of a role's price holds of a
   model's: the person's to say, per million tokens, request and answer
   apart, in one currency of their choosing. A role played by several
   models has no one price, so where the decisions bounding calls and steps
   speak of a role without a price (``DEC_CALLS_BOUNDED_BY_PRICE_OR_COUNT``,
   ``DEC_STEPS_BOUNDED_BY_PRICE_OR_COUNT``, ``DEC_SPEND_LIMIT_PER_RUN``),
   they read as a role mapped to a model without one. A refusal for a
   missing budget names that role and that model.

   Lost: one price per role, under which a role falling back from a free
   model to a paid one counts the paid model's calls at nothing, and from a
   paid one to a free one counts the free one's at a price.

.. dec:: An exchange is recorded with the model that answered it
   :id: DEC_RECORD_HOLDS_THE_MODEL
   :dec_status: accepted
   :decided_on: 2026-12-15
   :decided_in: PR_117
   :supersedes: DEC_RECORD_HOLDS_TOKENS
   :supported_by: EVD_STEP_OUTGREW_ITS_MODEL
   :statement: Agconflo shall record with each exchange the role it was made for, the name the mapping gives the model that answered it and the tokens its provider reported, at a record version of its own.

   What ``DEC_RECORD_HOLDS_TOKENS`` kept, and the model beside it: with a
   role played by several models the role no longer says which one wrote an
   answer, and a resumed run counts each exchange at the price of the model
   that answered it, as the mapping given prices that model. The name is
   the mapping's, as the role is, and not the provider's, so a resumed run
   finds the price where the mapping gives it. The version goes to 9, and a
   record of version 8 is refused as another version, as every earlier
   change of the record was.

   Lost: a mark that a later model answered, which says nothing of which
   once a role has three; and the provider's name of the model, which two
   models of the mapping may share and which the mapping prices nowhere.

.. dec:: An exchange is recorded with the models that refused its request
   :id: DEC_RECORD_HOLDS_THE_REFUSERS
   :dec_status: accepted
   :decided_on: 2026-12-16
   :decided_in: PR_117
   :supported_by: EVD_RESUMED_CALL_COUNTED_FEWER_REQUESTS
   :statement: Agconflo shall record with each exchange the names of the models that refused its request as too long, in order, at the record's version 9.

   A refusal was a request sent and counted, and a call resumed from its
   record counted only the requests that were answered, so it had calls
   left that the call made fresh did not
   (``EVD_RESUMED_CALL_COUNTED_FEWER_REQUESTS``). Recorded, the refusals are
   counted again on resume, and the models that refused are passed over as
   the call made fresh passed them. Version 9 came with this branch and no
   record of it was kept before, so the version stays.

   Lost: counting no refusal at all, which a call made fresh sends and
   ``DEC_EVERY_TURN_COUNTED`` counts; and inferring the refusals from the
   models before the one that answered, which counts a model passed over
   for its context, unasked, as a request sent.

.. dec:: An exchange is recorded with the reasoning beside its answer and the time it took
   :id: DEC_RECORD_HOLDS_REASONING_AND_TIME
   :dec_status: accepted
   :decided_on: 2026-12-17
   :decided_in: PR_119
   :supported_by: EVD_REASONING_IN_NO_RECORD, EVD_RECORD_WITH_REASONING_MEASURED
   :statement: Agconflo shall record with each exchange the reasoning its provider sent beside the answer and the milliseconds its answered request took, as a text and a number in the exchange's entry, at a record version of its own.

   The local server sends a model's reasoning beside its answer, and no
   record kept it (``EVD_REASONING_IN_NO_RECORD``). It is not a context: no
   step is given it, so it takes no identifier from the run's source and
   joins no window. It is written as ``reasoning`` in the exchange's entry,
   a text of several lines written as its lines, and the time as
   ``milliseconds``, a decimal string as every number of a record is.
   Either is left out where it is not known, as the role, the model and the
   tokens are; a reasoning the provider sent empty is kept empty. Written
   whole after every answer, a record holding long reasoning stays a matter
   of milliseconds to write and read (``EVD_RECORD_WITH_REASONING_MEASURED``).

   The version goes to 10, and a record of version 9 is refused as another
   version, as every earlier change of the record was, though read as
   holding none it would say nothing false: an older engine given a new
   record then names the version, and not a key it does not know. Of the
   branches of one round changing the record, merged one by one, each takes
   the next version.

   Lost: a context of its own for the reasoning, an identifier for bytes no
   step is given, held by the run as if wired; the reasoning beside the
   exchange on the event rather than in it, the exchange then in two places
   for no gain in reading; and a file of its own beside the record, matched
   to it by hand, which is what a logger in front of the model server gave.

.. dec:: A model's reasoning is the text the provider sent
   :id: DEC_REASONING_AS_SENT
   :dec_status: accepted
   :decided_on: 2026-12-17
   :decided_in: PR_119
   :supported_by: EVD_GENAI_TRIMS_REASONING
   :statement: Agconflo shall read a model's reasoning from the response the provider sent rather than from genai's reading of it for OpenAI's response format, and from genai's reading for any other.

   ``genai`` trims the reasoning it reads from OpenAI's format and keeps
   Anthropic's whole (``EVD_GENAI_TRIMS_REASONING``), as it does an answer
   (``DEC_ANSWER_AS_SENT``), and a record is to hold what the provider sent.
   In OpenAI's format it is read where ``genai`` reads it, under
   ``reasoning`` and else under ``reasoning_content``, the local server's;
   one sent empty is kept empty, and none sent is none. Any other format
   is ``genai``'s reading: Anthropic's thinking blocks, which a call cannot
   ask for while a role's request options cannot be set
   (Felix-Ruh/agconflo-issues#10), were not seen from a provider.

   Lost: ``genai``'s reading for every format, a trimmed text where the
   provider sent another; and Anthropic's thinking blocks read from the
   body as well, code for a format never seen to carry any.

.. dec:: A model call is timed by the engine's clock around the request that was answered
   :id: DEC_CALL_TIMED_BY_THE_ENGINE
   :dec_status: accepted
   :decided_on: 2026-12-17
   :decided_in: PR_119
   :supported_by: EVD_CALL_TIME_PAST_THE_SERVER_TIMINGS
   :statement: Agconflo shall time a model call by its own clock from sending the request that was answered to reading its answer, in whole milliseconds, for a decision as for a call, and time no request refused as too long.

   What the run waited for the model, whatever the provider: the local
   server's own timings left out eleven twelfths of what one request took
   (``EVD_CALL_TIME_PAST_THE_SERVER_TIMINGS``). A decision is an exchange
   too, and timed alike. Waiting for a model's device to be free is the
   engine's scheduling, not the call, and a request refused as too long is
   no answer: neither is counted in.

   Lost: the provider's timings, one server's format, which ``genai`` does
   not read; the time from the call's first request, which mixes in the
   wait for the device and each refusal, so the number no longer says how
   long the model took; and a fraction of a second, which the record's
   numbers, written as digits, do not hold.

.. dec:: A model's ceiling is written on its table in the mapping, and unset by default
   :id: DEC_CEILING_ON_THE_MODEL
   :dec_status: accepted
   :decided_on: 2026-12-17
   :decided_in: PR_127
   :supported_by: EVD_A_STEP_THOUGHT_TEN_MINUTES, EVD_STRATA_CUTS_AT_MAX_TOKENS
   :statement: Agconflo shall read a chat model's ceiling from max_tokens on its table in the model mapping, a whole number from 1 to 4294967295, send it with each request to that model, and send none for a model given none.

   How long a model may write is the model's and the machine's, like its
   ``context`` and its ``device``, and a role is a list of models tried in
   turn, each of which may need its own. One option, the most tokens an
   answer may take with its thinking: nothing measured asks for another,
   and the mapping refuses keys it does not read, so one can be added on its
   own evidence. The largest number is ``genai``'s, which takes the ceiling
   as a 32-bit count and writes it into the request as the provider names
   it: ``max_tokens``, or ``max_completion_tokens`` for OpenAI's models
   that refuse the first. Unset, a request carries none, as every request did
   before, since a ceiling is a guard set far above what a step needs
   (``RULE_NO_CAP_ON_THINKING``). A decisions model's endpoint takes no such
   option, and its entry is refused one. The local server honours the
   ceiling with the thinking counted in (``EVD_STRATA_CUTS_AT_MAX_TOKENS``).

   Lost: a ceiling per role, which would have to turn a role's list into a
   table for one option; a reasoning effort or budget, which the
   maintainer's objection of 2026-12-12 rules out and nothing measured
   asks for; and a default ceiling, a number nobody chose that would end
   the longest calls of a working step (``EVD_A_STEP_THOUGHT_TEN_MINUTES``).

.. dec:: A call whose answer stopped at its ceiling fails, its tokens counted first
   :id: DEC_CEILING_REACHED_FAILS
   :dec_status: accepted
   :decided_on: 2026-12-17
   :decided_in: PR_127
   :supported_by: EVD_STRATA_CUTS_AT_MAX_TOKENS
   :statement: Agconflo shall fail a model call whose answer stopped at its model's ceiling with a failure naming the model and the ceiling, its tokens counted toward the run's spending first.

   An answer cut at its ceiling is at best its own beginning: of the 64
   tokens the local server wrote under a ceiling of 64, 58 and then 48 were
   thinking, and the answer was the first 8 lines of 200
   (``EVD_STRATA_CUTS_AT_MAX_TOKENS``). Handed on, it is read as if whole,
   or refused for its form and asked again, which thinks as long again. A
   failure of its own says which bound was reached (``STKH_TYPED_FAILURE``).
   The provider charged for what was written, so the spending counts it;
   the call leaves no exchange, so a resumed run does not count it again
   where an item's failure was kept (Felix-Ruh/agconflo-issues#41).
   The stop is read from ``genai``'s stop reason, which reads OpenAI's
   ``length`` and Anthropic's ``max_tokens`` alike. An answer stopped by a
   limit of the provider's own, for a model given no ceiling, is handed on
   as before. One stopped under its ceiling, by another limit such as the
   model's context running out, fails the same, and its failure says it
   stopped under the ceiling, so that nobody raises a ceiling that was not
   reached.

   Lost: the cut answer handed to the script, the start of an answer read
   as if it were all of it; the cut answer handed on marked as cut, a new
   answer for the script host to give for one guard; and every answer
   stopped at a limit failed, ceiling or not, which fails runs that worked
   before for a limit nobody set.

.. dec:: A request that got no answer is sent again, after 5, 15 and 45 seconds
   :id: DEC_MODEL_REQUEST_TRIED_AGAIN
   :dec_status: accepted
   :decided_on: 2026-12-18
   :decided_in: PR_143
   :supported_by: EVD_MODEL_CALL_FAILED_DURING_A_START, EVD_COLD_START_ANSWERED
   :statement: Agconflo shall send a request to a model again that got no response, after waits of 5, 15 and 45 seconds, before failing its call, and to a priced model only where the request could not be sent.

   No response: the connection refused, closed or reset before the
   provider gave any status. An answer with a status, an error among them,
   is the provider's and fails the call as before. The waits add up to 65
   s, past the 34 to 52 s the local model took to start
   (``EVD_COLD_START_ANSWERED``, ``EVD_MODEL_CALL_FAILED_DURING_A_START``).
   A priced model may have been sent and charged for a request whose
   connection then dropped, so it gets one again only where the connection
   was refused. Chat calls and decisions alike.

   Lost: failing at once, as today, which lost a stage of 36 minutes on
   issue 41; the whole stage run again by ``run.sh``, which redoes every
   call before; every failure tried again, a provider's refusal among
   them, which fails slower and charges again; and trying until an answer
   comes, which hangs a run on a server that is gone.

   Approved by the maintainer on 2026-12-18 with the plan of ``PR_143``:
   "I approve the decisions".

.. dec:: A failed model call's message gives each of its causes
   :id: DEC_MODEL_FAILURE_GIVES_ITS_CAUSES
   :dec_status: accepted
   :decided_on: 2026-12-18
   :decided_in: PR_143
   :supported_by: EVD_MODEL_FAILURE_WITHOUT_ITS_CAUSE
   :statement: Agconflo shall give with a failed model call's message each cause its error carries.

   A refused, a closed and a dropped connection read alike today
   (``EVD_MODEL_FAILURE_WITHOUT_ITS_CAUSE``), so the failure on issue 41
   cannot be told from any of them.

   Lost: the top message alone, as today.

   Approved by the maintainer on 2026-12-18 with the plan of ``PR_143``:
   "I approve the decisions".

.. dec:: A failed try of a request is reported, not recorded
   :id: DEC_MODEL_FAILED_TRY_REPORTED
   :dec_status: accepted
   :decided_on: 2026-12-18
   :decided_in: PR_143
   :statement: Agconflo shall report each failed try of a request to a model on its standard error with its cause and the wait before the next, and keep no failed try in the run's record.

   The record holds what a run was answered, and a try that got no answer
   holds nothing to answer from on a resume; ``run.sh`` keeps each stage's
   standard error in the run folder.

   Lost: an event of its own in the record, which changes the record's
   version and gives a resume an entry to skip.

   Approved by the maintainer on 2026-12-18 with the plan of ``PR_143``:
   "I approve the decisions".

.. dec:: Each request to a model has a connection of its own
   :id: DEC_CONNECTION_FOR_EACH_REQUEST
   :dec_status: accepted
   :decided_on: 2026-12-23
   :decided_in: PR_188
   :supported_by: EVD_CALL_FAILS_AFTER_A_PAUSE, EVD_REQUEST_WRITTEN_TO_A_CLOSED_CONNECTION, EVD_POOL_SEES_A_CLOSING_ONLY_WHEN_POLLED, EVD_WAYS_PAST_A_CLOSED_CONNECTION, EVD_COST_OF_A_CONNECTION_FOR_EACH_REQUEST
   :statement: Agconflo shall open a connection for each request to a model, a chat call's or a decision's, and keep none after its answer.

   A step holds the run's one thread for as long as a person thinks or a command
   runs, so nobody sees a kept connection closed, and the next request is
   written into it. That failure cannot be told from a server's that read the
   request and dropped it, so a priced model is rightly not asked again
   (``DEC_MODEL_REQUEST_TRIED_AGAIN``). Where no connection is kept it does not
   arise, whatever step came before and however short a server keeps one.

   The cost is a connection for each request, 0.5 ms on the loopback and 48 ms to
   a far server, before an answer of seconds to minutes
   (``EVD_COST_OF_A_CONNECTION_FOR_EACH_REQUEST``).

   ``genai`` has no setting for it and takes a client made elsewhere, so
   ``agconflo-lua`` makes one with ``genai``'s own settings but that, for the
   chat models of the mapping and for its decisions alike. A decision over
   HTTP/2 is given up, as a chat call is, where its server answers no ping.

   The alternatives lose (``EVD_WAYS_PAST_A_CLOSED_CONNECTION``):

   - **The idle connections dropped after a person's step**, or none kept across
     one. A tool's step holds the thread as well, and a run with a priced model
     still ends after it.
   - **A request sent again at once** where its connection was closed. With a
     priced model it is not sent again at all, as it may have been charged for;
     and a server that dropped a request for what was in it gets it at once.
   - **Connections kept for less time than servers keep them.** No server says how
     long that is: kept for 0.5 s, the call to one that keeps 0.3 s failed.
   - **The thread left free while a step is performed.** A change to how the
     runner performs every step, and a server closing just as the request goes
     out is still met.

   Accepted on 2026-12-23 with ``PR_188``, by the maintainer's word for the
   chat it was made in: "I also allow you again to push and merge anything you
   want in this chat if you think it's good enough".
