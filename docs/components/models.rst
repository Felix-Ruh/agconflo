=============================
Components of calling a model
=============================

The component ``ARCH_MODELS`` adds, and the requirements allocated to it and to
the script host for calling a model. Each title is the grammatical subject of
the requirements allocated to it, and the gate in ``scripts/gates`` refuses a
component requirement whose subject is anything else.

.. comp:: Model roster
   :id: COMP_MODEL_ROSTER
   :crate: agconflo-lua

   The caller's mapping from role to model, and the client that reaches them.
   It turns one call - a role and a prompt - into a request to the right
   provider, and the provider's answer or failure into a value.

   Nothing in it knows about scripts or activations. That is what lets its
   requirements be tested with no script at all, against a stub.

.. comp_req:: A role reaches a model it is mapped to
   :id: CREQ_ROSTER_ROLE_TO_MODEL
   :derived_from: FEAT_MODEL_BY_ROLE
   :allocated_to: COMP_MODEL_ROSTER
   :ears_pattern: ubiquitous
   :statement: Model roster shall send a call for a role to a model that role is mapped to.

   Revised under ``DEC_CHANGE_ROSTER_ROLE_TO_MODEL`` with its parent: it had
   said "the model", one for each role.

   Failure modes:

   - **Every role sent to one model.** A roster mapping two roles to two
     providers then reaches one, and a test with a single mapping passes.
   - **The role taken as a model name.** A script's role then reaches whichever
     provider ``genai`` guesses from the name, which is the vendor choice the
     role exists to keep out of the workflow.
   - **The mapping read once and kept.** A caller changing the mapping between
     runs, which is the whole of provider choice, changes nothing.

.. comp_req:: A call sends its contexts whole and nothing else
   :id: CREQ_ROSTER_CONTEXTS_WHOLE
   :derived_from: FEAT_MODEL_WINDOW_IS_THE_PROMPT
   :allocated_to: COMP_MODEL_ROSTER
   :ears_pattern: ubiquitous
   :statement: Model roster shall send a call no text but the renderings of the contexts the call is made with, whole and byte for byte.

   Measured, ``genai`` adds parameters and no text
   (``EVD_GENAI_TWO_FORMATS_EXACT``), so this is a requirement on the roster's
   own restraint. How the text is divided into messages is not this
   requirement's: ``DEC_PROMPT_IS_A_CONTEXT`` sends a prompt's rendering as one
   user message.

   Failure modes:

   - **A system prompt added.** The window then holds text no wire brought.
   - **The text trimmed, normalised or re-encoded.** A trailing space or a
     line ending changed is a different window, and a model can answer it
     differently.
   - **Part of a context left out.** A window cut down to fit is one nobody
     wired, and the model answers a question it was not asked.

   Revised under ``DEC_CHANGE_MODEL_WINDOW`` with its parent, and renamed from
   ``CREQ_ROSTER_ONE_MESSAGE``. It had said "as one user message holding the
   prompt's rendering and no other content", and counted a prompt's parts sent
   as separate messages among its failure modes. Into how many messages the
   text goes is a choice, and the decision makes it.

.. comp_req:: A call to an unmapped role fails without reaching a provider
   :id: CREQ_ROSTER_UNMAPPED_ROLE
   :derived_from: FEAT_MODEL_FAILURE_CARRIED
   :allocated_to: COMP_MODEL_ROSTER
   :ears_pattern: unwanted
   :statement: If a call names a role that is mapped to no model, then Model roster shall fail that call naming the role without reaching any provider.

   Failure modes:

   - **The role sent as a model name.** The call reaches whatever provider the
     name resembles, is billed there, and fails or - worse - succeeds.
   - **A default model used.** A misspelt role then quietly answers from a
     model nobody chose.
   - **Failed without the role.** A caller mapping several cannot tell which to
     add.

.. comp_req:: No request goes over a connection its server may have closed for being idle
   :id: CREQ_ROSTER_NO_IDLE_CONNECTION
   :derived_from: FEAT_MODEL_CALL_AFTER_ANY_PAUSE
   :allocated_to: COMP_MODEL_ROSTER
   :ears_pattern: ubiquitous
   :statement: Model roster shall send no request, for a chat call or a decision, over a connection its server may have closed for being idle.

   Such a request fails as one the server dropped does, and what follows is the
   same: after 5 s it is sent again, or, to a priced model, the call fails
   (``CREQ_ROSTER_TRIES_AGAIN_UNANSWERED``). ``DEC_CONNECTION_FOR_EACH_REQUEST``
   keeps none that could go idle.

   Failure modes:

   - **A connection's closing not seen**, as the run's one thread was held by the
     step in between.
   - **A connection kept for less time than some servers do**, and another
     server keeps it for less still.
   - **Decisions sent over connections kept**, by a client of their own.

.. comp_req:: A request that got no answer is sent again after each wait
   :id: CREQ_ROSTER_TRIES_AGAIN_UNANSWERED
   :derived_from: FEAT_MODEL_REQUEST_TRIED_AGAIN
   :allocated_to: COMP_MODEL_ROSTER
   :ears_pattern: unwanted
   :statement: If a request to a model gets no response, then Model roster shall send it again after each of its waits in turn, to a priced model only where the connection was refused, and fail the call once the waits are spent.

   No response: the connection refused, closed or reset before any status.
   The waits are 5, 15 and 45 s (``DEC_MODEL_REQUEST_TRIED_AGAIN``), and each
   failed try is told on standard error (``DEC_MODEL_FAILED_TRY_REPORTED``).

   Failure modes:

   - **A dropped request failed at once.** A stage of a run is lost to a
     server that was starting.
   - **A priced request sent twice.** One the provider may have read and
     charged for goes again.
   - **An answer with a status sent again.** A refusal fails slower and is
     charged again.
   - **No end to the tries.** A run hangs on a server that is gone.
   - **Ended by telling of a failed try.** Nobody reads standard error, and the
     request is not sent again for it (``DEC_MESSAGE_LOST_NOT_THE_RUN``).

.. comp_req:: A provider's failure is carried as values
   :id: CREQ_ROSTER_PROVIDER_FAILURE
   :derived_from: FEAT_MODEL_FAILURE_CARRIED
   :allocated_to: COMP_MODEL_ROSTER
   :ears_pattern: unwanted
   :statement: If a provider fails a call, then Model roster shall fail that call carrying the role, the provider's status when it gave one, and the failure's message.

   The status is a value ``genai`` already holds (``EVD_GENAI_ERROR_STATUS``),
   and a provider that could not be reached gave none.

   Failure modes:

   - **The status folded into the message.** A caller telling an expired key
     from an overloaded provider parses prose.
   - **A provider that could not be reached given a status.** There was no
     answer, and a made-up status is a claim about one.
   - **The message dropped.** The status says which class of failure and the
     message says which instance of it.

.. comp_req:: A model's answer comes back as a new context
   :id: CREQ_HOST_MODEL_ANSWER
   :derived_from: FEAT_MODEL_ANSWER_IS_A_CONTEXT
   :allocated_to: COMP_SCRIPT_HOST
   :ears_pattern: ubiquitous
   :statement: Script host shall give a script a model's answer as a new context of the type the script names for it, or of its output's declared type when it names none, failing the call where it names none and its node type declares none.

   Issued from the run's one identifier source, like every context a script
   makes, so it is new to the run (``CREQ_RUN_REFUSES_SHARED_OUTPUT_IDENTIFIER``).
   A router's node type declares no output (``DEC_ROUTER_DECLARES_NO_OUTPUT``),
   so its script names the type of every answer it asks for.

   Failure modes:

   - **The answer returned as a string.** The model's bytes enter the output as
     the script's.
   - **The answer's type chosen by the host.** A script composing answers of two
     kinds cannot tell them apart by type; one whose node type declares no
     output is given an answer typed by nothing it wrote.
   - **The answer's text altered.** Trimmed or normalised, it is no longer what
     the model said.
   - **The call sent when it can only fail.** A model is paid for an answer no
     type can hold.

   Revised under ``DEC_CHANGE_HOST_MODEL_ANSWER``: it had given every answer
   the script did not type its output's declared type.

.. comp_req:: A prompt that is not a context is refused
   :id: CREQ_HOST_PROMPT_IS_A_CONTEXT
   :derived_from: FEAT_MODEL_WINDOW_IS_THE_PROMPT
   :allocated_to: COMP_SCRIPT_HOST
   :ears_pattern: unwanted
   :statement: If a script passes a model call a prompt that is not a context, then Script host shall fail that activation as a script error without making the call.

   Failure modes:

   - **A string accepted and sent.** The window is then text the run never held
     (``DEC_PROMPT_IS_A_CONTEXT``).
   - **The call made and then failed.** A call once made is spent.

.. comp_req:: A script over its model call limit fails before the call
   :id: CREQ_HOST_MODEL_CALL_LIMIT
   :derived_from: FEAT_MODEL_CALLS_LIMITED
   :allocated_to: COMP_SCRIPT_HOST
   :ears_pattern: unwanted
   :statement: If a script makes more calls to models given no price than its limit, then Script host shall fail that activation as having exceeded its model call limit without making that call.

   Revised under ``DEC_CHANGE_HOST_MODEL_CALL_LIMIT``: a call to a priced model
   is bounded by what it costs (``CREQ_HOST_SPEND_LIMIT``), and one to a model
   priced at nothing is not counted.

   Failure modes:

   - **No limit.** The measured shape: 2000 calls in one activation.
   - **The call made and then counted.** One call over the limit on every
     activation that reaches it, each one billed.
   - **Counted per run.** One node's calls exhaust what the rest were given.
   - **Reported as a script error.** A caller cannot tell a script that called
     too often from one that broke.

.. comp_req:: A failed model call ends the activation with its failure
   :id: CREQ_HOST_MODEL_FAILURE
   :derived_from: FEAT_MODEL_FAILURE_CARRIED
   :allocated_to: COMP_SCRIPT_HOST
   :ears_pattern: unwanted
   :statement: If a model call fails, then Script host shall fail that activation carrying the call's failure.

   A script cannot catch the failure (``CREQ_HOST_NO_CATCHING``), so it ends the
   activation like any other error.

   Failure modes:

   - **The failure handed to the script as a value it may ignore.** The script
     goes on with no answer, and its output says nothing of the failure.
   - **Reported as a script error.** The status and the role, which the roster
     carried as values, become prose.

.. comp_req:: A call's answer is the text the provider sent
   :id: CREQ_ROSTER_ANSWER_AS_SENT
   :derived_from: FEAT_MODEL_ANSWER_IS_A_CONTEXT
   :allocated_to: COMP_MODEL_ROSTER
   :ears_pattern: ubiquitous
   :statement: Model roster shall return a call's answer as the text the provider sent, whitespace included, for the response formats of OpenAI and Anthropic.

   Added while implementing, when ``genai``'s OpenAI adapter was measured
   trimming answers and its Anthropic adapter not (``EVD_GENAI_OPENAI_TRIMS``,
   ``DEC_ANSWER_AS_SENT``). The two formats named are the two measured.

   Failure modes:

   - **The answer taken from ``genai``'s reading.** Whitespace at either end is
     gone for one provider and kept for another.
   - **Only the first of several text blocks kept.** Anthropic's format may hold
     the answer in more than one, and the rest are dropped without a word.
   - **The reasoning included.** A model reporting its reasoning separately has
     not answered with it.

.. comp_req:: A priced call is refused once the run has spent its limit
   :id: CREQ_HOST_SPEND_LIMIT
   :derived_from: FEAT_PRICED_CALLS_BOUNDED, FEAT_FREE_CALLS_UNBOUNDED
   :allocated_to: COMP_SCRIPT_HOST
   :ears_pattern: unwanted
   :statement: If a script asks for a call to a model priced above nothing once the run has spent its spending limit, then Script host shall fail that activation as having spent it without making the call.

   ``DEC_SPEND_LIMIT_PER_RUN``: each call made adds what it cost, its tokens
   at its model's price, to what the roster holds as spent; a call answered
   from the record adds nothing, the runner having counted it. A call to a
   model priced at nothing is neither counted nor costed.

   Failure modes:

   - **The call made and then refused.** Spent money over the limit on every
     run that reaches it.
   - **A free model held to the count.** The step ended for no saving.
   - **Reported as the count.** A caller cannot tell a spent run from a
     looping script.

.. comp_req:: A priced call whose tokens are not reported fails
   :id: CREQ_HOST_UNPRICEABLE_CALL
   :derived_from: FEAT_PRICED_CALLS_BOUNDED
   :allocated_to: COMP_SCRIPT_HOST
   :ears_pattern: unwanted
   :statement: If a call to a model priced above nothing comes back with no tokens reported, then Script host shall fail that activation naming the call's role.

   What the call cost is not known, so the run cannot be held to its limit;
   counting it as free would leave it unbounded, and estimating its tokens
   would present a guess as a cost.

   Failure modes:

   - **Counted as free.** A provider that never reports tokens never stops.
   - **The role not named.** A caller mapping several cannot tell which to
     fix.

.. comp_req:: A call's answer comes with the tokens its provider reported
   :id: CREQ_ROSTER_REPORTS_TOKENS
   :derived_from: FEAT_PRICED_CALLS_BOUNDED
   :allocated_to: COMP_MODEL_ROSTER
   :ears_pattern: event
   :statement: When a model answers a call, Model roster shall give back the tokens the provider reported for its request and its answer, or none where it reported either not.

   Taken from what ``genai`` reads of the provider's usage. Cached input is
   counted as input, at its price, which may count more than the provider
   charges and never less.

   Failure modes:

   - **A missing count read as zero.** A call that cost something counted as
     free.

.. comp_req:: A mapping gives each model's price and the run's spending limit
   :id: CREQ_MODEL_MAP_READS_PRICES
   :derived_from: FEAT_PRICED_CALLS_BOUNDED, FEAT_FREE_CALLS_UNBOUNDED
   :allocated_to: COMP_MODEL_MAP
   :ears_pattern: event
   :statement: When a model mapping is read, Model map shall give the roster each chat model's price and the spending limit the mapping names.

   ``DEC_PRICES_PER_MODEL``: ``price = { input = .., output = .. }`` on a
   model's table, for a million tokens each, and ``spend`` beside the tables,
   both in whatever currency the person keeps. A model without a price has
   none. Revised under ``DEC_CHANGE_MODEL_MAP_READS_PRICES``: it had given
   each chat role's price.

   Failure modes:

   - **A free model read as unpriced.** Held to the count it was priced to
     escape.
   - **A price read off the role.** A role whose models cost differently
     counted at one of them.

.. comp_req:: A priced model without a limit or a price that is no amount is refused
   :id: CREQ_MODEL_MAP_REFUSES_UNBOUNDED_PRICE
   :derived_from: FEAT_PRICED_CALLS_BOUNDED, FEAT_RUNNER_REFUSES_BEFORE_RUNNING
   :allocated_to: COMP_MODEL_MAP
   :ears_pattern: unwanted
   :statement: If a model mapping prices a model above nothing and names no spending limit or gives a price or limit that is no amount or prices a decisions model, then Model map shall refuse it at that key.

   ``DEC_SPEND_LIMIT_PER_RUN``: a sum of money nobody chose is not made up. A
   price is a number from 0, a limit one above 0. A decisions model keeps the
   count, its calls not reporting tokens through this path. Revised under
   ``DEC_CHANGE_MODEL_MAP_REFUSES_UNBOUNDED_PRICE``: it had spoken of a role
   priced, and of a decisions role.

   Failure modes:

   - **A paid model read with no limit.** Unbounded, the case the goal is for.
   - **A negative price.** Spending that grows the budget.

.. comp_req:: The model map names a role mapped to a model it gives no price
   :id: CREQ_MODEL_MAP_NAMES_UNPRICED_ROLE
   :derived_from: FEAT_PRICED_RUN_NOT_COUNTED, FEAT_UNPRICED_RUN_NEEDS_A_BUDGET
   :allocated_to: COMP_MODEL_MAP
   :ears_pattern: event
   :statement: When a model mapping is read, Model map shall give the first role in it mapped to a model that has no price, a decisions model included, and that model, or none where no role is.

   What decides whether a run is held to a budget
   (``DEC_STEPS_BOUNDED_BY_PRICE_OR_COUNT``), and the role and model a refusal
   for a missing budget names. A mapping of no roles has none without a
   price, and a model no role names is never called. Revised under
   ``DEC_CHANGE_MODEL_MAP_NAMES_UNPRICED_ROLE``: it had named the first role
   with no price.

   Failure modes:

   - **A decisions model passed over.** It cannot take a price, and a run
     calling it would be held to no count.
   - **A model priced at nothing taken as unpriced.** The local model's run
     held to a count again.
   - **Only a role's first model looked at.** A role falling back to a model
     with no price holds its run to no count.

.. comp_req:: A role naming no model, an undefined one or models of both kinds is refused
   :id: CREQ_MODEL_MAP_REFUSES_BAD_ROLE
   :derived_from: FEAT_FIRST_MODEL_THAT_FITS, FEAT_RUNNER_REFUSES_BEFORE_RUNNING
   :allocated_to: COMP_MODEL_MAP
   :ears_pattern: unwanted
   :statement: If a role of a model mapping names no model or a model the mapping does not define or both chat and decisions models or more than one decisions model, then Model map shall refuse the mapping at that role.

   ``DEC_MODELS_LISTED_BY_ROLE``: a role is an array of the names the
   ``models`` table defines, the first preferred. A decisions role names one,
   since no decisions model's answer to a request too long for it has been
   measured.

   Failure modes:

   - **An undefined name read as a model's.** The role reaches whatever
     provider ``genai`` guesses from the name.
   - **An empty role read.** Its first call fails as unmapped, after the run
     started.
   - **A chat model listed behind a decisions model.** A decision sent to a
     chat model, or a chat call to a decisions endpoint, fails at the step.

.. comp_req:: An exchange's role and tokens are recorded and read back
   :id: CREQ_RECORD_HOLDS_TOKENS
   :derived_from: FEAT_PRICED_CALLS_BOUNDED
   :allocated_to: COMP_RUN_RECORD
   :ears_pattern: event
   :statement: When an exchange is recorded, Run record shall hold the role it was made for and the tokens its provider reported, and give both back when the record is read.

   ``DEC_RECORD_HOLDS_TOKENS``: written as ``role`` and ``tokens``, two
   numbers as text, beside the exchange's contexts, at the record's version
   7. Either is left out where it is not known. The model that answered is
   written beside them since ``DEC_RECORD_HOLDS_THE_MODEL``
   (``CREQ_RECORD_HOLDS_THE_MODEL``).

   Failure modes:

   - **Tokens dropped on reading.** A resumed run counting nothing spent.
   - **A record of version 6 read as holding none.** Spending forgotten
     silently; it is refused as another version instead.

.. comp_req:: A resumed or answered run counts what its record says it spent
   :id: CREQ_RUNNER_COUNTS_RECORDED_SPEND
   :derived_from: FEAT_PRICED_CALLS_BOUNDED
   :allocated_to: COMP_RUNNER
   :ears_pattern: event
   :statement: When a run is resumed or answered, Runner shall count as spent what the exchanges its record holds cost at the prices of the mapping given.

   The calls of earlier starts, resumes and answers of the same run are its
   own. A run another one invoked keeps its exchanges in its own record, and
   those are not counted here. Each exchange is counted at the price the
   mapping given gives the model it names (``DEC_RECORD_HOLDS_THE_MODEL``).

   Failure modes:

   - **Spending forgotten across a resume.** A run resumed until it has
     spent many times its limit.
   - **Counted at the role's first model.** A call a later, dearer model
     answered counted at the cheaper one's price.

.. comp_req:: A record naming a model the mapping does not define is refused
   :id: CREQ_RUNNER_REFUSES_UNKNOWN_RECORDED_MODEL
   :derived_from: FEAT_ANSWERING_MODEL_RECORDED, FEAT_PRICED_CALLS_BOUNDED
   :allocated_to: COMP_RUNNER
   :ears_pattern: unwanted
   :statement: If the record of a run resumed or answered names a model that the mapping given does not define, then Runner shall refuse the run before any node runs, naming that model and leaving the record as it was.

   What the record's calls cost follows from the price the mapping gives
   the model each names (``DEC_RECORD_HOLDS_THE_MODEL``), and a model the
   mapping does not define has none to give. A mapping defining it again
   lets the same record go on.

   Failure modes:

   - **Counted at nothing.** A dearer model renamed between start and resume
     spends the limit again.
   - **The record written over.** The run the person meant to go on with is
     lost to a mapping's typo.

.. comp_req:: A model's answer says which model gave it
   :id: CREQ_ROSTER_SAYS_WHICH_MODEL
   :derived_from: FEAT_ANSWERING_MODEL_RECORDED
   :allocated_to: COMP_MODEL_ROSTER
   :ears_pattern: event
   :statement: When a model answers a call or a decision, Model roster shall give back with the answer the name the caller defined that model under.

   The caller's name and not the provider's (``DEC_RECORD_HOLDS_THE_MODEL``):
   two models of a mapping may reach one provider's model, priced apart.

   Failure modes:

   - **The provider's name given back.** Two of the caller's models reached
     as one name are told apart by nothing.
   - **The role's first model named whatever answered.** A record that says
     the wrong model wrote an answer.

.. comp_req:: An exchange is reported with the model that answered it
   :id: CREQ_HOST_EXCHANGE_NAMES_THE_MODEL
   :derived_from: FEAT_ANSWERING_MODEL_RECORDED
   :allocated_to: COMP_SCRIPT_HOST
   :ears_pattern: event
   :statement: When a model answers a call or a decision a script asked for, Script host shall report the exchange with the name of the model that answered it.

   Beside the role, as ``CREQ_HOST_REPORTS_EXCHANGES`` reports the exchange
   itself.

   Failure modes:

   - **The model left out of a decision's exchange.** A decision's answer
     with no model to say where it came from.

.. comp_req:: An exchange's model is recorded and read back
   :id: CREQ_RECORD_HOLDS_THE_MODEL
   :derived_from: FEAT_ANSWERING_MODEL_RECORDED
   :allocated_to: COMP_RUN_RECORD
   :ears_pattern: event
   :statement: When an exchange is recorded, Run record shall hold the name of the model that answered it, give it back when the record is read, and give each exchange's model with its tokens.

   ``DEC_RECORD_HOLDS_THE_MODEL``: written as ``model`` beside ``role``, at
   the record's version 9, and left out where it is not known. A record of
   version 8 is refused as another version.

   Failure modes:

   - **The model dropped on reading.** A resumed run counting a dearer
     model's calls at no price.
   - **A record of version 8 read as naming no model.** Every exchange of a
     run resumed across the change counted at nothing.

.. comp_req:: A request goes to the first model of its role not known too small for it
   :id: CREQ_ROSTER_FIRST_THAT_FITS
   :derived_from: FEAT_FIRST_MODEL_THAT_FITS
   :allocated_to: COMP_MODEL_ROSTER
   :ears_pattern: ubiquitous
   :statement: Model roster shall choose for each request of a call the first model of its role that has not refused a request of that call and whose context, where it has one, is larger than what the call knows of the request's size.

   ``DEC_FIRST_MODEL_NOT_KNOWN_TOO_SMALL``. Where none is left, the roster
   says so and chooses none; a role mapped to no model or to a decisions
   model fails as it would be sent.

   Failure modes:

   - **Always the first model.** Each turn of a long step refused before it
     reaches the model that can take it.
   - **A model holding exactly what is known chosen.** The next request,
     which holds that and more, refused.
   - **A model with no context passed over unasked.** A role whose models
     give no size never reaches its first.

.. comp_req:: An answer that a request is too long is told apart
   :id: CREQ_ROSTER_TELLS_TOO_LONG
   :derived_from: FEAT_OUTGROWN_REQUEST_MOVES_ON
   :allocated_to: COMP_MODEL_ROSTER
   :ears_pattern: unwanted
   :statement: If a chat model answers a request with the status 400 and an error of the type exceed_context_size_error, then Model roster shall fail it as too long, carrying the role, the model, the tokens the answer reports and the answer.

   ``DEC_TOO_LONG_READ_FROM_THE_ANSWER``. Every other failure stays the
   provider's (``CREQ_ROSTER_PROVIDER_FAILURE``), a 400 of another type and
   another status with that type among them.

   Failure modes:

   - **Any 400 taken as too long.** A malformed request sent again, its
     failure reported against another model.
   - **The reported size dropped.** A model whose context the answer just
     ruled out asked again.

.. comp_req:: A request refused as too long goes on to the next model
   :id: CREQ_HOST_MOVES_ON
   :derived_from: FEAT_OUTGROWN_REQUEST_MOVES_ON
   :allocated_to: COMP_SCRIPT_HOST
   :ears_pattern: unwanted
   :statement: If a model refuses a request of a call as too long, then Script host shall send the same request to the model the roster chooses next, and fail the activation carrying that refusal only where none is left.

   ``DEC_MOVE_ON_IN_THE_SAME_CALL``: within the same ``host.complete``, the
   window and the offer byte for byte, each request counted and bounded by
   the model it goes to (``DEC_PRICES_PER_MODEL``, ``DEC_EVERY_TURN_COUNTED``).
   A call that knows its request too large for every model before any
   refusal fails as outgrown.

   Failure modes:

   - **The refusal ending the activation.** The step fails where a later
     model would have answered, the measured shape
     (``EVD_STEP_OUTGREW_ITS_MODEL``).
   - **A different request sent on.** The step redoes or loses what it did.
   - **The next model's price ignored.** A paid model behind a free one
     called past the spending limit.

.. comp_req:: A call keeps what it knows of its requests' size
   :id: CREQ_HOST_KEEPS_WHAT_IS_KNOWN
   :derived_from: FEAT_FIRST_MODEL_THAT_FITS, FEAT_OUTGROWN_REQUEST_MOVES_ON
   :allocated_to: COMP_SCRIPT_HOST
   :ears_pattern: event
   :statement: When a request of a call is answered or refused as too long, Script host shall keep for the rest of that call the tokens reported and the models that refused, and pass over, resumed, the models before the one its record names.

   What the roster chooses by (``CREQ_ROSTER_FIRST_THAT_FITS``). A request
   holds the last one and its answer, so an answer's tokens are what the
   next request holds at least.

   Failure modes:

   - **Forgotten between requests.** Each turn of a long step refused by the
     first model again, and on one server swapping twice.
   - **Kept past the call.** The next call of the activation, which may
     fit, sent past the small model.
   - **Not taken from the record.** A resumed step's first request refused
     before it reaches the model the record says answered.

.. comp_req:: A mapping gives each chat model's context
   :id: CREQ_MODEL_MAP_READS_CONTEXTS
   :derived_from: FEAT_FIRST_MODEL_THAT_FITS, FEAT_RUNNER_REFUSES_BEFORE_RUNNING
   :allocated_to: COMP_MODEL_MAP
   :ears_pattern: event
   :statement: When a model mapping is read, Model map shall give the roster the context a chat model's table gives as a whole number of tokens above 0, and refuse the mapping at any other context or at one a decisions model is given.

   ``context`` on a model's table, optional; a model without one is tried
   until it refuses (``DEC_FIRST_MODEL_NOT_KNOWN_TOO_SMALL``).

   Failure modes:

   - **A context of 0 or a fraction read.** A model never chosen, or chosen
     for a request it cannot hold.
   - **A decisions model's context read and ignored.** A setting that does
     nothing.

.. comp_req:: An exchange's refusing models are recorded and read back
   :id: CREQ_RECORD_HOLDS_THE_OUTGROWN
   :derived_from: FEAT_OUTGROWN_REQUEST_MOVES_ON, FEAT_ANSWERING_MODEL_RECORDED
   :allocated_to: COMP_RUN_RECORD
   :ears_pattern: event
   :statement: When an exchange is recorded, Run record shall hold the names of the models that refused its request as too long, in order, and give them back with every model the record's exchanges name when it is read.

   ``DEC_RECORD_HOLDS_THE_REFUSERS``: written as ``outgrown`` beside
   ``model``, an array of the mapping's names, left out where no model
   refused.

   Failure modes:

   - **Dropped on reading.** A resumed call counts fewer requests than it
     made (``EVD_RESUMED_CALL_COUNTED_FEWER_REQUESTS``).
   - **Left out of the models named.** A refusing model the mapping no
     longer defines resumed without a word.

.. comp_req:: An exchange is reported with the models that refused its request
   :id: CREQ_HOST_EXCHANGE_NAMES_THE_OUTGROWN
   :derived_from: FEAT_OUTGROWN_REQUEST_MOVES_ON
   :allocated_to: COMP_SCRIPT_HOST
   :ears_pattern: event
   :statement: When a model answers a request that other models refused as too long, Script host shall report the exchange with the names of those models, in the order they refused.

   Beside the model that answered (``CREQ_HOST_EXCHANGE_NAMES_THE_MODEL``).

   Failure modes:

   - **The refusals left out.** The record says one request was sent where
     three were.

.. comp_req:: A resumed call counts the requests its record says were refused
   :id: CREQ_HOST_COUNTS_RECORDED_REFUSALS
   :derived_from: FEAT_MODEL_CALLS_LIMITED, FEAT_OUTGROWN_REQUEST_MOVES_ON
   :allocated_to: COMP_SCRIPT_HOST
   :ears_pattern: event
   :statement: When a call is resumed from its record, Script host shall count against the model call limit each request the record says a model given no price refused as too long, as the call counted it when made.

   And passes over each of those models for the rest of the call, as the
   call did (``CREQ_HOST_KEEPS_WHAT_IS_KNOWN``).

   Failure modes:

   - **Refusals not counted on resume.** A resumed call goes past the limit
     the call made fresh stopped at, the measured shape
     (``EVD_RESUMED_CALL_COUNTED_FEWER_REQUESTS``).

.. comp_req:: A device switches to another model only between requests
   :id: CREQ_ROSTER_SWITCHES_BETWEEN_REQUESTS
   :derived_from: FEAT_MODELS_SWITCHED_BETWEEN_REQUESTS
   :allocated_to: COMP_MODEL_ROSTER
   :ears_pattern: optional
   :statement: Where models name one device, Model roster shall let a request in to one of them only while no request to another of them runs, and hold back new requests to the one serving while a request waits to switch.

   ``DEC_SWITCHED_PER_DEVICE``: a request waits for the ones running to end,
   and the requests arriving for the model serving wait with it, so a
   switch is not put off for ever. Models naming no device, or another,
   never wait for these.

   Failure modes:

   - **A switch while a request runs.** The server swaps away a model
     mid-answer, or keeps two loaded.
   - **The serving model let in past a waiting switch.** The switch waits as
     long as requests keep coming.
   - **A waiting request that gives up leaving its claim.** Every other
     model of the device held back for good.

.. comp_req:: A long call's model serves its device until the last long call ends
   :id: CREQ_ROSTER_KEEPS_THE_LONG_MODEL
   :derived_from: FEAT_MODELS_SWITCHED_BETWEEN_REQUESTS
   :allocated_to: COMP_MODEL_ROSTER
   :ears_pattern: state
   :statement: While a long call holds a model of a device, Model roster shall send it every request of a role it plays and can take, and let the device's other models serve again only once no long call holds one.

   ``DEC_SWITCHED_PER_DEVICE``. A request it cannot take, of a role it does
   not play or known too large for it, switches all the same, after the
   requests running.

   Failure modes:

   - **Back to the first model at the next request.** The two alternate,
     each switch losing the other's cache.
   - **Back after the first long call ends.** A second still running is
     switched away from.
   - **A long call's callee made to wait.** The callee waits for its caller
     for ever.

.. comp_req:: A long call holds its model until it ends
   :id: CREQ_HOST_HOLDS_THE_DEVICE
   :derived_from: FEAT_MODELS_SWITCHED_BETWEEN_REQUESTS
   :allocated_to: COMP_SCRIPT_HOST
   :ears_pattern: event
   :statement: When a request of a call goes past a model of its role known too small for it, Script host shall hold the model it goes to on that model's device until the call ends, however it ends.

   What the roster keeps serving by (``CREQ_ROSTER_KEEPS_THE_LONG_MODEL``),
   held by the call's own knowledge of its size and given back with it.

   Failure modes:

   - **Never held.** Another call's request switches the device back between
     the long call's requests.
   - **Held past the call.** The device kept on the slower model for steps
     that would fit the faster.

.. comp_req:: A mapping gives each chat model's device
   :id: CREQ_MODEL_MAP_READS_DEVICES
   :derived_from: FEAT_MODELS_SWITCHED_BETWEEN_REQUESTS, FEAT_RUNNER_REFUSES_BEFORE_RUNNING
   :allocated_to: COMP_MODEL_MAP
   :ears_pattern: event
   :statement: When a model mapping is read, Model map shall give the roster the device a chat model's table names, and refuse the mapping at a device that is not a string or at one a decisions model is given.

   ``device`` on a model's table, optional; models naming the same one are
   loaded one at a time (``DEC_SWITCHED_PER_DEVICE``).

   Failure modes:

   - **A device read from the endpoint.** Models of one hosted provider
     held apart for nothing.
   - **A decisions model's device read and ignored.** A setting that does
     nothing.

.. comp_req:: An exchange's reasoning and time are recorded and read back
   :id: CREQ_RECORD_HOLDS_REASONING_AND_TIME
   :derived_from: FEAT_CALL_REASONING_AND_TIME_RECORDED
   :allocated_to: COMP_RUN_RECORD
   :ears_pattern: event
   :statement: When an exchange is recorded, Run record shall hold the reasoning and the time it was reported with, and give both back as they were when the record is read.

   ``DEC_RECORD_HOLDS_REASONING_AND_TIME``: written as ``reasoning`` and
   ``milliseconds`` in the exchange's entry, at the record's version 10.

   Failure modes:

   - **Dropped on reading.** The record written after a resume has lost
     what the one before it held.
   - **The text changed by the format.** A reasoning with a carriage
     return, a control character or three quotes read back as another.
   - **An empty reasoning read as none, or none as an empty one.** What the
     provider sent and what it did not told apart no longer.
   - **A record of version 9 read as holding none.** A record of another
     version resumed as this one, where it is refused as every earlier
     change of the record had it.
   - **A time not written as a record writes a number read all the same.**
     A damaged record resumed with a time nobody measured.

.. comp_req:: A call's answer comes with the reasoning its provider sent beside it
   :id: CREQ_ROSTER_REPORTS_REASONING
   :derived_from: FEAT_CALL_REASONING_AND_TIME_RECORDED
   :allocated_to: COMP_MODEL_ROSTER
   :ears_pattern: event
   :statement: When a chat model answers a call, Model roster shall give back the reasoning its provider sent beside the answer, as sent for OpenAI's response format, and none where it sent none.

   ``DEC_REASONING_AS_SENT``. For any other format it is ``genai``'s
   reading, the stated limit ``DEC_ANSWER_AS_SENT`` keeps for answers.

   Failure modes:

   - **Trimmed.** The record holds another text than the provider sent
     (``EVD_GENAI_TRIMS_REASONING``).
   - **Taken as the answer, or into it.** A step is given what the model
     thought, which no step is to be given.
   - **Sent back in a later request.** A model shown its reasoning again,
     where its call is made with the contexts alone
     (``FEAT_MODEL_WINDOW_IS_THE_PROMPT``).
   - **An empty reasoning given back as none, or none as an empty one.**
     What the provider sent and what it did not told apart no longer.
   - **The second key read first.** A server sending both gives the one
     ``genai`` would not.

.. comp_req:: A call's answer comes with how long its request took
   :id: CREQ_ROSTER_TIMES_THE_REQUEST
   :derived_from: FEAT_CALL_REASONING_AND_TIME_RECORDED
   :allocated_to: COMP_MODEL_ROSTER
   :ears_pattern: event
   :statement: When a model answers a call or a decision, Model roster shall give back how long the request it answered took, in whole milliseconds.

   ``DEC_CALL_TIMED_BY_THE_ENGINE``.

   Failure modes:

   - **Not timed, or in another unit.** A time of 0 for a request of
     seconds, or a thousand times what it took.
   - **A decision left untimed.** An exchange without its time.

.. comp_req:: An exchange is reported with its reasoning and its time
   :id: CREQ_HOST_EXCHANGE_HOLDS_REASONING_AND_TIME
   :derived_from: FEAT_CALL_REASONING_AND_TIME_RECORDED
   :allocated_to: COMP_SCRIPT_HOST
   :ears_pattern: event
   :statement: When a model answers a call or a decision a script asked for, Script host shall report the exchange with the reasoning and the time the roster gave back with the answer.

   Beside the model that answered (``CREQ_HOST_EXCHANGE_NAMES_THE_MODEL``).
   A request refused as too long is timed by nothing
   (``DEC_CALL_TIMED_BY_THE_ENGINE``).

   Failure modes:

   - **Left off the exchange.** The record keeps nothing the roster gave
     back.
   - **A decision's time left off.** A decision's exchange without its time.
   - **The refused requests counted in.** An exchange answered by a later
     model given the time its refusals took as well.
   - **A replayed exchange timed again.** A resumed run's record holding
     another time than the call took.

.. comp_req:: A mapping gives each chat model's ceiling
   :id: CREQ_MODEL_MAP_READS_CEILINGS
   :derived_from: FEAT_MODEL_CALL_CEILING, FEAT_RUNNER_REFUSES_BEFORE_RUNNING
   :allocated_to: COMP_MODEL_MAP
   :ears_pattern: event
   :statement: When a model mapping is read, Model map shall give the roster the max_tokens a chat model's table gives as a whole number from 1 to 4294967295, and refuse the mapping at any other or at one a decisions model is given.

   ``max_tokens`` on a model's table, optional; a model without one is sent
   none (``DEC_CEILING_ON_THE_MODEL``).

   Failure modes:

   - **A ceiling of 0, a fraction or one past what a request can name
     read.** A model no call of which can answer, or a ceiling cut down to
     another number than the person wrote.
   - **A decisions model's ceiling read and ignored.** A setting that does
     nothing.

.. comp_req:: A request is sent with its model's ceiling
   :id: CREQ_ROSTER_SENDS_THE_CEILING
   :derived_from: FEAT_MODEL_CALL_CEILING
   :allocated_to: COMP_MODEL_ROSTER
   :ears_pattern: ubiquitous
   :statement: Model roster shall send each request to a chat model with that model's ceiling as the most tokens its answer may take, and with none where the model has none.

   As ``max_tokens``, in OpenAI's format and in Anthropic's
   (``DEC_CEILING_ON_THE_MODEL``).

   Failure modes:

   - **Not sent.** The model writes on past the ceiling the person set.
   - **Sent for a model without one.** A model given a limit nobody set.
   - **Another model's ceiling sent.** A role of several models bounded by
     the wrong one.

.. comp_req:: An answer stopped at its model's ceiling fails the call
   :id: CREQ_ROSTER_TELLS_CEILING_REACHED
   :derived_from: FEAT_MODEL_CALL_CEILING
   :allocated_to: COMP_MODEL_ROSTER
   :ears_pattern: unwanted
   :statement: If a chat model with a ceiling answers a request with an answer stopped at its token limit, then Model roster shall fail the call carrying the role, the model, the ceiling and the tokens its provider reported.

   ``DEC_CEILING_REACHED_FAILS``. An answer stopped at a limit of the
   provider's own, from a model without a ceiling, is handed on as before.

   Failure modes:

   - **The cut answer handed on.** A step reads the first tokens of what
     the model was thinking as its answer.
   - **An answer ending under the ceiling failed.** A whole answer thrown
     away.
   - **The model without a ceiling failed.** A run that worked before
     fails now.
   - **A stop under the ceiling said to be at it.** A person raises a
     ceiling that was never reached, where another limit stopped the
     answer.

.. comp_req:: A call failed at its ceiling is counted before the activation fails
   :id: CREQ_HOST_COUNTS_A_CUT_CALL
   :derived_from: FEAT_MODEL_CALL_CEILING, FEAT_PRICED_CALLS_BOUNDED
   :allocated_to: COMP_SCRIPT_HOST
   :ears_pattern: unwanted
   :statement: If a model call fails at its model's ceiling, then Script host shall count the tokens the call took toward the run's spending at that model's price before it fails the activation.

   The provider charged for what it wrote before it stopped. Where it
   reported no tokens, nothing is counted, and the activation fails all the
   same.

   Failure modes:

   - **Not counted.** A run whose calls stop at their ceiling spends past
     its limit without the limit seeing it.
