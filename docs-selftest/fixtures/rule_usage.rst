===================
Fixture: rule_usage
===================

.. The checks of a usage, each broken once, and the enum of written_in.
   Every need is otherwise conformant, so the only defect of each is the one
   its title names.

.. stkh_req:: A goal the requirement below serves
   :id: STKH_US
   :stakeholder: user
   :statement: Agconflo shall run a workflow from its documents alone.

.. feat_req:: Reading a manifest
   :id: FEAT_US
   :derived_from: STKH_US
   :ears_pattern: event
   :verification_method: test
   :statement: When a run is asked for, Agconflo shall read the documents its manifest names.

.. dec:: A decision, used as a target that is no requirement
   :id: DEC_US
   :dec_status: accepted
   :decided_on: 2026-12-12
   :decided_in: PR_1
   :statement: Agconflo shall name a workflow to the runner by a manifest.

.. evd:: A measurement, used as a target no usage may concern
   :id: EVD_US
   :evd_kind: measurement
   :observed_on: 2026-12-12
   :observation: A manifest naming two documents was read in 3 ms.

.. usage:: A usage whose id has the wrong prefix
   :id: USAGE_US_PREFIX
   :written_in: manifest
   :specified_by: FEAT_US

   .. code-block:: toml

      workflow = "flow.toml"

.. usage:: A usage saying nowhere it is written
   :id: USE_US_NOWHERE
   :specified_by: FEAT_US

   .. code-block:: toml

      workflow = "flow.toml"

.. usage:: A usage written in a place outside its enum
   :id: USE_US_BAD_PLACE
   :written_in: readme
   :specified_by: FEAT_US

   .. code-block:: toml

      workflow = "flow.toml"

.. usage:: A usage specified by nothing
   :id: USE_US_UNSPECIFIED
   :written_in: manifest

   .. code-block:: toml

      workflow = "flow.toml"

.. usage:: A usage specified by a decision alone
   :id: USE_US_BY_DECISION
   :written_in: manifest
   :specified_by: DEC_US

   .. code-block:: toml

      workflow = "flow.toml"

.. usage:: A usage specified by a requirement and a decision
   :id: USE_US_MIXED
   :written_in: manifest
   :specified_by: FEAT_US, DEC_US

   .. code-block:: toml

      workflow = "flow.toml"

.. usage:: A usage concerning a measurement
   :id: USE_US_WRONG_CONCERNS
   :written_in: manifest
   :specified_by: FEAT_US
   :concerns: EVD_US

   .. code-block:: toml

      workflow = "flow.toml"

.. pull_request:: The pull request the decisions above were made in
   :id: PR_1
