=================
Fixture: ok_usage
=================

.. The control for rule_usage: a usage specified by a feature requirement and
   a component requirement, concerning a tool, with its example, every link
   and field as intended, so this file's golden records no diagnostics.

.. stkh_req:: A goal the requirements below serve
   :id: STKH_OU
   :stakeholder: user
   :statement: Agconflo shall run a workflow from its documents alone.

.. feat_req:: Reading a manifest
   :id: FEAT_OU
   :derived_from: STKH_OU
   :ears_pattern: event
   :verification_method: test
   :statement: When a run is asked for, Agconflo shall read the documents its manifest names.

.. comp:: Project reader
   :id: COMP_OU
   :crate: agconflo-runner

.. comp_req:: The manifest is read
   :id: CREQ_OU
   :derived_from: FEAT_OU
   :allocated_to: COMP_OU
   :ears_pattern: event
   :statement: When a manifest is read, Project reader shall give the documents it names.

.. tool:: A tool the usage below needs
   :id: TOOL_OU

.. usage:: A manifest names a workflow's documents
   :id: USE_OU
   :written_in: manifest
   :specified_by: FEAT_OU, CREQ_OU
   :concerns: TOOL_OU

   .. code-block:: toml

      workflow = "flow.toml"
      types = ["types.toml"]
