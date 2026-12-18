=====================
Code in workflow-edit
=====================

The code of the issue workflow's edit tool, built into its tool image, and the
decisions it follows. The tool is development tooling and meets no component
requirement, so each of its markers is a trace (``DEC_TRACE_MARKERS``), placed
on the item that follows the decision::

  // @<title>,<TRACE id>,trace,[],[<decision ids>]

The identifier is ``TRACE_`` followed by the module and a name for what the code
does there.

.. code_note:: How workflow-edit reads a need
   :id: NOTE_WORKFLOW_EDIT_DIRECTIVES

   A need is a directive starting at a line ``.. type:: title``; its options
   are the lines below it that start with ``:key:``, a line indented further
   continuing the option above it; its block ends before the first line, after
   the options and any body, that is not blank and is indented no further than
   the directive. The tool finds a need by its ``:id:`` option in every
   ``.rst`` document under the folder it is given, and refuses an id it finds
   no time or more than once, so a wrong match cannot change another need.

.. src-trace::
   :project: workflow-edit
