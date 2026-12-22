==============================================
Decisions on inputs read where they are needed
==============================================

How a binding reads what a step was given, how a parameter takes its argument
part by part, and how a manifest says which parameter of an invoked workflow
each thing it hands over fills (Felix-Ruh/agconflo-issues#73). All were taken
on 2026-12-22 in ``PR_174``.

.. dec:: A binding reads an input of any step, on the passes its output would be read on
   :id: DEC_INPUT_OF_ANY_STEP
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_174
   :supported_by: EVD_INPUTS_NOT_READ_WHERE_NEEDED
   :statement: Agconflo shall give a binding naming an input of an instance the context that instance was given for it on the pass whose output or route the binding would otherwise carry, whether or not the instance routes.

   Written as for a router, ``{ from = "edit", input = "item" }``
   (``DEC_ROUTED_INPUT_BOUND_BY_TABLE``), and with ``ending`` beside it on the
   passes it ended there on. The reader waits for the step to have run, as for
   its output: what a step was given says that it was given it, and a reader
   of both reads one pass of it. A step given an input it read from another so
   hands it on in turn, and a first context or an argument is an input as any.
   The record holds nothing new: what each step was given follows from it.

   The alternatives lose:

   - **A step whose only work is passing it on.** One more step for each input
     read later, which is what the workflows shown to need this drew without.
   - **The reader bound to where the step's input came from.** Where that is
     whichever of several, a first context or a loop's last pass, the reader
     restates the step's wiring, and is refused where the passes differ.
   - **On every pass the step runs, failed ones too.** Beside the step's
     output, the reader would be given two passes.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: The input a step takes part by part is read as its whole list
   :id: DEC_INPUT_TAKEN_BY_PARTS_IS_ITS_LIST
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_174
   :statement: Agconflo shall give a binding naming the input an instance takes part by part the whole list, and refuse before anything runs one that reads it where that list is taken in rounds.

   Beside the results composed in the list's order, the list is what pairs
   each with its item. In rounds the results are those of every round so far
   (``DEC_ROUNDS_GIVE_EVERY_PART_SO_FAR``), and one round's list beside them
   would pair the wrong ones without a word; the steps on the loop read the
   list from the step making it. The step's other inputs are read in rounds as
   anywhere.

   The alternatives lose:

   - **The last part given.** It is one of many, and which is no one's choice.
   - **Every round's list composed into one.** A context no step made, for a
     shape no workflow has drawn.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: What is taken part by part is a step's output or the workflow's argument
   :id: DEC_EACH_OF_AN_OUTPUT_OR_AN_ARGUMENT
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_174
   :supersedes: DEC_EACH_ONCE_OF_A_NODE_OUTPUT
   :supported_by: EVD_INPUTS_NOT_READ_WHERE_NEEDED, EVD_TWO_EACH_SILENTLY_WRONG
   :statement: Agconflo shall let an instance that does not route take at most one input part by part, and that one only from another node's output or the workflow's argument, bound with no input of an instance and no first context.

   What ``DEC_EACH_ONCE_OF_A_NODE_OUTPUT`` held of a second list, of a first
   context and of a router's instance stands. It kept arguments out because a
   list is checked where it is made and an argument is made by no node; an
   argument is checked as the run starts instead
   (``DEC_ARGUMENT_TAKEN_PART_BY_PART``), so a list within a list is gone
   through by the workflow the outer one's step invokes.

   Still refused is the input of another instance taken part by part, a
   router's or any: the node that made it would have to be found through every
   step handing it on to be told that it made no list, and its reader can bind
   the list where it was made.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: A parameter says that its argument is taken part by part in a binding with no source
   :id: DEC_ARGUMENT_TAKEN_PART_BY_PART
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_174
   :supported_by: EVD_INPUTS_NOT_READ_WHERE_NEEDED
   :statement: Agconflo shall take the argument of a parameter part by part where its instance's binding says argument and each in place of a source, keep the parameter among those the workflow takes, and refuse to start a run given no list for it.

   Written ``one = { argument = true, each = true }``, with whatever else goes
   beside ``each``. The parameter is still one that nothing binds
   (``DEC_SIGNATURE_WITH_ENDINGS``): an invoking step fills it, or ``--arg``.
   ``argument = true`` alone, or with a ``label``, is a parameter nothing
   binds, said in words. Each part is of the parameter's type, checked before
   any step runs: found by the step taking it, the run would have paid for
   every step before.

   The alternatives lose:

   - **``each = true`` alone.** A forgotten ``from`` would become a workflow
     asking its caller for a list.
   - **Said on the node type.** Whether a step goes through a list is the
     workflow's (``DEC_EACH_DECLARED_ON_THE_BINDING``).
   - **Taken so wherever a list is given.** The same workflow would run its
     step once or many times by what its caller happened to hand it.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: Each text given for a parameter taken part by part is one item
   :id: DEC_EACH_ARGUMENT_TEXT_AN_ITEM
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_174
   :supported_by: EVD_INPUTS_NOT_READ_WHERE_NEEDED
   :statement: Agconflo shall make the texts a person gives for a parameter whose argument is taken part by part the items of its list, in the order given, joined by a line end.

   ``--arg go it x --arg go it y`` is a list of two, and ``--arg go it x`` of
   one, so a workflow written to be invoked can be run alone. The texts of
   ``--arg-file`` come after those of ``--arg``, as any arguments' do. A text has no
   parts of its own, and given as it is would run the step for nothing
   (``EVD_TEXT_TAKEN_PART_BY_PART_GIVES_NOTHING``). No ``--arg`` for it is
   refused as for any parameter. Any other parameter takes one text, as before.

   The alternatives lose:

   - **Refused.** Such a workflow could be run by no person.
   - **One text split at its line ends.** An item may hold several lines, and
     a path or a title may be split by a line end nobody meant.
   - **A flag for the empty list.** No workflow has needed to be started with
     one; an invoking step hands one over as any list.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: A manifest says which parameter each parameter fills where its name does not
   :id: DEC_FILLS_SAID_WHERE_NAMES_DO_NOT
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_174
   :supersedes: DEC_PARAMETER_NAMES_ITS_INSTANCE
   :supported_by: EVD_INPUTS_NOT_READ_WHERE_NEEDED
   :statement: Agconflo shall have a parameter of an invoking node type fill the invoked workflow's parameter that the manifest entry's fills names for it, or, where fills leaves it out, the one left unfilled on the instance it is named as.

   ``DEC_PARAMETER_NAMES_ITS_INSTANCE`` left the mapping out until "a workflow
   is shown to need an instance with two parameters filled from outside", which
   one is. An entry is a manifest's path as before, or a table: ``edit = {
   manifest = "edit/manifest.toml", fills = { item = "edit.item", approach =
   "edit.approach" } }``. A parameter ``fills`` leaves out is named for its
   instance as before, which may then have one more parameter that another
   fills. Every parameter nothing binds is still filled by exactly one, of its
   type, and every mismatch refused before a run and named by ``check``.

   A name may hold a dot (``DEC_ROUTED_INPUT_BOUND_BY_TABLE``), so
   ``edit.item`` is looked up among the parameters the invoked workflow leaves
   unbound, and refused where it could be two of them.

   The alternatives lose:

   - **A table of ``instance`` and ``parameter`` for each.** Three words more
     for each fill, for a doubt no workflow has.
   - **Matched by parameter name alone.** Two instances of one node type share
     their parameters' names (``EVD_RUN_ENTRY_NAME_SHARED``).
   - **Said in the invoked workflow.** It does not know who invokes it, nor by
     what names.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: A workflow's ending gives an input of the step it ends at
   :id: DEC_ENDING_GIVES_AN_INPUT
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_174
   :statement: Agconflo shall let a workflow's ending name an input of the instance it ends at, and end the run there with the context that instance was given for it on the pass reaching the ending.

   ``proven = { from = "proves_it", input = "test", ending = "yes" }``: a
   judge says yes, and what the workflow gives is the thing judged. The same
   binding as anywhere (``DEC_INPUT_OF_ANY_STEP``), so an ending is held to
   the invoking node type's output by the input's type.

   The alternative loses:

   - **A step after the judge handing its input on.** It is the step without
     work this does away with.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".
