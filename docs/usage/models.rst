=======================
Writing a model mapping
=======================

How the models a workflow's roles are played by are named, in a file of the
machine's own, given with ``--models`` (``DEC_USAGE_IS_A_NEED_TYPE``).

.. usage:: A model mapping defines models and names the ones each role is played by
   :id: USE_MODEL_MAPPING
   :written_in: models
   :specified_by: CREQ_MODEL_MAP_ROLE_TO_MODEL, CREQ_MODEL_MAP_REFUSES_UNNAMESPACED, CREQ_MODEL_MAP_REFUSES_UNSET_VARIABLE, CREQ_MODEL_MAP_REFUSES_UNREADABLE, CREQ_MODEL_MAP_READS_PRICES, CREQ_MODEL_MAP_REFUSES_UNBOUNDED_PRICE, CREQ_HOST_SPEND_LIMIT, CREQ_MODEL_MAP_NAMES_UNPRICED_ROLE, CREQ_MODEL_MAP_REFUSES_BAD_ROLE, CREQ_MODEL_MAP_READS_CONTEXTS, CREQ_HOST_MOVES_ON, CREQ_MODEL_MAP_READS_DEVICES, CREQ_MODEL_MAP_READS_CEILINGS, CREQ_ROSTER_TELLS_CEILING_REACHED

   ``models`` defines each model under a name of the person's choosing, and
   ``roles`` gives each role the names of its models, the first preferred.
   A model is named with its provider, and a key is read only from the
   variable ``key_env`` names. ``RULE_MARKED_CACHE_THROUGH_ITS_ADAPTER``
   says which adapter to name a model through. ``price`` gives what a million
   tokens of request and of answer cost, and ``spend`` what a run may spend,
   in one currency of the person's choosing: a model priced at nothing is
   called without a bound, a priced one until the run has spent ``spend``,
   which a priced model needs, and one with no price is counted against the
   manifest's ``model_calls``. The steps of a run follow the same prices: a
   mapping whose roles name only priced models holds a run to no count of
   steps, and one with a role naming a model without a price holds it to the
   manifest's ``budget``. ``context`` gives the tokens a model holds: a
   request known to need as many or more goes past it to the next model of
   its role, and a request a model refuses as too long goes on to the next
   one the same. Models naming one ``device`` are loaded one at a time, as
   two presets of one local server are: they are switched only between
   requests, and kept on the later one while a call that outgrew the
   earlier goes on. ``max_tokens`` gives the most tokens one answer of a
   model may take, its thinking counted in: a guard against a call that
   never ends, set far above what any step needs. A call that reaches it
   fails the step, saying the model and the ceiling, and a model without
   one is sent none.

   .. code-block:: toml

      spend = 5.0                 # the prices below are examples, not any provider's
      [models]
      sonnet = { model = "anthropic::claude-sonnet-5", price = { input = 3.0, output = 15.0 } }
      qwen = { model = "openai::qwen3.8-27b-ridge", endpoint = "http://localhost:1234/v1/", key_env = "LM_API_TOKEN", price = { input = 0, output = 0 }, context = 65536, max_tokens = 32768 }
      mini = "openai::gpt-5-mini"

      [roles]
      drafting = ["sonnet"]
      asking = ["qwen", "sonnet"]
      judging = ["mini"]

.. usage:: A model mapping defines a decisions model for a role
   :id: USE_DECISIONS_MODEL
   :written_in: models
   :specified_by: CREQ_MODEL_MAP_READS_DECISIONS, CREQ_MODEL_MAP_REFUSES_BAD_DECISIONS_ENTRY, CREQ_ROSTER_SENDS_DECISION, CREQ_ROSTER_REFUSES_KIND_MISMATCH, CREQ_MODEL_MAP_REFUSES_BAD_ROLE

   A decisions model chooses among named options rather than writing text,
   and is asked with ``host.decide`` (``USE_SCRIPT_DECIDE``). The endpoint,
   ending in ``/``, and the key variable are both required. A role it plays
   names it alone.

   .. code-block:: toml

      [models]
      jev = { decisions = "~typesafe/jev-latest", endpoint = "https://openrouter.ai/api/alpha/", key_env = "OPEN_ROUTER_API_KEY" }

      [roles]
      routing = ["jev"]
