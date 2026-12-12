===========================
Fixture: gate_usage_example
===========================

.. The fixture for the usage-example Cypher gate in scripts/gates/. Every need
   here is valid by every schema rule, so this file's golden records no
   diagnostics.

   Every need whose id contains _BAD_ must be reported, and no other. The
   controls show their example in a code block, of TOML and of a shell
   command; the offenders show none, or show it only as inline code or as a
   literal block that names no language.

.. stkh_req:: The goal the requirement below serves
   :id: STKH_GU
   :stakeholder: user
   :statement: Agconflo shall run a workflow from its documents alone.

.. feat_req:: Reading a manifest
   :id: FEAT_GU
   :derived_from: STKH_GU
   :ears_pattern: event
   :verification_method: test
   :statement: When a run is asked for, Agconflo shall read the documents its manifest names.

.. usage:: A manifest, shown in TOML
   :id: USE_GU_TOML
   :written_in: manifest
   :specified_by: FEAT_GU

   .. code-block:: toml

      workflow = "flow.toml"

.. usage:: A command, shown as a shell line
   :id: USE_GU_SHELL
   :written_in: command
   :specified_by: FEAT_GU

   A run is checked first.

   .. code-block:: sh

      agconflo check manifest.toml

.. usage:: A usage with prose and no example
   :id: USE_GU_BAD_PROSE
   :written_in: manifest
   :specified_by: FEAT_GU

   A manifest names the workflow document and the node type documents.

.. usage:: A usage with no body at all
   :id: USE_GU_BAD_EMPTY
   :written_in: manifest
   :specified_by: FEAT_GU

.. usage:: A usage with inline code only
   :id: USE_GU_BAD_INLINE
   :written_in: manifest
   :specified_by: FEAT_GU

   A manifest names its workflow as ``workflow = "flow.toml"``.

.. usage:: A usage with a literal block naming no language
   :id: USE_GU_BAD_LITERAL
   :written_in: manifest
   :specified_by: FEAT_GU

   A manifest::

      workflow = "flow.toml"
