======================================
Components of contexts many steps read
======================================

What each component does for a context many steps of a workflow read without a
wire drawn to each (``ARCH_GLOBALS``).

.. comp_req:: The instances supplying a workflow's globals are read
   :id: CREQ_READER_READS_GLOBALS
   :derived_from: FEAT_GLOBAL_GIVEN_TO_ITS_READERS
   :allocated_to: COMP_TOPOLOGY_READER
   :ears_pattern: event
   :statement: When a workflow document holds a globals table, Topology reader shall read each context type it names with the instance supplying it in the order written and refuse any other value where it is written.

   ``[globals]`` keys each context type to an instance's name, looked up
   nowhere (``CREQ_READER_NAMES_UNRESOLVED``).

   Failure modes:

   - **The table passed over**, its readers then taken for ones a run's
     arguments give.
   - **A value that is no name read**, as a table of ``from``, and its global
     supplied by nothing.

.. comp_req:: The instances supplying a workflow's globals are written back
   :id: CREQ_WRITER_WRITES_GLOBALS
   :derived_from: FEAT_GLOBAL_GIVEN_TO_ITS_READERS
   :allocated_to: COMP_TOPOLOGY_WRITER
   :ears_pattern: event
   :statement: When Topology writer writes a definition, Topology writer shall write each global it supplies with its instance, keep an unchanged entry as written, remove one no longer held and refuse one supplied twice.

   Failure modes:

   - **An entry dropped or kept past its removal**, the workflow then taking
     the global from the run or from an instance it no longer names.
   - **A comment lost** beside an entry nothing changed.
   - **One of two suppliers written and the other dropped** without a word.

.. comp_req:: An instance that cannot make a global is a defect
   :id: CREQ_VALIDATOR_GLOBAL_SUPPLIED
   :derived_from: FEAT_GLOBAL_UNSUPPLIED_REFUSED
   :allocated_to: COMP_WIRING_VALIDATOR
   :ears_pattern: unwanted
   :statement: If a definition supplies a global twice or from no instance of it or from one not making one output of that type or with no instance reading it, then Wiring validator shall report a defect naming that global.

   A router makes no output, and an instance declaring a failure or endings
   makes one on some of its branches (``DEC_GLOBAL_ONE_CONTEXT_A_RUN``). An
   instance reads the globals of its own node type and of each node type its
   model may call. Every such defect is reported at once, in the order the
   definition names its globals.

   Failure modes:

   - **An entry naming nothing let through**, its readers waiting for ever.
   - **An entry nothing reads let through**, a misspelt type then asked of
     the run as an argument.
   - **A global read only through a call taken for one nothing reads.**

.. comp_req:: A supplier not run exactly once is a defect
   :id: CREQ_VALIDATOR_GLOBAL_MADE_ONCE
   :derived_from: FEAT_GLOBAL_UNSUPPLIED_REFUSED
   :allocated_to: COMP_WIRING_VALIDATOR
   :ears_pattern: unwanted
   :statement: If an instance supplying a global runs on other passes than the run's one pass, then Wiring validator shall report a defect naming the instance, the global and the passes it runs on.

   On a cycle, on a router's branch, behind a step's failure or ending, or on
   a cycle run in rounds. One taking a list part by part on the run's one pass
   makes one composition, and one reading what rounds left runs once.

   Failure modes:

   - **A supplier on a loop let through**, its readers given whichever pass
     had been made.
   - **A supplier a route leaves out let through**, its readers waiting for
     ever.
   - **One gathering a list's parts refused**, though it makes one output.

.. comp_req:: A supplier waiting on a reader of its own global is a defect
   :id: CREQ_VALIDATOR_SUPPLIER_WAITS_ON_NO_READER
   :derived_from: FEAT_GLOBAL_UNSUPPLIED_REFUSED
   :allocated_to: COMP_WIRING_VALIDATOR
   :ears_pattern: unwanted
   :statement: If an instance supplying a global reads it or waits itself or through others on an instance reading it, then Wiring validator shall report a defect naming both instances and the global.

   It waits on what its bindings name, on what it comes after, and on the
   supplier of each global it reads. The reader named is the nearest.

   Failure modes:

   - **A wait through an order, a list in rounds, a call or another global
     missed**, the run ending unable to go on and naming neither.
   - **An instance reading the global after the supplier refused.**

.. comp_req:: A node type two of whose inputs share a name is a defect
   :id: CREQ_VALIDATOR_INPUTS_NAMED_ONCE
   :derived_from: FEAT_GLOBAL_UNSUPPLIED_REFUSED
   :allocated_to: COMP_WIRING_VALIDATOR
   :ears_pattern: unwanted
   :statement: If a node type reads a global named as one of its parameters is or lists a global twice, then Wiring validator shall report a defect naming the node type and the global.

   A step is given each input under its name
   (``DEC_GLOBAL_GIVEN_AS_AN_INPUT``). Every node type the definition carries
   is looked at, one no instance is of too.

   Failure modes:

   - **One input written over the other**, the step given the wrong one.
   - **A global whose type a parameter also has refused**, though their names
     tell them apart.

.. comp_req:: An activation is given each global its node type reads
   :id: CREQ_SCHEDULER_GIVES_GLOBALS
   :derived_from: FEAT_GLOBAL_GIVEN_TO_ITS_READERS
   :allocated_to: COMP_RUN_SCHEDULER
   :ears_pattern: event
   :statement: When an instance whose node type reads globals is offered, Run scheduler shall give its activation the run's one context of each after its parameters, named by the global's type and in the order the node type lists them.

   The run's one context is what the instance the workflow names for the type
   made, or where it names none the argument given for it
   (``DEC_GLOBAL_ONE_CONTEXT_A_RUN``). Every pass, round and part of a list is
   given the same one, under one identifier.

   Failure modes:

   - **A second context of one global**, by a copy or by another pass: a
     record then names two where the run had one.
   - **A global among the parameters**, moving what a step reads in the order
     its node type declares it.
   - **A step given a global its node type does not list**, as one whose model
     may call a step reading it.

.. comp_req:: A reader of a global waits until it is there
   :id: CREQ_SCHEDULER_WAITS_FOR_GLOBALS
   :derived_from: FEAT_GLOBAL_GIVEN_TO_ITS_READERS
   :allocated_to: COMP_RUN_SCHEDULER
   :ears_pattern: ubiquitous
   :statement: Run scheduler shall offer an instance's activation or gathering only once the run holds each global that its node type or a node type its model may call reads.

   A call is performed while its caller waits, so a global made after the
   caller started could not reach it (``DEC_GLOBAL_WAITED_FOR``).

   Failure modes:

   - **A reader written before the supplier offered first**, without the
     global.
   - **A caller offered before what a step it may call reads is there.**
   - **An empty list gathered before the global is there.** It has no
     activation to wait, and is gathered as soon as it is made.

.. comp_req:: A called step is given each global its node type reads
   :id: CREQ_RUN_GIVES_CALLED_GLOBALS
   :derived_from: FEAT_GLOBAL_GIVEN_TO_ITS_READERS
   :allocated_to: COMP_WORKFLOW_RUN
   :ears_pattern: event
   :statement: When its caller reports a call to a node type reading globals, Workflow run shall give the activation it offers for that call the run's one context of each after the call's own.

   The model is offered no parameter for a global, and a call filling one is
   refused as filling a parameter the node type does not declare
   (``CREQ_RUN_REFUSES_UNFILLED_CALL``).

   Failure modes:

   - **The called step run without it.**
   - **The caller's globals given in place of the called step's.**

.. comp_req:: A run is given each global nothing in its workflow supplies
   :id: CREQ_RUN_REFUSES_UNGIVEN_GLOBAL
   :derived_from: FEAT_GLOBAL_UNSUPPLIED_REFUSED
   :allocated_to: COMP_WORKFLOW_RUN
   :ears_pattern: unwanted
   :statement: If a run's arguments do not give each global its workflow reads and no instance supplies exactly once or give one that nothing reads or an instance supplies, then Workflow run shall refuse to start naming each such global.

   Such a global is part of the workflow's signature, as a parameter nothing
   binds is (``CREQ_RUN_REFUSES_UNFILLED_SIGNATURE``), and is refused beside
   those. One not given is named with the instances reading it, the first five
   and how many more.

   Failure modes:

   - **A global not given found while running**, the run ending able to make no
     further progress.
   - **One given for a type nothing reads let through**, a misspelt type then
     leaving its reader's unnamed.
   - **One given beside an instance supplying it**, and one of the two dropped
     without a word.

.. comp_req:: A run's record holds the globals it was given
   :id: CREQ_RECORD_HOLDS_GLOBALS
   :derived_from: FEAT_GLOBAL_GIVEN_TO_ITS_READERS, FEAT_RUN_RECORDED
   :allocated_to: COMP_RUN_RECORD
   :ears_pattern: ubiquitous
   :statement: Run record shall write each global a run was given as an argument in an entry of its own naming its context and resume the run given each such context again.

   ``[[global]]`` with ``context``, whose type says which global it is
   (``DEC_GLOBAL_ARGUMENTS_RECORDED_APART``). What an activation was given is
   among its inputs, those an instance supplied too, and a resume holds them to
   what the workflow would give (``CREQ_RECORD_REFUSES_DIVERGENCE``).

   Failure modes:

   - **A resumed run given none**, and refused for a global it was started
     with.
   - **A record disagreeing with the workflow resumed**: one holding none or
     another's, or one the workflow now reads nowhere or supplies itself.
   - **A run given none writing an entry**, so that every record changes.

.. comp_req:: A node type invoking a workflow reads the globals that workflow needs
   :id: CREQ_PROJECT_HANDS_ON_GLOBALS
   :derived_from: FEAT_GLOBAL_HANDED_ON
   :allocated_to: COMP_PROJECT_READER
   :ears_pattern: event
   :statement: When a manifest names a workflow for a node type, Project reader shall give that node type each global the workflow's nodes read and no instance of it supplies, those of each workflow it invokes in turn among them.

   After those its own document lists, and by name, so that what is read does
   not turn on where the manifests lie. A workflow invoking itself needs what
   its other nodes read and no more.

   Failure modes:

   - **Only what the invoked workflow's own steps read**, a step two workflows
     deep left without.
   - **What an invoked workflow supplies itself asked of the run invoking
     it.**
   - **A workflow invoking itself followed for ever.**
   - **One listed in the document and needed read twice.**

.. comp_req:: A node type's globals not matching the workflow it invokes are refused
   :id: CREQ_PROJECT_REFUSES_MISMATCHED_GLOBALS
   :derived_from: FEAT_GLOBAL_UNSUPPLIED_REFUSED
   :allocated_to: COMP_PROJECT_READER
   :ears_pattern: unwanted
   :statement: If a node type a workflow performs lists a global that workflow needs from no run or declares a parameter named as a global it needs, then Project reader shall refuse the manifest naming the node type and the global.

   Told beside every other mismatch
   (``CREQ_PROJECT_REFUSES_MISMATCHED_INVOCATION``). Such a node type's
   parameters are named for instances of the invoked workflow
   (``DEC_PARAMETER_NAMES_ITS_INSTANCE``), so the refusal says to rename that
   instance.

   Failure modes:

   - **A global listed and dropped at the invocation**, whoever wrote it
     believing it handed on.
   - **One only the node type's own listing makes its workflow read** taken
     for one it needs, where a workflow invokes itself.
   - **A shared name refused by the validator alone**, which knows nothing of
     the workflow whose instance has to be renamed.

.. comp_req:: A text given for a global is a context of its type
   :id: CREQ_RUNNER_GLOBAL_AS_TEXT
   :derived_from: FEAT_GLOBAL_GIVEN_TO_ITS_READERS
   :allocated_to: COMP_RUNNER
   :ears_pattern: event
   :statement: When text is given for a global, Runner shall supply the run a context of the type it names holding that text exactly and refuse one given under no name.

   Whether the run takes it is the run's to say
   (``CREQ_RUN_REFUSES_UNGIVEN_GLOBAL``).

   Failure modes:

   - **The text trimmed**, or its line endings translated.
   - **An empty name passed on or dropped**, where it is most likely a
     variable left unset in whatever starts the run.

.. comp_req:: An invoked run is given the globals it needs
   :id: CREQ_RUNNER_HANDS_ON_GLOBALS
   :derived_from: FEAT_GLOBAL_HANDED_ON
   :allocated_to: COMP_RUNNER
   :ears_pattern: event
   :statement: When it starts a run of an invoked workflow, Runner shall give it each global that workflow needs as the text of the invoking step's input of that type.

   As an argument of the invoked run, so its record holds it
   (``CREQ_RECORD_HOLDS_GLOBALS``) and a run resumed from that record is given
   the same. A step a model called is performed the same way.

   Failure modes:

   - **The first run's context given to a workflow whose invoking one supplies
     its own.**
   - **A resumed invoked run given them anew**, beside those its record holds.
   - **One missing given as an empty text**, where the invoked run would refuse
     to start without it.

.. comp_req:: A tool not handed a global its node type reads is refused
   :id: CREQ_RUNNER_REFUSES_UNPASSED_GLOBAL
   :derived_from: FEAT_GLOBAL_UNSUPPLIED_REFUSED
   :allocated_to: COMP_RUNNER
   :ears_pattern: unwanted
   :statement: If a tool's node type reads a global that its fixed command names no argument for or its action takes no input of, then Runner shall refuse the run before any node runs naming the tool and the global.

   Beside a parameter left out (``CREQ_RUNNER_REFUSES_UNPASSED_PARAMETER``) and
   where it is found, and reported by a check. A fixed command names a global
   under its arguments as it names a parameter, and an action takes one named
   as its input is, a read's ``path`` say.

   Failure modes:

   - **The global dropped at the step**, whose command never sees what its node
     type says it reads.
   - **An argument naming a global refused** as naming no parameter.

.. comp_req:: The globals of a withheld call are still needed
   :id: CREQ_RUNNER_WITHHELD_CALLS_COUNTED
   :derived_from: FEAT_GLOBAL_UNSUPPLIED_REFUSED
   :allocated_to: COMP_RUNNER
   :ears_pattern: event
   :statement: When it drops a call a run does not provide, Runner shall keep the globals of the called node type among those the run needs.

   So what a run is given does not turn on its grants
   (``DEC_GLOBAL_WAITED_FOR``).

   Failure modes:

   - **A run given a global refused** on the one project whose grants withhold
     the only tool reading it.
   - **What ``check`` names and what a run takes differing.**
