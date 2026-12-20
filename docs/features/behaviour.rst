======================
Running node behaviour
======================

The first feature in which a node does something: each activation a run hands
out is performed by running a script its node type was given, and the script's
result is what the run is told. Every requirement here derives from a goal in
``stakeholder/authoring``, ``stakeholder/context`` or ``stakeholder/execution``,
and each is written against the decisions in ``decisions/behaviour`` rather than
re-opening them.

What a script does not do here is what keeps this a slice. It reaches no
provider, no file and no clock, it activates no node twice
(``DEC_ACTIVATION_ONCE_PER_RUN``), and nothing it does is persisted. A script
performs an activation the way any caller of the run would
(``DEC_RUN_IS_DRIVEN``), so everything the run already guarantees - which node
may activate, what it is given, the four ways a run ends and the outputs it
refuses - holds unchanged, and nothing here restates it.

Each requirement was checked by hand against the question no rule can ask:
could this be false while its parent is true? The body of each says how. Two
parents are judgements rather than readings, and those bodies say why the parent
is the one it is: the instruction limit's and the refusal before a run starts.

Two statements were narrowed a day later by ``features/person``: a node type
the caller names as performed by a person has no script, and its activations
run none. Everything else here is unchanged by that.

The feature's architecture closes the file. It realises all seven requirements
and names the two components they are divided between, which are defined in
``components/behaviour``.

Five of the seven statements use the ``unwanted`` pattern and two
``ubiquitous``: what a node runs, and what it can read, are true of every
activation rather than triggered by something. That is the distribution a
feature made mostly of failure modes produces, and ``DEC_EARS_SIX_PATTERNS`` has
already been looked at again for a feature with the same shape.

.. feat_req:: A node does what its script says
   :id: FEAT_BEHAVIOUR_FROM_SCRIPT
   :derived_from: STKH_LIVE_BEHAVIOUR
   :ears_pattern: ubiquitous
   :verification_method: test
   :statement: Agconflo shall perform each activation of a node type its caller supplied a script for by running that script.

   The parent asks that behaviour change without recompiling the engine. This
   says how: the behaviour is text handed over when a run starts
   (``DEC_SCRIPTS_FROM_CALLER``), run as a Lua script (``DEC_BEHAVIOUR_IN_LUA``).

   It can be false while the parent holds. Plugins loaded from a library built
   separately change behaviour without recompiling the engine, and so meet the
   parent word for word, while still needing a compiler to change a node - the
   cost the parent was written to remove. So can a script read once and cached
   for the life of a process, which changes nothing until the process restarts.
   A script supplied with each run is one that a changed script reaches on the
   next run.

   The test is the parent's own claim made concrete: one build, two runs of one
   workflow with two different scripts for one node type, and two different
   results.

   Its statement lost "each activation" in #27, a closure its parent never made;
   kept under ``DEC_CHANGE_BEHAVIOUR_FROM_SCRIPT``.

.. feat_req:: A script's output is one context the run accepts
   :id: FEAT_BEHAVIOUR_ONE_CONTEXT
   :derived_from: STKH_ONE_OUTPUT
   :ears_pattern: unwanted
   :verification_method: test
   :statement: If a node's script returns other than one context the run accepts and an ending's name where its type has endings or that context alone where it has only an output or anything where it has none, then Agconflo shall fail that activation.

   The parent restricts a node to one output. A script is the first thing that
   can return any number of anything, and this is what the restriction means
   for it.

   It can be false while the parent holds. A host that takes the first of two
   values returned has restricted the node to one output, and has discarded the
   second without a word. One that turns a returned string into a context has
   given the node an output, of a type the host chose rather than the one
   declared. Both leave the parent met and the node's author misled.

   "That the run accepts" is what joins this to the run's own refusals: an
   output of the wrong type, or one the run already holds, is refused by the run
   (``CREQ_RUN_REFUSES_UNDECLARED_OUTPUT``, ``CREQ_RUN_REFUSES_HELD_IDENTIFIER``),
   and the script's activation then fails rather than being tried again, since a
   script run twice with the same inputs has no reason to answer differently.

   An ending's name is not an output: a node whose type declares endings
   returns it after its one context, and the run refuses a name its type
   does not declare (``FEAT_NODE_ENDS_IN_NAMED_WAYS``,
   ``DEC_CHANGE_BEHAVIOUR_ONE_CONTEXT_ENDINGS``).

   One output is not always a context. A node whose type declares no output
   has an output of another kind - a router's is the instances it names - so
   its script returns nothing. Revised under
   ``DEC_CHANGE_BEHAVIOUR_ONE_CONTEXT``: it had asked one context of every
   script, which is more than one output asks.

.. feat_req:: A script reads only what its activation carries
   :id: FEAT_BEHAVIOUR_READS_ONLY_ITS_INPUTS
   :derived_from: STKH_EXPLICIT_CONTEXT
   :ears_pattern: ubiquitous
   :verification_method: test
   :statement: Agconflo shall give a node's script nothing to read but the contexts its activation carries.

   The parent says what the engine gives a node. This says what a node can take,
   which is the half a script makes a question at all: a script is code, and
   code reaches for things.

   It can be false while the parent holds, in each of the ways measured. The run
   gives a node exactly what was wired to it, and a script given Lua's default
   state then reads files, the process's environment and the clock
   (``EVD_LUA_DEFAULT_STATE_EXPOSES``), draws numbers that differ from process to
   process (``EVD_LUA_RANDOM_PER_PROCESS``), or reads what the previous node's
   script left behind in a shared state (``EVD_LUA_SHARED_STATE_LEAKS``). None
   of those is a context, so none is anything the parent speaks of, and each is
   an input the node's output depends on that no wire shows.

   ``DEC_ENVIRONMENT_BY_NAME`` and ``DEC_STATE_PER_ACTIVATION`` are how it is
   met.

   It is not a claim that a script's output is a function of its inputs alone.
   The order ``pairs`` visits string keys in differed between processes
   (``EVD_LUA_ORDER_PER_PROCESS``), and a script can put its output together in
   that order. What this requires is that nothing reaches a script except
   through its activation - which the order of its own table's keys does not.

.. feat_req:: A script's error fails its activation and says what it was
   :id: FEAT_BEHAVIOUR_ERROR_CARRIED
   :derived_from: STKH_TYPED_FAILURE
   :ears_pattern: unwanted
   :verification_method: test
   :statement: If a node's script raises an error, then Agconflo shall fail that activation carrying the error's message.

   The parent says which failure occurred is reported when a node fails. A
   script's error is the commonest way a node will, and this is what reporting
   it means.

   It can be false while the parent holds. A failure that says "the script
   failed" has said which failure occurred at the level of the host - and told
   the person who wrote the script nothing about which line, or why. Carrying
   the message is what lets the script's author act on it.

   The message is all Lua has to carry, and not always that: an error raised
   with a table rather than a string renders as the table's address, which
   changes from run to run. That the failure is a script error rather than a
   limit or a wrong output is what is always carried, as its kind.

.. feat_req:: A script that runs too long is stopped
   :id: FEAT_BEHAVIOUR_INSTRUCTION_LIMIT
   :derived_from: STKH_STUCK_RUN
   :ears_pattern: unwanted
   :verification_method: test
   :statement: If a node's script executes more instructions than its limit allows, then Agconflo shall fail that activation.

   This derivation is a judgement, and the reason for the parent is worth
   giving. The parent reports a run in which no node can make further progress.
   A script in an endless loop is exactly that run: nothing is running that will
   ever finish, and because the run is waiting on an activation that never
   returns, it never gets the chance to say so. Nothing reports it at all.

   It can be false while the parent holds. The run's quiescence report
   (``CREQ_RUN_ENDS_QUIESCENT``) meets the parent for every run the engine can
   see into, and cannot see into an activation. ``STKH_STEP_BUDGET`` was the
   other candidate parent and is not true of it: the budget counts activations,
   and an endless script is one activation.

   Counted in instructions rather than time (``DEC_LIMITS_NOT_TIME``), so the
   same script stops at the same point on every machine.

.. feat_req:: A script that takes too much memory is stopped
   :id: FEAT_BEHAVIOUR_MEMORY_LIMIT
   :derived_from: STKH_TYPED_FAILURE
   :ears_pattern: unwanted
   :verification_method: test
   :statement: If a node's script allocates more memory than its limit allows, then Agconflo shall fail that activation.

   The parent says which failure occurred is reported when a node fails. A
   script allocating without limit does not fail in a way anything can report:
   the process runs out, and whatever stops it stops everything, the run and its
   record included.

   It can be false while the parent holds. Every failure a script can report
   about itself is reported, and the one that ends the process is not a failure
   anything is left to report. A limit turns it into an activation that failed,
   which is a failure the run carries like any other.

   It is a separate requirement from the instruction limit because the two are
   met separately and fail separately. Which one a script meets first depends on
   its shape and on the Lua version (``EVD_LUA_LIMITS_STOP``), and a host with
   only one limit has a script it cannot stop.

.. feat_req:: A run whose scripts cannot run does not start
   :id: FEAT_BEHAVIOUR_REFUSED_BEFORE_START
   :derived_from: STKH_WIRING_CHECKED
   :ears_pattern: unwanted
   :verification_method: test
   :statement: If a node type named by an instance of a workflow has no behaviour supplied for it or has a supplied behaviour found defective without running it, then Agconflo shall refuse to start the run.

   This derivation is a judgement too, and the reason for the parent is in its
   body: the value of refusing an invalid workflow before any node runs is that a
   mistake costs a rejection rather than half of an expensive run. A node type
   with nothing to perform it is that mistake, and so is one whose behaviour can
   be seen to be broken before it runs. Found when the node is reached, it costs
   every activation before it.

   It can be false while the parent holds. The wiring can be sound, so the
   parent is met and the run starts, and the fifth node then has nothing to run.
   ``STKH_EXPLICIT_CONTEXT`` and ``STKH_LIVE_BEHAVIOUR`` were the other
   candidates, and neither is about when a mistake is found.

   "Does not compile" is the whole of what can be known before a run without
   running any of the script (``EVD_LUA_COMPILES_WITHOUT_RUNNING``). A call to a
   function that does not exist compiles, and fails when the script runs, as a
   script error.

   Revised under ``DEC_CHANGE_BEHAVIOUR_REFUSED_BEFORE_START``. It had named the
   ways of supplying a behaviour that existed when it was written - a script,
   then a script or a person - as the only ones, which its parent never asked;
   it now names the property. A script is supplied by defining it and a person
   by naming the node type (``DEC_PERSON_NAMED_BY_CALLER``), and not compiling
   is what a script can be found defective by.

.. feat_arch:: Node behaviour splits into a behaviour set and a script host
   :id: ARCH_BEHAVIOUR
   :realises: FEAT_BEHAVIOUR_FROM_SCRIPT, FEAT_BEHAVIOUR_ONE_CONTEXT, FEAT_BEHAVIOUR_READS_ONLY_ITS_INPUTS, FEAT_BEHAVIOUR_ERROR_CARRIED, FEAT_BEHAVIOUR_INSTRUCTION_LIMIT, FEAT_BEHAVIOUR_MEMORY_LIMIT, FEAT_BEHAVIOUR_REFUSED_BEFORE_START
   :uses: COMP_BEHAVIOUR_SET, COMP_SCRIPT_HOST
   :statement: Agconflo shall allocate running node behaviour to the behaviour set and the script host.

   Two components, each answerable for what the other cannot guarantee:

   - The behaviour set answers for the scripts a run is given, before it starts.
     Whether every node type the workflow instantiates has exactly one script,
     and whether each compiles, are questions about the scripts and the
     definition together, answered once and before anything has run.
   - The script host answers for one activation: the state it runs in, what the
     script can reach there, the limits it runs under, and what becomes of what
     it returns. None of that depends on any other activation, and a fresh state
     for each (``DEC_STATE_PER_ACTIVATION``) is what makes that true rather than
     hoped.

   ``FEAT_BEHAVIOUR_FROM_SCRIPT`` is the one requirement split across both, and
   the split is the clearest statement of the division: that the script supplied
   is the only one for its node type is the set's, and that running it is how the
   activation is performed is the host's.

   What drives a run from its start to its ending - handing each activation the
   run offers to the host and telling the run what came back - is not a third
   component, for the reason ``ARCH_RUN`` dropped one: nothing about it is true or
   false taken alone. Every requirement it could carry is already the run's, the
   set's or the host's.

   The decisions this is built against are named here rather than linked:

   - ``DEC_BEHAVIOUR_IN_LUA``: the script is Lua 5.5.
   - ``DEC_BEHAVIOUR_OWN_CRATE``: both components live in ``agconflo-lua``, and
     ``agconflo-core`` gains no dependency.
   - ``DEC_STATE_PER_ACTIVATION``: the host creates a state for each activation.
   - ``DEC_ENVIRONMENT_BY_NAME``: the state holds named libraries, less what
     reads outside the activation or catches an error.
   - ``DEC_SCRIPTS_FROM_CALLER``: the set is given text and document names, and
     opens nothing.
   - ``DEC_SCRIPT_IS_THE_BODY``: the host runs the script itself, with the
     activation's inputs and the host functions as its arguments, so compiling
     it is the whole of what the set can check.
   - ``DEC_LIMITS_NOT_TIME``: the limits are instructions and memory.
   - ``DEC_HOST_FUNCTIONS_CONTEXT_API``: a script calls the context API and
     nothing else.
