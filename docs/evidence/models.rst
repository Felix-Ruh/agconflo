==============================
Evidence about calling a model
==============================

Measurements the way a node reaches a language model rests on. All of them were
taken on the same day in a throwaway crate outside the repository, against the
newest release of everything involved: ``genai`` 0.7.0-beta.24, ``mlua`` 0.12.1
with Lua 5.5 and its ``async`` feature, and ``tokio`` 1.53.1, with
``agconflo-core`` by path at ``15d355a``.

No provider was reached. ``genai`` lets a caller decide where each model's
requests go, and the spike sent them to a stub on the loopback interface that
answered in OpenAI's chat-completions format at ``/v1/chat/completions`` and in
Anthropic's messages format at ``/v1/messages``, recording every request's path
and body. What reached the stub is what would have reached a provider; whether a
provider then answers the same way is not something these measurements can say.

.. evd:: genai spoke two providers' formats to a local stub, sending the prompt exactly
   :id: EVD_GENAI_TWO_FORMATS_EXACT
   :evd_kind: measurement
   :observed_on: 2026-09-23
   :observation: genai 0.7.0-beta.24 sent one user message to a local stub in OpenAI's format and in Anthropic's, each at its own path, and both carried the prompt byte for byte, trailing spaces, an accent, a dash and an emoji included.

   The client was given a resolver sending model names beginning ``openai::``
   to the stub as OpenAI and ``anthropic::`` as Anthropic, with a placeholder
   key. Both answers came back as text.

   What else went on the wire was the request's parameters and not content: the
   OpenAI request's keys were ``model``, ``stream`` and ``messages``, and the
   Anthropic request added ``max_tokens``, which ``genai`` fills in per model
   when the caller does not. So the only text a model was shown was the prompt.

.. evd:: A host blocking on a model call panicked under an async caller
   :id: EVD_BLOCK_ON_IN_ASYNC_PANICS
   :evd_kind: measurement
   :observed_on: 2026-09-23
   :observation: Blocking on a runtime of its own from inside a caller that was itself running on tokio panicked with Cannot start a runtime from within a runtime.

   The shape a synchronous host function would need: it cannot await, so it
   starts a runtime and blocks on the call. That works for a caller with no
   runtime at all, and panics for one that has one - which is every caller that
   is itself doing anything else asynchronous, a server or an editor among them.

.. evd:: The state's instruction hook did not reach an asynchronous call
   :id: EVD_LUA_HOOK_PER_THREAD
   :evd_kind: measurement
   :observed_on: 2026-09-23
   :observation: On Lua 5.5 an endless loop run through call_async was not stopped by an instruction hook set on the state and ran until killed after 10 s, while the same hook set on the Lua thread running it stopped the loop in 6.2 ms.

   Run with ``call``, the state-wide hook stopped the same loop in 6.0 ms, as
   measured before (``EVD_LUA_LIMITS_STOP``). ``call_async`` runs a chunk in a
   coroutine, and Lua's hooks belong to a thread, so the one set on the state
   never ran there: the loop was killed by the harness twice, once with a yield
   before it and once without.

   Setting the hook on the thread the chunk runs in - created by the caller
   rather than by ``call_async`` - stopped it, yield and all. The memory limit
   belongs to the state and held under ``call_async``: a one-gigabyte
   ``string.rep`` failed with a memory error.

.. evd:: A looping script made every model call it asked for
   :id: EVD_MODEL_CALLS_UNLIMITED
   :evd_kind: measurement
   :observed_on: 2026-09-23
   :observation: On Lua 5.5 under a one-million instruction limit a script calling a model 2000 times in a loop made all 2000 calls in 1.6 s, and the instruction limit was never reached.

   Each iteration costs a handful of instructions, and awaiting a model costs
   none, so the instruction limit - which exists for scripts that compute too
   long - does not bound how often a script calls out. Against a provider that
   bills per call, that is 2000 calls from one activation, with the run's step
   budget counting it as one.

.. evd:: A provider's failure kept its status
   :id: EVD_GENAI_ERROR_STATUS
   :evd_kind: measurement
   :observed_on: 2026-09-23
   :observation: A stub answering 401 made genai fail the call with a three-line message beginning Web call failed for model, and the error's status accessor returned 401.

   So which failure occurred is available as a value, where the message alone
   would make a caller parse prose to tell an expired key from an overloaded
   provider.

.. evd:: genai costs about half a minute to build
   :id: EVD_GENAI_BUILD_COST
   :evd_kind: measurement
   :observed_on: 2026-09-23
   :observation: A clean debug build of the dependencies of a crate depending on genai 0.7.0-beta.24 alone took 33.2 s and 33.7 s, over 201 crates including aws-lc-rs.

   Two builds from an empty target directory with the sources fetched.
   ``aws-lc-rs`` is ``rustls``'s default cryptography and builds C and assembly,
   as vendored Lua builds C; it built on this Windows machine with the tools Rust
   already needs. For comparison, the same measurement of ``mlua`` alone was
   under six seconds (``EVD_LUAU_BUILD_COST``).

.. evd:: A run can be held across an await on any runtime
   :id: EVD_RUN_IS_SEND
   :evd_kind: measurement
   :observed_on: 2026-09-23
   :observation: agconflo-core at 15d355a compiled a check that Run and Context are Send, so an asynchronous caller can hold a run across an await on a multi-threaded runtime.

   ``DEC_RUN_IS_DRIVEN`` rested on the argument that its caller is free to be
   asynchronous without the core knowing, and said that claim was the one most
   worth disproving early. This is the first measurement of it, and it holds.

   A Lua state is not ``Send`` with the features in use - the same check written
   for ``mlua::Lua`` failed to compile, on an ``Rc`` inside it - so a caller
   running scripts keeps them on one thread. That is the script host's
   constraint, not the run's.

The last three were taken the same day while implementing, two of them against
the same stub and one against a real model: a local server on this machine,
LM Studio, serving ``qwen3.8-27b-ridge`` through its OpenAI-compatible
interface, with a token held outside the repository.

.. evd:: genai trimmed an OpenAI answer and kept an Anthropic one whole
   :id: EVD_GENAI_OPENAI_TRIMS
   :evd_kind: measurement
   :observed_on: 2026-09-23
   :observation: genai 0.7.0-beta.24 returned a stubbed answer with its leading and trailing whitespace removed through its OpenAI adapter and intact through its Anthropic adapter, while the raw response body it captured held the answer exactly in both.

   The stub answered ``"  openai answer 1 \n"`` in one format and the same
   shape in the other. ``first_text`` gave ``"openai answer 1"`` for OpenAI's and
   the whole string for Anthropic's. The OpenAI adapter's source trims the
   content it reads; the Anthropic adapter's does not.

   The real model did not show it: asked for a poem with empty lines around it,
   its answer began and ended with text in the raw body too, so there was
   nothing to trim. The difference is measured on the stub and not yet seen on
   a model.

.. evd:: A real model answered through genai and the local server
   :id: EVD_GENAI_REAL_LOCAL_MODEL
   :evd_kind: measurement
   :observed_on: 2026-09-23
   :observation: genai 0.7.0-beta.24 reached qwen3.8-27b-ridge through LM Studio, which answered pong in 11.3 s with 31 of 35 completion tokens spent on reasoning the answer text left out, and a wrong token gave status 401.

   The prompt asked for exactly one word, and the answer was that word. The
   model reported its reasoning separately and ``genai`` kept it out of the
   answer's text, so an answer context holds what the model answered and not
   how it got there. The server counted 63 prompt tokens for a nine-word
   prompt: its chat template wraps the message, on the provider's side of the
   wire, and changes nothing Agconflo sends.

   A second prompt took 30.3 s and 1165 reasoning tokens for a two-line poem,
   which is the order of time a call to a local model costs here.

.. evd:: mlua's async feature put the coroutine library back
   :id: EVD_MLUA_ASYNC_LOADS_COROUTINE
   :evd_kind: measurement
   :observed_on: 2026-09-23
   :observation: With mlua 0.12.1's async feature enabled, a state built without the coroutine library gave a script a coroutine table once an asynchronous function had been created in it, and removing that global afterwards left asynchronous calls working.

   Found by the existing case ``TEST_HOST_NOTHING_CATCHES_AN_ERROR``, which
   expected ``coroutine`` to be ``nil`` and read a table. ``mlua``'s source loads
   the library when the first asynchronous function is made, and reads
   ``coroutine.yield`` into its poller at that moment, so removing the global
   once the host functions exist takes it from scripts without taking it from
   ``mlua``: every model case passed with it removed.

The rest were taken on 2026-12-17 for a model call's reasoning and time,
against the local model server (``TOOL_MODEL_SERVER``) and with
``agconflo-core`` at ``c026ca7`` and after it.

.. evd:: The local server sent a model's reasoning, and no record kept it
   :id: EVD_REASONING_IN_NO_RECORD
   :evd_kind: measurement
   :observed_on: 2026-12-17
   :concerns: TOOL_MODEL_SERVER
   :observation: On c026ca7 a run of the issue workflow's three-step message stage on the local model wrote a record holding each exchange's tokens and no line with the word reasoning, while the server sends reasoning_content beside each answer.

   One request to the server, asking whether 91 is prime, came back with
   ``"content": "NO"`` and ``"reasoning_content": "91 = 7 × 13. Not prime."``
   in ``choices[0].message``, and with ``usage`` holding ``prompt_tokens``
   43, ``completion_tokens`` 16 and ``total_tokens`` 59, but no count of
   reasoning tokens. The stage's record named for each exchange ``answer``,
   ``calls``, ``model``, ``offer``, ``role``, ``tokens`` and ``window``,
   tokens 403 and 362, 322 and 285, 408 and 754, and ``grep -c -i
   reasoning`` on it gave 0. The same stage run with the reasoning recorded
   held 500 to 1,419 characters of it for each exchange, and the same
   request tokens, 403, 322 and 408.

.. evd:: A record holding long reasoning was written and read in milliseconds
   :id: EVD_RECORD_WITH_REASONING_MEASURED
   :evd_kind: measurement
   :observed_on: 2026-12-17
   :observation: A debug build of agconflo-core wrote a record of 100 exchanges, each with 24,000 characters of reasoning, as 2.4 MB in 35 ms and resumed it in 129 ms; without the reasoning the record was 25 KB, written in 3 ms.

   Thirty exchanges of 24,000 characters made 0.73 MB, written in 11 ms and
   resumed in 39 ms, and thirty of 90,000 made 2.7 MB, in 33 ms and 136 ms.
   Each record written again after its resume was the same text. A record
   is written whole after every answer, and the local model's calls take
   seconds to minutes (``EVD_GENAI_REAL_LOCAL_MODEL``).

.. evd:: genai trimmed a reasoning in OpenAI's format and kept Anthropic's whole
   :id: EVD_GENAI_TRIMS_REASONING
   :evd_kind: measurement
   :observed_on: 2026-12-17
   :concerns: TOOL_GENAI
   :observation: genai 0.7.0-beta.24 gave a stubbed reasoning with its leading and trailing whitespace removed through its OpenAI adapter and whole through its Anthropic adapter, while the response body it captured held it whole in both.

   The stub sent ``"\n  spaced thought  \n"`` as ``reasoning_content`` in
   OpenAI's format and as a thinking block in Anthropic's.
   ``reasoning_content`` of ``genai``'s response was ``"spaced thought"``
   for the first and the whole text for the second; read from the captured
   body, the whole text for both. A reasoning sent empty came back as an
   empty one both ways. The OpenAI adapter's source trims what it reads
   under ``reasoning`` or else ``reasoning_content``, as it trims an answer
   (``EVD_GENAI_OPENAI_TRIMS``).

.. evd:: A call's time from the engine held more than the server's own timings
   :id: EVD_CALL_TIME_PAST_THE_SERVER_TIMINGS
   :evd_kind: measurement
   :observed_on: 2026-12-17
   :concerns: TOOL_MODEL_SERVER
   :observation: One request to the local server took 10.8 s from sending to its answer, of which the server's own timings gave 594.7 ms to reading the prompt and 293.3 ms to writing the answer, 0.89 s in all.

   Sent with ``curl`` to the preset for small steps, with a short prompt.
   The answer's ``timings`` object, a field of llama.cpp's that ``genai``
   does not read, held ``prompt_ms`` and ``predicted_ms`` and nothing for
   the rest. The server loads one preset at a time
   (``EVD_SERVER_SWAPS_BETWEEN_REQUESTS``), and which one was loaded before
   the request was not recorded.

.. evd:: A live run's record held each call's reasoning, tokens and time
   :id: EVD_RECORD_HOLDS_REASONING_LIVE
   :evd_kind: measurement
   :observed_on: 2026-12-17
   :concerns: TOOL_MODEL_SERVER
   :observation: The issue workflow's message stage run on the local model wrote a record of version 10 whose three exchanges each held tokens, a time of 18463, 4985 and 2482 ms, and 1252, 797 and 262 characters of reasoning.

   The same three requests as in ``EVD_REASONING_IN_NO_RECORD``, with the
   same request tokens, 403, 322 and 408. Resumed with ``agconflo resume``
   against a mapping pointing at a port nothing listens on, the run asked
   no model, ended as it had, and replaced its record with the same text
   byte for byte. A record of version 9 given to the same command was
   refused, ``version '9', where this reads version 10``, and left as it
   was.

.. evd:: The local server stopped an answer at a request's max_tokens, its thinking counted in
   :id: EVD_STRATA_CUTS_AT_MAX_TOKENS
   :evd_kind: measurement
   :observed_on: 2026-12-17
   :concerns: TOOL_MODEL_SERVER, TOOL_GENAI
   :observation: Asked to count to 200 with max_tokens 64, Strata wrote 64 tokens, 58 and then 48 of them thinking, and answered finish_reason length; the second answer was the first 8 lines of the 200.

   Sent with ``curl`` to Strata at ``127.0.0.1:9932``, the issue workflow's
   model (``DEC_ISSUE_WORKFLOW_ON_STRATA``), twice on 2026-12-17: the usage
   reported 64 completion tokens and ``reasoning_tokens`` of 58 and 48. The
   same request through ``agconflo run``, a one-step workflow and a mapping
   giving the model ``max_tokens = 64``, ended with exit status 5 after 2 s:
   ``the model local for worker reached its ceiling of 64 tokens before it
   finished its answer``. Without the ceiling it answered all 200 lines; with
   one of 4096, a question asking for one word was answered ``YES``.
   ``genai`` 0.7.0-beta.24 sends the ceiling as ``max_tokens`` for this
   model's name and reads ``length`` as its stop reason ``MaxTokens``.

Taken on 2026-12-23 at ``e9b78a0``, while planning ``PR_188``, with debug
builds of ``agconflo`` against a stand-in on the loopback in OpenAI's format:

.. evd:: A model call after a longer step failed its first try, and with a priced model the run
   :id: EVD_CALL_FAILS_AFTER_A_PAUSE
   :evd_kind: measurement
   :observed_on: 2026-12-23
   :observation: Where a model server closed connections idle for 1 s, the call after a person's step or a tool's of 2 s failed its first try: it was sent again 5 s later to a model without a price and ended the run with a priced one.

   A workflow of a model call, the step, and a second call. The person's answer
   came through standard input under ``--answers-from-stdin``; the tool's step
   ran ``sleep 2`` in a container. Without a price the run exited 0 after "got no
   answer, sent again in 5 s"; with one it exited 5, "connection closed before
   message completed", its answer already given. Felix-Ruh/agconflo-issues#56
   knew of the person's step and the 5 s.

   A server that closes a connection right after its answer, saying nothing of
   it in the answer, failed the second of two calls with no step between them
   in the same two ways, in 5 of 5 runs.

.. evd:: The request after a pause was written into a connection already closed
   :id: EVD_REQUEST_WRITTEN_TO_A_CLOSED_CONNECTION
   :evd_kind: measurement
   :observed_on: 2026-12-23
   :observation: Traced with strace, the run wrote its second request into the connection its server had closed a second before, and only then read from it and found its end; the 5 s passed before it connected again.

   The run of ``EVD_CALL_FAILS_AFTER_A_PAUSE`` with a person's step. Between the
   first answer and the second request the run's one thread did nothing: it
   waited for the person (``DEC_RUNNER_ON_ONE_THREAD``), and nothing looked at
   the connection.

.. evd:: The libraries find a connection closed only where their tasks run
   :id: EVD_POOL_SEES_A_CLOSING_ONLY_WHEN_POLLED
   :evd_kind: vendor_doc
   :observed_on: 2026-12-23
   :concerns: TOOL_GENAI
   :observation: hyper-util 0.1.20 takes a kept connection unless its task has seen it closed or its time is up, and sends a request again only where it was handed back unsent; genai 0.7.0-beta.24 keeps 4 for each server, for up to 90 s.

   Read in their sources, at the versions ``Cargo.lock`` pins.
   ``IdlePopper::pop`` in ``hyper-util``'s ``client/legacy/pool.rs`` asks a kept
   connection whether it is open, which ``hyper`` 1.11.1 answers from what the
   connection's own task last saw, and compares its age with the clock.
   ``try_send_request`` in ``client.rs`` beside it can send again what ``hyper``
   hands back; a request already written is not handed back.

   ``WebConfig::apply_to_builder`` in ``genai``'s ``client/web_config.rs`` sets 4
   for each server and offers no field for it; ``with_reqwest`` takes a client
   made elsewhere. The 90 s are the default of ``reqwest`` 0.13.5, whose
   ``pool_max_idle_per_host`` of 0 has ``hyper-util`` keep no pool.

.. evd:: Of four ways past a closed connection only a connection for each request answered every call
   :id: EVD_WAYS_PAST_A_CLOSED_CONNECTION
   :evd_kind: prototype
   :observed_on: 2026-12-23
   :observation: Of four ways past a closed idle connection, only opening one for each request answered every second call at once: after a person's step and a tool's, with a priced model, and with servers that keep one for 1 s, 0.3 s or not at all.

   The second call of ``EVD_CALL_FAILS_AFTER_A_PAUSE``: ``0`` answered at once,
   ``5 s`` sent again after the wait, ``failed`` the run ended with status 5.

   .. list-table::
      :header-rows: 1

      * - Way
        - Person
        - Person, priced
        - Tool
        - Tool, priced
        - Kept 0.3 s
        - Not kept
        - Not kept, priced
      * - As it was
        - 5 s
        - failed
        - 5 s
        - failed
        - 5 s
        - 5 s
        - failed
      * - Sent again at once
        - 0
        - failed
        - 0
        - failed
        - 0
        - 0
        - failed
      * - Kept for at most 0.5 s
        - 0
        - 0
        - 0
        - 0
        - 5 s
        - 5 s
        - failed
      * - The thread left free while a person is waited for
        - 0
        - 0
        - 5 s
        - failed
        - 0
        - 5 s
        - failed
      * - A connection for each request
        - 0
        - 0
        - 0
        - 0
        - 0
        - 0
        - 0

   The last three columns had a person's step of 0.45 s and no step. With the
   thread left free the connection's closing is seen while the run waits, so
   that no call after a person's step meets it: what dropping the idle
   connections after such a step does, or keeping none across it. A request the
   server read and dropped was sent again after 5 s by every way but the second,
   which sent it at once.

.. evd:: A connection for each request cost half a millisecond on the loopback and 48 ms to a far server
   :id: EVD_COST_OF_A_CONNECTION_FOR_EACH_REQUEST
   :evd_kind: measurement
   :observed_on: 2026-12-23
   :observation: A request over a connection of its own took 0.5 ms on the loopback, and to a public server behind TLS, over HTTP/2, 72 ms at the median where one over a kept connection took 24 ms.

   ``reqwest`` 0.13.5 with ``genai``'s settings, a debug build, one request after
   another: 199 to a small HTTP/1.1 server, 39 to the index of crates.io. Looked
   at every 0.3 s with ``ss``, the second had one connection open at the most, so
   HTTP/2 leaves none behind either. The calls of a stage on the local model took
   2482 to 18463 ms (``EVD_RECORD_HOLDS_REASONING_LIVE``).
