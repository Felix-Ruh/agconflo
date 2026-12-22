======================================
Decisions on supplying global contexts
======================================

Where a global context a node type reads comes from, how it reaches the steps
of a run and of the workflows it invokes, and what a run's record holds of it
(Felix-Ruh/agconflo-issues#69). All were taken on 2026-12-21 in ``PR_165``, on
the measurement of ``EVD_GLOBAL_READ_AS_NOTHING``. That a node type declares
the global types it reads is ``DEC_DECLARED_PARAMETERS``'s and stands.

.. dec:: A global context comes from the instance the workflow names for it, or from the run's arguments
   :id: DEC_GLOBAL_FROM_AN_INSTANCE_OR_AN_ARGUMENT
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_165
   :supported_by: EVD_GLOBAL_READ_AS_NOTHING
   :statement: Agconflo shall take a global context from the instance a workflow's globals table names for its type, and each other global the workflow's nodes read from the arguments of its run.

   Written ``[globals]`` with ``issue = "read_issue"`` at the top of the
   workflow document. A global no instance supplies is part of the workflow's
   signature, as a parameter nothing binds is (``DEC_SIGNATURE_WITH_ENDINGS``):
   a run is given each exactly once, or does not start. Both sources are
   needed: a text one step of the workflow reads, and one whoever starts the
   run holds.

   The alternatives lose:

   - **On the instance, as ``supplies = "issue"``.** Which of two instances
     supplies a type would be read off every instance, where a table's key
     can name one alone.
   - **Any instance making an output of that type.** A second step making the
     type, added later, would take the first one's readers without a word.
   - **Arguments alone.** A text a step of the run reads would have to be read
     before the run and outside its record.
   - **An instance alone.** What the caller holds would need a step whose only
     work is passing it on.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: A global a workflow does not supply is handed on by the run invoking it
   :id: DEC_GLOBAL_HANDED_ON_BY_THE_INVOKING_RUN
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_165
   :supported_by: EVD_GLOBAL_READ_AS_NOTHING
   :statement: Agconflo shall give an invoked workflow each global it needs and does not supply from the run invoking it, the invoking node type reading it for that workflow without declaring it.

   The project reader adds what an invoked workflow needs to the globals of
   the node type invoking it, through any depth and through a workflow
   invoking itself, so the validator, the scheduler, the record and the
   structure meet one more reader and know nothing of invocations
   (``DEC_WORKFLOW_PERFORMED_BY_THE_RUNNER``). It crosses as every input
   does (``DEC_PARTS_ACROSS_AN_INVOCATION``). A workflow supplying the type
   itself uses its own and asks for none.

   The alternatives lose:

   - **Written at each level**, the invoking node type declaring it. A step
     two workflows deep reading one more global changes every document above
     it, for what follows from them.
   - **Looked up in the invoking run while the invoked one runs.** An invoked
     run's record would no longer hold what it was given.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: An instance supplies a global only where it makes one output in a run
   :id: DEC_GLOBAL_ONE_CONTEXT_A_RUN
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_165
   :statement: Agconflo shall let an instance supply a global only where it runs on the run's one pass and is no router and declares neither a failure nor endings.

   Each reader is then given one context whatever pass, round or part it runs
   for, and none waits for an output a branch left out. The run's one pass is
   what the clocks already say of an instance no loop repeats and no branch
   holds (``DEC_PASS_CLOCKS``); an instance taken part by part on it makes one
   composition. A router makes no output, and one declaring a failure or
   endings is a fork of them, whose output a binding has to say the branch of
   (``DEC_PASS_FAILURE_A_BRANCH``, ``DEC_ENDING_A_BRANCH_OF_ITS_INSTANCE``).

   The alternatives lose:

   - **Each reader given the supplier's latest output.** What a step is given
     would turn on the order the scheduler finds instances in, which
     ``DEC_PASS_CLOCKS`` keeps out of it.
   - **The first output of a supplier on a loop.** The later ones would be
     dropped without a word.
   - **A supplier with endings, whichever it reaches.** A reader of a fork
     naming no branch is refused everywhere else.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: A step waits for every global it or a node type its model may call reads
   :id: DEC_GLOBAL_WAITED_FOR
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_165
   :statement: Agconflo shall offer an instance only once each global its node type or a node type its model may call reads is there, and refuse a workflow whose supplier waits on a reader of what it supplies.

   A call is performed while its caller waits, so a global made later could
   not reach it. The called step is given the global beside what the model
   filled in, and the model is offered no parameter for it: a value it could
   write is no global. A call a run does not provide
   (``DEC_TOOL_PROVIDED_WHEN_ITS_SETTING_IS_SET``) is counted all the same,
   or a workflow's signature would change with the grants a run is given.

   The alternatives lose:

   - **A called node type reading a global refused.** A tool handed the
     project's rules by the run is what a global is for.
   - **Found while running.** The run would end able to make no further
     progress, naming every step waiting and not why.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: A global is given and recorded as an input named by its type
   :id: DEC_GLOBAL_GIVEN_AS_AN_INPUT
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_165
   :statement: Agconflo shall give an activation each global its node type reads as an input under the global's type name after its parameters, record it as any input and refuse a node type two of whose inputs would share a name.

   A script reads ``given.issue``, a person is shown it, a tool's fixed
   command is handed it by naming it under ``arguments``, and each
   activation's inputs in the record name it and its context, which a resume
   compares as it compares every input. ``STKH_EXPLICIT_CONTEXT`` asks for
   globals to be recorded as genuine inputs. A tool whose command is not
   handed a global its node type reads is refused, as one leaving out a
   parameter is.

   The alternatives lose:

   - **A table of their own, ``given.globals.issue``, and a list of their own
     in the record.** Every place reading an activation's inputs would read
     two, to say what the node type's declaration says.
   - **A parameter winning over a global of its name.** The global would be
     dropped without a word.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: The globals given to a run are recorded in entries of their own, at version 14
   :id: DEC_GLOBAL_ARGUMENTS_RECORDED_APART
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_165
   :statement: Agconflo shall record each global context a run was given as an argument in an entry of its own naming the context, and keep the record at version 14.

   Written ``[[global]]`` with ``context``, beside ``[[argument]]``, which
   names an instance and a parameter a global has none of; the context's own
   type says which global it is, so nothing in the entry can disagree with
   it. A record of a run given none is written as before. Version 14 came with
   ``PR_160`` on the branch this one goes into, and no record of it was kept
   before, so it stays, as version 9 did for
   ``DEC_RECORD_HOLDS_THE_REFUSERS``.

   The alternatives lose:

   - **Version 15.** Every record of version 14 would be refused for a key
     none of them could hold.
   - **An ``[[argument]]`` with an empty instance.** An entry whose keys do
     not say what it is.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: A run is given a global on the command line by its type
   :id: DEC_GLOBAL_GIVEN_BY_ITS_TYPE
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_165
   :statement: Agconflo's command line shall take each global context a run is given as a text or a file's text beside the global's type, by flags of their own.

   ``--global issue "the text"`` and ``--global-file rules plan.txt``, beside
   ``--arg`` and ``--arg-file``.

   The alternative loses:

   - **``--arg`` with two values, or an instance that is none.** ``--arg``
     takes three, and one flag taking either cannot say which value is
     missing.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: Check names the globals a run must be given, and the structure says where each comes from
   :id: DEC_GLOBAL_NEEDS_TOLD_BY_CHECK
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_165
   :statement: Agconflo's command line shall name each global a run must be given when check finds nothing that would refuse the run, and print each workflow's globals in its structure with the instance supplying each or none.

   A global is read by steps that say nothing of it in the workflow document,
   at any depth, so whoever starts a run learns from ``check`` what to give it
   rather than from a refused run. It is no finding: a run given them starts.

   The alternatives lose:

   - **A finding of ``check``.** Every workflow taking a global as an argument
     would be refused by ``check`` for ever.
   - **In the structure alone.** Whoever starts a run would read JSON for one
     word.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".
