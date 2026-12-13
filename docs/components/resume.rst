============================
Components of resuming a run
============================

The component ``ARCH_RESUME`` adds, and the requirements allocated to it and to
the script host for resuming a run. Each title is the grammatical subject of
the requirements allocated to it, and the gate in ``scripts/gates`` refuses a
component requirement whose subject is anything else.

One requirement here derives from a feature of ``features/run`` rather than of
``features/resume``: that a resumed run's identifier source repeats nothing is
the run's rule of one context per identifier, kept across an interruption.

.. comp:: Run record
   :id: COMP_RUN_RECORD
   :crate: agconflo-core

   A run written down as text, and a run taken up again from the text. It
   writes what a run holds and reads it back into a run that holds the same,
   together with an identifier source that continues where the recorded one
   stood.

   It resumes a run by starting one and reporting the recorded outputs to it
   (``DEC_RESUME_BY_REPLAY``), so what it adds to the run's own checks is what
   only a record can get wrong: text that is not a record, contexts that do not
   hold together, and a history the workflow would not have produced.

.. comp_req:: A record holds everything a run holds
   :id: CREQ_RECORD_HOLDS_THE_RUN
   :derived_from: FEAT_RUN_RECORDED
   :allocated_to: COMP_RUN_RECORD
   :ears_pattern: ubiquitous
   :statement: Run record shall write a run as text holding any budget it has, the activations it spent, its arguments, each report it accepted in the order accepted with the inputs its activation was given, and every context those hold once each.

   A report is what the run's caller gave for an activation performed: its
   output, or a router's route, which a router gives in place of one
   (``DEC_ROUTE_RECORDED_ALONE``). Measured, those are the whole of a run's
   state (``EVD_RUN_STATE_DERIVABLE``), and the inputs are what tells its
   workflow from another (``DEC_RECORD_IS_OUTPUTS``).

   Revised under ``DEC_CHANGE_RECORD_HOLDS_THE_RUN``: it had held each output
   accepted. Revised under ``DEC_CHANGE_RECORD_HOLDS_ANY_BUDGET``: it had held
   a budget, which a run held to none does not have
   (``DEC_NO_BUDGET_RECORDED``).

   Failure modes:

   - **The activations spent left out.** A run recorded with an activation
     outstanding resumes with none, and spends its budget on it a second time.
   - **The inputs left out.** A rewired workflow resumes the run
     (``EVD_REPLAY_BY_NAME_ACCEPTS_REWIRING``).
   - **A composition written inside its parent.** A deep one is written and
     never read back (``EVD_NESTED_RECORD_REFUSED``).
   - **A context written once per holder.** A part held by two contexts comes
     back as two values under one identifier.

.. comp_req:: A record holds the first contexts its run holds
   :id: CREQ_RECORD_HOLDS_FIRSTS
   :derived_from: FEAT_RUN_RECORDED
   :allocated_to: COMP_RUN_RECORD
   :ears_pattern: ubiquitous
   :statement: Run record shall write each first context a run holds for a binding apart from its arguments, naming the binding's instance and parameter and the context.

   A run makes the first context of each binding declaring one when it starts
   (``CREQ_RUN_HOLDS_DECLARED_FIRST``), from the source its caller lends it,
   so it is part of the run's state as an argument is, and is not one: it is
   the workflow's (``DEC_FIRST_CONTEXT_DECLARED``). The record's version says
   whether it holds them.

   Failure modes:

   - **The first contexts left out.** A resumed run makes them again under
     new identifiers, and every activation recorded as given one diverges.
   - **The first contexts written as arguments.** A resumed run starts with
     an argument for a parameter a binding fills, which the run refuses.
   - **A record of the earlier version read as one holding none.** A run
     recorded before a binding declared its first context resumes with
     contexts it never held.

.. comp_req:: A resumed run continues where it was recorded
   :id: CREQ_RECORD_CONTINUES_THE_RUN
   :derived_from: FEAT_RESUME_REPEATS_NO_OUTPUT
   :allocated_to: COMP_RUN_RECORD
   :ears_pattern: ubiquitous
   :statement: Run record shall resume a run having accepted every report its record holds, having spent the activations its record spent, and offering again the activation that was outstanding when it was recorded.

   A report is an output or a router's route (``CREQ_RECORD_HOLDS_THE_RUN``).

   Failure modes:

   - **The outstanding activation charged again.** A run with a budget exactly
     large enough stops short of completing after being resumed.
   - **The outstanding activation lost.** The resumed run offers the next one,
     and the instance that was running never produces.
   - **The recorded activations handed to the caller to perform again.** Every
     recorded activation runs twice, which is the measured shape
     (``EVD_INTERRUPTED_RUN_REPEATS_CALLS``).

   Revised under ``DEC_CHANGE_RECORD_CONTINUES_THE_RUN``: it had held every
   output its record holds.

.. comp_req:: A record holding no budget resumes a run held to none
   :id: CREQ_RECORD_RESUMES_WITHOUT_A_BUDGET
   :derived_from: FEAT_PRICED_RUN_NOT_COUNTED
   :allocated_to: COMP_RUN_RECORD
   :ears_pattern: ubiquitous
   :statement: Run record shall resume the run of a record holding no budget as a run with no budget.

   A run started with no budget is resumed with none, whatever the mapping
   says by then (``DEC_NO_BUDGET_RECORDED``).

   Failure modes:

   - **A missing budget refused.** Every run held to no count stops for good
     at its first interruption.
   - **A missing budget read as nought.** The resumed run ends at once, over
     a budget it never had.

.. comp_req:: A resumed context is the context recorded
   :id: CREQ_RECORD_KEEPS_CONTEXTS
   :derived_from: FEAT_RESUME_KEEPS_CONTEXTS
   :allocated_to: COMP_RUN_RECORD
   :ears_pattern: ubiquitous
   :statement: Run record shall resume each context its record holds with the identifier, declared type, text or parts and separator it was written with, as one value however many contexts hold it.

   Failure modes:

   - **Text changed on the way.** Line endings converted, whitespace trimmed or
     characters escaped and not unescaped: the resumed run holds bytes nobody
     produced (``EVD_RECORD_TEXT_EXACT``).
   - **A part made once per holder.** Two values under one identifier, which the
     run refuses (``DEC_IDENTIFIER_NAMES_ONE_CONTEXT``), so a sound record is
     refused.
   - **A deep composition built by recursion.** 100,000 levels were measured
     aborting a recursive render; a recursive resume aborts the same way.

.. comp_req:: A resumed run's source repeats nothing the recorded one issued
   :id: CREQ_RECORD_SOURCE_CONTINUES
   :derived_from: FEAT_RUN_ONE_CONTEXT_PER_IDENTIFIER
   :allocated_to: COMP_RUN_RECORD
   :ears_pattern: ubiquitous
   :statement: Run record shall resume a run together with an identifier source that issues no identifier the recorded run's source had issued.

   The recorded source's position is part of the record
   (``DEC_RECORD_CARRIES_THE_SOURCE``), and an exhausted source comes back
   exhausted.

   Failure modes:

   - **A fresh source.** Its first identifier is one the run holds, and every
     output made from it is refused (``CREQ_RUN_REFUSES_HELD_IDENTIFIER``).
   - **A source continuing from the highest identifier held.** An identifier
     issued and not held - a context a script made and dropped - is issued
     again.
   - **An exhausted source resumed as fresh.** Its first identifier repeats the
     first ever issued.
   - **A record naming an identifier its source had not reached.** Resumed,
     the source then issues it a second time. So a record holding an
     identifier at or past its source's position is refused, and one whose
     source is exhausted resumes with a source that issues nothing. Moved here
     from ``CREQ_SOURCE_SOLE_ISSUER`` by ``DEC_CHANGE_SOURCE_SOLE_ISSUER``.

.. comp_req:: A record the workflow would not have produced is refused
   :id: CREQ_RECORD_REFUSES_DIVERGENCE
   :derived_from: FEAT_RESUME_REFUSES_ANOTHER_RUN
   :allocated_to: COMP_RUN_RECORD
   :ears_pattern: unwanted
   :statement: If the workflow a record is resumed against would not have offered each recorded report's activation in the recorded order with the recorded inputs, then Run record shall refuse to resume it naming the first recorded report that differs.

   The run offers each activation in turn and is handed the recorded report,
   an output or a router's route (``DEC_RESUME_BY_REPLAY``,
   ``CREQ_RECORD_HOLDS_THE_RUN``); what the run offers is compared first.

   Failure modes:

   - **Only instance names compared.** The measured shape: a rewired workflow
     resumes (``EVD_REPLAY_BY_NAME_ACCEPTS_REWIRING``).
   - **Recorded reports left over.** A record holding more reports than the
     workflow would have asked for - one after its designated output, or one
     for an instance it does not have - resumes with some of them never
     reported.
   - **A report the run refuses made anyway.** A recorded output of a type
     the workflow no longer declares for its instance is held by the resumed
     run.
   - **More activations spent than a run could have spent.** A count below the
     reports, or above them by more than the activations the run would have
     outstanding, describes no run.

   Revised under ``DEC_CHANGE_RECORD_REFUSES_DIVERGENCE``: it had spoken of
   each recorded output.

.. comp_req:: A record whose run would not start is refused as the start refuses
   :id: CREQ_RECORD_REFUSES_WHAT_START_REFUSES
   :derived_from: FEAT_RESUME_REFUSES_ANOTHER_RUN
   :allocated_to: COMP_RUN_RECORD
   :ears_pattern: unwanted
   :statement: If a run of the workflow a record is resumed against would be refused its start with the record's arguments, then Run record shall refuse to resume it carrying that refusal.

   Failure modes:

   - **The refusal reported as a divergence.** A wiring defect in the workflow
     is a fault a caller fixes in the workflow, and it arrives looking like a
     fault in the record.
   - **The start's checks skipped.** A defective workflow is resumed, which no
     run of it could have been.

.. comp_req:: A record whose first contexts are not the workflow's is refused
   :id: CREQ_RECORD_REFUSES_CHANGED_FIRST
   :derived_from: FEAT_RESUME_REFUSES_ANOTHER_RUN
   :allocated_to: COMP_RUN_RECORD
   :ears_pattern: unwanted
   :statement: If a record's first context for a binding is not the text and type the workflow it is resumed against declares for that binding, then Run record shall refuse to resume it naming the binding's instance and parameter.

   A binding declaring none with one recorded, and one declaring one with
   none recorded, are refused alike: the record is then of a run of another
   workflow (``DEC_FIRST_CONTEXT_DECLARED``).

   Failure modes:

   - **The first context made again from the workflow.** A record of a run
     whose first context has since been edited resumes with outputs made from
     a text the run no longer gives.
   - **Only the text compared.** A first context of another type, which no
     run of the workflow could have held, is resumed.

.. comp_req:: A text that is not a record is refused with its fault
   :id: CREQ_RECORD_REFUSES_UNREADABLE
   :derived_from: FEAT_RESUME_REFUSES_ANOTHER_RUN
   :allocated_to: COMP_RUN_RECORD
   :ears_pattern: unwanted
   :statement: If a text cannot be read as a run record, then Run record shall refuse to resume it naming the fault and where in the text it is.

   Where is a line and a column for every fault, since every value of a parsed
   record carries its place, and the key the fault is under for every fault but
   text that is not TOML at all.

   Failure modes:

   - **Any TOML accepted.** A record of another version, or with a field
     missing, resumes with a default in its place.
   - **An unknown field ignored.** A record written by something else is read
     as if it were one of these, minus whatever that field said.
   - **An identifier written in another form.** ``07`` beside ``7`` is two
     contexts under one identifier (``EVD_TOML_RECORD_KEYS``).
   - **A part naming no recorded context, or a composition holding itself.**
     Resumed, the first has nothing to point to and the second never finishes
     being built.
   - **An identifier at or past the recorded source's position.** No source at
     that position could have issued it, so the record is not one run's.
   - **A context nothing holds, kept.** A record holds what its run held, and a
     context no argument, output or part reaches was written by something
     else; resumed, it would be dropped without a word.

.. comp_req:: A scripted run hands over its record at the start and after each output
   :id: CREQ_HOST_HANDS_RECORDS
   :derived_from: FEAT_SCRIPTED_RUN_RECORDED
   :allocated_to: COMP_SCRIPT_HOST
   :ears_pattern: event
   :statement: When a scripted run starts or accepts an output, Script host shall hand the run's caller a record taken after that output was accepted and holding the position of the source the run's scripts draw from.

   Failure modes:

   - **Handed only at the end.** The measured shape: an interrupted run leaves
     nothing (``EVD_INTERRUPTED_RUN_REPEATS_CALLS``).
   - **Handed before the output is accepted.** A record holding an output the
     run then refused describes a run that never happened.
   - **The position read from the caller's source while it is lent.** What
     stands in its place during a run is a fresh source, so the record claims
     a position of zero and every identifier it holds is past it.
