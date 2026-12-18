=============
Pull requests
=============

Each pull request of Agconflo's repository is a need, its id ``PR_`` and its
number, titled as the pull request is. Its body holds the plan of its work, and
every decision made in it names it by ``decided_in``
(``DEC_PULL_REQUEST_IS_A_NEED_TYPE``).

.. pull_request:: Keep each plan and its decisions in the graph, under a need for its pull request
   :id: PR_132

   **Scope.** The metamodel gains ``pull_request``, ``decided_in`` from a
   decision to one, ``issues`` on a pull request, and ``proposed`` as a
   decision's status. Every decision recorded so far is linked to the pull
   request whose merge first put it on main, and a schema rule then requires
   the link of every decision. Evidence is not linked to pull requests; the
   ruling named decisions.

   **Build order.**

   1. The type, the link, the field and the status, with the rules on a pull
      request's id and on the link's target and count, and their fixtures;
      the decisions and rules of this plan; this need. Verified by the
      self-test, ``ubc check``, ``ubc format`` and the Cypher gates.
   2. The pull requests of the 385 decisions recorded before, as needs, each
      decision linked to its own, and the rule requiring the link, with its
      fixture; the trace as evidence. Verified by the same, and by counting
      decisions without the link (none) against decisions in the graph.

   **Pitfalls.**

   1. A decision whose id was added to main by two commits, moved or
      renamed, traced to the wrong pull request: the first commit on main's
      first-parent line adding its ``:id:`` line is taken, the one that
      recorded it.
   2. A merge commit whose subject names no pull request, as #2's: the
      pull request is found by its merge commit through ``gh``, not by its
      subject.
   3. A schema rule requiring the link added before the link is everywhere:
      every check fails. It comes in the second commit, with the links.
   4. Fixtures holding a decision failing the new rule for a reason not their
      own: each gets a pull request and the link, and the blessed diff is
      read line by line (``RULE_READ_THE_BLESSED_DIFF``).

   **Tests.** Each new rule and the ``issues`` pattern break once in
   ``rule_pull_request``: an id with another prefix, an id with no number, a
   decision decided in evidence, a decision decided in two pull requests,
   issues written without the repository; ``ok_pull_request`` holds a pull
   request working on two issues with a proposed and an accepted decision.
   After the second commit, a decision with no ``decided_in`` breaks the
   presence rule.

   **Most likely wrong:** a decision traced to a pull request that only moved
   it. **Cannot be verified here:** that a decision first added to main was
   also decided there, rather than in a chat before. **Most likely to
   grow:** evidence and rules linked to their pull requests as well.
