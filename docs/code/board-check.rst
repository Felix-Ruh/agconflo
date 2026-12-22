===================
Code in board-check
===================

The code of the tool proving a workflow's planning board and the needs
recording it map one to one (``DEC_BOARD_CHECKED_BY_A_WORKSPACE_TOOL``), run
by ``scripts/board-check.sh``, and holding the workflow as built to those
needs (``DEC_BUILT_CHECKED_BY_THE_BOARD_TOOL``). The tool is development
tooling and meets no component requirement, so each of its markers is a
trace (``DEC_TRACE_MARKERS``), placed on the item that follows the
decision::

  // @<title>,<TRACE id>,trace,[],[<decision ids>]

The identifier is ``TRACE_`` followed by the module and a name for what the code
does there.

.. code_note:: What board-check expects of each element
   :id: NOTE_BOARD_CHECK_EXPECTED

   Left out: the section titled "Legend" and all inside it, a text lying in
   no section, which is a heading, and an arrow from or to either. Each
   other element is one need naming it in ``board``: a block a ``step``,
   whose ``step_kind`` its shape and colour give as the legend draws them; a
   section a ``part``, ``suggested_for_each`` where blue, ``for_each`` where
   its title begins "For each" or "Each", ``phase`` where no section holds
   it, else
   ``group``; an arrow a ``flow``, ``asks`` where coloured as the legend's
   asking arrow, ``from_back`` where dashed, ``orders`` where unlabelled,
   else ``hands_on``, ``carries`` its label, ``leaves`` and ``enters`` its
   ends; a text a ``mark``. A step's, a part's and a mark's ``title`` is its
   text's first line without ``**`` and " (new)", its body the whole text,
   and ``within`` the smallest section holding it whole; one lying across a
   section's edge is named. A text is placed by its corner, a block and a
   section by their box.

.. code_note:: What board-check built expects of each need
   :id: NOTE_BUILT_CHECK_EXPECTED

   Each instance, binding, order, section and ending of the structure
   ``check --structure`` prints names in its ``label`` the ids of the needs
   it builds, separated by blanks; one naming nothing, an id no need has,
   or a note's, a mark beginning "**Net:**", is refused. A step is built by
   exactly one instance, and by an ending besides where its text names
   one: a model or code step a script or an instance invoking a workflow, a
   tool step a tool naming no secret, a GitHub step a tool naming one, a
   person step a person's step, a model or code fork a router or a step
   whose node type names endings, an ask a person's router with a default. A
   phase or a group is built by
   one section; a loop by one instance invoking a workflow, which takes one
   list part by part or goes round by one of its own endings. An instance is held by its section, else by the
   instance invoking its workflow, a section by the one it is within, else
   the same, each compared with the part the board draws it within. An
   arrow is built by bindings, or orders where it only orders, and by
   endings passing it out of a workflow or ending the run at the text it
   enters, which the ending names too; each starts where what it reads is
   made, followed through an invoked workflow's output or the ending
   taken, and ends where it is given, followed through the parameter it
   fills, at the arrow's end or within it. Leaving a fork, a router's
   branch names the instance it goes on to, or the binding takes one of
   the fork's endings. A mark not a note is built by at least one element.

   What a binding reads is followed to what made it: through the input of a
   step it names, that input's own source, and out of an invoked workflow to
   what the invoking instance is given, as a binding taking the workflow's
   argument is; an ending passing on what a router was given likewise. An
   order starts at the ending it names, and one entering a step inside a loop
   stands on the loop's instance. A binding whose label names several
   arrows may hand on what was made further back than one of them starts: it
   starts at the start of one and ends at the end of another, and between
   them each arrow starts where the one before ends, in it or around it,
   none of them only ordering. So does one reading what a fork was given,
   whichever route the fork takes. Such a binding builds none of its arrows,
   which each need an element joining their own two ends. A binding labelled
   with a model or code fork, which it leaves by one of its routes, is a
   route only the fork's text names, and is refused where the board draws an
   arrow from the fork to what it gives to.

   A model step's instance names its script, read from the folder of the
   top manifest given with ``--root``, or for an invoked workflow from its
   manifest's folder there, with every module of its workflow that it
   requires, directly or through another. Together they ask a model,
   ``host.complete`` or ``host.decide`` in their text, and one of them holds
   the body of the question asked at the step, each run of blanks taken as
   one; the node type reads the global ``rules_`` and the question's activity
   without ``ACT_`` in lower case. At least one question is asked at a model
   step, and as many as its text counts, "3 model steps". A step asking
   several is an instance invoking a workflow, in which one instance asking a
   model is labelled with each, held as a step is, and every one asking a
   model is labelled so. A model step of one question and a code step may be
   such an instance too. Inside it no element names a need of the board but
   an instance the question it asks there, and one naming nothing is not
   refused. A code step asks no model, by its script, its modules or anything
   inside it.

   A decision with a ``value`` limits what it ``bounds``, once that is
   built. The ``rounds`` or ``most`` a binding takes is the value of the
   nearest decision bounding the loop its instance builds, the step it is
   inside of, or a part around either, and there is one; a decision bounding
   a part governs at least one such binding. A decision bounding a step that
   governs none is named by one line of the built workflow's scripts, in a
   comment after what sets the number: ``local tries = 3 --
   DEC_BOARD_EDIT_TRIES``. The value is a figure of the decision's statement
   and, where the bounded text on the board writes any, of that text. A step
   or a part whose text writes a limit, "3 tries", "2 no's", "3 at most", and
   a step's "top N", is bounded by a decision. A label naming a decision, or
   outside a block a question, is refused.

   A need is held once the section of its phase is declared, an arrow once
   both its ends' are, every need with ``--complete``; the others wait,
   counted for each phase.

.. src-trace::
   :project: board-check
