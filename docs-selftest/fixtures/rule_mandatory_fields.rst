==============================
Fixture: rule_mandatory_fields
==============================

.. One need of every type with its mandatory fields missing, covering all nine
   mandatory-field rules. Ids and links are correct throughout, so the only
   defect in each need is the absent field - and `required` reports one
   diagnostic per missing FIELD, not one per need, which is why the golden file
   holds eighteen lines for nine needs.

   As in rule_id_prefix, the needs link to each other: a link rule checks its
   target's TYPE, which is right here even though the targets are themselves
   incomplete.

   Note what `required` means: the AUTHOR must have set the field. A default does
   not count as present, which is what makes these rules work at all.

.. stkh_req:: No statement, no stakeholder
   :id: STKH_NO_FIELDS

.. feat_req:: No statement, pattern or verification method
   :id: FEAT_NO_FIELDS
   :derived_from: STKH_NO_FIELDS

.. feat_arch:: No statement
   :id: ARCH_NO_FIELDS
   :realises: FEAT_NO_FIELDS
   :uses: COMP_NO_FIELDS

.. comp:: No crate
   :id: COMP_NO_FIELDS

.. comp_req:: No statement or pattern
   :id: CREQ_NO_FIELDS
   :derived_from: FEAT_NO_FIELDS
   :allocated_to: COMP_NO_FIELDS

.. test_case:: No kind or coverage
   :id: TEST_NO_FIELDS
   :verifies: CREQ_NO_FIELDS

.. dec:: No statement, status or date
   :id: DEC_NO_FIELDS
   :decided_in: PR_1

.. evd:: No observation, kind or date
   :id: EVD_NO_FIELDS

.. impl:: No code url
   :id: IMPL_NO_FIELDS
   :implements: CREQ_NO_FIELDS

.. test_run:: No outcome
   :id: RUN_NO_FIELDS
   :executes: TEST_NO_FIELDS

.. trace:: No code url
   :id: TRACE_NO_FIELDS
   :follows: DEC_NO_FIELDS

.. pull_request:: The pull request the decisions above were made in
   :id: PR_1
