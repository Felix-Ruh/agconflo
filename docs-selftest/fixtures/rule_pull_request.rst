==========================
Fixture: rule_pull_request
==========================

.. The checks of a pull request and of a decision's link to one, each broken
   once, and the pattern of issues. Every need is otherwise conformant, so the
   only defect of each is the one its title names.

.. pull_request:: A pull request, used as the target of the decisions below
   :id: PR_1

.. pull_request:: A second pull request, for a decision decided in two
   :id: PR_2

.. evd:: A measurement, used as a target that is no pull request
   :id: EVD_PR
   :evd_kind: measurement
   :observed_on: 2026-12-18
   :observation: A pull request named by a decision was found by one query.

.. pull_request:: A pull request whose id has the wrong prefix
   :id: PULL_3

.. pull_request:: A pull request whose id holds no number
   :id: PR_THREE

.. pull_request:: A pull request naming its issue without the repository
   :id: PR_4
   :issues: agconflo-issues#4

.. dec:: A decision decided in evidence
   :id: DEC_PR_IN_EVIDENCE
   :dec_status: accepted
   :decided_on: 2026-12-18
   :decided_in: EVD_PR
   :statement: Agconflo shall name the pull request of a decision by a link.

.. dec:: A decision decided in no pull request
   :id: DEC_PR_UNDECIDED
   :dec_status: accepted
   :decided_on: 2026-12-18
   :statement: Agconflo shall name the pull request of a decision by a link.

.. dec:: A decision decided in two pull requests
   :id: DEC_PR_TWICE
   :dec_status: proposed
   :decided_on: 2026-12-18
   :decided_in: PR_1, PR_2
   :statement: Agconflo shall name the pull request of a decision by a link.
