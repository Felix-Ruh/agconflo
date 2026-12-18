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
