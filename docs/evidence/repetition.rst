========================================
Evidence about pairing a pass's contexts
========================================

Measurements behind how a repeated node is given its contexts, taken on
2026-10-04 before anything was decided for it. The first two ran the engine as
it stood at ``00fc67b``, through a throwaway test driving a run by hand, each
activation producing a fresh context labelled with what it was given. The third
ran a model of the decision being weighed, in Python, over the wiring of the
first development workflow written for Agconflo, at ``52b4088``. Nothing of
any of them was kept but what is written here.

The fourth was taken live once that decision was built. The two after it were
taken the same day at ``6d84dcf``, before deciding where a loop's first context
comes from: one ran the ``agconflo`` command over the fourth's workflow, the
other read every first context the repository and the first development
workflow give. The seventh was taken live once that was decided and built, at
``84676b1``. The three after it were taken on 2026-12-17, before and after a
step's failure was made the result of its pass. The last, taken on 2026-12-20,
is of an instance naming another it comes after.

.. evd:: A join after a branch some passes skip is given contexts of two passes
   :id: EVD_PASSES_MISPAIRED_ACROSS_A_BRANCH
   :evd_kind: measurement
   :observed_on: 2026-10-04
   :observation: A node joining a node run on every pass with one a router sent the draft to on its second pass only was given the first pass's context beside the second pass's, with no fault or warning.

   The workflow: a drafter ``d`` reading a brief and what a router ``r`` sends
   back, the run giving it an empty first; ``x`` and ``r`` both reading the
   draft; ``y`` taking the draft through ``r``; and ``j`` joining ``x`` and
   ``y``. The router named ``d`` on its first pass, ``d`` and ``y`` on its
   second, and nothing on its third. As run::

     activate x pass 1: inputs [draft=D1] -> X1(draft=D1)
     activate r pass 1: inputs [draft=D1] -> R1(draft=D1)
        r routes to ["d"]
     activate x pass 2: inputs [draft=D2] -> X2(draft=D2)
     activate r pass 2: inputs [draft=D2] -> R2(draft=D2)
        r routes to ["d", "y"]
     activate y pass 1: inputs [draft=D2] -> Y1(draft=D2)
     activate j pass 1: inputs [x=X1(draft=D1), y=Y1(draft=D2)]

   Each edge into ``j`` held its contexts in the order walked, and ``j`` took
   the first of each: one walked on every pass, the other on one pass of
   three, so the first of each came from different passes. The run then ended
   quiescent, as the workflow's designated instance never ran.

.. evd:: A standing output that is made again reaches its readers by the order of the instances
   :id: EVD_STANDING_BY_INSTANCE_ORDER
   :evd_kind: measurement
   :observed_on: 2026-10-04
   :observation: A standing summary made again on every pass of a review loop reached a node reading it beside the draft as each pass's own when written before that node, and as the first pass's on every pass when written after it.

   The workflow: the same drafter and router, the router sending the draft
   back twice; ``s``, of a node type declared ``standing = true``, summarising
   each draft; and ``j`` reading the draft and the summary. Run twice, the
   definitions differing in nothing but the order ``s`` and ``j`` are
   written in::

     s before j: b[] d[B1,arg] r[D1] d[B1,R1] r[D2] d[B1,R2] r[D3]
                 s[D1] s[D2] s[D3] j[D1,S(D1)] j[D2,S(D2)] j[D3,S(D3)]
     j before s: b[] d[B1,arg] r[D1] d[B1,R1] r[D2] d[B1,R2] r[D3]
                 s[D1] j[D1,S(D1)] j[D2,S(D1)] j[D3,S(D1)] s[D2] s[D3]

   Each activation is written as its instance and what it was given. A
   standing output serves the latest context its node has made, and which is
   latest when ``j`` runs is decided by which of the two the scheduler offers
   first, which is the first in the definition's order: written first, ``j``
   ran all three passes before ``s`` had summarised the second draft. Two documents
   meaning the same workflow give two answers, as ``EVD_RUN_OPTIONAL_BY_ORDER``
   found of optional parameters.

.. evd:: The first development workflow pairs pass by pass once its router's branches are known
   :id: EVD_RECORD_GOALS_NEEDS_BRANCHES
   :evd_kind: prototype
   :observed_on: 2026-10-04
   :observation: Over record-goals' 55 instances, a model of pairing by clocks accepted the wiring with its router's two branches as its script names them, and refused it with each instance the router names taken as a branch of its own.

   ``workflows/record-goals`` at ``52b4088`` has one router, ``judge``, whose
   script names ``head`` and ``judge`` together to go round again and
   ``cmd_fin``, ``describe`` and ``approval`` together to finish, and the run
   gives ``head.state`` and ``judge.previous`` their first contexts. With
   those two branches the model put 29 instances on the loop's passes, 9 on
   the finishing branch's and 17 on the run's one pass, every node's inputs
   on one of them. With one branch per instance named, it refused ``judge``,
   whose inputs came on the passes of three branches no one of which holds
   the others. The same model accepted the review loop of
   ``TEST_SCRIPTED_REVIEW_LOOP``, put ``j`` of
   ``EVD_PASSES_MISPAIRED_ACROSS_A_BRANCH`` on the branch's passes with
   ``x`` read from the same pass, put ``s`` and ``j`` of
   ``EVD_STANDING_BY_INSTANCE_ORDER`` on the loop's passes with no order
   between them, and refused a node joining two branches of one router.

.. evd:: A review loop runs live, each pass given its own, and the last node the review of the last pass
   :id: EVD_REVIEW_LOOP_LIVE
   :evd_kind: measurement
   :observed_on: 2026-10-04
   :observation: Against qwen3.8-27b-ridge on LM Studio, a review loop with declared branches revised once and ended in 19 s, every activation given its own pass's contexts and the node after the loop the review of the pass it ended on.

   Taken after #72 merged, with the ``agconflo`` binary built at ``f878ace``
   for debugging, in a scratch directory, the model mapping sending the role
   ``drafting`` to ``openai::qwen3.8-27b-ridge`` at LM Studio's endpoint with
   its key in ``LM_API_TOKEN``, read from the repository's ``.env``, and every
   ``*_API_KEY`` variable removed from the process's environment.

   The workflow: a brief; a drafter asking the model for one sentence,
   reading the brief, the draft the router sends back and the router's
   verdict, the run giving it an empty first of each; a reviewer asking the
   model to approve only a sentence naming a sound, a colour and a smell; a
   router declaring ``branches = { again = ["drafter"], done = ["finisher"] }``
   and sending the draft on when the review approves it; a finisher; and a
   last node joining the finisher and the reviewer, on the passes of
   ``done`` reading the reviewer from every pass of the loop. Each activation
   in the record, written as what made each input::

     drafter#0  given brief#0, empty, empty
     reviewer#0 given drafter#0
     router#0   given drafter#0, reviewer#0   route ["drafter"]
     drafter#1  given brief#0, drafter#0, router#0
     reviewer#1 given drafter#1
     router#1   given drafter#1, reviewer#1   route ["finisher"]
     finisher#0 given drafter#1
     final#0    given finisher#0, reviewer#1

   The last node was given ``reviewer#1``, of the pass the loop ended on;
   counted per edge, it would have been ``reviewer#0``, the first its edge
   held. Two runs before it: with the reviewer approving freely, the first
   draft was approved and the run ended in one pass in 11 s; with the
   drafter not yet wired to the verdict, nothing it wrote was approved and
   the budget of 20 stopped the run at the drafter's seventh pass, after six
   of the router's, each drafter, reviewer and router given its own pass's
   contexts and every drafter the one brief.

   Given the first ``previous`` and not the first ``feedback``, the run was
   refused before any model was called, exit status 4, no record file
   written, the drafter's two inputs from the router coming on different
   passes. The message said only "the workflow carries 1 node whose inputs
   cannot be paired": every refusal a run starts with is printed as a count
   by ``agconflo run``, which names neither the node nor its inputs.

.. evd:: A check passes a loop that its runs leave stuck or refuse
   :id: EVD_LOOP_FIRST_CONTEXT_UNCHECKED
   :evd_kind: measurement
   :observed_on: 2026-10-04
   :observation: agconflo check reported nothing that would refuse the review loop, while a run given no first context ran one node and ended with no node able to go on, and a run given one of its two was refused.

   The workflow of ``EVD_REVIEW_LOOP_LIVE``, with the ``agconflo`` binary
   built at ``6d84dcf`` and its model mapping read as for that run. Its
   drafter takes ``previous`` and ``feedback`` from the router, and the run is
   what gave each its first context. Three commands, as printed::

     agconflo check  -> agconflo: nothing found that would refuse a run   (exit 0)
     agconflo run --arg brief input "a lighthouse"
                     -> agconflo: no node can make further progress; nothing
                        came from drafter, reviewer, router, finisher, final  (exit 7)
     agconflo run --arg brief input "a lighthouse" --arg drafter previous ""
                     -> agconflo: refused: the workflow carries 1 node whose
                        inputs cannot be paired: the inputs of 'drafter' ...  (exit 4)

   The second run's record holds one activation, ``brief``'s: a part of the
   workflow ran before the run found it could not go on. A check cannot know
   which parameters a run will give a first context to, so the loop's passes,
   and whether its nodes share one, are left to each run.

.. evd:: Every first context a loop is given is the same text on every run
   :id: EVD_FIRST_CONTEXTS_ARE_CONSTANT
   :evd_kind: measurement
   :observed_on: 2026-10-04
   :observation: Of the four first contexts the live review loop and the first development workflow give a loop, all four are a fixed text, two of them empty and two of four lines, and none varies from one run to the next.

   Read at ``6d84dcf`` and, for the development workflow, at ``52b4088`` on
   its open branch. The live review loop gives its drafter an empty
   ``previous`` and ``feedback``, and the repository's tests give a fixed
   placeholder text or an empty one. The development
   workflow keeps one file per first context, ``arguments/head.state.txt``
   holding ``goal 1``, ``pass 1``, ``stage no`` and ``feedback:``, and
   ``arguments/judge.previous.txt`` holding ``start``, ``notes:``, an empty
   line and ``feedback:``; its ``run.sh`` hands every file there to every run
   as an argument. What the run gives the loop is part of the workflow, kept
   beside it, and nothing about it is the caller's.

.. evd:: A review loop whose first contexts its workflow declares runs live, and a check finds one that declares none
   :id: EVD_FIRST_CONTEXT_LIVE
   :evd_kind: measurement
   :observed_on: 2026-10-04
   :observation: Against qwen3.8-27b-ridge on LM Studio, the review loop declaring its drafter's two first contexts revised three times and completed in 56 s, while agconflo check named the cycle of the same loop declaring one of the two or none.

   The workflow of ``EVD_REVIEW_LOOP_LIVE``, with the ``agconflo`` binary
   built at ``84676b1`` for debugging and the model mapping, key and
   environment as for that run. The drafter's two bindings from the router
   now declare their first contexts::

     previous = { from = "router", input = "draft", first = { text = "" } }
     feedback = { from = "router", first = { text = "" } }

   Run with ``--arg brief input "a lighthouse at night"`` and nothing for the
   drafter, each activation in the record, written as what made each input::

     drafter#0  given brief#0, first:drafter.previous, first:drafter.feedback
     reviewer#0 given drafter#0
     router#0   given drafter#0, reviewer#0   route ["drafter"]
     drafter#1  given brief#0, drafter#0, router#0
     ...
     router#3   given drafter#3, reviewer#3   route ["finisher"]
     finisher#0 given drafter#3
     final#0    given finisher#0, reviewer#3

   The record is version 3, holding the two first contexts as ``[[first]]``
   entries, each an empty ``note``, under identifiers 1 and 2, made after the
   brief's 0 from the source the runner lent the run.

   Four commands around it, as printed::

     check, both declared       -> agconflo: nothing found that would refuse a run   (exit 0)
     check, feedback's dropped  -> agconflo: the nodes 'drafter', 'reviewer', 'router' form a
                                   cycle no binding on which declares a first context, so none
                                   of them can ever run   (exit 4)
     check, neither declared    -> the same, exit 4
     run --arg drafter previous ""
                                -> agconflo: refused: the workflow carries 1 signature fault:
                                   drafter.previous is not a parameter of this workflow   (exit 4)

   The last wrote no record. The workflow declaring neither is the one
   ``EVD_LOOP_FIRST_CONTEXT_UNCHECKED`` checked at ``6d84dcf``, where the
   check found nothing.

.. evd:: A loop's second pass failing ended the run, its third never run
   :id: EVD_PASS_FAILURE_ENDS_THE_LOOP
   :evd_kind: measurement
   :observed_on: 2026-12-17
   :observation: On main at 039177a, a loop of three passes whose work step fails on its second ended agconflo run with exit 5 and "pass 2 breaks", its record holding 3 events; failed = and failure = were refused as keys the tables do not hold.

   A probe workflow without a model: ``work`` reads the state its router
   ``judge`` passes back, a first context starting it, and fails with
   ``error("pass 2 breaks")`` on the second pass; ``judge`` goes round until
   the third. The record held the brief's step, ``work``'s first pass and
   the router's. The same workflow declaring ``failed = "lost"`` on ``work``
   and taking ``{ failure = "work" }`` in ``either`` was refused by
   ``agconflo check``, exit 4, at the ``failure`` key
   (Felix-Ruh/agconflo-issues#39).

.. evd:: A loop declaring its step's failure went on past the failed pass to the third
   :id: EVD_PASS_FAILURE_LOOP_GOES_ON
   :evd_kind: measurement
   :observed_on: 2026-12-17
   :observation: With the failure declared and taken in either, the probe of EVD_PASS_FAILURE_ENDS_THE_LOOP ran to pass 3 with exit 0, 8 activations spent and one failed event among 8; a router telling the failure apart by type() ran the same.

   The probe as ``EVD_PASS_FAILURE_ENDS_THE_LOOP`` measured it before, run by
   ``agconflo run`` built from the branch of Felix-Ruh/agconflo-issues#39:
   ``work`` failed on its second pass, ``judge`` was given the failure and
   went round, and the third pass made the result. A ``judge`` routing back
   whenever ``given.state:type()`` is ``lost`` gave the same result and
   record counts.

.. evd:: The engine before reads a record holding a pass's failure as a divergence
   :id: EVD_OLDER_ENGINE_ON_A_PASS_FAILURE
   :evd_kind: measurement
   :observed_on: 2026-12-17
   :observation: The engine at 039177a refused the workflow declaring the failure at its failure key, exit 4; given it without the declaration and the record relabelled version 12, it refused report 3 as one the workflow would not have produced.

   The record of the probe of ``EVD_PASS_FAILURE_ENDS_THE_LOOP``, run to
   ``pass 3`` with the failure declared on the branch of
   Felix-Ruh/agconflo-issues#39, holds one ``failed`` event. Resumed by the
   engine of main at 039177a with the workflow declaring the failure, the
   workflow was refused before the record was read. With the workflow as it
   was before, the record relabelled version 12, ``agconflo resume`` said
   "the run takes no such failure of an item there", exit 4.

.. evd:: An after key on an instance was passed over and the instance ran first
   :id: EVD_AFTER_PASSED_OVER
   :evd_kind: measurement
   :observed_on: 2026-12-20
   :observation: On the integration branch at dca0d98, agconflo check found nothing in a workflow whose instance b declared after = ["a"], and agconflo run made b before a; bound as a parameter b's type lacks, check refused it, exit 4.

   A probe workflow without a model: ``b`` and ``a``, each a script reading
   nothing, ``b`` written first and declaring ``after = ["a"]``, and ``c``
   joining their outputs. ``agconflo check`` said "nothing found that would
   refuse a run", exit 0, and the record of ``agconflo run`` held the
   events of ``b``, ``a`` and ``c`` in that order. Written as
   ``bindings = { after = "a" }`` instead, ``check`` said "'after' is bound
   on the node 'b', and its type declares no such parameter", exit 4, as
   Felix-Ruh/agconflo-issues#63 measured on 2026-12-19.

.. evd:: Loops in a row, two ways back, joined exits and a hint on one way back were each refused
   :id: EVD_LOOPS_IN_A_ROW_REFUSED
   :evd_kind: measurement
   :observed_on: 2026-12-21
   :observation: On the integration branch at 5f823cc, agconflo check refused, exit 4, a loop entered from another's exit, rounds entered on a branch, a loop with two ways back, a step after two forks' exits, and an input only one way back makes.

   Five minimal workflows of scripts, for Felix-Ruh/agconflo-issues#70, and
   what ``agconflo check`` said of each:

   - A loop entered from the exit of another loop's router: "the inputs of
     'two' come on passes no one of which encloses the others ...:
     'from_one' on the passes on which 'r1' takes 'on', 'back' on a first
     context declared, then the passes on which 'r2' takes 'again'".
   - A loop in rounds entered on one branch of a router: the same of its
     list step; and of the step reading either that loop's result or the
     other branch's, "they are not all made on branches of one router".
   - One loop gone back to from two routers, ``either`` beside ``first``:
     "'instances.edit.bindings.back.first' is not a key this table holds".
   - A step reading ``either`` of two routers' bad exits, their good exits
     leading elsewhere: "the branch 'fine' of the router 'b' makes none of
     them".
   - A step gone back to with a history on one branch and a hint made on
     another: "the inputs of 'edit' come on passes no one of which encloses
     the others".

.. evd:: Random workflows ran as before on passes held by a loop's routes, but where the old pairing was wrong
   :id: EVD_PASSES_COMPARED_ON_RANDOM_WORKFLOWS
   :evd_kind: measurement
   :observed_on: 2026-12-21
   :observation: Of 8,609 random workflows both engines accepted, 103,288 runs were the same activation by activation at 5675967 as at 5f823cc and 20 were not; one workflow accepted before was refused; 32,819 records of the old engine resumed and 5 did not.

   84,000 workflows of three to thirteen steps drawn at random - forks,
   steps with endings, bindings to one source or several, first contexts,
   orders, rounds - were given to the core at 5f823cc and at 5675967, each
   run twelve times on random routes, the comparison kept outside the
   repository. What the new one accepted was judged from its runs alone:
   whether an activation was made from two passes of one step but across a
   first context, whether a step with inputs of one pass never ran on them,
   whether the workflow written in reverse ran the same, and whether runs
   resumed from their records on the way went on the same.

   The 20 runs are of two kinds. A router named nothing on a pass, and the
   old engine held a step reading its branches among others on that pass for
   ever, where the new one goes past it. Or a step read round a cycle what a
   fork beside it had made on some passes only: the old engine gave it the
   next such context, of a later pass, where the new one waits for the
   pass's own. Four of the five records are of the first kind and one of the
   second. The workflow refused has a step reading the passes of two loops;
   written as a document, the old engine passed it in 40 of the 120 orders
   its five steps can stand in and refused it in the other 80. The new one
   refused it in all 120.

   The comparison found two defects of the first build: a first context
   given on the reader's first pass rather than the loop's, a mispairing
   nothing had shown; and a step after a loop's exit no alternative to what
   the loop made on every pass, an acceptance lost. Run again at c56bc08 on
   2026-12-22, over 70,000 workflows with bindings read otherwise, 74,721
   runs were the same and 15 of the same two kinds, and each workflow's
   verdict was the same in four more orders of its steps. Before that commit
   was made it found a step gone round for ever on passes nothing came back
   on.

   Once ``PR_165`` and ``PR_168`` were merged, 72,000 more were given to the
   integration branch at 347c7d1 and to the merge, with lists going on at
   endings, orders after an ending and ends on a router's branch drawn too:
   79,650 runs were the same and 30 of the same two kinds. For who runs when,
   a list going on at some endings is a plain step whose endings gone on at
   are its first, and one nothing stops a step without endings
   (``DEC_LIST_GONE_THROUGH_ENDS_TOGETHER``): each workflow of such lists was
   refused or accepted as its twin written so, 7,094 of them, and 4,919 of
   4,927 runs gave the steps beside the lists the same. In the other eight a
   list with no item goes round itself, where the run stops for want of
   progress (``DEC_NO_GATHERING_WITHOUT_PROGRESS``) and the twin goes on.

.. evd:: The sets of routes double with each fork standing on both sides of the one picking a source
   :id: EVD_ROUTES_DOUBLE_BESIDE_A_PICK
   :evd_kind: measurement
   :observed_on: 2026-12-22
   :observation: At da4cd9f, check of a binding of n sources, each on one of n branches and reading one fork numbered before the picking one and one after it, took 0.09 s at n = 12, 1.6 s at 16, 5 s at 18 and 25 s at 20.

   The forks numbered last are asked first, and only then which source was
   picked, so every combination of theirs is a set of its own. The engine at
   5f823cc refused the shape, from n = 4 to 16. A chain of 200 routers, each
   with a second branch, was checked in 0.39 s, and by that engine in 0.35.

.. evd:: Asking the routers that part a binding's sources early ends the doubling and changes no answer
   :id: EVD_ORDERS_OF_ROUTERS_COMPARED
   :evd_kind: measurement
   :observed_on: 2026-12-23
   :observation: With parting routers asked early one pick of 20 steps is checked in 3 ms for 36 s, and of 40 in 18 ms; 200 random workflows of 120 steps took 1.10 times the sets, and 100,000 small ones were told the same.

   The check at e9b78a0 with its sets asking in six orders, a release build on
   a machine at work: the shape of ``EVD_ROUTES_DOUBLE_BESIDE_A_PICK`` at n
   sources; six picks of ten steps in a row, each entered from the last; one
   of four steps picked that each read a pick of five; and the sets made for
   200 workflows grown at random to 120 steps. Stopped at 40 s.

   .. list-table::
      :header-rows: 1

      * - Asked first
        - n = 12
        - 16
        - 18
        - 20
        - 40
        - In a row
        - Of picks
        - Random
      * - The last router, as until now
        - 74 ms
        - 1.7 s
        - 8.2 s
        - 36 s
        - over 40 s
        - 2.8 s
        - over 40 s
        - 52,198
      * - The first router
        - 138 ms
        - 5.9 s
        - 27 s
        - over 40 s
        - over 40 s
        - over 40 s
        - 10 ms
        - 115,267
      * - The one parting the most sources
        - 2 ms
        - 2 ms
        - 4 ms
        - 5 ms
        - 17 ms
        - over 40 s
        - 93 ms
        - 83,214
      * - Those of the last binding, then of the one before
        - 1 ms
        - 2 ms
        - 2 ms
        - 3 ms
        - 17 ms
        - 165 ms
        - 6 ms
        - 88,199
      * - The last, moved from 1,000 sets on
        - 10 ms
        - 34 ms
        - 46 ms
        - 54 ms
        - 436 ms
        - 2.1 s
        - 46 ms
        - 52,198
      * - ``DEC_PARTING_ROUTERS_ASKED_FIRST``
        - 1 ms
        - 2 ms
        - 2 ms
        - 3 ms
        - 18 ms
        - 160 ms
        - 3 ms
        - 57,258

   Through ``agconflo check``, the documents read among it, 20 sources took
   0.01 s and 40 took 0.03; a chain of 200 routers with a second branch each
   took 0.45 s before and 0.42 after, ten checks each and three times over.
   The worst of the random workflows took 2.9 times its sets.

   The check before and this one said the same, word for word, of 60,000
   workflows drawn at random and 40,000 grown part by part: 28,086 of those
   sound, the others with each fault of passes there is. The comparison was
   kept outside the repository.

   Three bindings, each of the steps two routers' branches make where a
   clause over them holds, pass when one step reads them all, and are refused
   as sharing no pass when a fourth leaves no way to meet the four.

.. evd:: The five shapes refused before run through the binary, and check and run take no longer
   :id: EVD_LOOPS_IN_A_ROW_RUN
   :evd_kind: measurement
   :observed_on: 2026-12-22
   :observation: At c56bc08 the shapes of EVD_LOOPS_IN_A_ROW_REFUSED passed check and ran to their end, resumed the same; on a chain of 400 steps check took 647 ms for 781 and run 925 for 1,195, and check of 101 steps in ten loops in a row 14 ms.

   The five workflows of ``EVD_LOOPS_IN_A_ROW_REFUSED``, the hint's with
   ``otherwise`` beside its first context and the branch making it naming the
   edit too. Each was resumed from its record as it stood before and after
   every one of its events, 47 records in all, to the same result and the
   same record. The times are medians of eleven alternating runs of release
   builds at 5f823cc and c56bc08, nine for the one loop, on a machine other
   builds were running on: a chain of 400 script steps, checked and run with
   its record; one loop of 300 passes, run in 1,245 ms for 1,331; and ten
   loops of ten steps, each entered from the exit of the one before, which
   the old engine refused in 14 ms.
