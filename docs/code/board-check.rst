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
   section a ``part``, ``suggested_for_each`` where blue, ``phase`` where no
   section holds it, ``for_each`` where its title begins "For each" or
   "Each", else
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
   one: a model or code step a script, a tool step a tool naming no
   secret, a GitHub step a tool naming one, a person step a person's step,
   a model or code fork a router or a step whose node type names endings,
   an ask a person's router with a default. A phase or a group is built by
   one section; a loop by one instance invoking a workflow and taking one
   list part by part. An instance is held by its section, else by the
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
   A model step's instance names its script, read from the folder of the
   top manifest given with ``--root``, or for an invoked workflow from its
   manifest's folder there, which asks a model, ``host.complete``
   or ``host.decide`` in its text, and holds the body of the one question
   asked at the step, each run of blanks taken as one; its node type reads
   the global ``rules_`` and the question's activity without ``ACT_`` in
   lower case. A code step's script asks no model. A label naming a
   question is refused.
   A need is held once the section of its phase is declared, an arrow once
   both its ends' are, every need with ``--complete``; the others wait,
   counted for each phase.

.. src-trace::
   :project: board-check
