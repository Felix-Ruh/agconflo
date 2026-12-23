===================================================
Evidence from the issue workflow on the local model
===================================================

What was measured on 2026-12-12 while the issue workflow was built in small
steps and run on the local model: how small steps answer, what one run cost,
what the engine refused, and how the model's server can be set for it.

.. evd:: Small steps answer in form on the local model
   :id: EVD_SMALL_STEPS_ON_THE_LOCAL_MODEL
   :evd_kind: prototype
   :observed_on: 2026-12-12
   :concerns: TOOL_MODEL_SERVER
   :observation: Steps asking for a yes or no, one sentence or a short list came back in the required form on the first ask in 9 of 9 probes on the local model, thinking about 300 tokens for a yes or no and 1400 to 4200 for a five-item list.

   A probe workflow of one model node asking one question of a fixed form,
   through a shared module that checks the form, run for each of the three
   forms on the local Qwen4
   35B A3B model at about 42 tokens a second, its thinking counted through a
   logging pass-through. A yes or no took 7 to 18 s, a sentence 300 to 450
   tokens of thinking, a list 33 to 98 s.

.. evd:: One run holds one loop that matters
   :id: EVD_ONE_LOOP_PER_RUN
   :evd_kind: prototype
   :observed_on: 2026-12-12
   :observation: The engine refused a loop inside a loop, a loop fed by an earlier loop's result, and two alternative branches meeting again, each before anything ran.

   Probed with model-free workflows written for each shape. The refusals are
   the ones ``DEC_PAIRING_IS_WIRING`` gives, and each became an engine issue
   in Felix-Ruh/agconflo-issues (#3, #4) under
   ``STKH_ENGINE_FROM_WORKFLOW_NEEDS``.

.. evd:: Steps that skip themselves still run, and a tool step runs a command that does nothing
   :id: EVD_STEPS_SKIP_THEMSELVES
   :evd_kind: measurement
   :observed_on: 2026-12-17
   :observation: On a stub model the check stage whose experiments all broke down took 27 activations, 6 of them steps skipping themselves, and the edit stage whose edits were all refused ran its check step 3 times on the command true.

   Model-free, on c026ca7: a loopback stub answering the stages' questions by
   their text, the tool steps in the issue workflow's image. In the check
   stage ``shows.lua`` and ``observed.lua`` answer "unclear" and "the command
   broke down" themselves when ``usable`` says no; in the edit stage
   ``verify_command.lua`` hands the check step ``true`` when the edit was not
   applied. Where each should run is a choice the graph does not show:
   ``agconflo check`` refused a node reading two alternative branches with
   "the inputs of 'record' come on passes no one of which encloses the
   others", for want of a way for branches to meet again.

.. evd:: The check and edit stages branched give the same results without the skipped steps
   :id: EVD_STAGES_BRANCHED
   :evd_kind: measurement
   :observed_on: 2026-12-17
   :observation: On a stub model the check and edit stages with branches where steps skipped themselves gave the same attempts and result as before in five runs, and the edit stage ran no check on a refused edit.

   Model-free, on the build reading ``either``, against the loopback stub of
   ``EVD_STEPS_SKIP_THEMSELVES``, the stages of ``main`` beside the branched
   ones, on #8's exit statuses and #6's copies. The check stage routes on
   ``ran`` after ``usable``: an attempt that broke down goes to ``broke``,
   which records it, and ``more`` reads ``tally`` or ``broke``. Every attempt
   broken down took 24 activations for 27, one settled attempt 12 for 11,
   and broken, unclear and settled 28 for 27. The edit stage routes on
   ``checking`` after ``apply``, by the apply command's exit status: three
   refused edits took 22 activations for 25 and ran no check where it had run
   ``true`` three times; refused, failed and passed took 24 for 25 and ran the
   check twice for three times. The ``tried`` given to ``result`` and the
   result were the same text each time, and a record of each branched mixed
   run resumed unchanged.

.. evd:: Each item of a list in its own run, without the engine's help
   :id: EVD_PER_ITEM_WITHOUT_THE_ENGINE
   :evd_kind: prototype
   :observed_on: 2026-12-12
   :observation: A model-free loop handing each item of a three-item list to an activation of its own took 14 activations, and one model node with a shell tool in a container answered right in 5 s.

   The cost of working through a list item by item with what the engine has
   today, the evidence behind Felix-Ruh/agconflo-issues#2.

.. evd:: The issue workflow's first full run on the local model
   :id: EVD_FIRST_FULL_RUN
   :evd_kind: measurement
   :observed_on: 2026-12-12
   :concerns: TOOL_MODEL_SERVER
   :observation: On the rotate fixture the issue workflow ran 3 h 56 min to exit 0 and one commit, its fix right and 13 of its checks passing, while 3 of the 4 fixes its review made changed behaviour the task never mentioned.

   The defect was reproduced by experiment in 104 s with a control case the
   workflow added itself, the fix was two quote characters, made at the first
   try, and ten tests were added. The review raised 20 suspicions in 2 h 50
   min, five repeating another, and confirmed four by experiment. What went
   wrong, each a flaw of the workflow recorded on its own: the review fixing
   what the change did not break; nine files of experiments in the commit; no
   test shown to fail without the main fix, the proof reversing patches that
   later edits had touched; a verdict contradicting its own observation; four
   steps stopped at the limit of 30 model calls, one after 32 minutes; and a
   commit message counting 25 suspicions for 20, a fault of the driver. Its
   stages ran as small workflows joined by a shell driver, the stopgap the
   workflow's own needs name.

   It made 617 model calls and wrote 546000 output tokens, all but about a
   minute of the run in the model, on the general preset at about 40 tokens
   a second. The checks of suspicions took 104 min over 20 runs, the tests for
   fixes 40 min, the five review questions 39 min, the fixes 17 min,
   understanding, the baseline, the reproduction, the plan and the change 17
   min, the checks after a fix 9 min, the planned tests 9 min, and the
   message, the revert proofs and the final checks a minute. It gave evidence
   for engine needs: independent steps run one after another
   (Felix-Ruh/agconflo-issues#11), a call nothing can bound (#10), a reading
   step writing files that reached the commit (#6), a wrong verdict's
   reasoning only in the logger's files (#5), and every loop and condition of
   the run held by the driver (#1, #2, #4). The task was the fixture's own,
   ``workflows/issue/fixtures/rotate/task.md``; the flaws it showed are the
   ``flaw`` needs of ``WORKFLOW_ISSUE`` that name it in ``seen_in``.

.. evd:: A step's thinking is bounded by nothing
   :id: EVD_A_STEP_THOUGHT_TEN_MINUTES
   :evd_kind: measurement
   :observed_on: 2026-12-12
   :concerns: TOOL_MODEL_SERVER, TOOL_GENAI
   :observation: One review step asked for up to four things that could be wrong with a diff thought for 588 s and wrote 21974 tokens before its four-line answer; agconflo sends a model no request options at all.

   In the first full run. In all 18 of its calls over 5000 tokens, 94 to 100
   per cent of the sentences of the thinking were distinct: long thinking,
   not a loop. The maintainer's words of 2026-12-12 on capping it: "some
   tasks are more complicated than others, so limiting thinking might have
   negative consequences". What the engine lacks is the means to set a
   request's options for a role at all, Felix-Ruh/agconflo-issues#10.

.. evd:: The local model's server set for small steps
   :id: EVD_STEPS_PRESET_MEASURED
   :evd_kind: measurement
   :observed_on: 2026-12-12
   :concerns: TOOL_MODEL_SERVER
   :observation: A preset of 64k context, the default batch and multi-token prediction at depth 3 generated 62.7 tok/s against 37.9 for the long-session preset, and four requests at once at 64k each gave 84.4 tok/s in total against 61.8 for one.

   Measured back to back on the development machine with an 8k-token prompt,
   384 tokens generated, the median of three. A smaller free margin than the
   default crashed with out of memory on the first request, so the margin
   stays. Several requests at once add up in total: two gave 73.6 tok/s,
   four 84.4, and four of 16k each 102.4. The maintainer's words on what
   counts: "the total tok/s is more important than per request, as 60 tok/s
   on two requests is still 1.5 times as fast as only one request would be".
   The preset ``workflows/issue/models.toml`` names has one slot, since
   nothing sends steps side by side yet (Felix-Ruh/agconflo-issues#11).

.. evd:: A run on Agconflo itself ended in its first stage at the limit of 30 model calls
   :id: EVD_AGCONFLO_RUN_ENDED_AT_THE_CALL_LIMIT
   :evd_kind: measurement
   :observed_on: 2026-12-13
   :concerns: TOOL_DSH, TOOL_MODEL_SERVER
   :observation: Started by a dsh agent from the prompt "Use the new workflow to fix issue 2", the run on Agconflo ended after 270 s with "the node files failed: the script exceeded its model call limit", before its checks ran.

   A headless dsh agent with the web profile's hooks, model and sandbox, in
   the agconflo workspace at ``dfa71f8``, read the issue, asked the start
   page's queries and the workflow's stopgaps, wrote the issue to a task
   file and ran ``run.sh`` with no other argument, which dsh made a
   background job. The understanding stage's ``files`` step, one of its
   five that read the project with a shell, spent its 30 calls exploring a
   project far larger than the fixtures the workflow had run on.

.. evd:: A run on Agconflo itself ended in its first stage at a budget spent on shell calls
   :id: EVD_AGCONFLO_RUN_ENDED_AT_THE_BUDGET
   :evd_kind: measurement
   :observed_on: 2026-12-13
   :concerns: TOOL_DSH, TOOL_MODEL_SERVER
   :observation: Started by a dsh agent on issue 2 at b1c1b83, the understanding stage stopped after 616 s at its budget of 120 activations: 8 steps and 112 shell calls, its 84 requests to a model priced at nothing counting for none.

   Read from the stage's record. The ``files`` step made 35 requests and 50
   shell calls, its window growing from 1958 to 54439 tokens, and answered;
   ``how`` made 42 and 58 over three askings, the first two refused for
   their length and each asked afresh (Felix-Ruh/agconflo-issues#23);
   ``users`` had made 4 when the budget ran out. Since #115 the model's
   calls were bounded by nothing, and a shell call costs nothing either:
   every activation the budget counted was free.

.. evd:: A run on Agconflo itself failed when a step outgrew its model's context
   :id: EVD_STEP_OUTGREW_ITS_MODEL
   :evd_kind: measurement
   :observed_on: 2026-12-14
   :concerns: TOOL_DSH, TOOL_MODEL_SERVER
   :observation: Started by a dsh agent on issue 2 at 24be51b, the understanding stage failed after 582 s in its users step, the server refusing a request of 66242 tokens as exceeding its context of 65536.

   The server answered 400, its error of the type
   ``exceed_context_size_error`` with ``n_prompt_tokens`` 66242 and
   ``n_ctx`` 65536. Read from the run's journal, the stage's error and its
   record as the dsh agent quoted them; the run folder was gone by the next
   day, dsh emptying its ``/tmp``. The ``users`` step's window grew from 823
   tokens at its first request to 66242, one shell call's output after
   another, and the preset for small steps ``workflows/issue/models.toml``
   names holds 65536. No stage after the first ran. The preset's sibling on
   the same server, the same weights with 409600 tokens of context, was not
   mapped to anything.

.. evd:: The local model server swaps presets only between their requests
   :id: EVD_SERVER_SWAPS_BETWEEN_REQUESTS
   :evd_kind: measurement
   :observed_on: 2026-12-15
   :concerns: TOOL_MODEL_SERVER
   :observation: A request for the 409600-token preset sent while one for the 65536-token preset streamed waited for it to finish, about 4 s, then about 6 s for the swap; a 70024-token request to the smaller preset was refused at once with 400.

   The second request was sent 2 s into the first, which finished all 600
   of its tokens. Measured with a script outside the repository against the
   router the development machine serves (``--models-max 1``, one preset on
   the GPU at a time), nothing loaded when it began and unloaded again
   after. The refusal's error was of the type
   ``exceed_context_size_error``, with ``n_prompt_tokens`` 70024 and
   ``n_ctx`` 65536, the same shape as the run's
   (``EVD_STEP_OUTGREW_ITS_MODEL``). The router cuts no request off, and
   nothing keeps it from swapping back at the next request for the other
   preset; the tuning notes the presets were set from say that loading
   another model loses the one unloaded's prompt cache.

.. evd:: A resumed call counted fewer requests than the same call made fresh
   :id: EVD_RESUMED_CALL_COUNTED_FEWER_REQUESTS
   :evd_kind: measurement
   :observed_on: 2026-12-16
   :observation: Limited to two calls on two unpriced models, the first refusing as too long, a call made fresh stopped before its third request; resumed from the record after its first answer, it sent that request and completed.

   Found by a review of this branch's diff, with a test in a copy outside
   the repository: the refusal was counted when the call was made and not
   when it was replayed, the record holding only answered requests. Now
   ``scripted::resumed_refusals_counted``.

.. evd:: The issue workflow read every exit status it decided by out of text
   :id: EVD_EXIT_STATUS_READ_FROM_TEXT
   :evd_kind: measurement
   :observed_on: 2026-12-17
   :concerns: WORKFLOW_ISSUE
   :observation: On c026ca7 a run step's output was one text, 'exit status 3' and a line end before the output; blocks.lua's ran matched it for the edit stage, and run.sh took it with sed for the baseline, each revert proof and the final gate.

   Read in the workflow's files and measured with a probe workflow, a run
   step and a script printing its output's parts, which found none:
   ``echo hello; exit 3`` gave the one text ``exit status 3``, a line end,
   ``hello`` and a line end. ``lib/blocks.lua``'s ``ran`` matched
   ``^exit status (%d+)``, and ``run.sh``'s ``run_command`` took
   ``sed -n '1s/^exit status //p'`` of the run stage's printed result. Five
   branches stood on a command's result. Whether an edit's check passed was
   the one script branch on the status (``stages/edit/attempts.lua``).
   Whether an edit was applied was decided from the output's text
   ``applied: `` in ``verify_command.lua`` and ``attempts.lua``, though the
   command applying it exits 0 exactly when it prints that line. Whether the
   checks pass before and after the change, and whether they fail with a
   change taken out, were the driver's, one ``sed`` for the three. The check
   stage's three readers hand the output whole to a model and branch on
   nothing. Past the output's limit its first and last halves were kept,
   ``seq 1 200`` at 100 bytes giving the numbers up to 20 and from 189 on,
   and the status line, joined in front after the cut, was whole.

.. evd:: The edit stage reading a command's status from its parts came out as before and sent the same requests
   :id: EVD_EDIT_STAGE_READS_PARTS
   :evd_kind: measurement
   :observed_on: 2026-12-17
   :concerns: WORKFLOW_ISSUE, TOOL_DOCKER
   :observation: Against a stub model, the edit stage gave the same three results on c026ca7 and with its scripts reading a status's parts, and the stub was sent the same messages; c026ca7 with the new scripts took an applied edit as not applied.

   The stub answered every request from a file, outside the repository: an
   edit that applies, then one whose text to find is in no file. Each run
   worked on a copy of ``fixtures/rotate`` in the workflow's own tool image,
   two seconds a run. The three cases: the edit applied and its check passed
   (``STATUS: done``, 1 request); refused three times (``STATUS: failed``, 3
   requests); applied with a check exiting 1, then refused twice, its text
   gone (``STATUS: failed``, 3). Results compared with ``cmp``, requests as
   parsed JSON. The records grew from 6604, 19106 and 18524 bytes to 7022,
   20345 and 19768. The control - the new scripts on c026ca7, where a run
   step's output has no parts - changed ``rotate.sh`` and still reported
   ``STATUS: failed``, the scripts having found no status.

.. evd:: Strata generated step-sized requests at more than twice the speed of the preset for small steps, its whole context as fast as a short one
   :id: EVD_STRATA_STEPS_MEASURED
   :evd_kind: measurement
   :observed_on: 2026-12-17
   :concerns: TOOL_MODEL_SERVER
   :observation: Requests of about 3,000 tokens generating 1,024 while thinking got 155 to 160 tok/s from Strata at 409600 tokens of context, 158 to 164 from it at 65536, and 66 from llama-server's preset for small steps.

   Measured back to back on the development machine with a script outside
   the repository, the PC otherwise idle: Qwen4 35B A3B, the Q4 quant with
   the Q6 quant's table, the same files under both engines, no prompt
   reused, Qwen's sampling for thinking, three requests a figure and the
   median taken, generation timed by the client from the first token to the
   last. Strata at 409600 was started twice, first and last (160, then 155);
   at 65536 five times, with one to four slots (158 to 164). Generated
   tokens per second of wall time, prompt reading included: 140 to 143,
   142 to 148, and 51.5. On the older test of an 8,000-token prompt and 384
   tokens generated: 166 and 168 tok/s, 164 to 176, and 75. Strata reads a
   prompt at 5,500 to 6,100 tok/s either way, llama-server's preset at 670.
   The spread between two starts of one configuration is as wide as the gap
   between the two contexts: with 16,384 cells of the window in graphics
   memory at either size and the rest in pinned memory, a smaller context
   frees no room for the model's experts.

.. evd:: Several slots of Strata added a third of one request's speed at most, and two slots at the whole context nothing
   :id: EVD_STRATA_SLOTS_MEASURED
   :evd_kind: measurement
   :observed_on: 2026-12-17
   :concerns: TOOL_MODEL_SERVER
   :observation: Four step-sized requests at once gave 218 tok/s in total on four slots of 65536 tokens against 161 for one, two at once 157 to 196 on two or four slots, and two at once on two slots of 409600 gave 151 against 149 alone.

   The requests and the measuring of ``EVD_STRATA_STEPS_MEASURED``, sent at
   the same moment, two rounds a figure, the total the sum of each
   request's speed. Batched slots draft no tokens unless told to; told to,
   two requests rose from 157 to 185 tok/s on four slots and 196 on two,
   four stayed at 219. A lone request was as fast with four slots as with
   one. Each slot holds a whole window: four of 65536 took 1.3 GiB of
   graphics memory from the experts and 0.64 GiB of pinned memory each, two
   of 409600 kept 3,704 experts in graphics memory instead of 4,591, read
   prompts at 4,459 tok/s instead of about 5,700, and Strata's process held
   45 GB of the machine's 62 GB of memory. Four slots of 409600 were not
   started, for the memory they would pin.

.. evd:: The local model's own configuration gives it 1048576 positions natively, with no scaling of its rotary positions
   :id: EVD_LOCAL_MODEL_NATIVE_CONTEXT
   :evd_kind: vendor_doc
   :observed_on: 2026-12-20
   :concerns: TOOL_MODEL_SERVER
   :observation: Qwen's config.json for Qwen4-35B-A3B sets max_position_embeddings to 1048576 with rope_type default, and its model card says "Context Length: 1,048,576 natively."

   Read from the model's repository on Hugging Face, ``Qwen/Qwen4-35B-A3B``
   at ``main``. The Q4 GGUF the machine serves says the same: context length
   1048576, rotary base 10000000, no scaling keys. Strata's launcher and
   engine warn that 400k and 1M are past a trained context of 262144; its
   own launcher code calls the model natively 1,048,576 tokens and adds no
   scaling, so the warning is a stale default. The card's "1,000,000-token
   context window" elsewhere is the same length rounded.

.. evd:: Strata at 614400 and 1048576 tokens of context served requests up to 300k as fast as at 409600, and found facts across a whole 1M prompt
   :id: EVD_STRATA_WHOLE_CONTEXT_MEASURED
   :evd_kind: measurement
   :observed_on: 2026-12-20
   :concerns: TOOL_MODEL_SERVER
   :observation: Prompts of 32k to 294k tokens were read within 4 % of the speed at 409600 at both larger sizes, a 210k agent turn took 43 s cold at each, and four of four facts asked were found in a prompt of 1,002,354 tokens.

   One start of Strata's preset per size, measured with scripts outside the
   repository on the development machine, a browser closed: Qwen4 35B A3B,
   the Q4 quant with the Q6 quant's table, no prompt reused, Qwen's sampling
   for thinking. Prompts of 32k, 143k and 294k tokens were read at 6,269,
   5,715 and 5,039 tok/s at 409600, 6,229, 5,690 and 5,021 at 614400, and
   6,169, 5,536 and 4,986 at 1048576; a follow-up turn of the 210k agent
   conversation took 5.3, 5.2 and 6.3 s. Generation spread 10 to 15 %
   between runs of one size and showed no trend: 179, 174 and 180 tok/s on an 8,000-token prompt, 125,
   144 and 133 at 294k. Experts held in graphics memory: 4,459, 4,198 and
   4,006; pinned memory for the window: 4.0, 6.0 and 10.3 GiB. A start took
   24 to 30 s at 409600 and 614400, 62 to 140 s at 1048576. At 1048576 a
   prompt of 1,002,026 tokens was read at 2,975 tok/s and answered at 88
   tok/s, and the 16 facts were spread evenly through the prompt, four asked
   at once from 3 to 97 % of it. Next-token probabilities at short prompts
   differed between 409600 and 1048576 by 0.088 in KL divergence, between
   two starts at 409600 on two days by 0.090. At 512000, measured with the
   browser open against 409600 likewise, nothing differed either.

.. evd:: The issue workflow's message stage ran on Strata in 4.5 s and kept every call's reasoning, tokens and time
   :id: EVD_STAGE_ON_STRATA
   :evd_kind: measurement
   :observed_on: 2026-12-17
   :concerns: WORKFLOW_ISSUE, TOOL_MODEL_SERVER
   :observation: With models.toml naming Strata, the message stage's three model steps completed in 4.5 s, its calls taking 855, 2503 and 1047 ms; from a stopped Strata the run took 40.5 s, its first call 36.0 s.

   The inputs of ``EVD_RECORD_HOLDS_REASONING_LIVE``'s run, whose three
   calls on the preset for small steps took 18.5, 5.0 and 2.5 s. The same
   prompt tokens were counted, 403, 322 and 408, and the record kept each
   call's reasoning beside its answer. The first call of the first run
   waited while the machine started Strata and loaded the model; no request
   timed out.

.. evd:: Four stages told their model the shell has no network, which Agconflo's profile grants
   :id: EVD_STAGES_TOLD_NO_NETWORK
   :evd_kind: measurement
   :observed_on: 2026-12-17
   :concerns: WORKFLOW_ISSUE
   :observation: On 8219f23 the sh tool's description in the check, edit, plan and understand stages said "There is no network.", while the profile for Agconflo set NETWORK=true, granting the network through the caller's proxy.

   Read in ``workflows/issue/stages/*/types.toml`` and
   ``workflows/issue/profiles/agconflo/profile.sh``. The descriptions are
   fixed text in the workflow, the same whatever profile a run is given, and
   a profile is the person's to set (``DEC_GRANTS_NARROW_BY_DEFAULT``), so a
   sentence about the network is false for one profile or the other. Not
   measured: whether a step went wrong for it (Felix-Ruh/agconflo-issues#32).

.. evd:: A whole run on Strata wrote at most 29,572 tokens in one request
   :id: EVD_LONGEST_CALL_ON_STRATA
   :evd_kind: measurement
   :observed_on: 2026-12-17
   :concerns: WORKFLOW_ISSUE, TOOL_MODEL_SERVER
   :observation: The issue workflow on the wrap fixture made 731 model requests on Strata in 80 min; the longest wrote 29,572 tokens in 177 s, a review step of the suspect stage, the next two 27,452 and 23,232.

   Run with ``fixtures/try.sh wrap`` from ``main`` at f14c5cc. Its stages
   from the fifth check of a suspicion on ran on the next commit's binary,
   which sends the same requests for a mapping without ``max_tokens``. The
   six longest requests were all in the suspect stage, whose questions are
   asked over the whole change, at about 167 tokens a second. On the
   earlier server the longest request measured was 21,974 tokens
   (``EVD_A_STEP_THOUGHT_TEN_MINUTES``). The run ended committed, with 2 of
   its changes caught by no test.

.. evd:: A step refused for its answer's length looked at the project again on each retry
   :id: EVD_RETRY_LOOKED_AGAIN_ON_ISSUE_2
   :evd_kind: measurement
   :observed_on: 2026-12-13
   :concerns: WORKFLOW_ISSUE
   :observation: On issue 2 the understand stage's how step made 37 shell calls for an answer of 1614 characters, refused as over 700, then 17 for 894, refused again, then 4 for 631: 54 of its 58 calls went into answers refused for their length.

   ``lib/ask.lua`` asked again with the whole first prompt, its instruction
   to look with the tool included, and the first 600 characters of the
   refused answer, as a request of its own holding none of the step's calls.
   The 58 calls were half of what ended the stage at its budget, on the
   earlier server (Felix-Ruh/agconflo-issues#23).

.. evd:: A whole run made 214 of its 731 requests on retries, 155 of them shell calls
   :id: EVD_RETRY_LOOKED_AGAIN_ON_A_FIXTURE
   :evd_kind: measurement
   :observed_on: 2026-12-17
   :concerns: WORKFLOW_ISSUE, TOOL_MODEL_SERVER
   :observation: In the run of EVD_LONGEST_CALL_ON_STRATA, 214 of the 731 model requests were asked again after a refused answer and made 155 shell calls; one edit step made 30 such requests with 28 calls.

   Counted in the run's records: a request is a retry where its prompt holds
   the section ``lib/ask.lua`` adds to say the last answer could not be used.
   The plan stage's ``changes`` step gave an item of 547 characters (limit
   400), looked again with 2 calls and gave one of 457, refused again, and
   looked once more. An edit of 1,350 characters, its block after three
   sentences, was refused for its layout; the retry showed its first 600
   characters, the sentences without the block, and the model read the file
   again before it answered.

.. evd:: Asked to say its refused answer again, a step looked at the project in 3 of 22 retries
   :id: EVD_RESTATE_RETRY_ON_STRATA
   :evd_kind: measurement
   :observed_on: 2026-12-17
   :concerns: WORKFLOW_ISSUE, TOOL_MODEL_SERVER
   :observation: Refused answers of EVD_RETRY_LOOKED_AGAIN_ON_A_FIXTURE sent again on Strata: the retry of today looked at the project 8 of 8 times; one asking to say the same again looked 3 of 22 times and gave a usable answer 16 times.

   Each request held the step's first prompt with the shell offered, and
   was sent once per try, its calls counted and not performed. The retry
   asking to say the same again left out the instruction to look, held the
   whole refused answer and the fault with its length measured, and ended
   "Say the same again in the form asked for. It holds what is needed, so do
   not look at the project again." Over two refused lists of the plan
   stage, 16 tries, it looked once in 3 and was refused again in 3; over a
   refused edit, 6 tries, it gave the edit in its layout 6 times, its FIND
   lines standing once in the file each time. The retry of today looked in
   all 5 and all 3. Two refused answers were calls written out as text, 2
   of the run's 110 requests until then (Felix-Ruh/agconflo-issues#40):
   told not to look, the plan step answered from its facts 5 of 5 and the
   edit step looked anyway 3 of 5. The earlier server, probed on
   2026-12-13 with the refused answer of ``EVD_RETRY_LOOKED_AGAIN_ON_ISSUE_2``,
   looked again 3 of 3 under the retry of today and 0 of 13 when asked to
   say the same again (Felix-Ruh/agconflo-issues#23).

.. evd:: Against a stub model the retry held the whole refused answer and asked nothing of the tool
   :id: EVD_RETRY_RESTATE_CHECKED
   :evd_kind: measurement
   :observed_on: 2026-12-17
   :concerns: WORKFLOW_ISSUE
   :observation: Run on lib/ask.lua against a stub model, a tool step's retry was one request holding its whole refused answer and the fault "an item was 650 characters long, longer than 400", without its look sentence or the earlier call.

   One-step workflows through ``agconflo run``, the stub answering each
   request with a scripted reply and keeping its body. A step without
   ``look`` sent its first request byte for byte as the ``lib/ask.lua`` of
   ``main`` at 6cd633f did, and failed after five unusable answers with
   ``no usable answer after 5 tries`` and the last fault; its retry ended
   "It holds what is needed." with nothing of looking. A refused edit of
   more than 600 characters was shown again whole, its block included. The
   same 20 checks run on the ``lib/ask.lua`` of ``main`` failed 10, the
   whole answer among them.

.. evd:: With the retry restating the answer a whole run made 58 of its 517 requests on retries, 6 of them shell calls
   :id: EVD_RESTATING_RETRY_ON_A_FIXTURE
   :evd_kind: measurement
   :observed_on: 2026-12-17
   :concerns: WORKFLOW_ISSUE, TOOL_MODEL_SERVER
   :observation: On the wrap fixture with the retry saying the refused answer again, 58 of 517 model requests were retries and made 6 shell calls, all in one edit step; before, 214 of 731 made 155 (EVD_RETRY_LOOKED_AGAIN_ON_A_FIXTURE).

   Run with ``fixtures/try.sh wrap`` on Strata from bb93648, the work of
   Felix-Ruh/agconflo-issues#23 merged as 039177a, with the ceiling of
   ``DEC_ISSUE_WORKFLOW_CEILING``; counted in its 46 records as
   ``EVD_RETRY_LOOKED_AGAIN_ON_A_FIXTURE`` counts. It ended committed in
   81 min, no step running out of its five tries. The 6 calls came from
   the edit of one test, in 7 requests on retries, which looked at the
   project again although told not to; no other step made more than 3
   requests on retries, nor any call in them. Two runs of a sampled model,
   not a controlled comparison: the retries and the calls on them both
   fell.

.. evd:: Offered a shell the model mostly read, listed and searched, and tried things out in its edits and experiments
   :id: EVD_SHELL_CALLS_COUNTED
   :evd_kind: measurement
   :observed_on: 2026-12-17
   :concerns: WORKFLOW_ISSUE
   :observation: Of the model's 327 shell calls in the run of EVD_RESTATING_RETRY_ON_A_FIXTURE, 211 read a file, 93 listed files, 57 searched, 115 wrote a file and 97 built or tested; 205 were in edits and 110 in check experiments.

   Counted in that run's 46 records from the first line of each call's
   command, a call counting under each kind it held: ``cat``, ``sed``,
   ``nl`` and ``awk`` as reading, ``ls`` and ``find`` as listing, ``rg``
   and ``grep`` as searching, a redirection or ``printf``, ``mkdir``,
   ``cp`` and the like as writing, ``cargo`` and ``rustc`` as building or
   testing. 68 calls used git, 32 of them in the edits fixing a review's
   finding, which are given the whole change as a diff. The understanding
   and planning stages made 12 calls. 121 of the 211 reading calls numbered
   the lines (``cat -n``, ``nl``) or took a part of the file (``sed -n``
   with a range, ``head``, ``tail``).

.. evd:: In the issue workflow's image ubc answered a query of a read-only clone in about half a second with --no-cache
   :id: EVD_UBC_QUERY_WITHOUT_ITS_CACHE
   :evd_kind: measurement
   :observed_on: 2026-12-17
   :concerns: WORKFLOW_ISSUE, TOOL_UBC
   :observation: In the issue workflow's image with the network, ubc query cypher on a read-only clone took 0.95 s and 0.50 s with --no-cache, the container's start included; without it, 0.50 s after a line saying it could not use the project cache.

   Each a ``docker run`` of the image as the person's user with ``HOME`` in
   ``/tmp``, the clone mounted read-only at ``/work/project`` with
   ``tools/ubc`` copied in and its origin set to the GitHub URL
   (``EVD_UBC_NO_GRANT_FOR_A_LOCAL_ORIGIN``), counting the decisions. Each
   answered the same 380. The warning names the cache folder under
   ``docs/.ub_cache`` that a read-only project cannot hold. Without the
   network, the same query on the checkout answered that it needs an active
   licence, as ``EVD_UBC_CACHE_DOES_NOT_TRAVEL`` found.

.. evd:: Offered the graph on Agconflo the understanding stage queried it and still read the graph's documents
   :id: EVD_GRAPH_NODE_ON_AGCONFLO
   :evd_kind: measurement
   :observed_on: 2026-12-17
   :concerns: WORKFLOW_ISSUE, TOOL_UBC, TOOL_MODEL_SERVER
   :observation: Given Felix-Ruh/agconflo-issues#41 and the graph node, the understand stage on Agconflo ran in 6 min with 117 requests; its model put 8 queries to the graph, each answered, and read 109 files, 32 of them under docs/.

   The stage alone, on Strata, composed by ``compose.sh`` with Agconflo's
   ``GRAPH`` and run from a clone with the profile's copied files, origin
   and network, its notes the project's README. Besides the 8 queries and
   109 reads it made 51 searches and 4 lists, and no call was refused. Six
   of the queries came from ``files``, which asked for the project's rules
   and the needs about spending and invoked runs, one from ``tests`` and
   one from ``docs``, which then read the graph's documents as files 32
   times; ``how`` and ``users`` put none. The
   stage exited 0 with a sheet naming the decisions the change touches by
   file and line.

.. evd:: With read, search and list in place of a shell a whole run committed sooner, and its checks took more attempts
   :id: EVD_NARROW_NODES_ON_A_FIXTURE
   :evd_kind: measurement
   :observed_on: 2026-12-17
   :concerns: WORKFLOW_ISSUE, TOOL_MODEL_SERVER
   :observation: On the wrap fixture with read, search and list in place of a shell, a run committed in 71 min with 459 requests and 236 calls, 3 more refused for their arguments; its 16 checks took 31 attempts, 2 settling nothing, where 17 took 17.

   Run with ``fixtures/try.sh wrap`` on Strata from 39fe772, the commit
   giving the looking steps their nodes, and compared with the run of
   ``EVD_RESTATING_RETRY_ON_A_FIXTURE``: 81 min, 517 requests, 327 shell
   calls and none refused, 17 checks each settled by its first attempt. The
   calls were 156 to ``read``, 74 to ``list`` and 6 to ``search``. Of the
   three refused, two left out ``read``'s ``lines`` and one gave it
   ``list``'s ``folder``; each was answered with its fault and its step went
   on. All five fixes were made, where before three of five were and two
   changed nothing; the fixes and their tests took 12 attempts over 10
   edits, where before 13 over 8. 13 tests were added and one left
   unchanged.

   Of the 16 checks, 8 confirmed their suspicion, 6 refuted it and 2
   settled nothing. One experiment wrote a Rust probe as a one-line
   command whose braces did not close, and it failed to compile in each of
   its three attempts, where a step offered the shell could have run it
   first. The other ran, and its three attempts settled nothing as its
   steps read them. Retries rose to 84 of the requests, from 58: those of
   the check's short steps rose with their attempts (``expect`` 28,
   ``shows`` 17, ``observed`` 9, ``experiment`` 9), mostly "not one of the
   words offered", while the edit's fell from 24 to 12. With one fix taken
   out the tests still passed; that fix was to the tests' coverage.

   The composed stages of ``DEC_ISSUE_WORKFLOW_GRAPH_NODE`` were not in
   this run; for a profile naming no graph they are the repository's byte
   for byte. Two runs of a sampled model, not a controlled comparison.

.. evd:: With try offered to the experiment a whole run's checks settled at fewer attempts
   :id: EVD_TRY_NODE_ON_A_FIXTURE
   :evd_kind: measurement
   :observed_on: 2026-12-18
   :concerns: WORKFLOW_ISSUE, TOOL_MODEL_SERVER
   :observation: With try offered to the experiment, a run on the wrap fixture committed in 52 min with 554 requests; its 20 checks took 24 attempts and none settled nothing, where 16 had taken 31 with 2 settling nothing.

   Run with ``fixtures/try.sh wrap`` on Strata from 96f45d0, the commit
   giving the experiment ``try``, with the binary built from b1deb75, and
   compared with the run of ``EVD_NARROW_NODES_ON_A_FIXTURE``: 71 min, 459
   requests and 236 calls. Of this run's 344 calls, 171 were to ``try``,
   110 to ``read``, 51 to ``list`` and 12 to ``search``, and one was refused
   for its arguments. Every one of the 26 runs of the check stage - the
   reproduction, 20 reviews and 5 rechecks - called ``try``, up to 23
   times.

   Of the 20 reviews, 9 confirmed their suspicion and 11 refuted it; 17
   settled at their first attempt, 2 at their second and 1 at its third.
   The reproduction and the 5 rechecks each settled at their first. Retries
   were 76 of the requests, from 84: ``expect`` 21 (28 before), ``shows`` 9
   (17), ``observed`` 6 (9), ``experiment`` 10 (9) and the edits' 15 (12).
   All five fixes were made, and the fixes and their tests took 13
   attempts over 10 edits, where before 12 over 10; 13 tests were added
   and one left unchanged. Of the six changes to the code taken out again,
   one made the checks fail, one fix did not, and four could not be taken
   out alone.

   This run's review found 20 suspicions where the other found 16. Two runs
   of a sampled model, not a controlled comparison.

.. evd:: ubc writes no need
   :id: EVD_UBC_WRITES_NO_NEED
   :evd_kind: measurement
   :observed_on: 2026-12-18
   :concerns: TOOL_UBC
   :observation: ubc 0.35.0 writes no need: its Cypher is read-only, none of its subcommands edits a document, and the six tools of its MCP server all read.

   Read from ``ubc --help``, ``ubc query --help``, ``ubc agent --help`` and
   ``ubc serve --help``, and from the tool list ``ubc serve mcp`` gave over
   standard input: ``fetch_doc_page``, ``get_graph_schema``,
   ``query_cypher``, ``resolve_reference``, ``search_docs`` and
   ``search_references``. ``ubc agent audit`` gives a need's file and line
   range, which an edit made by other means could start from.

.. evd:: The issue workflow's tool image has Perl and no Python
   :id: EVD_ISSUE_IMAGE_HAS_PERL_NOT_PYTHON
   :evd_kind: measurement
   :observed_on: 2026-12-18
   :concerns: WORKFLOW_ISSUE
   :observation: The issue workflow's tool image has Perl 5.40.1 on its path and neither python3 nor lua.

   Asked with ``command -v python3 perl lua`` and ``perl -v`` in a container
   of the image ``prepare.sh`` built, the one ``.local`` names for this
   machine's Docker daemon.

.. evd:: A graph's folder is left out by its normalised path, and its namesakes are not
   :id: EVD_GRAPH_FOLDER_LEFT_OUT_BY_PATH
   :evd_kind: measurement
   :observed_on: 2026-12-18
   :concerns: WORKFLOW_ISSUE
   :observation: In the tool image realpath -m made docs/a.rst of ./docs/a.rst, src/../docs/a.rst and a symlink to it; rg -g '!/docs/**' and git ls-files ':(exclude)docs' left out docs and kept docsx.

   A git repository holding ``docs/a.rst``, ``docs/src.rst``,
   ``docsx/a.rst``, ``src/x.rs`` and ``link.rst`` linking to
   ``docs/a.rst``, each holding one word, run in a container of the tool
   image as the workflow's tools run. ``rg`` searching ``.`` found the word
   in ``docsx/a.rst`` and ``src/x.rs`` only, the symlink skipped as ``rg``
   skips one by default; ``git ls-files -co --exclude-standard -- .
   ':(exclude)docs'`` listed ``docsx/a.rst``, ``link.rst`` and ``src/x.rs``.
   ``../x`` stayed ``../x``.

.. evd:: Agconflo's graph checks take under a second
   :id: EVD_GRAPH_CHECKS_TIMED
   :evd_kind: measurement
   :observed_on: 2026-12-18
   :concerns: TOOL_UBC
   :observation: On Agconflo's graph, ubc check --deny warning took 0.04 s, ubc format --check of the whole project 0.34 s and the three Cypher gates 0.29 s.

   Timed with ``/usr/bin/time`` on this machine, ubc's cache warm. In a tool
   container ubc also fetches its licence over the network
   (``EVD_UBC_CACHE_DOES_NOT_TRAVEL``). ubc's cache, ``docs/.ub_cache/``,
   is ignored by git, so a check run in a run's clone adds nothing to its
   diff.

.. evd:: With the graph's documents refused the understanding stage asked the graph and named no need
   :id: EVD_GRAPH_FILES_REFUSED_ON_AGCONFLO
   :evd_kind: measurement
   :observed_on: 2026-12-18
   :concerns: WORKFLOW_ISSUE, TOOL_MODEL_SERVER
   :observation: Refused the graph's documents, the understand stage on Agconflo aimed 3 calls at them, all refused, where 32 reads went through before, and put 23 queries to the graph, not 8; its sheet then named no need.

   The run of ``EVD_GRAPH_NODE_ON_AGCONFLO`` again, from 18ba84f composed
   with Agconflo's ``GRAPH_FILES``: the stage alone on Strata, given
   Felix-Ruh/agconflo-issues#41 and the README, in a clone with the
   profile's copied files, origin and network. It took 461 s and 154
   requests where that took 6 min and 117, with 140 reads, 57 searches and
   4 lists. Two reads and one search were aimed at ``docs`` and refused with
   the pointer to ``graph``.

   19 of the 23 queries came from ``docs``, the step naming what describes
   the behaviour, and the others from ``files`` (2), ``how`` and ``tests``.
   Its answer named 8 doc comments in the code and no need: each item was to
   start with ``path:line``, which a need read through the graph has none
   of.

.. evd:: Allowed a need's id, the understanding stage named the needs it found through the graph
   :id: EVD_DOCS_NAME_NEEDS_ON_AGCONFLO
   :evd_kind: measurement
   :observed_on: 2026-12-18
   :concerns: WORKFLOW_ISSUE, TOOL_MODEL_SERVER
   :observation: Allowed to name a need by its id, the understand stage on Agconflo named 5 needs and 3 doc comments as describing the behaviour, put 30 queries to the graph and aimed no call at its documents.

   The run of ``EVD_GRAPH_FILES_REFUSED_ON_AGCONFLO`` again, from 0e9a6f2,
   whose ``docs`` step may name a need by its id where ``graph`` is offered:
   531 s and 119 requests, with 128 reads, 38 searches and 4 lists. Of the
   30 queries ``docs`` put 17, ``tests`` 8, ``files`` 4 and ``users`` 1. The
   needs named were a component requirement on what a resumed run counts,
   the architecture of bounding calls by cost, the decision that a call cut
   at its ceiling fails, a component requirement counting such a call, and
   the usage of the model mapping's ``spend``.

.. evd:: Three changes to Agconflo's graph were made through the need nodes, each at its first attempt
   :id: EVD_NEED_NODES_ON_AGCONFLO
   :evd_kind: measurement
   :observed_on: 2026-12-18
   :concerns: WORKFLOW_ISSUE, TOOL_MODEL_SERVER
   :observation: Three edit-stage runs on Agconflo reworded a statement, recorded a decision and linked an evidence through need nodes, each at its first attempt in 13 to 47 s; all 6 calls aimed at the documents were refused.

   The edit stage alone on Strata, from 18ba84f composed with Agconflo's
   keys, in a clone with the profile's copied files, origin and network,
   each change committed before the next as ``run.sh`` commits them. Its
   check was ``GRAPH_CHECK`` alone, the build left out. Each answered
   ``NONE``.

   - **A feature requirement's statement reworded** as asked: 8 requests,
     one ``need_set``, 2 graph queries; a read, a search and a list aimed at
     ``docs``, each refused.
   - **A decision inserted** after a named one, with its status, date, pull
     request, evidence and concern, and a body of two sentences: 25
     requests, one ``need_insert``, 4 ``need_set``, 3 ``need_link``, 20
     graph queries; a read and a list aimed at ``docs``, refused.
   - **An evidence linked** to an existing decision: 17 requests, one
     ``need_link``, 8 graph queries; a list aimed at ``docs``, refused.

   Afterwards ``ubc check`` found no error and the Cypher gates passed, but
   ``scripts/change-records.sh`` refused the reworded requirement, which no
   change record named: the commit hook would have refused it, and the
   graph check the nodes answered with did not run that script.

.. evd:: A fixture run's planned negative test failed on the code before the change
   :id: EVD_TEST_KINDS_ON_A_FIXTURE
   :evd_kind: measurement
   :observed_on: 2026-12-18
   :concerns: WORKFLOW_ISSUE
   :observation: Of the three negative tests a wrap fixture run planned, one failed on the code before the change, a catching test the run never ran there; none of its nine planned tests fed an empty text or a width of 0.

   The run of ``EVD_TRY_NODE_ON_A_FIXTURE``: its plan named three positive,
   three catching and three negative tests. Its final tests were run, in the
   tool image, against ``wrap`` as it stood at the fixture's base: 8 of the
   17 failed. Of the negative ones, meant to pass before the change as after
   it, ``two_words_that_overflow_only_with_the_space_are_broken`` failed,
   asserting the very case the change put right; the other two passed. The
   three catching tests failed there, as they should, but the run had shown
   none of them failing, nor any negative one passing. The planned tests were
   all cases of ordinary text, none an input the function takes apart from
   it.

.. evd:: A fixture run's confirmed defects past the cap and older than its change stayed in its folder
   :id: EVD_FINDINGS_LEFT_IN_THE_RUN_FOLDER
   :evd_kind: measurement
   :observed_on: 2026-12-18
   :concerns: WORKFLOW_ISSUE
   :observation: Run 43 confirmed 9 items of its review and put right 5, the cap; a sixth confirmed defect stayed in review.txt only, and a defect older than its change, byte widths, was put right inside the change.

   The run of ``EVD_TRY_NODE_ON_A_FIXTURE``, read from its folder. The sixth
   confirmed defect: three of the new tests still pass with the ``+ 1``
   deleted. The byte widths: the old code measured ``line.len()`` as well,
   and ``fix-3`` changed the condition to ``chars().count()`` inside the
   change. Nothing of the run reached the issue tracker; the understanding's
   and the reproduction's notes beyond the task stayed in its report.

.. evd:: The plan stage on Agconflo named the requirements its edits change and why
   :id: EVD_PLAN_NAMES_REQUIREMENTS_ON_AGCONFLO
   :evd_kind: measurement
   :observed_on: 2026-12-18
   :concerns: WORKFLOW_ISSUE, TOOL_MODEL_SERVER
   :observation: Composed with impact, the plan stage on Agconflo named a component requirement wrong against its parent and a decision changed for neither reason, after 10 graph queries and 6 impact runs; a whole run would stop with status 7.

   The plan stage alone on Strata, from fa34706 composed with all of
   Agconflo's keys, ``IMPACT`` among them, on the task and the facts of
   ``EVD_DOCS_NAME_NEEDS_ON_AGCONFLO``, nothing shown by an experiment:
   1537 s and 188 requests, with 149 reads, 66 searches, 14 graph queries
   and 8 impact runs; one search aimed at the documents was refused. Its
   requirements step took 13 requests and 315 s of the model's time, with
   10 of the queries and 6 of the impact runs, and answered:

   - ``CREQ_RUNNER_COUNTS_RECORDED_SPEND``: ``WRONG``, its clause that the
     exchanges of invoked runs are not counted being false against its
     parent ``FEAT_PRICED_CALLS_BOUNDED``, whose budget covers the whole
     tree;
   - ``DEC_CEILING_REACHED_FAILS``: ``NEITHER``, the planned edits
     contradicting its clause that a call cut at its ceiling is not counted
     again, with no parent it derives from.

   The second ends a whole run with status 7, the maintainer's to decide:
   the question the issue leaves open, whether a failed call's cost is
   recorded with the failure. The step counted a decision among the
   requirements, which the project changes by a decision superseding it,
   approved by the maintainer as well.

.. evd:: A decision inserted through the need nodes failed the graph check for want of a pull request
   :id: EVD_RUN_DECISION_NEEDS_A_PULL_REQUEST
   :evd_kind: measurement
   :observed_on: 2026-12-18
   :concerns: WORKFLOW_ISSUE
   :observation: A decision inserted through workflow-edit with a statement and a status, as a run's need nodes insert one, failed ubc check on Agconflo: no decided_in link, which no run can give without a pull request.

   In the tool image, on a clone of 192b70d with the change records' script
   of 6fece47, and its origin and network as a run has them:
   ``workflow-edit insert``, then ``set`` of the statement and
   of ``dec_status`` to ``proposed``. ``GRAPH_CHECK`` then failed with two
   errors: ``Too few valid links of type 'decided_in' (0 < 1)`` by rule [82],
   and the missing ``decided_on``, which a run can set.

.. evd:: A pull request's need holding a plan's raw text passed the graph's checks
   :id: EVD_PLAN_TEXT_STANDS_IN_A_NEED
   :evd_kind: measurement
   :observed_on: 2026-12-18
   :concerns: WORKFLOW_ISSUE
   :observation: A pull request need whose body held a plan sheet with backticks, a lone asterisk and a backslash passed ubc check on Agconflo, as a literal block and as plain lines; the CI builds no Sphinx.

   In the tool image on the same clone, a ``pull_request`` need inserted
   and filled through ``workflow-edit``, once with the sheet under ``::``
   and once as it stands: ``GRAPH_CHECK`` passed both. The CI's ``docs`` job
   runs ``ubc check``, ``ubc format``, the self-test and the Cypher gates,
   and no Sphinx build that would warn of inline markup.

.. evd:: Only main requires signed commits on Agconflo's repository
   :id: EVD_ONLY_MAIN_REQUIRES_SIGNATURES
   :evd_kind: measurement
   :observed_on: 2026-12-18
   :concerns: WORKFLOW_ISSUE
   :observation: GitHub's branch protection of main requires signed commits and the rust and docs checks; the repository has no ruleset, so an unsigned commit can be pushed to any other branch.

   Read through ``gh api``: ``branches/main/protection`` with
   ``required_signatures`` enabled and the checks ``rust`` and ``docs``;
   ``rulesets`` empty; ``delete_branch_on_merge`` false. The squash merges
   on main are committed by GitHub and verified (152538c, read the same
   way). That a pull request holding unsigned commits could therefore be
   merged was wrong: ``EVD_UNSIGNED_COMMITS_BLOCK_THE_MERGE``.

.. evd:: Main refused to merge a pull request holding unsigned commits
   :id: EVD_UNSIGNED_COMMITS_BLOCK_THE_MERGE
   :evd_kind: measurement
   :observed_on: 2026-12-18
   :concerns: WORKFLOW_ISSUE, TOOL_GIT
   :observation: Pull request 137, its six commits unsigned and its checks passed, was BLOCKED: the base branch policy prohibits the merge; re-signed by rebase with its trees unchanged, it was CLEAN and merged.

   Its commits were made in a clone whose git config held no signing key,
   ``commit.gpgsign`` being set in the main checkout's own config alone.
   ``gh pr merge --squash`` answered "the base branch policy prohibits the
   merge" while ``rust`` and ``docs`` had passed; ``mergeStateStatus`` read
   ``BLOCKED``. After ``git rebase --force-rebase --gpg-sign`` onto the same
   base, each commit read verified, the CI passed again, the state read
   ``CLEAN`` and the merge went through as 7eba364. ``main``'s required
   signatures hold for every commit of a pull request, a squash merge too.

.. evd:: Commits from two clones were published under another address
   :id: EVD_CLONES_COMMITTED_UNDER_ANOTHER_ADDRESS
   :evd_kind: measurement
   :observed_on: 2026-12-22
   :concerns: TOOL_GIT
   :observation: Seven commits of two pull requests, made in clones that held no identity of their own, were pushed unsigned and under the address the machine's general git configuration has, which no commit on main carries.

   Nothing said so: the commit hook passed, and so did the CI. It showed when
   ``main`` refused the first of the two for its missing signatures. Written
   anew with the checkout's identity and signing, their trees unchanged, all
   seven read verified. What was pushed before stays reachable on GitHub by
   its hash.

.. evd:: A whole run on issue 41 opened its pull request and stopped for the maintainer after its plan
   :id: EVD_WHOLE_RUN_ON_ISSUE_41
   :evd_kind: measurement
   :observed_on: 2026-12-18
   :concerns: WORKFLOW_ISSUE
   :observation: run.sh --issue 41 on Agconflo: understanding 360 s, reproduction 1552 s and confirmed, decide CHANGE, draft pull request 138 opened, the plan pushed in its need, then status 7 after 2822 s on reasons written in lower case.

   Started at 13:39 with ``run.sh`` of 25e5e52 on the base 152538c, before
   the workflow's app was wired: its two commits, 9b25f9b opening the
   branch and 89d3390 holding the plan in ``PR_138``'s need, are unsigned
   and were pushed with the maintainer's login, and the pull request is the
   maintainer's.
   ``decide`` took 7 s and the plan stage 846 s. The plan named three
   requirements its edits change, each ending "wrong against its parent",
   which ``run.sh``'s case-sensitive check read as no reason
   (Felix-Ruh/agconflo-issues#48); so the run stopped with status 7 and its
   comment on the draft asked the maintainer. Its plan commit failed the
   ``docs`` check (``EVD_PLAN_NEED_FAILED_THE_FORMAT_CHECK``). A first run
   that day ended in its reproduction stage on a dropped model connection
   (Felix-Ruh/agconflo-issues#47).

.. evd:: The plan's need as the profile wrote it failed the format check
   :id: EVD_PLAN_NEED_FAILED_THE_FORMAT_CHECK
   :evd_kind: measurement
   :observed_on: 2026-12-18
   :concerns: WORKFLOW_ISSUE
   :observation: 89d3390, the plan's commit of the run on issue 41, failed the docs check: ubc format would reformat docs/pull-requests.rst, whose literal block holding the plan was indented four spaces where it writes two.

   On the same base in the tool image, ``PULL_REQUEST_NEED`` with that
   run's plan left one file to reformat; with the block indented two
   spaces, ``ubc format --check`` and ``ubc check`` passed, after the
   retitling call too. A tab in a plan drew ``ubc check``'s warning "At
   least one tab character in line" and a reformat, both gone with the
   tabs expanded first. ``ubc format`` cannot run in the command's
   container instead: with no network it answered "Not determined to be an
   open source project". ``GRAPH_CHECK``, which the edit stages run,
   formats the documents before checking them, so only the need's commit
   was pushed unformatted.

.. evd:: A commit the workflow's app makes through GitHub's API reads verified
   :id: EVD_APP_COMMIT_THROUGH_THE_API_VERIFIED
   :evd_kind: measurement
   :observed_on: 2026-12-18
   :concerns: WORKFLOW_ISSUE, TOOL_GH
   :observation: A commit made through the REST git data API with the app's installation token and no author given read verified, its author agconflo-workflow[bot], its committer GitHub, an executable file's mode kept.

   With a token from the app's key: a blob, whose sha was the one ``git
   hash-object`` gives, a tree on ``main``'s holding it as ``100755``, a
   commit on ``main`` (cf15a39), and the branch ``workflow/app-test`` made
   at it. GitHub's answer read ``verified`` true, reason ``valid``. Making
   the branch again was refused with 422, "Reference already exists";
   moving it from a second commit back to the first with ``force`` false
   was refused with 422, "Update is not a fast forward". The repository read
   as the app gives every ``permissions`` field false, so whether the app
   may write shows only on writing. GraphQL's ``createCommitOnBranch`` takes
   its files as ``FileAddition``, which has ``path`` and ``contents`` and
   no mode. A JWT of the app expiring 700 s ahead was refused as "too far in
   the future", one expiring 540 s ahead taken. The branch was deleted.

.. evd:: The workflow's app opens, comments on, edits and readies a pull request
   :id: EVD_APP_ACTS_ON_ITS_PULL_REQUEST
   :evd_kind: measurement
   :observed_on: 2026-12-18
   :concerns: WORKFLOW_ISSUE, TOOL_GH
   :observation: With an installation token of the app as GH_TOKEN, gh opened a draft pull request, found it by its body, commented on, edited and readied it, and read an issue; the pull request's author read app/agconflo-workflow.

   Pull request 139, from ``workflow/app-test``: ``gh pr create --draft``,
   ``gh pr list`` with ``run.sh``'s filter on a line of the body, ``gh pr
   comment``, ``gh pr edit`` with a title and a body file and ``gh pr
   ready`` all answered, and ``gh issue view`` read
   Felix-Ruh/agconflo-issues#45. The CI ran on the app's commits: ``docs``
   had passed and ``rust`` was running when the pull request read
   ``BLOCKED``. The run was cancelled and the pull request closed unmerged.

.. evd:: A run pushes its three commits as the workflow's app, each verified
   :id: EVD_RUN_PUSHES_AS_THE_APP
   :evd_kind: measurement
   :observed_on: 2026-12-18
   :concerns: WORKFLOW_ISSUE, TOOL_GH
   :observation: run.sh on issue 9999 against Felix-Ruh/agconflo as the app, its stages stand-ins, in a run of 24 s: three commits, each verified and the app's, GitHub's tree the clone's, its pull request edited and readied.

   ``run.sh`` of #45's branch, ``--base`` ``main`` (7eba364), with a
   stand-in ``agconflo`` answering the stages, an edit adding an executable
   file and deleting ``workflows/issue/models.toml``, and Agconflo's
   ``PULL_REQUEST_NEED`` recording the pull request's need. Pull request
   141 read ready and the app's; its commits 4f5b149, f7f3ed3 and 0c3f943
   read ``valid``; the file was ``100755`` and ``models.toml`` gone. A
   first try, pull request 140, whose edit failed, ended with status 5 and
   the app's comment on its draft. Both were closed unmerged and the branch
   deleted.

.. evd:: A model call that started the stopped local model failed 31 s in
   :id: EVD_MODEL_CALL_FAILED_DURING_A_START
   :evd_kind: measurement
   :observed_on: 2026-12-18
   :concerns: WORKFLOW_ISSUE
   :observation: In the first run on issue 41, the call made at 13:37:29 started the local model, stopped after ten idle minutes, and failed at 13:38:00 with "error sending request"; the model answered from 13:38:21, its load having taken 45 s.

   Read from the run's files and the user journal. The experiment before
   the call had hung until its step's limit, and the record was last
   written at 13:37:29. ``strata-qwen4-proxy.socket`` holds
   ``127.0.0.1:9932``; its proxy service waits for ``strata-qwen4.service``,
   of ``Type=notify`` with 15 minutes to start, which logged "Starting" at
   13:37:29 and "Started" at 13:38:21. The stage failed with status 5 after
   2140 s (Felix-Ruh/agconflo-issues#47). What cut the call is not in either
   log (``EVD_MODEL_FAILURE_WITHOUT_ITS_CAUSE``).

.. evd:: Sent to the stopped local model, a request is answered once it has started
   :id: EVD_COLD_START_ANSWERED
   :evd_kind: measurement
   :observed_on: 2026-12-18
   :concerns: WORKFLOW_ISSUE
   :observation: Sent to the stopped local model, a request by curl was answered after 35.4 s, and the run on issue 41's decide stage through the engine finished in 41 s, the model starting in 34 s; again warm, 5 s.

   ``curl`` at 15:00 with a one-token request, and ``agconflo run`` of the
   stage's composed manifest at 15:10:37, while ``strata-qwen4.service``
   was still stopping after its idle time; it started again at 15:10:38 and
   reported started at 15:11:12. Neither request failed, so the start of a
   stopped model alone does not fail a call.

.. evd:: Sent to the stopped local model at 1048576 tokens, a call by agconflo is answered once it has started
   :id: EVD_COLD_START_ANSWERED_AT_NATIVE_CONTEXT
   :evd_kind: measurement
   :observed_on: 2026-12-20
   :concerns: WORKFLOW_ISSUE
   :observation: One step asking the role worker through the issue workflow's own mapping at 1048576 tokens, run by agconflo with the model stopped, ended with status 0 after 34.5 s, its call taking 34,440 ms, 32 tokens in and 24 out.

   A workflow of one ``ask`` step, written outside the repository, run by
   ``agconflo run`` with ``--models workflows/issue/models.toml`` at 15:50:52,
   ``agconflo check`` having found nothing that would refuse it first.
   ``strata-qwen4.service`` logged "Starting" at 15:50:52 and "Started" at
   15:51:26, its engine at ``--max-context 1048576``. The start took 34 s,
   where the starts measured for ``EVD_STRATA_WHOLE_CONTEXT_MEASURED`` took
   62 to 140 s; what makes the difference was not measured.

.. evd:: A connection refused, closed or dropped fails a model call with the same words
   :id: EVD_MODEL_FAILURE_WITHOUT_ITS_CAUSE
   :evd_kind: measurement
   :observed_on: 2026-12-18
   :concerns: WORKFLOW_ISSUE
   :observation: A model call to no server, to one closing each connection at once and to one closing it after reading the request each failed within a second with "error sending request for url", the cause not given.

   One step of ``lib/ask.lua`` run by ``agconflo`` against a models file
   naming ``127.0.0.1:9762``: nothing listening there, then a server
   closing each connection on accepting it, then one closing it after
   reading the request. Each failed with the same message, ending "Cause:
   Reqwest error: error sending request for url
   (http://127.0.0.1:9762/v1/chat/completions)", so the failure of
   ``EVD_MODEL_CALL_FAILED_DURING_A_START`` cannot be told from any of them.

.. evd:: The stages run from their own documents sent the same requests as from compose.sh's copy
   :id: EVD_STAGES_UNCHANGED_WITHOUT_COMPOSE
   :evd_kind: measurement
   :observed_on: 2026-12-18
   :concerns: WORKFLOW_ISSUE
   :observation: Against a stand-in model, the understanding stage sent the same bytes from compose.sh's copy as from its own documents under settings, on wrap and on Agconflo; its first step with tools offered graph on Agconflo alone.

   Both runs used ``run.sh`` with ``--models`` naming a stand-in endpoint
   that answered the stage's first two steps and stopped the run at the
   third, the first offering tools; ``main`` at 4911e56 against PR_147's
   stages, the same ``agconflo`` binary. The three request bodies of each
   pair compared equal with ``cmp``. The stand-in then called the tools
   through the engine: on Agconflo ``graph`` answered its query, ``read``
   of ``./docs/index.rst`` was refused naming the graph, and ``search`` of
   ``.`` left ``docs`` out and said so; on ``wrap`` ``graph`` was refused
   as not offered and nothing was left out. Run directly, the edit stage's
   ``need_insert`` inserted a decision and ran the graph's check, which
   refused it unfilled, ``need_delete`` took it out under the guard of
   ``GRAPH_KEPT`` and ``GRAPH_STATUS``, and ``impact`` answered.

.. evd:: The issue workflow's edit form splits a heading's underline
   :id: EVD_EDIT_SEPARATOR_IN_A_HEADING
   :evd_kind: measurement
   :observed_on: 2026-12-21
   :observation: Given an edit finding "Title" underlined by ten equals signs, the issue workflow's form ended the text to find after three of them and put the other seven at the start of the replacement.

   ``forms.edit.read`` of ``workflows/issue/lib/ask.lua`` at dc8165b, run by
   itself under Lua 5.4. Its pattern takes the first seven equals signs
   before a line end for the mark between the two texts, wherever in a line
   they stand. The edit is then refused, since the text it is left to find
   is not in the file as it stands, or it leaves a broken heading. No run is
   known to have met it.
