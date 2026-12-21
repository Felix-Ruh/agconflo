====================================
Contexts many steps read: test cases
====================================

How each requirement of ``features/globals`` and ``components/globals`` is
checked.

.. test_case:: A workflow's globals are read with the instances supplying them
   :id: TEST_READER_GLOBALS_READ
   :verifies: CREQ_READER_READS_GLOBALS
   :test_kind: error_path
   :coverage: full

   ``globals`` written inline and as a table of its own: each type read with
   its instance in the order written, one naming no instance read as it is; a
   document without the key supplies none. ``globals`` not a table, an entry
   that is a table and a type of no name are each refused at their line and
   column, the message read as a sentence.

   Catches: the table passed over; an entry of another kind read or dropped;
   a fault placed elsewhere than where it is written.

.. test_case:: A workflow's globals are written back, entry by entry
   :id: TEST_WRITER_GLOBALS_WRITTEN
   :verifies: CREQ_WRITER_WRITES_GLOBALS
   :test_kind: positive
   :coverage: full

   A table of its own, with comments, is written back byte for byte, and so is
   one holding a comment and no entry. One entry given another instance keeps
   its place and its comment, one taken out goes and one added comes last;
   none left, the key goes; one again, it is written anew. Each is read back
   as the definition. One supplied three times is refused as one unwritable
   shape, the document left as it was.

   Catches: an entry dropped, kept past its removal or written over the
   comment beside it; a definition written that is read back otherwise.

.. test_case:: Each global a workflow supplies is made by its instance and read
   :id: TEST_WIRING_GLOBALS_CHECKED
   :verifies: CREQ_VALIDATOR_GLOBAL_SUPPLIED, FEAT_GLOBAL_UNSUPPLIED_REFUSED
   :test_kind: error_path
   :coverage: full

   A global read by a node type of the workflow, or by one a model may call,
   reports nothing, supplied by an instance or by none. An entry naming no
   instance, one making another type, a router, one declaring its failure and
   one with endings are each one defect; an entry nothing reads is one, beside
   its other fault; one global supplied three times is one. Each is read as a
   sentence. A supplier sharing its name with another instance is the shared
   name's one defect. A binding taking from a router the global that router
   reads is refused as taking an input it does not declare.

   Catches: an entry no run could supply let through; a global read by a
   called node type alone taken for one nothing reads; one fault hiding
   another; a router handing on a global.

.. test_case:: An instance off the run's one pass supplies no global
   :id: TEST_WIRING_SUPPLIERS_MADE_ONCE_CHECKED
   :verifies: CREQ_VALIDATOR_GLOBAL_MADE_ONCE, FEAT_GLOBAL_UNSUPPLIED_REFUSED
   :test_kind: error_path
   :coverage: full

   One workflow of a loop through a router, a list taken in rounds, a step
   that may fail and a list taken part by part. An instance with no input, the
   one gathering the parts and the one reading what the rounds left supply a
   global. One in the loop, one on the branch out of it, one reading the
   output of the step that may fail, one its failure, and each on the rounds'
   cycle are refused, the passes each runs on told as a sentence.

   Catches: a global made on several passes or on none let through; one made
   once refused for the list or the rounds before it.

.. test_case:: An instance waiting on a reader of its global supplies none
   :id: TEST_WIRING_SUPPLIER_WAITING_ON_A_READER_REPORTED
   :verifies: CREQ_VALIDATOR_SUPPLIER_WAITS_ON_NO_READER, FEAT_GLOBAL_UNSUPPLIED_REFUSED
   :test_kind: error_path
   :coverage: full

   A supplier reading its own global, by its node type or by one its model may
   call, and one waiting on a reader through a binding, two bindings, an
   order, a reader's call, a step of a list's rounds, and the supplier of
   another global, where each of the two suppliers waits on the other: each
   refused, naming the reader. One waiting on what reads nothing is not.

   Catches: a run that would end able to make no further progress let
   through, by any of the ways an instance waits.

.. test_case:: A node type's inputs each have a name of their own
   :id: TEST_WIRING_INPUTS_NAMED_ONCE_CHECKED
   :verifies: CREQ_VALIDATOR_INPUTS_NAMED_ONCE, FEAT_GLOBAL_UNSUPPLIED_REFUSED
   :test_kind: error_path
   :coverage: full

   A node type no instance is of, reading a global of its parameter's name and
   another listed three times: one defect for each, naming no instance, read
   as a sentence. One reading a global of its parameter's type, under another
   name, reports nothing.

   Catches: one input written over another of its name; a type taken for a
   name.

.. test_case:: An instance reading globals is offered once they are there
   :id: TEST_SCHEDULER_GLOBALS_GIVEN_ONCE_THERE
   :verifies: CREQ_SCHEDULER_GIVES_GLOBALS, CREQ_SCHEDULER_WAITS_FOR_GLOBALS
   :test_kind: error_path
   :coverage: partial

   An instance written first, its one parameter there, reads a global made by
   an instance written last and one given to the run. It is not offered while
   the first is missing, the supplier being offered instead, nor where the
   second is not given. Given both, its activation carries its parameter and
   then the two contexts themselves, named by their types in the order its node
   type lists them, which is not the order they came in.

   Catches: a reader run before its supplier because it is written first; a
   global missing without a word; the wrong one of two given.

.. test_case:: An instance whose model may call a reader waits for its globals
   :id: TEST_SCHEDULER_CALLED_TYPES_GLOBALS_AWAITED
   :verifies: CREQ_SCHEDULER_WAITS_FOR_GLOBALS, CREQ_SCHEDULER_GIVES_GLOBALS
   :test_kind: error_path
   :coverage: partial

   An instance whose node type reads no global and whose model may call one
   reading ``issue`` is not offered before ``issue`` is made. Once it is, it is
   offered and given nothing.

   Catches: a call made to a step whose global is not there yet; a caller given
   what it did not declare.

.. test_case:: Every activation of a run reads one context of a global
   :id: TEST_RUN_ONE_GLOBAL_FOR_EVERY_ACTIVATION
   :verifies: CREQ_SCHEDULER_GIVES_GLOBALS, CREQ_RECORD_HOLDS_GLOBALS, FEAT_GLOBAL_GIVEN_TO_ITS_READERS
   :test_kind: positive
   :coverage: full

   A loop going round three times through a router, and a list taken part by
   part in three rounds, every node type of either reading one global an
   instance written last supplies and one given to the run: the supplier runs
   once and first, and every other activation, the router's and each part's
   among them, ends with the same two contexts by identifier. Resumed from every
   record taken on the way, before each step and while an activation was
   outstanding, each run offers the rest with the same inputs and ends with the
   same result.

   Catches: a global made anew for a pass, a round or a part; one lost or
   renumbered by a resume.

.. test_case:: A called step is given the globals its own node type reads
   :id: TEST_RUN_CALLED_TYPE_GIVEN_ITS_GLOBALS
   :verifies: CREQ_RUN_GIVES_CALLED_GLOBALS, CREQ_SCHEDULER_WAITS_FOR_GLOBALS
   :test_kind: error_path
   :coverage: full

   A step whose model calls a node type reading one global of each source: the
   caller, written first, is offered after the supplier, and given neither. A
   call filling one as if it were a parameter is refused as filling an
   undeclared one; the call as declared is given its own two contexts and then
   both globals in the order listed.

   Catches: a called step run without its globals; a model writing one.

.. test_case:: An empty list's gathering waits for the global its instance reads
   :id: TEST_RUN_GATHERING_WAITS_FOR_A_GLOBAL
   :verifies: CREQ_SCHEDULER_WAITS_FOR_GLOBALS
   :test_kind: error_path
   :coverage: partial

   A list with no part, taken by an instance reading a global whose supplier is
   written last: the supplier runs, and then the list is gathered, where it
   would otherwise be gathered before any activation.

   Catches: a gathering handed over before the global is there.

.. test_case:: A global a list's instance supplies is what its parts made together
   :id: TEST_RUN_GLOBAL_GATHERED_FROM_A_LIST
   :verifies: CREQ_SCHEDULER_WAITS_FOR_GLOBALS, CREQ_SCHEDULER_GIVES_GLOBALS
   :test_kind: positive
   :coverage: partial

   A step written first reads what an instance makes of a list of two taken
   part by part: it runs after both parts and their gathering.

   Catches: the first part's output given as the global.

.. test_case:: A run given its globals amiss does not start
   :id: TEST_RUN_GLOBALS_GIVEN_AMISS_REFUSED
   :verifies: CREQ_RUN_REFUSES_UNGIVEN_GLOBAL, FEAT_GLOBAL_UNSUPPLIED_REFUSED
   :test_kind: error_path
   :coverage: full

   One global supplied by an instance and one by none, read by six instances
   and by a node type a seventh's model may call. Given exactly the second, the
   run starts. Given nothing, given it three times, given one of a type nothing
   reads and given the first too, each is refused with one sentence naming the
   global, and one not given the first five instances reading it and how many
   more. All at once, each is told, after a parameter nothing gives.

   Catches: a global left out found while running; one of two contexts dropped
   without a word; a misspelt type; a reader through a call not named.

.. test_case:: A global sharing an identifier with another argument is refused
   :id: TEST_RUN_GLOBAL_SHARING_AN_IDENTIFIER_REFUSED
   :verifies: CREQ_RUN_REFUSES_SHARED_ARGUMENT_IDENTIFIER
   :test_kind: error_path
   :coverage: partial

   A parameter's argument and a global's made by two sources under one
   identifier: refused naming it. Under identifiers of their own, the run
   starts.

   Catches: a global let in beside the arguments unlooked at, one identifier
   then naming two contexts in the record.

.. test_case:: A run's record holds its globals and resumes with them
   :id: TEST_RECORD_GLOBALS_RECORDED_AND_RESUMED
   :verifies: CREQ_RECORD_HOLDS_GLOBALS
   :test_kind: positive
   :coverage: full

   A run given one global, whose asker reads it and one an instance supplies
   and calls a step reading the first. Its record holds one ``[[global]]``
   naming the given context alone, no ``[[argument]]``, and each activation's
   inputs by name, the globals among them. Resumed while the call was
   outstanding, the called step is offered with what it had; resumed once
   ended, it writes the same record. A run given none writes the word nowhere.

   Catches: a global recorded as a parameter's argument; one missing from an
   activation's inputs; a call resumed without the called step's.

.. test_case:: A record whose globals the workflow would not take is refused
   :id: TEST_RECORD_GLOBALS_OTHERWISE_REFUSED
   :verifies: CREQ_RECORD_HOLDS_GLOBALS, CREQ_RECORD_REFUSES_WHAT_START_REFUSES, CREQ_RECORD_REFUSES_DIVERGENCE, CREQ_RECORD_REFUSES_UNREADABLE
   :test_kind: error_path
   :coverage: partial

   The record of a run given one global, changed to hold none, another one's
   context, and the same twice: each refused as its start would be. So is the
   record as it was where the workflow now reads that global nowhere or names
   an instance supplying it. Where another instance supplies the one an
   instance supplied, the reader's inputs are said to differ, with both
   contexts. An entry without its context, one naming no context held and one
   with another key are refused naming the key.

   Catches: a resumed run going on with other globals than it was started with.

.. test_case:: A script reads a global by its type beside its parameters
   :id: TEST_HOST_GLOBALS_BY_THEIR_TYPE
   :verifies: CREQ_HOST_RUNS_THE_SCRIPT, FEAT_GLOBAL_GIVEN_TO_ITS_READERS
   :test_kind: positive
   :coverage: partial

   A script reads ``given.issue``, made by a step written after it, and
   ``given["house rules"]``, given to the run, beside its parameter, each a
   context as its parameter is. A script whose node type declares neither is
   given nothing.

   Catches: a global read as nothing; one given to a script not declaring it.

.. test_case:: A node type invoking a workflow reads what that workflow needs
   :id: TEST_PROJECT_INVOKING_TYPE_READS_WHAT_IS_NEEDED
   :verifies: CREQ_PROJECT_HANDS_ON_GLOBALS, FEAT_GLOBAL_HANDED_ON
   :test_kind: positive
   :coverage: full

   Three workflows, the lowest reading two globals and one it supplies, the
   middle one supplying one of the two, the first reading one more and
   invoking itself: the node type invoking the lowest reads both by name, the
   one invoking the middle reads the one left, and the one invoking the first
   reads that and the first's own. The first needs two, each with its readers.
   No workflow's wiring has a defect. One the document lists as well is read
   once, in its place.

   Catches: a need lost between two workflows or asked of a run whose workflow
   supplies it; reading that does not end.

.. test_case:: A node type listing or naming a global amiss is refused at its manifest
   :id: TEST_PROJECT_MISMATCHED_GLOBALS_REFUSED
   :verifies: CREQ_PROJECT_REFUSES_MISMATCHED_GLOBALS, FEAT_GLOBAL_UNSUPPLIED_REFUSED
   :test_kind: error_path
   :coverage: full

   A node type invoking a workflow and listing a global that workflow supplies
   itself and one it reads nowhere, and one of a workflow invoking itself
   listing what nothing else in it reads: each refused with a sentence naming
   the manifest's line, the node type and the global, both of two told at once.
   A parameter named as a global two workflows need, one below the other, is
   refused in the workflow holding it, saying which instance to rename.

   Catches: a listed global dropped without a word; one justified by its own
   listing; two inputs of one name let through to a step.

.. test_case:: A step invoking a workflow that reads what it supplies is a defect
   :id: TEST_PROJECT_SUPPLIER_INVOKING_A_READER_REPORTED
   :verifies: CREQ_PROJECT_HANDS_ON_GLOBALS, CREQ_VALIDATOR_SUPPLIER_WAITS_ON_NO_READER
   :test_kind: error_path
   :coverage: partial

   A workflow takes a global from the step invoking another, a step of which
   reads that global: the wiring validator, given the workflow as it was read,
   reports the one step as supplying what it reads.

   Catches: a wait through an invoked workflow seen by nobody before the run
   ends unable to go on.

.. test_case:: A step two workflows deep reads the first run's globals
   :id: TEST_RUNNER_GLOBALS_HANDED_TWO_WORKFLOWS_DEEP
   :verifies: CREQ_RUNNER_HANDS_ON_GLOBALS, CREQ_RUNNER_GLOBAL_AS_TEXT, FEAT_GLOBAL_HANDED_ON
   :test_kind: positive
   :coverage: full

   A step of the first workflow and one two workflows below it read a text
   given to the run, spaces and line ends kept, and one the first workflow's
   last written instance makes. Each run's record holds what that run was
   given and not what its workflow supplies. Where the middle workflow supplies
   the second itself, the lowest reads that one and the first its own.

   Catches: a text changed on its way down; one run's context read where the
   workflow between supplies its own; a need written at no level going missing.

.. test_case:: A run of workflows two deep resumes with its globals from every state
   :id: TEST_RUNNER_GLOBALS_RESUMED_AT_EVERY_SAVED_STATE
   :verifies: CREQ_RUNNER_HANDS_ON_GLOBALS, CREQ_RECORD_HOLDS_GLOBALS, FEAT_GLOBAL_HANDED_ON
   :test_kind: positive
   :coverage: full

   The same three workflows, each step a tool fixing its command and naming the
   globals before its parameter. Every record is saved before each of the six
   steps, and the run resumed from each, as it was and with each invoked run
   begun by then at its end and not yet told of: every time the records come
   out as the uninterrupted run's, and only the steps left are performed.

   Catches: an invoked run resumed without its globals or given them twice; a
   resumed run giving its next invocation others.

.. test_case:: A run given its globals amiss is refused by name
   :id: TEST_RUNNER_GLOBALS_GIVEN_AMISS_REFUSE_THE_RUN
   :verifies: CREQ_RUNNER_GLOBAL_AS_TEXT, FEAT_GLOBAL_UNSUPPLIED_REFUSED
   :test_kind: error_path
   :coverage: full

   A run not given the one global it needs is refused naming it with its two
   readers, the instance invoking the workflow that needs it one of them; given
   it twice, given one nothing reads, one an instance supplies and one under an
   empty name, each is refused with its own sentence, and no record is left.
   Given an empty text, the run goes on with it.

   Catches: a run started without what a workflow below it needs; an empty text
   taken for none.

.. test_case:: A person, a router and a tool given its input are given globals
   :id: TEST_RUNNER_PERSON_ROUTER_AND_TOOL_GIVEN_GLOBALS
   :verifies: FEAT_GLOBAL_GIVEN_TO_ITS_READERS, CREQ_RUNNER_REFUSES_UNPASSED_GLOBAL
   :test_kind: positive
   :coverage: partial

   A read tool whose node type reads the global ``path`` and declares no
   parameter reads there. A person's router awaited and a person's step
   awaited after it are handed back with their parameter and then the globals
   each reads, the second's in the order its node type lists them.

   Catches: a person shown a step without what its node type reads; a global an
   action takes refused as no parameter.

.. test_case:: A tool not handed a global its node type reads is refused
   :id: TEST_RUNNER_UNPASSED_GLOBAL_REFUSED
   :verifies: CREQ_RUNNER_REFUSES_UNPASSED_GLOBAL, FEAT_GLOBAL_UNSUPPLIED_REFUSED
   :test_kind: error_path
   :coverage: full

   By a check: a fixed command naming one of the two globals its node type
   reads, one naming it misspelt, and a run tool given its command, each told
   the global it would drop, the misspelt argument besides. One naming every
   input, the globals first and last, is found nothing wrong with.

   Catches: a global dropped between the run and the command; one named under
   arguments refused.

.. test_case:: A workflow a model calls is given its globals and asked for none
   :id: TEST_RUNNER_CALLED_WORKFLOW_GIVEN_GLOBALS
   :verifies: CREQ_RUNNER_HANDS_ON_GLOBALS, CREQ_RUN_GIVES_CALLED_GLOBALS, FEAT_GLOBAL_HANDED_ON
   :test_kind: positive
   :coverage: partial

   A model calls a node type another workflow performs, a step of which reads a
   global. A run not given it is refused naming the calling instance. Given it,
   the model is offered the one parameter alone, and the call's answer holds the
   global's text.

   Catches: a called workflow started without its globals; the model asked to
   write one.

.. test_case:: What a withheld call reads is needed all the same
   :id: TEST_RUNNER_WITHHELD_CALLS_GLOBALS_STILL_NEEDED
   :verifies: CREQ_RUNNER_WITHHELD_CALLS_COUNTED, CREQ_RUNNER_DROPS_UNPROVIDED_CALLS
   :test_kind: error_path
   :coverage: full

   A model may call one tool, offered only where a setting is set, which alone
   reads a global. With the setting set and with it empty, a run not given the
   global is refused naming the caller, and one given it ends the same; the
   model is offered the tool in the first and nothing in the second.

   Catches: a run's globals turning on its grants.

.. test_case:: A run is given its globals by their type on the command line
   :id: TEST_COMMAND_GLOBALS_GIVEN_BY_THEIR_TYPE
   :verifies: CREQ_COMMAND_READS_GLOBALS, FEAT_GLOBAL_HANDED_ON, FEAT_GLOBAL_UNSUPPLIED_REFUSED
   :test_kind: positive
   :coverage: partial

   Through the binary: a step of the first workflow and one two workflows below
   read what a step written after them made, and the lowest reads a text given
   with ``--global`` and one given with ``--global-file``, its spaces, tab and
   line ends kept. Given none, one nothing reads, one twice, one an instance
   supplies, one under an empty name, and a file that is not there beside a
   parameter's and alone, each run is refused with status 4, its own sentence
   and no record. A type with no text exits with 2.

   Catches: a flag read and dropped; a file's text changed; a refusal that does
   not say which.

.. test_case:: check names the globals a run must be given and no other
   :id: TEST_COMMAND_NEEDED_GLOBALS_NAMED_BY_CHECK
   :verifies: CREQ_COMMAND_NAMES_NEEDED_GLOBALS
   :test_kind: positive
   :coverage: full

   The same workflows: ``check``, with and without ``--structure``, exits 0 and
   names the one global nothing supplies with the step invoking the workflow
   that needs it. The lowest workflow checked by itself needs both. Where a
   run would be refused, none is named.

   Catches: a need met by an instance told to whoever starts a run; one needed
   two workflows deep left for the run to refuse.

.. test_case:: check --structure prints each workflow's globals with what supplies them
   :id: TEST_COMMAND_GLOBALS_OF_EACH_WORKFLOW_PRINTED
   :verifies: CREQ_COMMAND_PRINTS_GLOBALS
   :test_kind: positive
   :coverage: full

   The same workflows printed: the first's two globals, one with the instance
   supplying it and one with null, and the two invoked workflows' own, both
   with null.

   Catches: a workflow's globals left out, or printed with an instance of
   another.
