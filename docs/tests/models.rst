================
Model test cases
================

How each requirement in ``components/models`` is to be checked, with one
feature-level case where the claim is about a whole run. Results are never
written here: they are imported from the test runner.

No case reaches a provider. Each points the roster at a stub on the loopback
interface that answers in OpenAI's or Anthropic's format and records what it was
sent, which is how the measurements behind this feature were taken
(``EVD_GENAI_TWO_FORMATS_EXACT``). What reaches the stub is what would reach a
provider; that a provider answers alike is outside what a test here can show,
and no key is needed or held.

A case's id is the path of the Rust test that implements it, uppercased. The
roster's cases live in the module ``models``, which ``agconflo-core`` does not
have, so no id can repeat one of its.

Every failure mode listed in ``components/models`` is named by the case that
catches it. Two cases verify requirements of ``components/behaviour``: the
limits, which were measured not holding once a script had awaited a call
unless they are set where the script runs (``EVD_LUA_HOOK_PER_THREAD``).

.. test_case:: Each role reaches the model it is mapped to
   :id: TEST_MODELS_ROLES_REACH_THEIR_MODELS
   :verifies: CREQ_ROSTER_ROLE_TO_MODEL
   :test_kind: positive
   :coverage: partial

   A roster mapping two roles to two models of two providers. A call for each
   reaches its provider's path with its model's name, and a role that looks like
   a model name reaches the model it is mapped to rather than the one its name
   suggests.

   Catches: every role sent to one model; the role taken as a model name.

.. test_case:: A prompt is sent as one message and nothing else
   :id: TEST_MODELS_PROMPT_SENT_EXACTLY
   :verifies: CREQ_ROSTER_CONTEXTS_WHOLE
   :test_kind: property
   :coverage: partial

   For any prompt text - whitespace at either end, line endings of both kinds,
   characters outside ASCII - and for a prompt composed of several parts, the
   request holds exactly one message, from the user, whose text is the prompt's
   rendering byte for byte, and no system prompt.

   Catches: a system prompt added; the prompt trimmed, normalised or re-encoded.
   That the request holds one message is ``DEC_PROMPT_IS_A_CONTEXT``'s division
   of the text rather than the requirement's, and is asserted for the decision.

.. test_case:: A call to an unmapped role fails and reaches nothing
   :id: TEST_MODELS_UNMAPPED_ROLE_FAILS
   :verifies: CREQ_ROSTER_UNMAPPED_ROLE
   :test_kind: error_path
   :coverage: partial

   A call naming a role the roster does not map, including one spelled like a
   model the client would resolve on its own. The call fails naming the role,
   and the stub records no request.

   Catches: the role sent as a model name; a default model used; failed without
   the role.

.. test_case:: A provider's failure keeps its status and message
   :id: TEST_MODELS_PROVIDER_FAILURE_CARRIED
   :verifies: CREQ_ROSTER_PROVIDER_FAILURE
   :test_kind: error_path
   :coverage: partial

   Stubs answering 401 and 503. Each call fails carrying the role, the status as
   a value, and a message.

   Catches: the status folded into the message; the message dropped.

.. test_case:: A provider that cannot be reached gives no status
   :id: TEST_MODELS_UNREACHABLE_PROVIDER_HAS_NO_STATUS
   :verifies: CREQ_ROSTER_PROVIDER_FAILURE
   :test_kind: error_path
   :coverage: partial

   A roster pointed at a port nothing listens on. The call fails carrying the
   role and a message, and no status; the message gives the causes beneath
   it, the refused connection among them
   (``DEC_MODEL_FAILURE_GIVES_ITS_CAUSES``).

   Catches: a provider that could not be reached given a status; a refused,
   a closed and a dropped connection told in the same words.

.. test_case:: A decisions endpoint that cannot be reached names the causes
   :id: TEST_MODELS_UNREACHABLE_DECISIONS_ENDPOINT_NAMES_ITS_CAUSES
   :verifies: CREQ_ROSTER_PROVIDER_FAILURE
   :test_kind: error_path
   :coverage: partial

   A decision for a role mapped to a decisions model at a port nothing
   listens on. It fails with no status, its message giving the causes
   beneath it, the refused connection among them.

   Catches: a decision's failure told without what failed beneath it.

.. test_case:: A dropped request is sent again and answered
   :id: TEST_MODELS_DROPPED_REQUEST_SENT_AGAIN
   :verifies: CREQ_ROSTER_TRIES_AGAIN_UNANSWERED
   :test_kind: positive
   :coverage: partial

   A stub closing the connection of its first request unanswered and
   answering the second, the roster's waits a millisecond. The call is
   answered, and the stub saw two requests.

   Catches: a dropped request failed at once.

.. test_case:: A dropped request to a priced model is not sent again
   :id: TEST_MODELS_DROPPED_REQUEST_TO_A_PRICED_MODEL_NOT_SENT_AGAIN
   :verifies: CREQ_ROSTER_TRIES_AGAIN_UNANSWERED
   :test_kind: error_path
   :coverage: partial

   The same stub, the model priced. The call fails unanswered, and the stub
   saw one request.

   Catches: a priced request sent twice.

.. test_case:: A refused connection to a priced model is tried again
   :id: TEST_MODELS_REFUSED_CONNECTION_TO_A_PRICED_MODEL_SENT_AGAIN
   :verifies: CREQ_ROSTER_TRIES_AGAIN_UNANSWERED
   :test_kind: positive
   :coverage: partial

   A priced model at a port nothing listens on until a server binds it 30
   ms on, the roster's one wait 200 ms. The call is answered by that
   server: nothing was sent while the connection was refused.

   Catches: a priced request never tried again, even where nothing was sent.

.. test_case:: An answer with a status is not sent again
   :id: TEST_MODELS_ANSWERED_REFUSAL_NOT_SENT_AGAIN
   :verifies: CREQ_ROSTER_TRIES_AGAIN_UNANSWERED
   :test_kind: error_path
   :coverage: partial

   A stub refusing with 400, then one refusing with 500. Each call fails with
   its status, and each stub saw one request.

   Catches: an answer with a status sent again.

.. test_case:: A request never answered fails after its tries
   :id: TEST_MODELS_UNANSWERED_REQUEST_FAILS_AFTER_ITS_TRIES
   :verifies: CREQ_ROSTER_TRIES_AGAIN_UNANSWERED
   :test_kind: error_path
   :coverage: partial

   A stub closing every connection unanswered, the roster's three waits a
   millisecond. The call fails unanswered with its causes after four
   requests.

   Catches: no end to the tries; the failure without its causes.

.. test_case:: A request goes again where nobody can be told of its failed try
   :id: TEST_COMMAND_FAILED_TRY_UNREAD_STILL_SENT_AGAIN
   :verifies: CREQ_ROSTER_TRIES_AGAIN_UNANSWERED, CREQ_COMMAND_GOES_ON_WITHOUT_STANDARD_ERROR
   :test_kind: error_path
   :coverage: partial

   Through the binary, a run whose standard error's reader has gone and whose
   model closes the connection of its first request unanswered. It completes
   with status 0 and the model's answer, and the model saw two requests.

   Catches: the tries ended by telling of one.

.. test_case:: A dropped decision is sent again and answered
   :id: TEST_MODELS_DROPPED_DECISION_SENT_AGAIN
   :verifies: CREQ_ROSTER_TRIES_AGAIN_UNANSWERED
   :test_kind: positive
   :coverage: partial

   A decisions stub closing its first connection unanswered and answering the
   second. The decision is made, and the stub saw two requests.

   Catches: a decision's dropped request failed at once.

.. test_case:: A call and a decision are answered after their server closed an idle connection
   :id: TEST_MODELS_REQUESTS_ANSWERED_AFTER_THEIR_SERVER_CLOSED_AN_IDLE_CONNECTION
   :verifies: CREQ_ROSTER_NO_IDLE_CONNECTION
   :test_kind: error_path
   :coverage: full

   A server that keeps a connection until it has been idle for 100 ms, and a
   roster without any further try, so that one failed request fails its call. In
   one runtime two chat calls, its thread held for 400 ms between them; in
   another, two decisions likewise. All four are answered, over four requests.

   Catches: a connection's closing not seen; decisions sent over connections
   kept.

.. test_case:: A model is called at once after an answer that took longer than its server keeps a connection
   :id: TEST_COMMAND_MODEL_CALLED_AFTER_A_SLOW_ANSWER
   :verifies: FEAT_MODEL_CALL_AFTER_ANY_PAUSE, CREQ_ROSTER_NO_IDLE_CONNECTION
   :test_kind: error_path
   :coverage: partial

   Through the binary, a model call, a person's step answered on standard input
   after 0.8 s, and a second call, against a server that closes a connection idle
   for 0.2 s. With a model that has no price and with one that has, the run
   completes less than 4 s after the answer, tells of no failed try, and the
   server saw two requests.

   Catches: the call sent again after 5 s, a warning before it; the run of a
   priced model ended by it.

.. test_case:: A model's answer comes back as a context of the type asked for
   :id: TEST_HOST_MODEL_ANSWER_IS_A_CONTEXT
   :verifies: CREQ_HOST_MODEL_ANSWER
   :test_kind: positive
   :coverage: partial

   A script calling a model twice, once naming a type for the answer and once
   not, and composing both answers into its output. The answers render exactly
   as the stub sent them, whitespace included, the first is of the type named
   and the second of the output's declared type, and the output is accepted.

   Catches: the answer returned as a string; its type chosen by the host; its
   text altered.

.. test_case:: A router asking a model with no type fails before the call
   :id: TEST_HOST_UNTYPED_ANSWER_IN_ROUTER_FAILS
   :verifies: CREQ_HOST_MODEL_ANSWER
   :test_kind: error_path
   :coverage: partial

   A router's script, its node type declaring no output, asking a model and
   naming no type for the answer: the router's activation fails as a script
   error saying there is no output to type the answer by and asking for the
   type, and the stub receives nothing. The control: the same call naming
   ``verdict`` is answered with a context of that type, the router routes and
   the run completes, the stub having received one request.

   Catches: the answer's type chosen by the host; the call sent when it can
   only fail.

.. test_case:: A prompt that is not a context is refused before the call
   :id: TEST_HOST_PROMPT_MUST_BE_A_CONTEXT
   :verifies: CREQ_HOST_PROMPT_IS_A_CONTEXT
   :test_kind: error_path
   :coverage: partial

   A script passing a string as its prompt. The activation fails as a script
   error, and the stub records no request.

   Catches: a string accepted and sent; the call made and then failed.

.. test_case:: A script over its model call limit fails before the call
   :id: TEST_HOST_MODEL_CALL_LIMIT_HOLDS
   :verifies: CREQ_HOST_MODEL_CALL_LIMIT
   :test_kind: error_path
   :coverage: partial

   A limit of two calls. A script making three fails as having exceeded its
   model call limit, not as a script error, and the stub records two requests.
   A chain of two instances each making two calls completes, so the count is
   each activation's own.

   Catches: no limit; the call made and then counted; counted per run; reported
   as a script error.

.. test_case:: A failed model call ends the activation carrying the failure
   :id: TEST_HOST_MODEL_FAILURE_ENDS_THE_ACTIVATION
   :verifies: CREQ_HOST_MODEL_FAILURE
   :test_kind: error_path
   :coverage: partial

   A stub answering 503. The activation fails with the model failure - role,
   status and message as values - rather than as a script error, and nothing
   after it is performed.

   Catches: the failure handed to the script as a value it may ignore; reported
   as a script error.

.. test_case:: The instruction limit holds after a model call
   :id: TEST_HOST_INSTRUCTION_LIMIT_HOLDS_ACROSS_A_MODEL_CALL
   :verifies: CREQ_HOST_INSTRUCTION_LIMIT
   :test_kind: error_path
   :coverage: partial

   A script that calls a model and then loops for ever. It fails on the
   instruction limit within the time a test is allowed. Measured, a hook on the
   state would not have stopped it, and every earlier limit case would still
   have passed (``EVD_LUA_HOOK_PER_THREAD``).

.. test_case:: The memory limit holds after a model call
   :id: TEST_HOST_MEMORY_LIMIT_HOLDS_ACROSS_A_MODEL_CALL
   :verifies: CREQ_HOST_MEMORY_LIMIT
   :test_kind: error_path
   :coverage: partial

   A script that calls a model and then makes a string far larger than its
   memory limit. It fails on the memory limit.

.. test_case:: The same workflow reaches another provider by its caller's mapping alone
   :id: TEST_SCRIPTED_SAME_WORKFLOW_TWO_PROVIDERS
   :verifies: FEAT_MODEL_BY_ROLE
   :test_kind: positive
   :coverage: partial

   One workflow and one set of scripts calling the role ``drafting``, run twice:
   once with a roster mapping it to an OpenAI model and once to an Anthropic
   one. The first run's request reaches OpenAI's path and the second
   Anthropic's, and each result carries that provider's answer.

   The parent goal made concrete: nothing in the workflow changed.

.. test_case:: An answer keeps the whitespace the provider sent
   :id: TEST_MODELS_ANSWER_KEPT_AS_SENT
   :verifies: CREQ_ROSTER_ANSWER_AS_SENT
   :test_kind: error_path
   :coverage: partial

   A stub answering with whitespace at both ends, in OpenAI's format and in
   Anthropic's. Both calls return the answer exactly as sent.

   Catches: the answer taken from ``genai``'s reading, which is the measured
   defect for the OpenAI format. Not caught here, and recorded: several text
   blocks, and reasoning reported separately, since the stub sends neither.

.. test_case:: A scripted run hands its identifier source back advanced
   :id: TEST_SCRIPTED_SOURCE_HANDED_BACK_ADVANCED
   :verifies: FEAT_RUN_ONE_CONTEXT_PER_IDENTIFIER
   :test_kind: error_path
   :coverage: partial

   A scripted run lends the caller's identifier source to its scripts, because
   a function that awaits a model cannot borrow it. After the run, the next
   identifier the caller's source issues is none of those the run's contexts
   carry. Handed back reset, it would repeat the argument's and the run's own,
   and the caller's next run would hold two contexts under one identifier.

.. test_case:: A model priced at nothing is called past any count
   :id: TEST_HOST_FREE_MODEL_NOT_COUNTED
   :verifies: CREQ_HOST_SPEND_LIMIT, FEAT_FREE_CALLS_UNBOUNDED
   :test_kind: positive
   :coverage: full

   A chain of three activations under a limit of two calls, its first asking
   the drafting model five times and the others once, the model priced at
   nothing: the run completes, and the stub saw seven requests.

   Catches: a free model held to the count.

.. test_case:: A priced model's calls stop at the run's spending limit
   :id: TEST_HOST_SPEND_LIMIT_HOLDS
   :verifies: CREQ_HOST_SPEND_LIMIT, CREQ_ROSTER_REPORTS_TOKENS, FEAT_PRICED_CALLS_BOUNDED
   :test_kind: error_path
   :coverage: full

   Each call takes one token each way at a million for a million, so costs
   two, under a limit of five and a call count of two: asking ten times
   fails the activation as the spending limit, not the count, after three
   requests, with six spent. A roster that has spent its five before the
   run sends nothing and fails the same.

   Catches: the call made and then refused; the count still applied; a
   spent roster calling once more.

.. test_case:: A priced call whose provider reports no tokens fails naming its role
   :id: TEST_HOST_UNPRICEABLE_CALL_FAILS
   :verifies: CREQ_HOST_UNPRICEABLE_CALL, CREQ_ROSTER_REPORTS_TOKENS
   :test_kind: error_path
   :coverage: full

   A stub answering in OpenAI's format with no usage: a model priced above
   nothing fails its activation as unpriceable, naming ``drafting``, after
   one request; the same answers from a model priced at nothing complete the
   run.

   Catches: an unreported call counted as free.

.. test_case:: An exchange's role and tokens are recorded and read back
   :id: TEST_RECORD_TOKENS_KEPT
   :verifies: CREQ_RECORD_HOLDS_TOKENS
   :test_kind: positive
   :coverage: full

   A run reporting three exchanges - one with a role, a model and
   120000000000 and 34 tokens, one with a role, a model and none, one with
   neither - writes the first's role and both counts as text, and neither
   key where it has nothing; ``tokens_in`` gives the model of the first two,
   the first's with its tokens and the second's with none; resumed, the run
   holds each as it was reported. A record whose tokens hold one number is
   refused at the key.

   Catches: tokens dropped on reading; a count too large for TOML's integer.

.. test_case:: An exchange's model is recorded and read back
   :id: TEST_RECORD_MODEL_KEPT
   :verifies: CREQ_RECORD_HOLDS_THE_MODEL, CREQ_RECORD_HOLDS_THE_OUTGROWN
   :test_kind: positive
   :coverage: full

   A run reporting an exchange of the role ``worker`` that ``steps`` refused
   and ``long`` answered, and one naming no model, writes ``model = "long"``
   and ``outgrown = ["steps"]`` beside the role for the first and neither
   for the second; ``tokens_in`` gives ``steps`` with no tokens, then
   ``long`` with the first's, and passes over the second; resumed, the run
   holds both as reported. A model that is not a string and an ``outgrown``
   that is not an array are refused as the wrong type, and the record with
   its version set to 8 as another version.

   Catches: the model or the refusing models dropped on reading; a record
   of version 8 read as naming no model.

.. test_case:: A mapping gives each model's price and the run's spending limit
   :id: TEST_MODEL_MAP_PRICES_READ
   :verifies: CREQ_MODEL_MAP_READS_PRICES
   :test_kind: positive
   :coverage: full

   A mapping with a spending limit of 5 and three models - unpriced, priced
   at nothing, priced at 2.5 and 10 - gives no price, the zero price and
   that price, each looked up by the model's name; spending 5 spends the
   limit. A mapping of a free model alone needs no limit and is never spent.

   Catches: a free model read as unpriced; a limit not held.

.. test_case:: The model map names the first role mapped to a model it gives no price
   :id: TEST_MODEL_MAP_UNPRICED_ROLE_NAMED
   :verifies: CREQ_MODEL_MAP_NAMES_UNPRICED_ROLE
   :test_kind: positive
   :coverage: full

   A mapping of a free and a paid model names none; with two models without
   a price between them, it names the first, ``plain``, with its model; a
   role falling back from a paid model to an unpriced one is named with the
   unpriced one, after a role of two priced models; with a free model and a
   decisions model, the decisions role; a model no role names makes no role
   unpriced; a mapping of no roles names none.

   Catches: a decisions model passed over; a model priced at nothing taken
   as unpriced; only a role's first model looked at.

.. test_case:: A priced model without a limit or a price that is no amount is refused
   :id: TEST_MODEL_MAP_UNBOUNDED_PRICE_REFUSED
   :verifies: CREQ_MODEL_MAP_REFUSES_UNBOUNDED_PRICE
   :test_kind: error_path
   :coverage: full

   A model priced at 0 and 0.5 with no ``spend`` is refused at its line,
   naming it. Refused at their keys under ``models``: a ``spend`` of 0, of
   -1 and of text; a price of -1; a price lacking ``output``; a price with a
   third key. A decisions model given a price is refused as priced.

   Catches: a paid model with no limit; a negative price.

.. test_case:: A role naming no model, an undefined one or models of both kinds is refused
   :id: TEST_MODEL_MAP_BAD_ROLE_REFUSED
   :verifies: CREQ_MODEL_MAP_REFUSES_BAD_ROLE
   :test_kind: error_path
   :coverage: full

   Under a mapping of two chat and two decisions models, a role is refused
   at its place and named: empty, as naming no model; naming a model the
   mapping does not define, at that name, the message saying which; naming
   a chat and a decisions model, as both kinds; naming two decisions
   models, as several. A role of two chat models and a role of one
   decisions model read, the first giving its first model.

   Catches: an undefined name read as a model's; an empty role read; models
   of both kinds in one role.

.. test_case:: A resumed run counts what its record says it spent
   :id: TEST_RUNNER_RECORDED_SPEND_COUNTED
   :verifies: CREQ_RUNNER_COUNTS_RECORDED_SPEND, CREQ_RECORD_HOLDS_TOKENS, CREQ_HOST_EXCHANGE_NAMES_THE_MODEL, CREQ_ROSTER_SAYS_WHICH_MODEL
   :test_kind: positive
   :coverage: full

   A run that called a priced model once through the runner, one token each
   way: counted at a million for a million its record has spent 2, at three
   million for a million of request 3, and at nothing 0; under a mapping
   whose role now prefers a free model before the one that answered, 2, at
   the answering model's price; a text that is no record adds nothing.

   Catches: spending forgotten across a resume; the prices of the start used
   where the mapping given says otherwise; a call counted at the price of
   the role's first model rather than the one that answered.

.. test_case:: A record naming a model the mapping does not define is refused
   :id: TEST_RUNNER_UNKNOWN_RECORDED_MODEL_REFUSED
   :verifies: CREQ_RUNNER_REFUSES_UNKNOWN_RECORDED_MODEL
   :test_kind: error_path
   :coverage: full

   A run that called a priced model ``helping`` and awaits a person: under a
   mapping whose role names the same model as ``renamed``, the answer and a
   resume are each refused, saying "the record names the model helping,
   which the model mapping does not define; define it to go on with the
   run"; nothing is sent and the record file is byte for byte as it was.
   With the exchange's tokens taken out, as a provider reporting none leaves
   it, the answer is refused the same, naming ``helping``. Under the mapping
   defining ``helping`` again, the answer completes the run.

   Catches: a renamed model's calls counted at nothing; the record written
   over by a refused run; a model passed over because its exchange reports
   no tokens.

.. test_case:: An answered run is held to its limit with what its record spent
   :id: TEST_RUNNER_ANSWERED_RUN_COUNTS_ITS_SPEND
   :verifies: CREQ_RUNNER_COUNTS_RECORDED_SPEND, FEAT_PRICED_CALLS_BOUNDED
   :test_kind: error_path
   :coverage: partial

   A chain of a priced call, a person's step and a second priced call, each
   costing two: started under a limit of 100, it awaits the person having
   spent 2; answered under a limit of 2, the second call is refused as the
   spending limit with no request sent; a second such run answered under a
   limit of 3 completes.

   Catches: the record's spending forgotten when the run is answered.

.. test_case:: A resumed run is held to its limit with what its record spent
   :id: TEST_RUNNER_RESUMED_RUN_COUNTS_ITS_SPEND
   :verifies: CREQ_RUNNER_COUNTS_RECORDED_SPEND, FEAT_PRICED_CALLS_BOUNDED
   :test_kind: error_path
   :coverage: partial

   A chain of two priced calls, each costing two, interrupted while the
   second is held, its record holding the first: resumed under a limit of 2,
   the second call is refused as the spending limit with no request sent; a
   second such run resumed under a limit of 3 completes with one request.

   Catches: the record's spending forgotten when the run is resumed.

.. test_case:: A request goes to the first model of its role not known too small for it
   :id: TEST_MODELS_CHOSEN_BY_WHAT_IS_KNOWN
   :verifies: CREQ_ROSTER_FIRST_THAT_FITS
   :test_kind: positive
   :coverage: full

   A role of a model holding 65536 tokens, one giving no context and one
   holding 409600: chosen with nothing known, the first; once an answer
   reports 65536 tokens, the second, and a role of the two sized ones the
   third; once the second refused, the third; once the third refused a
   request of 500000, none, 500000 known. A step resumed at the third
   chooses it. A role mapped to none fails as unmapped.

   Catches: always the first model; a model holding exactly what is known
   chosen; a model with no context passed over unasked.

.. test_case:: An answer that a request is too long is told apart from other failures
   :id: TEST_MODELS_TOO_LONG_TOLD_APART
   :verifies: CREQ_ROSTER_TELLS_TOO_LONG
   :test_kind: error_path
   :coverage: full

   llama.cpp's refusal of a 70024-token request fails as too long, carrying
   the role, the model, 70024 and the message; the same type without a
   token count, as too long with none. A 400 of another type, a 500 of that
   type and a 400 that is not JSON each fail as the provider's, with their
   status.

   Catches: any 400 taken as too long; the reported size dropped.

.. test_case:: A request refused as too long goes on to the next model
   :id: TEST_SCRIPTED_TOO_LONG_MOVES_ON
   :verifies: CREQ_HOST_MOVES_ON, FEAT_OUTGROWN_REQUEST_MOVES_ON
   :test_kind: positive
   :coverage: full

   A role of ``small`` then ``large``, the first refusing as too long: the
   same request, byte for byte but for the model's name, goes to ``large``,
   which calls a lookup; the next request goes to ``large`` too, the run
   completes, and both exchanges name ``large``.

   Catches: the refusal ending the activation; a different request sent on.

.. test_case:: A call keeps what it knows and passes a model known too small
   :id: TEST_SCRIPTED_KNOWN_SIZE_PASSES_A_SMALL_MODEL
   :verifies: CREQ_HOST_KEEPS_WHAT_IS_KNOWN, FEAT_FIRST_MODEL_THAT_FITS
   :test_kind: positive
   :coverage: partial

   ``small`` holding 2 tokens answers with a lookup, its usage reporting two;
   the call's next request goes to ``large`` without ``small`` being asked.

   Catches: what the answer said forgotten between requests.

.. test_case:: The next call of an activation starts on the first model
   :id: TEST_SCRIPTED_NEXT_CALL_STARTS_ON_THE_FIRST_MODEL
   :verifies: CREQ_HOST_KEEPS_WHAT_IS_KNOWN, FEAT_FIRST_MODEL_THAT_FITS
   :test_kind: positive
   :coverage: partial

   A script making two calls, the first refused by ``small`` and answered by
   ``large``: the second call's request goes to ``small`` again.

   Catches: what one call knows kept past it.

.. test_case:: A refusal that is not for length is not sent on
   :id: TEST_SCRIPTED_OTHER_REFUSAL_NOT_SENT_ON
   :verifies: CREQ_ROSTER_TELLS_TOO_LONG, CREQ_HOST_MOVES_ON
   :test_kind: error_path
   :coverage: partial

   ``small`` answering 400 with an ``invalid_request_error``: the activation
   fails with the provider's failure for the role, status 400, and ``large``
   is never asked.

   Catches: a malformed request run twice and its failure blamed on the
   wrong model.

.. test_case:: A request too long for every model fails with the last refusal
   :id: TEST_SCRIPTED_TOO_LONG_FOR_EVERY_MODEL_FAILS
   :verifies: CREQ_HOST_MOVES_ON, FEAT_OUTGROWN_REQUEST_MOVES_ON
   :test_kind: error_path
   :coverage: full

   Both models refusing: the activation fails as too long for ``large``,
   carrying 420000 tokens, its message saying so, after two requests. A role
   of one model refusing fails as too long for it after one. Both holding 2
   tokens, the first answer reporting two: the next request is sent to
   neither, and the activation fails as outgrown at 2 tokens.

   Catches: the roster looping between models; a role of one model failing
   with an error that says nothing of length; a request sent to a model
   known too small for it.

.. test_case:: A paid model behind a free one is bounded by its price
   :id: TEST_SCRIPTED_PAID_MODEL_BEHIND_A_FREE_ONE_BOUNDED
   :verifies: CREQ_HOST_MOVES_ON, CREQ_HOST_SPEND_LIMIT, FEAT_PRICED_CALLS_BOUNDED
   :test_kind: error_path
   :coverage: partial

   A free ``small`` refusing and a paid ``large`` costing two a call, under a
   limit of 2: ``large`` answers with a lookup and the run has spent 2, the
   refusal nothing; the next request, bound for ``large``, fails as the
   spending limit before it is sent.

   Catches: a paid fallback behind a free model left unbounded; a refusal
   counted as spent.

.. test_case:: A resumed call goes on with the model its record names
   :id: TEST_SCRIPTED_RESUMED_STEP_GOES_ON_WITH_ITS_MODEL
   :verifies: CREQ_HOST_KEEPS_WHAT_IS_KNOWN
   :test_kind: positive
   :coverage: partial

   A run whose first request ``small`` refused and ``large`` answered with a
   lookup, resumed from the record holding the lookup's output: its next
   request goes to ``large``, ``small`` not asked.

   Catches: a resumed step refused by the first model again, and swapping.

.. test_case:: A mapping gives each chat model's context
   :id: TEST_MODEL_MAP_CONTEXTS_READ
   :verifies: CREQ_MODEL_MAP_READS_CONTEXTS
   :test_kind: error_path
   :coverage: full

   Contexts of 65536 and 409600 and none read as such. A context of 0, -1,
   1.5 and text each refused at its key on its line; a decisions model given
   a context refused at that key.

   Catches: a context of 0 or a fraction read; a decisions model's context
   read and ignored.

.. test_case:: The workflow's own mapping gives its model the server's whole context
   :id: TEST_MODEL_MAP_WORKFLOW_MAPPING_READ
   :verifies: CREQ_MODEL_MAP_READS_CONTEXTS
   :test_kind: positive
   :coverage: partial

   ``workflows/agconflo-workflow/models.toml`` as the repository holds it, its
   endpoint replaced by a stub's: the role worker goes first to ``local``, which holds
   1048576 tokens with a ceiling of 131072
   (``DEC_ISSUE_WORKFLOW_AT_NATIVE_CONTEXT``).

   Catches: the mapping left at another context than the server's.

.. test_case:: A step of the workflow goes on past 409600 tokens
   :id: TEST_MODEL_MAP_WORKFLOW_STEP_GROWS_PAST_409600
   :verifies: CREQ_ROSTER_FIRST_THAT_FITS
   :test_kind: positive
   :coverage: partial

   Through the workflow's own mapping, a model call whose first
   answer, a call to a tool, says it took 500,000 tokens sends its second
   request to ``local`` and completes; the stub was sent two requests.

   Catches: a step cut off at 409600 tokens while the server holds 1048576,
   as with the mapping before ``DEC_ISSUE_WORKFLOW_AT_NATIVE_CONTEXT``.

.. test_case:: A step of the workflow that took the whole window sends nothing more
   :id: TEST_MODEL_MAP_WORKFLOW_STEP_OUTGROWS_ITS_WINDOW
   :verifies: CREQ_ROSTER_FIRST_THAT_FITS
   :test_kind: error_path
   :coverage: partial

   Through the workflow's own mapping, a model call whose first
   answer, a call to a tool, says it took 1048576 tokens fails its step as
   outgrown, naming the role worker and 1048576, and the stub was sent
   one request: no model of the role is tried after ``local``.

   Catches: a mapping giving ``local`` more than the server holds, under
   which the step sends a request the server has no room for.

.. test_case:: A mapping gives each chat model's device
   :id: TEST_MODEL_MAP_DEVICES_READ
   :verifies: CREQ_MODEL_MAP_READS_DEVICES
   :test_kind: error_path
   :coverage: full

   Two models on ``gpu`` and one naming none read as such. A device that is
   a number refused at its key on its line; a decisions model given a device
   refused at that key.

   Catches: a device that is no name read; a decisions model's device read
   and ignored.

.. test_case:: A switch waits for the requests running, and new ones wait with it
   :id: TEST_MODELS_SWITCH_WAITS_FOR_RUNNING_REQUESTS
   :verifies: CREQ_ROSTER_SWITCHES_BETWEEN_REQUESTS
   :test_kind: positive
   :coverage: full

   ``small`` and ``large`` on one device, a request to ``small`` let in: a
   long call's request for ``large`` waits, and a new request for ``small``
   waits behind it. Once the first ends, ``large`` is let in and ``small``
   still waits; once ``large`` ends, ``small``, whose role ``large`` does
   not play, is let in. A request waiting to switch that is dropped leaves
   no claim: the next request for ``small`` is let in at once.

   Catches: a switch while a request runs; the serving model let in past a
   waiting switch; a waiting request that gives up leaving its claim.

.. test_case:: Models on another device or none never wait
   :id: TEST_MODELS_OTHER_DEVICES_NEVER_WAIT
   :verifies: CREQ_ROSTER_SWITCHES_BETWEEN_REQUESTS
   :test_kind: positive
   :coverage: partial

   With a request running on ``gpu`` and a switch waiting there, a request
   for a model on ``cpu`` and one for a model naming no device are each let
   in at once.

   Catches: a gate shared by every model, holding a hosted model back for a
   local switch.

.. test_case:: A long call's model serves the role's other calls while it lasts
   :id: TEST_MODELS_LONG_CALL_KEEPS_ITS_MODEL
   :verifies: CREQ_ROSTER_KEEPS_THE_LONG_MODEL, CREQ_HOST_HOLDS_THE_DEVICE
   :test_kind: positive
   :coverage: full

   A long call let in to ``large``: between its requests, another call of
   the same role preferring ``small`` goes to ``large`` without waiting; a
   call of a role ``large`` does not play switches to ``small`` at once,
   nothing running; once the long call ends, the role's request goes to
   ``small``.

   Catches: back to the first model at the next request; a long call's
   callee made to wait; held past the call.

.. test_case:: The first model serves again only after the last long call
   :id: TEST_MODELS_BACK_ONLY_AFTER_THE_LAST_LONG_CALL
   :verifies: CREQ_ROSTER_KEEPS_THE_LONG_MODEL
   :test_kind: positive
   :coverage: full

   Two long calls holding ``large``: once the first ends, a short call still
   goes to ``large``; once the second ends, to ``small``.

   Catches: back after the first long call ends while a second runs.

.. test_case:: A callee asking a model during a long call goes to the long call's model
   :id: TEST_SCRIPTED_CALLEE_OF_A_LONG_CALL_USES_ITS_MODEL
   :verifies: CREQ_HOST_HOLDS_THE_DEVICE, CREQ_ROSTER_KEEPS_THE_LONG_MODEL, FEAT_MODELS_SWITCHED_BETWEEN_REQUESTS
   :test_kind: positive
   :coverage: partial

   ``small`` and ``large`` on one device, the asker's call refused by
   ``small`` and answered by ``large`` with a lookup whose script asks the
   same role itself: the lookup's request goes to ``large``, the run
   completes, and the stub saw ``small``, ``large``, ``large``, ``large``.

   Catches: the host passing the gate by; a callee switching the device
   back under its caller, or waiting for it for ever.

.. test_case:: A waiting request's claim follows its target
   :id: TEST_MODELS_CLAIM_FOLLOWS_ITS_TARGET
   :verifies: CREQ_ROSTER_SWITCHES_BETWEEN_REQUESTS
   :test_kind: error_path
   :coverage: partial

   ``small``, ``large`` and ``huge`` on one device: a long call holds
   ``large``, a request to ``huge`` runs, and a short call's request is sent
   on to ``large``, waits and claims it. Once the long call and ``huge``
   end, the short call is let in to ``small``, its target now, and a later
   request to ``huge`` is let in too.

   Catches: a waiting request blocked by its own stale claim, and every other
   model of the device with it, for good.

.. test_case:: A long call's hold follows it off its device
   :id: TEST_MODELS_HOLD_FOLLOWS_THE_CALL_OFF_ITS_DEVICE
   :verifies: CREQ_ROSTER_KEEPS_THE_LONG_MODEL, CREQ_HOST_HOLDS_THE_DEVICE
   :test_kind: error_path
   :coverage: partial

   A role of ``small`` and ``large`` on ``gpu`` and ``cloud`` on none: a
   long call let in to ``large`` that ``large`` then refused goes on to
   ``cloud``; another call of the role goes to ``small``.

   Catches: a hold kept on a model the long call no longer uses, sending
   other calls to the slower model.

.. test_case:: A call keeps the held model it chose
   :id: TEST_MODELS_CHOSEN_HELD_MODEL_KEPT
   :verifies: CREQ_ROSTER_KEEPS_THE_LONG_MODEL
   :test_kind: error_path
   :coverage: partial

   Holds on ``large`` and on ``huge``, ``large`` serving: the call holding
   ``large`` chooses it again and is let in to ``large``.

   Catches: a call sent away from the held model it chose, serving, to the
   other held one, switching the device.

.. test_case:: A resumed long call holds its model as it did fresh
   :id: TEST_SCRIPTED_RESUMED_LONG_CALL_HOLDS_ITS_MODEL
   :verifies: CREQ_HOST_HOLDS_THE_DEVICE, CREQ_HOST_COUNTS_RECORDED_REFUSALS
   :test_kind: error_path
   :coverage: partial

   The run of ``TEST_SCRIPTED_CALLEE_OF_A_LONG_CALL_USES_ITS_MODEL``,
   resumed from the record holding the asker's first exchange alone: the
   lookup's request and the asker's next go to ``large``, as they did when
   the call was made.

   Catches: a resumed long call holding nothing until its next request, its
   callee switching the device back.

.. test_case:: A resumed call whose record has no tokens passes what the record passed
   :id: TEST_SCRIPTED_RESUMED_WITHOUT_TOKENS_PASSES_WHAT_ITS_RECORD_PASSED
   :verifies: CREQ_HOST_KEEPS_WHAT_IS_KNOWN
   :test_kind: error_path
   :coverage: partial

   ``small`` holding 2 tokens answers with a lookup and ``large``, past it
   by size, with another; resumed from the record of both lookups with every
   exchange's tokens taken out, the next request goes to ``large``, the
   model the record names, and not to ``small``.

   Catches: a resumed call that knows its size only from tokens, sent back
   to a model it went past, when its provider reported none.

.. test_case:: A resumed call counts the refusals its record holds
   :id: TEST_SCRIPTED_RESUMED_REFUSALS_COUNTED
   :verifies: CREQ_HOST_COUNTS_RECORDED_REFUSALS, CREQ_HOST_EXCHANGE_NAMES_THE_OUTGROWN, CREQ_RECORD_HOLDS_THE_OUTGROWN
   :test_kind: error_path
   :coverage: full

   Under a limit of two, two unpriced models, the first refusing: the call
   made fresh stops at the limit before its third request, its first
   exchange recording ``outgrown = ["small"]``; resumed from the record
   after that exchange, it stops at the limit the same, sending nothing.

   Catches: refusals not counted on resume, the measured shape
   (``EVD_RESUMED_CALL_COUNTED_FEWER_REQUESTS``).

.. test_case:: A free model's refusal spares the unpriced limit
   :id: TEST_SCRIPTED_FREE_REFUSAL_SPARES_THE_UNPRICED_LIMIT
   :verifies: CREQ_HOST_MODEL_CALL_LIMIT
   :test_kind: error_path
   :coverage: partial

   Under a limit of one, a ``small`` priced at nothing refusing and an
   unpriced ``large``: ``large`` is asked and the run completes.

   Catches: a priced model's request counted against the limit on models
   given no price, which ends the fallback before it is asked.

.. test_case:: An exchange's reasoning and time are recorded and read back
   :id: TEST_RECORD_REASONING_AND_TIME_KEPT
   :verifies: CREQ_RECORD_HOLDS_REASONING_AND_TIME
   :test_kind: positive
   :coverage: partial

   Three exchanges: one with a reasoning of several lines and a time, one
   timed at nothing with no reasoning, one with neither. The record writes
   ``reasoning`` and ``milliseconds`` where they were given, the reasoning
   as its lines, and nothing where they were not; resumed, each exchange
   gives back what it was given, and the record written again is the same
   text.

   Catches: dropped on reading; none read as an empty reasoning.

.. test_case:: Any reasoning and any time come back as written
   :id: TEST_RECORD_REASONING_KEPT_EXACTLY
   :verifies: CREQ_RECORD_HOLDS_REASONING_AND_TIME
   :test_kind: property
   :coverage: partial

   Generated reasonings, made of awkward texts around one another, and any
   time a 64-bit number holds: each comes back from the resumed record as it
   was, and the record written again is the same text.

   Catches: the text changed by the format; an empty reasoning read as
   none.

.. test_case:: A damaged reasoning or time is refused where it is written
   :id: TEST_RECORD_MALFORMED_REASONING_AND_TIME_REFUSED
   :verifies: CREQ_RECORD_HOLDS_REASONING_AND_TIME, CREQ_RECORD_REFUSES_UNREADABLE
   :test_kind: error_path
   :coverage: partial

   A time written ``1.5``, ``01``, ``-3``, past 64 bits or empty is refused
   as no number at its line and column; one written as a TOML integer, and a
   reasoning written as a number or an array, as of the wrong type; a key
   beside them no record holds as unexpected; and a record of the version
   before as of another version. The undamaged record resumes.

   Catches: a time not written as a record writes a number read all the
   same; a record of version 9 read as holding none.

.. test_case:: A reasoning keeps the whitespace the provider sent
   :id: TEST_MODELS_REASONING_KEPT_AS_SENT
   :verifies: CREQ_ROSTER_REPORTS_REASONING
   :test_kind: error_path
   :coverage: partial

   A reasoning with whitespace at both ends and an empty line, sent in
   OpenAI's format and in Anthropic's, comes back whole beside the answer,
   which is the answer alone. A body holding both ``reasoning`` and
   ``reasoning_content`` gives the first.

   Catches: trimmed; taken into the answer; the second key read first.

.. test_case:: A reasoning sent empty is told from none sent
   :id: TEST_MODELS_REASONING_ABSENT_TOLD_FROM_EMPTY
   :verifies: CREQ_ROSTER_REPORTS_REASONING
   :test_kind: error_path
   :coverage: partial

   In both formats, an answer sent with no reasoning gives none and one sent
   with an empty reasoning gives an empty one.

   Catches: an empty reasoning given back as none, or none as an empty one.

.. test_case:: A request's time is how long its answer took
   :id: TEST_MODELS_REQUEST_TIMED
   :verifies: CREQ_ROSTER_TIMES_THE_REQUEST
   :test_kind: positive
   :coverage: full

   A stub answering 200 ms after each request: a call in either format and
   a decision each come back with at least 200 and under 60,000
   milliseconds.

   Catches: not timed, or in another unit; a decision left untimed.

.. test_case:: Each exchange of a run is recorded with its reasoning and time
   :id: TEST_SCRIPTED_REASONING_AND_TIME_RECORDED
   :verifies: CREQ_HOST_EXCHANGE_HOLDS_REASONING_AND_TIME, CREQ_ROSTER_REPORTS_REASONING, FEAT_CALL_REASONING_AND_TIME_RECORDED
   :test_kind: positive
   :coverage: partial

   A run whose model looks a codeword up and then answers, in either
   format, each answer sent with a reasoning: its record holds both
   reasonings as sent, the first exchange timed at least at the 50 ms its
   answer was held back, the second timed too, and the answer context the
   answer alone. A decision's exchange holds its time and no reasoning.

   Catches: left off the exchange; a decision's time left off; taken into
   the answer.

.. test_case:: A model is never sent a reasoning
   :id: TEST_SCRIPTED_REASONING_NEVER_SENT
   :verifies: CREQ_ROSTER_REPORTS_REASONING, FEAT_MODEL_WINDOW_IS_THE_PROMPT
   :test_kind: positive
   :coverage: partial

   The same run against a stub answering with reasonings and one answering
   without: in either format the requests are the same bytes, none holds a
   word of a reasoning, and the run resumed after its first exchange sends
   the request the run made fresh.

   Catches: sent back in a later request, fresh or resumed.

.. test_case:: A resumed run keeps its record's reasoning and time
   :id: TEST_SCRIPTED_RESUMED_RUN_KEEPS_REASONING_AND_TIME
   :verifies: CREQ_HOST_EXCHANGE_HOLDS_REASONING_AND_TIME, CREQ_RECORD_HOLDS_REASONING_AND_TIME, FEAT_CALL_REASONING_AND_TIME_RECORDED
   :test_kind: positive
   :coverage: partial

   Resumed from the record holding its first exchange alone, the run's last
   record holds that exchange's reasoning and time as they were recorded,
   and the next exchange's own.

   Catches: a replayed exchange timed again; dropped on reading.

.. test_case:: A request refused as too long is not timed into the exchange
   :id: TEST_SCRIPTED_REFUSED_REQUEST_NOT_TIMED
   :verifies: CREQ_HOST_EXCHANGE_HOLDS_REASONING_AND_TIME
   :test_kind: error_path
   :coverage: partial

   ``small`` refuses the request as too long after a second and ``large``
   answers at once: the exchange names ``large`` and is timed under a
   second.

   Catches: the refused requests counted in.

.. test_case:: A mapping's ceilings are read, and wrong ones refused at their key
   :id: TEST_MODEL_MAP_CEILINGS_READ
   :verifies: CREQ_MODEL_MAP_READS_CEILINGS
   :test_kind: error_path
   :coverage: full

   Ceilings of 65536 and 4294967295 and none read as such. A ceiling of 0,
   -1, 4294967297 (which a cast to 32 bits would read as 1), 1.5 and text
   each refused at its key on its line; a decisions model given a ceiling
   refused at that key.

   Catches: a ceiling of 0, a fraction or one past what a request can name
   read; a decisions model's ceiling read and ignored.

.. test_case:: A request carries its model's ceiling, and none without one
   :id: TEST_MODELS_CEILING_SENT_AS_MAX_TOKENS
   :verifies: CREQ_ROSTER_SENDS_THE_CEILING, FEAT_MODEL_CALL_CEILING
   :test_kind: positive
   :coverage: full

   Three roles, each played by its own model: OpenAI's format with a
   ceiling of 512, Anthropic's with 2048, and OpenAI's with none. The
   requests carry ``max_tokens`` 512 and 2048, and the third neither
   ``max_tokens`` nor ``max_completion_tokens``.

   Catches: not sent; sent for a model without one; another model's
   ceiling sent.

.. test_case:: An answer stopped at its ceiling fails the call, and only then
   :id: TEST_MODELS_ANSWER_AT_ITS_CEILING_FAILS
   :verifies: CREQ_ROSTER_TELLS_CEILING_REACHED, FEAT_MODEL_CALL_CEILING
   :test_kind: error_path
   :coverage: full

   In either format, a model with a ceiling of 64 answering with an answer
   stopped at its limit fails the call carrying the role, the model, the
   ceiling and the tokens, and its message reads as a sentence naming them.
   The same stopped answer from the model without a ceiling is handed on,
   and a whole answer from the model with one is used.

   Catches: the cut answer handed on; an answer ending under the ceiling
   failed; the model without a ceiling failed.

.. test_case:: A call failed at its ceiling is counted before the activation fails
   :id: TEST_HOST_CUT_CALL_COUNTED_THEN_FAILED
   :verifies: CREQ_HOST_COUNTS_A_CUT_CALL, CREQ_HOST_MODEL_FAILURE
   :test_kind: error_path
   :coverage: full

   A script asking a priced model three times, its first answer stopped at
   the ceiling: the activation fails as a model failure naming the model
   and the ceiling of 64, the roster has spent the 2 that call cost, and no
   second request was sent.

   Catches: not counted.
