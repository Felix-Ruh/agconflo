=====================
Code in workflow-stub
=====================

The code of the tool standing in for what a development workflow reaches
outside itself, run by ``workflows/agconflo-workflow/commands/test.sh``: as
GitHub's API with ``github`` and as the web and a SearXNG with ``web``
(``DEC_COMMANDS_PROVED_AT_GITHUBS_NAME``). It is development tooling and meets
no component requirement, so each of its markers is a trace
(``DEC_TRACE_MARKERS``), placed on the item that follows the decision::

  // @<title>,<TRACE id>,trace,[],[<decision ids>]

The identifier is ``TRACE_`` followed by the module and a name for what the code
does there.

.. code_note:: How the stub of GitHub answers
   :id: NOTE_STUB_OF_GITHUB

   The repository is one of git's own, so each id it gives a blob, a tree or
   a commit is git's, and a tree is made in an index from its base, each
   entry put in or taken out. It refuses, with GitHub's status and words, a
   token of the app of another key or issuer, dated ahead or running out
   too late, a token without the repository or the permission a call needs,
   a branch there already or moved to what does not follow it, a pull
   request with no commit of its own or beside an open one, and a text
   longer than GitHub takes.

   ``faults.json``, read at each request, plans what goes wrong: a list,
   each entry ``on`` a method, a part of the path, its end where it ends in
   ``$``, and a text of the body; how many ``times``; and the ``status``,
   ``headers``, ``body`` or ``text`` answered, after ``sleep`` seconds, or
   ``drop`` for no answer at all. ``after`` has the call carried out first.
   ``requests.log`` holds a line for each call, ``state.json`` what is held
   now.

   Its TLS is an ``openssl s_server`` for each connection, which the stub
   hands the client's bytes: the workspace has no TLS server, and a client
   met without TLS would not show whether a call was lost before GitHub
   took it or after (``DEC_GITHUB_CALL_MADE_AGAIN``).

.. src-trace::
   :project: workflow-stub
