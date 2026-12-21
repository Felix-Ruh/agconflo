================================================
Evidence about inputs read where they are needed
================================================

What was measured before a step could read what another was given, and before
an invoked workflow could take a list part by part or two things for one step
(Felix-Ruh/agconflo-issues#73).

.. evd:: A step could not read what another was given, nor an invoked workflow take a list or two things for one step
   :id: EVD_INPUTS_NOT_READ_WHERE_NEEDED
   :evd_kind: measurement
   :observed_on: 2026-12-22
   :observation: At 4d9b3d5 check and run refused with status 4 a binding of a script's input, a parameter nothing binds taken part by part, a workflow whose one step takes two things from outside, and one parameter given two arguments.

   Minimal workflows of scripts through ``agconflo check`` and ``agconflo
   run``:

   - ``it = { from = "edit", input = "it" }``, ``edit`` a script: "takes the
     input 'it' of 'edit', which is not a router declaring that input".
   - ``it = { argument = true, each = true }``: "'instances.go.bindings.it.argument'
     is not a key this table holds"; ``{ each = true }`` alone, at 5f823cc,
     "'instances.alternative.bindings.one.from' is missing".
   - An invoked workflow whose instance ``edit`` has two parameters nothing
     binds: "its parameter item names no instance of the workflow", and named
     ``edit``, that it has two.
   - ``--arg go it x --arg go it y``: "go.it was given more than one
     argument", on any parameter.

   A step whose only work is passing something along stands in for each.
