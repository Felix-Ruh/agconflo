=======================
Writing a model mapping
=======================

How the models a workflow's roles are played by are named, in a file of the
machine's own, given with ``--models`` (``DEC_USAGE_IS_A_NEED_TYPE``).

.. usage:: A model mapping names the model each role is played by
   :id: USE_MODEL_MAPPING
   :written_in: models
   :specified_by: CREQ_MODEL_MAP_ROLE_TO_MODEL, CREQ_MODEL_MAP_REFUSES_UNNAMESPACED, CREQ_MODEL_MAP_REFUSES_UNSET_VARIABLE, CREQ_MODEL_MAP_REFUSES_UNREADABLE

   A model is named with its provider, and a key is read only from the
   variable ``key_env`` names. ``RULE_MARKED_CACHE_THROUGH_ITS_ADAPTER``
   says which adapter to name a model through.

   .. code-block:: toml

      [roles]
      drafting = "anthropic::claude-sonnet-5"
      asking = { model = "openai::qwen3.8-27b-ridge", endpoint = "http://localhost:1234/v1/", key_env = "LM_API_TOKEN" }

.. usage:: A model mapping names a decisions model for a role
   :id: USE_DECISIONS_MODEL
   :written_in: models
   :specified_by: CREQ_MODEL_MAP_READS_DECISIONS, CREQ_MODEL_MAP_REFUSES_BAD_DECISIONS_ENTRY, CREQ_ROSTER_SENDS_DECISION, CREQ_ROSTER_REFUSES_KIND_MISMATCH

   A decisions model chooses among named options rather than writing text,
   and is asked with ``host.decide`` (``USE_SCRIPT_DECIDE``). The endpoint,
   ending in ``/``, and the key variable are both required.

   .. code-block:: toml

      [roles]
      routing = { decisions = "~typesafe/jev-latest", endpoint = "https://openrouter.ai/api/alpha/", key_env = "OPEN_ROUTER_API_KEY" }
