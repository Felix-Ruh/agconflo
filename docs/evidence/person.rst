================================
Evidence about a person in a run
================================

Measurements that having a person take part in a run rests on. All were taken
on the same day, at ``5dac701``, through temporary tests added to a crate and
removed again: three through ``agconflo-core``'s public interface alone, as an
outside caller would drive a run, and two through ``agconflo-lua``'s scripted
run.

No person took part. Where one would supply a context, the test supplied a
fixed text in their place, which is all a person's answer is to the run - a
context arriving from outside it.

A temporary test proves nothing by passing, so the one that asserted rather
than printed what it found was given two planted wrong assertions, one on the
record and one on the result's lineage, and seen to fail on each.

.. evd:: A caller driving the core alone had a person perform an activation across a restart
   :id: EVD_CORE_PARKS_FOR_A_PERSON
   :evd_kind: measurement
   :observed_on: 2026-09-24
   :observation: A run parked on one activation, recorded, dropped and resumed from the text alone took a context supplied for that activation and completed holding it in its result's lineage, having spent one activation per node.

   A chain of three node types: ``draft``, then ``review`` bound to it with an
   output of type ``verdict``, then ``publish`` bound to both. The caller
   performed ``draft`` itself, stopped at ``review``, and recorded the run -
   once after asking for the next activation and once before, since a caller
   may keep either. Everything but the text was dropped.

   From either record, the resumed run offered ``review`` with the same input
   under the same identifier and asked for a ``verdict``. A context made from the
   source that came back with the run was accepted, and the run completed with
   three activations spent for three nodes. Asking the parked run for its next
   activation a second time gave the same one and left its record unchanged
   byte for byte.

   Held on the last activation its budget allowed, a resumed run offered that
   activation again rather than ending, accepted its output, and then ended on
   its budget.

   So the core needs nothing for a person to take part, which is what
   ``DEC_RUN_IS_DRIVEN`` argued without measuring: a run that is waiting is a
   run nobody has fed.

.. evd:: A scripted run refused a workflow with a step no script performs
   :id: EVD_SCRIPTED_RUN_REFUSES_A_PERSON
   :evd_kind: measurement
   :observed_on: 2026-09-24
   :observation: A scripted run of a three-node chain, its later two nodes of a type the caller had given no script because a person was to perform it, was refused before starting with the fault that the type has no script.

   The refusal is the one ``CREQ_BEHAVIOURS_REFUSE_MISSING`` requires, and it is
   right for what it was written against. It also means that the one caller in
   this project that drives a run from start to end cannot drive a run a person
   takes part in, whatever the core allows.

.. evd:: Work done inside an interrupted activation was done again
   :id: EVD_WORK_INSIDE_AN_ACTIVATION_REPEATS
   :evd_kind: measurement
   :observed_on: 2026-09-24
   :observation: A script making two model calls, its run dropped while the second was held open, left a record of no outputs, and resumed it made both calls again, the one already answered among them.

   The provider was a stub on the loopback interface that answered one request
   and held the next open, and the run was dropped the moment the second
   arrived. A record is taken between activations, never inside one, so what an
   activation had done when it was interrupted is not in it.

   A person asked for something from inside a script would be in the held
   call's place, for hours rather than seconds. A restart in that window would
   throw away everything the activation had done before asking, and the
   question itself, since the answer has nowhere to go.

.. evd:: A run with one activation outstanding offered no other
   :id: EVD_PARKED_ACTIVATION_HOLDS_OTHER_BRANCHES
   :evd_kind: measurement
   :observed_on: 2026-09-24
   :observation: With two instances ready at once in a fork, the run offered the one written first, and asked again before that one had produced, it offered the same one again rather than the other.

   Two instances bound to one entry instance, joined by a fourth. Written in
   one order the first ready instance offered was one, written in the other
   order it was the other, which is the scheduler scanning the definition.

   A run hands out one activation at a time (``DEC_RUN_IS_DRIVEN``) and holds
   it until it is answered (``DEC_REFUSED_OUTPUT_OUTSTANDING``). So while a
   person performs one activation, an instance on another branch that a script
   could run at once waits for the person, however long that takes. What the
   run ends with does not depend on it; when it ends does.

.. evd:: One record answered twice gave one identifier to two contexts
   :id: EVD_ONE_RECORD_ANSWERED_TWICE
   :evd_kind: measurement
   :observed_on: 2026-09-24
   :observation: A run recorded while it awaited a context, resumed twice from the one record and given a different context each time, issued the same identifier to both, so two runs went on, each sound, sharing an identifier.

   Each resumed run was a correct run on its own and every check it makes
   passed. Nothing in either could see the other: a resumed run is built from
   its record's text and nothing else, and the core stores nothing
   (``DEC_RECORD_IN_CORE``).

The last was taken the same day, once the scripted run could hand a person's
step over, and is the one measurement here of a person's step outliving the
process that reached it: against the local model the models feature was
measured on (``EVD_GENAI_REAL_LOCAL_MODEL``), from a scratch binary built on the
crates at the head of the implementation.

.. evd:: A person's step handed over by one process was answered in another
   :id: EVD_PERSON_ANSWERED_IN_A_NEW_PROCESS
   :evd_kind: measurement
   :observed_on: 2026-09-24
   :observation: A process drafted a poem with qwen3.8-27b-ridge, stopped at a person's review of it and exited; a new process answered from the kept record, made one call to revise the draft, and completed holding the draft as first made.

   Three node types: a draft written by the model, a review performed by a
   person, and a revision the model wrote from both. The first process kept
   each record it was handed in a file, and stopped 8.2 s in, returning the
   review step with the draft as its input under identifier 1, and exited
   normally.

   A second process read the file and supplied a review as text, and
   completed 31.1 s later. Its result held the draft as the first process had
   shown it, byte for byte, under identifier 1, so the draft was not written
   again; the review under identifier 2, as a ``verdict``; and the revision.
   The run spent three activations for three nodes.

The three below were taken on 2026-12-18, at ``4911e56``, while planning
Felix-Ruh/agconflo-issues#54: two through the ``agconflo`` binary and small
workflows outside the repository, run on Linux in the pinned ``alpine``,
and one through a shell script standing in for a process that asks.

.. evd:: A run held for a person lost its containers, and the step after the answer found its copy made anew
   :id: EVD_HELD_RUN_LOSES_ITS_COPY
   :evd_kind: measurement
   :observed_on: 2026-12-18
   :observation: A run whose tool wrote into its copy of a folder and then reached a person's step exited 3 with none of its containers left; answered with agconflo answer, the next step of the same container found no trace of the write.

   Four instances: the run's argument, a ``write`` tool running ``echo
   "$1" > project/mark``, a ``review`` the manifest lists under ``persons``,
   and a ``look`` tool running ``cat project/mark``, both tools in one
   container naming ``project`` a ``"copy"``. ``agconflo run`` printed the
   awaited ``review`` and exited 3; ``docker ps -a`` then listed no
   container whose name begins ``agconflo-``. ``agconflo answer
   --instance review --text ok`` completed with ``look``'s fallback, "no
   mark: the copy is new". The sandbox removes a run's containers, and the
   copies in them, when the process that made them lets it go
   (``IMPL_SANDBOX_RELEASE``), and each command is a process of its own.

.. evd:: A tool step read none of the input the caller gave the engine
   :id: EVD_TOOL_STEP_TAKES_NO_CALLER_INPUT
   :evd_kind: measurement
   :observed_on: 2026-12-18
   :observation: A run started with a line on its standard input completed a tool step running cat with nothing read: the step printed only the line its command echoed after cat.

   The tool's command was ``cat; echo "[end of what the step read]"``,
   fixed in the manifest, and the run was started as ``printf
   'from-the-caller\n' | agconflo run ...``. Its result was the status line
   and the echoed line alone. Every process the runner starts takes a pipe
   or nothing as its input (``crates/agconflo-runner/src/sandbox.rs``), so
   the engine's own standard input is read by nothing today.

.. evd:: A process asking twice was answered over a named pipe by commands run one at a time
   :id: EVD_PIPE_ANSWERED_MID_RUN
   :evd_kind: measurement
   :observed_on: 2026-12-18
   :observation: A script asking two questions, reading each answer up to a line holding only a dot from a named pipe held open, took a two-line answer and a one-line answer written by two separate shell commands and went on to its end.

   The stand-in printed a question and "answer ends at a line holding only
   .", read lines up to that one, printed what it got, and asked again. Its
   input was a named pipe whose writing end a ``sleep`` held open, so that
   the reader met no end of input between answers. Each answer was written
   by a command of its own, as an agent's shell tool runs them, such as
   ``printf 'one line\nand a second\n.\n' > in``; the stand-in printed
   ``one line|and a second|``, then ``answer two|``, then ended. So a
   caller outside any terminal answers a process mid-run with the shell
   alone.

The last was taken the same day, at ``f358e65``, once
Felix-Ruh/agconflo-issues#54 was built: the first probe above, run again
from the debug binary with ``--answers-from-stdin``.

.. evd:: A run answered from standard input kept its copy across the person's step
   :id: EVD_HELD_RUN_KEEPS_ITS_COPY_FROM_STDIN
   :evd_kind: measurement
   :observed_on: 2026-12-18
   :observation: The workflow of EVD_HELD_RUN_LOSES_ITS_COPY, run with --answers-from-stdin and answered through a named pipe by a later shell command, kept one container while it asked, then completed with the copy's mark and left none.

   ``agconflo run ... --answers-from-stdin < answers`` ran in the
   background, its input a named pipe a shell held open with ``exec 3>
   answers``. It asked for ``review`` on standard error and waited, one
   container labelled with its record running. ``printf 'looked at
   it\n.\n' >&3`` answered it, and the run exited 0 with ``look``'s
   output, ``exit status 0`` and ``hello``: the text ``write`` had put in
   its copy. Afterwards no container was labelled with the record, and the
   project's folder held no ``mark``.

The five below were taken on 2026-12-18 while planning
Felix-Ruh/agconflo-issues#55: the first with the debug binary at
``ac8bf17``, the next three with programs outside the repository, the last
read from tokio's source.

.. evd:: A run asking on standard input left its container and copy behind when a signal ended it
   :id: EVD_ASKING_RUN_LEFT_ITS_CONTAINERS_ON_A_SIGNAL
   :evd_kind: measurement
   :observed_on: 2026-12-18
   :observation: The workflow of EVD_HELD_RUN_LOSES_ITS_COPY, run with --answers-from-stdin and sent SIGINT, SIGTERM or SIGHUP while it asked, ended by the signal and left its container and copy's volume until the next agconflo answer.

   Each signal went to the process group, as a terminal's Ctrl-C sends
   SIGINT, once the step was asked on standard error. While it asked, one
   container and one volume carried the record's label, and no network;
   after the signal, the process had ended by it and the same two were
   still there. ``agconflo answer --instance review --text ok`` then exited
   0 and left none (``DEC_LEFTOVER_CONTAINERS_REMOVED``).

.. evd:: A bash script went on after Ctrl-C when the command it ran exited instead of dying by the signal
   :id: EVD_BASH_GOES_ON_AFTER_A_HANDLED_INTERRUPT
   :evd_kind: measurement
   :observed_on: 2026-12-18
   :observation: A bash script whose command caught SIGINT and exited with 130 or with 3 ran its next command after a SIGINT to its process group; one whose command ended by the signal stopped, and dash stopped in all three cases.

   The script was ``child; echo continued status $?``, run by ``bash -c``
   (5.3.9) and ``dash -c`` (0.5.12) in a session of its own, the child a
   Python program that caught SIGINT and either exited with 130, exited with
   3, or restored the default action and sent itself the signal again. A
   second later SIGINT went to the whole group. bash printed ``continued
   status 130`` and ``continued status 3`` and exited 0; with the signal
   raised again, bash itself ended by SIGINT. bash waits to see how its
   command ended before it acts on a SIGINT of its own, and goes on when
   the command exited normally.

.. evd:: An input ending right after a signal reached the waiting thread before the signal did
   :id: EVD_INPUT_END_OUTRUNS_THE_SIGNAL
   :evd_kind: prototype
   :observed_on: 2026-12-18
   :observation: A prototype waiting on one channel for an answer read on a thread and for signals from signal-hook's iterator got SIGINT, SIGTERM and SIGHUP followed at once by its input's end as the end, while a handler's flag held the signal.

   signal-hook 0.4.6, with ``flag::register_usize`` storing the signal's
   number, ``flag::register_conditional_default``, and
   ``iterator::Signals`` sending to the channel the reading thread sends
   to. The Python driver sent each signal to the process group and then
   closed the prototype's input, as a pipeline's writer killed by the same
   Ctrl-C closes it. The main thread got an empty answer first in all three
   runs and printed the flag: 2, 15 and 1. Two SIGINTs a tenth of a second
   apart, the input closed after the second, arrived as the signal.

.. evd:: A signal-hook default armed only outside a wait ended the process at once there and after cleanup inside it
   :id: EVD_SIGNAL_KEEPS_ITS_DEFAULT_OUTSIDE_THE_WAIT
   :evd_kind: prototype
   :observed_on: 2026-12-18
   :observation: In the prototype of EVD_INPUT_END_OUTRUNS_THE_SIGNAL, a SIGINT before its wait or after its answer ended it at once by SIGINT, and one during the wait ended it by SIGINT once its cleanup had run, through emulate_default_handler.

   ``flag::register_conditional_default`` was armed by a flag set true
   outside the wait and false inside it, and registered after the flag
   recording the signal. Before the wait, the process ended by SIGINT with
   nothing more printed; after the answer, the same. During the wait it
   printed its cleanup's two lines, then
   ``low_level::emulate_default_handler(2)`` ended it by SIGINT, and the
   line after that call was never printed.

.. evd:: tokio never removes a signal handler it has installed
   :id: EVD_TOKIO_SIGNAL_HANDLER_STAYS
   :evd_kind: vendor_doc
   :observed_on: 2026-12-18
   :observation: tokio 1.53.1 documents its signal listener, in src/signal/unix.rs, as installing a handler for the process that is never unregistered, with no way to keep or restore the signal's default action.

   "Once a signal handler is registered with the process the underlying
   libc signal handler is never unregistered." A process listening for
   SIGINT through tokio while it waits for an answer would from then on
   take every later SIGINT as a notification, during a tool step too.

The last was taken the same day, at ``49d9dae``, once
Felix-Ruh/agconflo-issues#55 was built: the first probe above, run again
from the debug binary.

.. evd:: A run asking on standard input left nothing behind when a signal ended it
   :id: EVD_ASKING_RUN_LEAVES_NOTHING_ON_A_SIGNAL
   :evd_kind: measurement
   :observed_on: 2026-12-18
   :observation: The probe of EVD_ASKING_RUN_LEFT_ITS_CONTAINERS_ON_A_SIGNAL, its run sent SIGINT, SIGTERM or SIGHUP while it asked, ended by that signal with no container, network or volume left, and agconflo answer then completed it.

   While each run asked, one container and one volume carried its record's
   label, as before the change. Once the signal had ended the process, by
   that signal, none was left, and its last line on standard error began
   ``agconflo: stopped by SIGHUP while asking for review;`` for SIGHUP and
   named ``agconflo answer``. ``agconflo answer --instance review --text
   ok`` exited 0 for each of the three.

Taken on 2026-12-23 beside Felix-Ruh/agconflo-issues#83:

.. evd:: A look every 100 ms for a signal ended an asking run a tenth of a second after it, for no processor time
   :id: EVD_SIGNAL_LOOKED_FOR_COSTS_NOTHING
   :evd_kind: measurement
   :observed_on: 2026-12-23
   :observation: Looking every 100 ms, an asking run ended 64 ms after its signal in the median of 30 and 114 ms at most, against 3 and 4 ms through the iterator; 15 s of waiting took under 10 ms of processor time with either.

   The debug binary of ``6dc50e0`` and of this change, one after the other: a
   workflow whose second step a person performs, SIGINT, SIGTERM and SIGHUP in
   turn sent 50 to 170 ms after it asked, 30 times each. Each run ended by its
   signal. Then both waited side by side for 15 s, woken 5 and 150 times. No
   step ran in a container, whose removal takes longer than either.

Taken on 2026-12-19 at ``1884061``, while mapping the one development
workflow's planning board onto the engine (``PR_154``):

.. evd:: A run reaching a person's router held itself, with nothing to say what to take
   :id: EVD_PERSON_ROUTER_HOLDS_A_RUN_NOBODY_ANSWERS
   :evd_kind: measurement
   :observed_on: 2026-12-19
   :observation: A run started without --answers-from-stdin that reached a person's router printed the step and its routes and exited 3, awaiting a person; no key of a workflow document declared a route to take instead.

   A workflow of a script giving a claim, a person's router ``fork`` with
   the branches ``yes`` and ``no``, a script on each and a step taking
   either: ``agconflo check`` found nothing, and ``agconflo run`` printed
   ``instance: fork`` and ``routes to: ya na`` and "the run awaits a person
   for fork; answer it with ``agconflo answer``", exit 3. The readers of a
   workflow document and of the project read no key that would name a
   route for a run nobody answers.
