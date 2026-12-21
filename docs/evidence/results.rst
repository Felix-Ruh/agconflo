=========================================================
Evidence about what a tool gives a workflow to go on from
=========================================================

What was measured before a tool's step could end two ways, have to succeed or
print a list, and before a script could call a tool
(Felix-Ruh/agconflo-issues#72).

.. evd:: A tool ending two ways failed its run, and the lines a tool printed were one item beside its status
   :id: EVD_TOOL_RESULTS_NOT_GONE_ON_FROM
   :evd_kind: measurement
   :observed_on: 2026-12-21
   :observation: At 5f823cc a tool whose node type declares two endings passed check and failed its run, one printing three lines ran the step taking them part by part on its status line and on all three at once, and a script had no way to call a tool.

   Minimal workflows through ``agconflo check`` and ``agconflo run``:

   - A tool fixing ``exit 1``, its node type declaring ``passed`` and
     ``failed``: ``check`` finds nothing, the run exits 5, "gate was reported
     ending at none of its endings".
   - A tool printing ``a``, ``b`` and ``c`` on a line each, read with ``each =
     true``: the reader runs twice, on ``exit status 0`` and on the three
     lines as one text.
   - A tool whose command fails: its output says ``exit status 1`` and the
     run goes on.
   - A script whose instance declares ``calls = ["sh"]``: its host holds
     ``calls complete compose decide output route text``.

   A step that works out what to run is three instances so: a script making
   the command, the tool, and a script reading what it printed.

.. evd:: A command stopped at its time limit came back as one that exited 137 by itself
   :id: EVD_STOPPED_COMMAND_LOOKS_LIKE_137
   :evd_kind: measurement
   :observed_on: 2026-12-21
   :observation: In the tests' alpine and python images, the wrapper gave status 137 alone for a command stopped at its limit and for one exiting 137; with a line written once the command ended, only the second had it, all output unchanged.

   Sixteen commands each in both images, under a limit of 2 s and 100 bytes,
   once through the wrapper as it was and once through one that runs the
   command in a shell of its own, which says on a descriptor the command does
   not hold that the command ended. Among them: exiting 3 and 137, killing
   itself, sleeping and spinning past the limit, killing every process,
   filling and emptying ``/tmp``, arguments holding quotes, and writing to
   descriptor 3. What each printed and its status were byte for byte the
   same in both. A command killing every process of its user ends the
   wrapper too, and comes back with neither.

.. evd:: A warning on standard error came back as a line of what a tool printed
   :id: EVD_WARNING_BESIDE_PRINTED_LINES
   :evd_kind: measurement
   :observed_on: 2026-12-21
   :observation: A command printing a, then a warning on standard error, then b, and exiting 0 came back from a tool's step as three lines, the warning between the two others and told apart by nothing.

   Through the sandbox's wrapper in the tests' alpine image: ``echo a; echo
   "warning: x" >&2; echo b``. Standard output and standard error are written
   to one file as they are printed (``DEC_COMMAND_WRAPPED``). Split at each
   line end, the warning would be an item a step then runs on. The same
   command under a second shell sending standard error to a file of its own
   printed the two lines alone.

.. evd:: Four commands a workflow would have to succeed said why they failed in 709 characters or fewer
   :id: EVD_FAILED_COMMANDS_SAY_LITTLE
   :evd_kind: measurement
   :observed_on: 2026-12-21
   :observation: A refused git push printed 572 characters, gh issue view of no such issue 101, cargo test with one failing test 709 and cargo build with one error 451; each named the failure in its last 600 or in all it printed.

   On this machine, standard output and standard error together, over a
   scratch repository with a diverged remote and a scratch crate. A failure
   of many tests prints far more, its summary last.

.. evd:: A script calling a node type without end was stopped by its instructions after hundreds of calls
   :id: EVD_ENDLESS_CALLS_END_LATE
   :evd_kind: measurement
   :observed_on: 2026-12-21
   :observation: A script calling a scripted node type in a loop that never ends was stopped by an instruction limit of 3,000 after 133 calls and of 10,000 after 366, in 2.8 s and 12.6 s of a debug build, with status 5 saying so.

   Through ``agconflo run`` with no budget and no model mapping, once
   ``host.call`` was built: about 27 instructions a call. The record is
   written whole after each call, so a call costs more the more there are.
