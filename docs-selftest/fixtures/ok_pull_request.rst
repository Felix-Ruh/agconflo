========================
Fixture: ok_pull_request
========================

.. A pull request working on two issues, holding its plan, with one decision
   proposed in it and one accepted: no diagnostic.

.. pull_request:: A pull request working on two issues
   :id: PR_7
   :issues: Felix-Ruh/agconflo-issues#33, Felix-Ruh/agconflo-issues#29

   Its plan: the scope, the build order, the pitfalls and the tests.

.. dec:: A decision proposed in it
   :id: DEC_PR_PROPOSED
   :dec_status: proposed
   :decided_on: 2026-12-18
   :decided_in: PR_7
   :statement: Agconflo shall name the pull request of a decision by a link.

.. dec:: A decision accepted in it
   :id: DEC_PR_ACCEPTED
   :dec_status: accepted
   :decided_on: 2026-12-18
   :decided_in: PR_7
   :statement: Agconflo shall keep the plan of a piece of work in its pull request's need.
