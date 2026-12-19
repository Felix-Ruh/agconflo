===================
Code in board-check
===================

The code of the tool proving a workflow's planning board and the needs
recording it map one to one (``DEC_BOARD_CHECKED_BY_A_WORKSPACE_TOOL``), run
by ``scripts/board-check.sh``. The tool is development tooling and meets no
component requirement, so each of its markers is a trace
(``DEC_TRACE_MARKERS``), placed on the item that follows the decision::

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

.. src-trace::
   :project: board-check
