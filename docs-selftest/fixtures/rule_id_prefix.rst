=======================
Fixture: rule_id_prefix
=======================

.. One need of every type whose id prefix disagrees with its type, so this
   fixture covers every id-prefix rule at once. Each need is otherwise fully
   conformant - every mandatory field present, every link pointing at a need of
   the right type - so the only thing wrong with any of them is the prefix.

   The needs link to each other rather than to a separate valid spine: a link
   rule cares about the TYPE of its target, and these are all of the right types
   despite their ids. That keeps the fixture to one need per type.

.. stkh_req:: A stakeholder requirement not called STKH
   :id: WRONG_STKH
   :stakeholder: maintainer
   :statement: Agconflo shall reject an id whose prefix disagrees with its type.

.. feat_req:: A feature requirement not called FEAT
   :id: WRONG_FEAT
   :derived_from: WRONG_STKH
   :ears_pattern: ubiquitous
   :verification_method: review
   :statement: Agconflo shall reject an id whose prefix disagrees with its type.

.. feat_arch:: A feature architecture not called ARCH
   :id: WRONG_ARCH
   :realises: WRONG_FEAT
   :uses: WRONG_COMP
   :statement: Agconflo shall check id prefixes in the schema layer.

.. comp:: A component not called COMP
   :id: WRONG_COMP
   :crate: agconflo-core

.. comp_req:: A component requirement not called CREQ
   :id: WRONG_CREQ
   :derived_from: WRONG_FEAT
   :allocated_to: WRONG_COMP
   :ears_pattern: ubiquitous
   :statement: A component not called COMP shall reject a mismatched id prefix.

.. test_case:: A test case not called TEST
   :id: WRONG_TEST
   :verifies: WRONG_CREQ
   :test_kind: error_path
   :coverage: full

.. dec:: A decision not called DEC
   :id: WRONG_DEC
   :dec_status: accepted
   :decided_on: 2026-08-18
   :decided_in: PR_1
   :statement: Agconflo shall reject an id whose prefix disagrees with its type.

.. evd:: Evidence not called EVD
   :id: WRONG_EVD
   :evd_kind: measurement
   :observed_on: 2026-08-18
   :observation: An id prefix disagreeing with its type was accepted before this rule.

.. impl:: An implementation not called IMPL
   :id: WRONG_IMPL
   :implements: WRONG_CREQ
   :code_url: https://example.invalid/src/lib.rs#L1

.. test_run:: A run not called RUN
   :id: WRONG_RUN
   :executes: WRONG_TEST
   :test_outcome: passed

.. code_note:: A note not called NOTE
   :id: WRONG_NOTE

.. trace:: A trace not called TRACE
   :id: WRONG_TRACE
   :follows: WRONG_NOTE
   :code_url: https://example.invalid/src/lib.rs#L1

.. pull_request:: The pull request the decisions above were made in
   :id: PR_1
