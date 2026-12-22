======================================
Test cases of a model choosing a route
======================================

How each requirement in ``components/routing`` is to be checked, and how the
requirements every model call is held to are checked for a decision. Results
are never written here: they are imported from the test runner.

No case reaches a provider. Each points the roster at a stub on the loopback
interface that answers in the shape the decisions endpoint was measured
answering (``EVD_DECISIONS_MODEL_SHAPE``, ``EVD_DECISIONS_REFUSALS``) and
records what it was sent. That the endpoint keeps that shape is outside what a
test here can show, and no key is needed or held.

A case's id is the path of the Rust test that implements it, uppercased: the
host's in the module ``host``, the roster's in ``models``, a resumed script's in
``scripted`` and the model map's in ``model_map``; and, for taking a branch,
the reader's in ``reader``, the writer's in ``writer``, the validator's in
``wiring``, the run's in ``run`` and the record's in ``record``, all in
``agconflo-core``, and for branches meeting the scheduler's in ``scheduler``
too. Every failure mode listed in
``components/routing`` is named by the case that catches it.

.. test_case:: A script is given each question's choice and the answer as a context
   :id: TEST_HOST_DECISION_CHOSEN
   :verifies: CREQ_HOST_GIVES_CHOICE
   :test_kind: positive
   :coverage: full

   A script asking two questions of a stub that answers them in the reverse
   order. The table gives each question's option and confidence under its own
   name; the answer is a new context of the type the script named, holding the
   answers as the stub sent them.

   Catches: the choice given as text to parse; one question's choice given for
   another's; the answer's type chosen by the host.

.. test_case:: A decision with malformed questions fails and sends nothing
   :id: TEST_HOST_BAD_QUESTIONS_REFUSED
   :verifies: CREQ_HOST_REFUSES_BAD_QUESTIONS
   :test_kind: error_path
   :coverage: full

   Scripts asking with no question, with a question lacking instructions, with
   one option, with a number where an option's meaning goes, and with a key
   that is neither instructions nor options. Each fails as a script error
   naming its fault, and the stub receives nothing.

   Catches: the request sent and refused by the provider; a question with one
   option answered; a number taken as text.

.. test_case:: A decision asked where the instance declares calls fails and sends nothing
   :id: TEST_HOST_DECISION_WITH_CALLS_REFUSED
   :verifies: CREQ_HOST_REFUSES_CHOICE_WITH_CALLS
   :test_kind: error_path
   :coverage: full

   A script asking for a decision in an activation whose instance declares a
   call fails as a script error, and the stub receives nothing. The same
   script in an instance declaring none is answered: the control.

   Catches: the decision sent without the declared offer; the declared node
   types sent to a decisions model.

.. test_case:: Decisions count against the model call limit
   :id: TEST_HOST_DECISIONS_COUNTED
   :verifies: CREQ_HOST_MODEL_CALL_LIMIT
   :test_kind: error_path
   :coverage: partial

   Under a limit of two, a script making a chat call and two decisions fails as
   having exceeded its limit at the second decision, and the stub receives two
   requests.

   Catches: a decision a script could make without limit, spending beside the
   calls the limit bounds.

.. test_case:: A resumed decision is answered from its record, and a changed one diverges
   :id: TEST_SCRIPTED_DECISION_REPLAYED
   :verifies: CREQ_HOST_REPLAY_DIVERGED, CREQ_HOST_EXCHANGE_NAMES_THE_MODEL, CREQ_ROSTER_SAYS_WHICH_MODEL
   :test_kind: error_path
   :coverage: partial

   A run whose router decided, recorded and resumed: the decision's exchange
   names its role and the decisions model, and it is answered from the
   record and the stub receives nothing. Resumed with a script whose
   question's instructions differ by one word, it fails as diverged before any
   request.

   Catches: a question outside the window, which replay does not compare, and
   a resumed router given an answer to a question it did not ask.

.. test_case:: A decision reaches its endpoint's decisions path with its contexts whole
   :id: TEST_MODELS_DECISION_SENT_TO_ITS_ENDPOINT
   :verifies: CREQ_ROSTER_SENDS_DECISION
   :test_kind: positive
   :coverage: full

   A decision for a role mapped to a decisions model at the stub reaches the
   path ``decisions`` under the endpoint, carrying the model's name, the
   state's rendering as the state, and each question's rendering byte for byte
   under its name.

   Catches: the chat path used; a question rebuilt from its parts.

.. test_case:: A decision and a chat call each fail at a role mapped to the other kind
   :id: TEST_MODELS_KIND_MISMATCH_FAILS
   :verifies: CREQ_ROSTER_REFUSES_KIND_MISMATCH
   :test_kind: error_path
   :coverage: full

   A decision for a role mapped to a chat model, and a chat call for a role
   mapped to a decisions model: each fails naming its role, and the stub
   receives nothing.

   Catches: the mismatch sent; failed without the role.

.. test_case:: A decisions answer that does not answer what was asked fails the call
   :id: TEST_MODELS_BAD_DECISION_ANSWER_FAILS
   :verifies: CREQ_ROSTER_REFUSES_BAD_ANSWER
   :test_kind: error_path
   :coverage: full

   A stub answering one of two questions, and one choosing an option that was
   not asked: each call fails naming the question.

   Catches: an option not asked given to the script; a missing question given
   as nothing; failed without the question.

.. test_case:: A decisions refusal is carried with its role and status
   :id: TEST_MODELS_DECISION_REFUSAL_CARRIED
   :verifies: CREQ_ROSTER_PROVIDER_FAILURE
   :test_kind: error_path
   :coverage: partial

   A stub refusing a decision with 400 and a list of issues, 401, and 404 with
   a guardrail's reason, each as measured (``EVD_DECISIONS_REFUSALS``): each
   call fails carrying the role, the status and the message whole.

   Catches: a refusal from the decisions endpoint read as an answer, or its
   message cut to the status.

.. test_case:: A role mapped to a decisions model reaches it with its key
   :id: TEST_MODEL_MAP_DECISIONS_REACH_THEIR_MODEL
   :verifies: CREQ_MODEL_MAP_READS_DECISIONS
   :test_kind: positive
   :coverage: full

   A mapping giving one role a chat model and another a decisions model at the
   stub, each with its own key variable: a decision for the second reaches the
   stub's decisions path with that model's name and that key, and a chat call
   for the first reaches its own path.

   Catches: the decisions model's name read as a chat model's; the key taken
   from anywhere but the variable named.

.. test_case:: A decisions entry that is incomplete or also names a chat model is refused
   :id: TEST_MODEL_MAP_BAD_DECISIONS_ENTRY_REFUSED
   :verifies: CREQ_MODEL_MAP_REFUSES_BAD_DECISIONS_ENTRY
   :test_kind: error_path
   :coverage: full

   Entries naming both ``model`` and ``decisions``, a decisions model with no
   ``key_env``, with no endpoint, and with an endpoint lacking its last slash:
   each refuses the mapping at that entry's line.

   Catches: both names accepted; an endpoint without its slash accepted; a
   missing key variable read as an empty key.

.. test_case:: A node type's routes declaration is read
   :id: TEST_READER_ROUTES_READ
   :verifies: CREQ_READER_READS_ROUTES
   :test_kind: positive
   :coverage: full

   Types declaring ``routes = true``, ``routes = false`` and neither read as a
   router, not a router and not a router; ``routes = 1`` is refused at its
   value.

   Catches: the key read past; ``routes = false`` read as a router.

.. test_case:: A binding written as a table takes a router's input
   :id: TEST_READER_ROUTED_INPUT_READ
   :verifies: CREQ_READER_READS_ROUTED_INPUT
   :test_kind: positive
   :coverage: full

   ``input = { from = "router", input = "draft" }`` reads as the edge
   carrying ``router``'s input ``draft``, and ``hint = "writer"`` beside it as
   the edge carrying ``writer``'s output; a table missing ``input``, and one
   holding a key besides the two, are each refused at their place.

   Catches: the table read as an output of the instance it names; ``from``
   and ``input`` swapped.

.. test_case:: A binding taking an input its instance does not declare is reported
   :id: TEST_WIRING_ROUTED_INPUT_CHECKED
   :verifies: CREQ_VALIDATOR_ROUTED_INPUT
   :test_kind: error_path
   :coverage: full

   Bindings taking an input that a router, or a node that does not route, does
   not declare are each reported naming the binding; one taking a ``note``
   input into a ``diff`` parameter, of either, is reported as a disagreement;
   one taking a declared input of either into a parameter of its type passes.

   Catches: the binding passed; the input's type not compared.

.. test_case:: A router's node type declaring an output is refused
   :id: TEST_READER_ROUTER_OUTPUT_REFUSED
   :verifies: CREQ_READER_ROUTER_DECLARES_NO_OUTPUT
   :test_kind: error_path
   :coverage: full

   A node type declaring ``routes = true`` and an output is refused at the
   ``output`` key's line and column, its message saying a router makes none;
   one declaring ``routes = false`` and no output is refused for the missing
   key. The controls: a router declaring none reads with no output, and a
   node type that does not route reads the output it declares.

   Catches: the output read and ignored; a router read as needing an output;
   a node type that does not route read without one.

.. test_case:: Taking from a router anything but its inputs is a defect
   :id: TEST_WIRING_ROUTER_GIVES_ONLY_INPUTS
   :verifies: CREQ_VALIDATOR_ROUTER_GIVES_ONLY_INPUTS
   :test_kind: error_path
   :coverage: full

   One definition holding all three faults: a binding of a router's output,
   the router designated as the definition's output, and an instance
   declaring a call to the router's node type. All three are reported at
   once, each naming its place - the binding's instance and parameter, the
   call's instance and node type, the definition - and the binding's message
   says the router makes no output. The control: the router's input taken
   and another instance designated, no defect.

   Catches: a binding of a router's output passed; a router passed as the
   designated output; a call to a router passed; only the first such fault
   reported.

.. test_case:: A router's script names where its run goes
   :id: TEST_HOST_ROUTE_NAMED
   :verifies: CREQ_HOST_ROUTE_NAMED
   :test_kind: positive
   :coverage: full

   A router's script naming two instances and returning nothing, and one
   naming none: each activation is reported as the names in the order named,
   or none, and the run accepts it, which it would not with an output beside
   them. Named for both, both branches run, each given the input the router
   was given; named for none, the run goes nowhere from it.

   Catches: the names dropped; the names reported in another order; a
   context reported for the router all the same.

.. test_case:: A route named where none may be, or not named where one must be, fails
   :id: TEST_HOST_ROUTE_REFUSED
   :verifies: CREQ_HOST_REFUSES_ROUTE
   :test_kind: error_path
   :coverage: full

   A script of a node type that does not route calling ``host.route``; a
   router's script calling it twice; and one returning without calling it:
   each fails as a script error, and nothing is reported to the run.

   Catches: a transform's script routing; a router ending without a route read
   as every edge; the second naming kept.

.. test_case:: A router's inputs go only into the instances named
   :id: TEST_RUN_ROUTED_WALKS_CHOSEN
   :verifies: CREQ_RUN_WALKS_ROUTED
   :test_kind: positive
   :coverage: full

   A router given a draft and a review, bound by two branches - one taking its
   inputs ``review`` and ``draft``, the other its input ``review`` - and
   routed to the first: that branch is given the very review and draft
   contexts the router was given, by identifier, and the other is given
   nothing. Routed to both, both are given theirs.

   Catches: every edge walked; an input walked as a copy; the input of another
   pass walked.

.. test_case:: A route the run cannot take is refused
   :id: TEST_RUN_BAD_ROUTE_REFUSED
   :verifies: CREQ_RUN_REFUSES_BAD_ROUTE
   :test_kind: error_path
   :coverage: full

   An output reported for a router, a route naming an instance no edge from
   the router enters, and a route reported for a transform: each is refused
   naming the instance, nothing is walked, and the same activation is still
   outstanding. A route naming nothing is taken, and the run goes nowhere.

   Catches: a context taken for a router; a name no edge enters ignored; a
   transform's output walked only where named.

.. test_case:: A router's naming is kept and resumed
   :id: TEST_RECORD_ROUTES_KEPT
   :verifies: CREQ_RECORD_HOLDS_ROUTES, CREQ_RECORD_REFUSES_DIVERGENCE
   :test_kind: positive
   :coverage: full

   A run whose router named one of two branches, written once it has: the
   router's entry holds its instance, its route and its inputs, and no
   output. Resumed, the run offers the branch named and not the other. A
   record whose router's entry holds an output beside its route is refused
   as unreadable, at the entry; one naming an instance the workflow no longer
   has is refused as diverging at the router's report; and one recording one
   activation spent for its output and its route is refused, counting two
   reports.

   Catches: the entry resumed without its names; an output written for the
   router; a record naming an instance the workflow no longer has resumed;
   a route left out of the reports the activations spent are held to.

.. test_case:: A router's instance declares its branches
   :id: TEST_READER_BRANCHES_READ
   :verifies: CREQ_READER_READS_BRANCHES
   :test_kind: positive
   :coverage: full

   A router's instance declaring three branches, one of them empty, written
   as an inline table and as a table of its own: each reads the branches in
   the order written, each with its instances in the order written. An
   instance declaring none has none. A ``branches`` that is an array, a branch
   that is a string, and a branch holding a number are each refused at the
   value.

   Catches: the key read past; a branch's instances read out of order or one
   dropped.

.. test_case:: A router's branches are written back as declared
   :id: TEST_WRITER_BRANCHES_WRITTEN
   :verifies: CREQ_WRITER_WRITES
   :test_kind: positive
   :coverage: partial

   A document whose router's branches are a table of their own, with a
   comment and its own spacing, written back unchanged is the same text. With
   the branches changed and a new router added, both are written as the
   definition declares them and read back as the definition; with none
   declared, the key goes.

.. test_case:: Branches that are not the branches after a router are reported
   :id: TEST_WIRING_BRANCHES_CHECKED
   :verifies: CREQ_VALIDATOR_BRANCHES
   :test_kind: error_path
   :coverage: full

   A router whose edges enter two instances, each through its input,
   declaring a branch for one, a branch for both and an empty branch: no
   defect. The same router with one entered instance in no
   branch, a branch naming an instance no edge enters twice, a second branch
   naming the same instances in another order, and branches on an instance
   that does not route: each reported once, naming the router and what is at
   fault, in the definition's order.

   Catches: an entered instance left in no branch passed; a branch naming an
   instance no edge enters passed; a repeated branch passed; branches on a
   node that does not route passed.

.. test_case:: A router's naming that is no branch is refused
   :id: TEST_RUN_ROUTE_NOT_A_BRANCH_REFUSED
   :verifies: CREQ_RUN_REFUSES_UNDECLARED_BRANCH
   :test_kind: error_path
   :coverage: full

   A router whose edges enter two instances, with branches for one and for
   both, naming the other alone: refused, naming what was named and both
   branches, the router still the activation outstanding. Then naming both
   in another order, one twice: accepted, and each is given its own.

   Catches: a set of instances that is no branch walked; a branch named in
   another order refused.

.. test_case:: A router naming no branch fails, and a person naming none answers again
   :id: TEST_SCRIPTED_ROUTE_NOT_A_BRANCH_REFUSED
   :verifies: CREQ_HOST_REFUSES_PERSON_ROUTE_NOT_A_BRANCH, FEAT_ROUTE_IS_A_DECLARED_BRANCH
   :test_kind: error_path
   :coverage: full

   The review loop of ``TEST_SCRIPTED_REVIEW_LOOP``, its router's branches
   sending the draft back or on. A router's script naming both instances
   fails the router's activation with the run's refusal. A person answering
   the router's step with both is refused, nothing run and no record handed
   over, and answering again with one branch is taken.

   Catches: the whole run failed for what the person can answer again; the
   answer taken as given.

.. test_case:: A binding naming sources under nested routers is on the passes of each of them
   :id: TEST_SCHEDULER_ALTERNATIVES_PAIRED
   :verifies: CREQ_SCHEDULER_GIVES_WHICHEVER, CREQ_VALIDATOR_REPORTS_SHARED_SOURCES
   :test_kind: positive
   :coverage: full

   A loop whose body routes on ``confirmed`` and, inside its ``yes`` branch,
   on ``made``, its tally reading the test, ``made``'s input or
   ``confirmed``'s: the tally and the loop's router reading it are on the
   passes making any of the three, and nothing is reported. A chain of three
   routers each stopping into one report: the report on each way out.

.. test_case:: Each way out of a chain of early endings gives the report what it made
   :id: TEST_SCHEDULER_ENDINGS_MEET
   :verifies: CREQ_SCHEDULER_GIVES_WHICHEVER
   :test_kind: positive
   :coverage: full

   Three routers each in the previous one's ``go`` branch, each passing its
   input on ``stop`` to the report, the last committing on ``ok``: on each of
   the four ways out the report is given what that way made, a router's
   input at three depths or the last step's output.

.. test_case:: On every pass the binding is given the one source made, however the routes went
   :id: TEST_SCHEDULER_WHICHEVER_GIVEN
   :verifies: CREQ_SCHEDULER_GIVES_WHICHEVER
   :test_kind: property
   :coverage: full

   The loop of ``TEST_SCHEDULER_ALTERNATIVES_PAIRED`` run for any sequence of
   one to six passes, each confirmed or not and fixed or not, and again with
   its instances in reverse order: on every pass the tally is given the
   output made last by the step the routes went through, the test, the fix
   or the check.

   Catches: a source's context of another pass given, counted by the
   binding's passes rather than its own; a pass of an inner router counted as
   the outer one's. Each, reverted, fails this case.

.. test_case:: Sources of one binding that are not alternatives are reported
   :id: TEST_WIRING_UNSOUND_ALTERNATIVES_REPORTED
   :verifies: CREQ_VALIDATOR_REPORTS_SHARED_SOURCES
   :test_kind: error_path
   :coverage: full

   Around a router with a ``yes`` and a ``no`` branch: two sources one branch
   names, the same source twice, a source on the run's one pass, one on a
   loop's passes, sources under two routers side by side, a source under a
   router inside a branch beside one on that branch, a node on the loop its
   own source is on, and a router inside a branch with a branch making none
   of the sources and leading to no end: each reported once, naming the
   binding, its sources with their passes and which fault, the forgotten
   branch also as a whole sentence. The controls: one source on each branch;
   the forgotten branch's source named too; that branch naming no instance;
   a router's input taken on the branch naming the node; a first context
   declared beside sound sources; none reported. A source on a cycle nothing
   starts: the cycle alone reported.

   Catches: two sources one branch makes passed; a source on every pass
   passed beside one on a branch; sources under two routers passed; a
   forgotten branch passed; a branch naming no instance asked for a source;
   the defect without the binding or the passes.

.. test_case:: Each source a binding names is checked as one binding naming it would be
   :id: TEST_WIRING_ALTERNATIVE_SOURCES_CHECKED
   :verifies: CREQ_VALIDATOR_BINDING_RESOLVES, CREQ_VALIDATOR_TYPES_AGREE, CREQ_VALIDATOR_ROUTED_INPUT, CREQ_VALIDATOR_ROUTER_GIVES_ONLY_INPUTS
   :test_kind: error_path
   :coverage: full

   A second source naming no instance, one of another output type, a
   router's output and a router's input it does not declare: each the defect
   a binding naming it alone gives, with the binding's parameter, and nothing
   about the alternatives beside it.

   Catches: a later source left unchecked.

.. test_case:: A binding's later sources are edges like its first
   :id: TEST_WIRING_ALTERNATIVES_ARE_EDGES
   :verifies: CREQ_VALIDATOR_BRANCHES, CREQ_VALIDATOR_CYCLE_STARTED
   :test_kind: error_path
   :coverage: full

   A router's input taken only as a binding's second source, the node in no
   branch: reported as entered and in no branch. A cycle only a second source
   closes, no binding on it declaring a first context: reported.

   Catches: an edge out of a router that only a later source makes left out
   of the branch check; a cycle through a later source passed, and the run
   waiting for ever.

.. test_case:: A route into a node a later source enters is walked
   :id: TEST_RUN_ROUTED_INTO_AN_ALTERNATIVE
   :verifies: CREQ_RUN_WALKS_ROUTED, CREQ_RUN_REFUSES_BAD_ROUTE, CREQ_SCHEDULER_GIVES_WHICHEVER
   :test_kind: positive
   :coverage: full

   A node reading a branch's output or, on the other branch, the router's
   input as its second source: the route naming it is accepted, it is given
   the router's input and the run completes with its output; the other
   branch gives it the branch's output; naming nothing leaves the run
   quiescent, the branch's node and it waiting.

   Catches: an edge only a later source makes refused as no edge; something
   given on a pass the router went nowhere.

.. test_case:: A run with a binding naming alternatives resumes from any record of it
   :id: TEST_RECORD_RESUMES_ALTERNATIVES
   :verifies: CREQ_RECORD_CONTINUES_THE_RUN, CREQ_RECORD_REFUSES_DIVERGENCE
   :test_kind: positive
   :coverage: full

   A loop of three passes whose router sends the second straight to the
   tally: a record taken before every step and while each activation is
   outstanding resumes to the same activations with the same inputs and the
   same end. The record with the second tally's input changed to the first's
   is refused as diverging at the tally.

.. test_case:: A binding written with either names its sources in order
   :id: TEST_READER_EITHER_READ
   :verifies: CREQ_READER_READS_EITHER, CREQ_READER_READS_FIRST, CREQ_READER_FAULT_LOCATED
   :test_kind: error_path
   :coverage: full

   Two names around a router's input, in an inline table and in a table of
   its own: three sources read in order, the first as the binding's own, no
   first context and not taken part by part. ``first`` beside two sources is
   read as the binding's first context. Refused, each at its line and
   column and naming its key: ``each`` beside ``either``, ``from`` beside it,
   a ``first`` that is a string,
   one entry, none, a string where the array goes, a number among the
   entries, an entry table lacking ``input``, one holding ``each``, and one
   whose ``from`` is a number; the message of one entry read as a sentence.

   Catches: a source read past; ``each`` or ``first`` beside ``either``
   dropped; a binding of one source written a second way.

.. test_case:: A binding naming several sources is written as either, and read back
   :id: TEST_WRITER_EITHER_WRITTEN
   :verifies: CREQ_WRITER_WRITES
   :test_kind: positive
   :coverage: partial

   A document whose binding names a node and a router's input under
   ``either`` is written back unchanged byte for byte, comment and quotes and
   all. A source changed, and a new instance naming a router's input and a
   node, are each written as ``either``, the binding whole with its comment
   kept, the router's input as a table; a first context declared beside the
   sources is written after them; down to one source and none, the binding
   goes back to the name alone. Each time the document reads back as the
   definition.

   Catches: alternatives dropped on the way back, which reads back as a node
   given one branch's context only.

.. test_case:: Branches meeting run end to end through agconflo
   :id: TEST_COMMAND_BRANCHES_MEET_END_TO_END
   :verifies: FEAT_BINDING_TAKES_WHICHEVER, FEAT_ALTERNATIVES_CHECKED
   :test_kind: positive
   :coverage: full

   A router fixing a draft or not, and a result reading the fix or the
   router's input under ``either``: ``agconflo check`` passes it, a run on
   each branch gives the result what that branch made, and the record of
   each resumes to the same result. With both sources on one branch, the
   check and a run both refuse it with exit status 4, naming the binding and
   each source's passes, and the run leaves no record.

The cases that follow are whole runs in the module ``passes``, each in both
written orders and from every record, as in ``tests/repetition``.

.. test_case:: A loop is gone back to by several ways, each pass given what the way taken made
   :id: TEST_PASSES_SEVERAL_WAYS_BACK_RUN
   :verifies: CREQ_SCHEDULER_GIVES_WHICHEVER, CREQ_SCHEDULER_GIVES_FIRST
   :test_kind: positive
   :coverage: full

   An edit gone back to from a fork after its build, one after its review and
   a step behind a third: over five passes it is given its first context, a
   fork's input, the review's, that step's output and the first fork's input
   again.

   Catches: a way back's context of another pass given; a pass counted by
   one way back alone.

.. test_case:: One step after the bad exits of two loops runs on whichever was left badly
   :id: TEST_PASSES_EXITS_JOINED_RUN
   :verifies: CREQ_SCHEDULER_GIVES_WHICHEVER, CREQ_SCHEDULER_READS_ENDED_LOOP, FEAT_BINDING_TAKES_WHICHEVER
   :test_kind: positive
   :coverage: full

   Two loops in a row, each left well or badly; ``wrong`` reads whichever was
   left badly, and ``report`` that or the second's good exit. On each of the
   three ways out the report is given what that way made, ``wrong`` not run
   where neither was left badly.

   Catches: the steps on a branch the binding leaves uncovered refused, or
   its node waiting on them.

.. test_case:: Exits joined inside a loop and leading back round it run on the passes making one
   :id: TEST_PASSES_JOINED_EXITS_OF_A_LOOP_GO_BACK_ROUND_IT
   :verifies: CREQ_SCHEDULER_GIVES_WHICHEVER
   :test_kind: positive
   :coverage: full

   ``wrong`` reads the bad exits of two forks of a loop's body and leads back
   to its head, a third fork going back or on: over four passes it runs on
   the first and third, each time given that pass's draft.

   Catches: a pass that made none of them waited on, and ``wrong`` never run
   again.

.. test_case:: What a loop's exit led to is met with what each of its passes made
   :id: TEST_PASSES_EXIT_MET_BESIDE_EACH_PASS_OF_ITS_LOOP
   :verifies: CREQ_SCHEDULER_GIVES_WHICHEVER
   :test_kind: positive
   :coverage: partial

   A log reading the draft sent back or, on the last pass, what two steps
   after the exit made of it runs on each of three passes, and a step reads
   its last entry beside that exit's.

   Catches: a step after an exit forgetting which loop it left, its context
   then no alternative to the loop's.

.. test_case:: A router naming nothing is passed over by what reads its branches among others
   :id: TEST_PASSES_ROUTER_NAMING_NOTHING_PASSED_OVER_BY_ITS_JOINED_READERS
   :verifies: CREQ_SCHEDULER_GIVES_WHICHEVER
   :test_kind: error_path
   :coverage: partial

   A step reads a branch of a fork or one of a fork beneath it, which names
   nothing on the first pass: the step does not run on that pass, and runs on
   the next, given its context. Naming nothing on both, it never runs.

   Catches: the step held for ever on the pass nothing was made on.

.. test_case:: Two ways back one pass could both take are a defect
   :id: TEST_PASSES_WAYS_BACK_ONE_PASS_COULD_BOTH_TAKE_REFUSED
   :verifies: CREQ_VALIDATOR_REPORTS_SHARED_SOURCES
   :test_kind: error_path
   :coverage: partial

   A drafter gone back to by two forks side by side on its draft: refused, as
   an author reads it. The control: the second fork behind the first.

   Catches: two ways back that both can be taken passed, and one of the two
   contexts dropped.

.. test_case:: A branch the binding leaves out is a defect only where it leads to no end
   :id: TEST_PASSES_BRANCH_LEADING_TO_NO_END_REFUSED
   :verifies: CREQ_VALIDATOR_REPORTS_SHARED_SOURCES, FEAT_ALTERNATIVES_CHECKED
   :test_kind: error_path
   :coverage: full

   A step after the bad exits of two forks, a third branch of the second
   leading to a step nothing reads: refused, naming that branch and its
   router. The control: the same branch leading to an ending of its own, the
   forks' good exits accepted in both. The step reading those exits
   otherwise, and so run on that branch too, it is accepted where the step is
   an ending and refused where it is none.

   Catches: a forgotten branch passed; a branch the run goes on along
   reported; a text read otherwise taken for an end of the run.

.. test_case:: An ending a list goes on at is no branch left out of a binding of the others
   :id: TEST_PASSES_ENDING_A_LIST_GOES_ON_AT_NO_BRANCH_LEFT_OUT
   :verifies: CREQ_VALIDATOR_REPORTS_SHARED_SOURCES, CREQ_SCHEDULER_GIVES_ENDINGS_GONE_ON
   :test_kind: error_path
   :coverage: full

   A step reading what a list's items came to at the first ending or at one
   that stops the list, or another branch's note: sound where the list goes
   on at the ending between. The control: a list stopped at that one is
   refused, the ending named.

   Catches: an ending whose items come with the first's taken for a branch of
   its own, and the workflow refused for it.

.. test_case:: A hint made on one of two ways back is read on the pass it was made for and on no other
   :id: TEST_PASSES_HINT_READ_ON_THE_PASS_IT_WAS_MADE_FOR
   :verifies: CREQ_SCHEDULER_GIVES_OTHERWISE, CREQ_RUN_HOLDS_OTHERWISE, FEAT_TEXT_READ_OTHERWISE
   :test_kind: positive
   :coverage: full

   An edit gone back to by a fork's input alone or, on another branch, with a
   hint as well: over five passes it reads its first context, then the text,
   the first hint, the text and the second hint. It waits for each hint,
   though its history is there before it.

   Catches: the text given while the hint is still to come; an earlier hint
   read again.

.. test_case:: A hint stands beside a history of three ways back
   :id: TEST_PASSES_HINT_BESIDE_A_HISTORY_OF_SEVERAL_WAYS_BACK
   :verifies: CREQ_SCHEDULER_GIVES_OTHERWISE, CREQ_SCHEDULER_GIVES_WHICHEVER
   :test_kind: positive
   :coverage: full

   Two forks and a person's step behind a third each send an edit back, its
   history under ``either``, the hint the last one's alone: on each pass it
   reads the history of the way taken, and the hint on that one's.

.. test_case:: A step all of whose ways back are read otherwise goes round where one of them came
   :id: TEST_PASSES_EVERY_WAY_BACK_READ_OTHERWISE
   :verifies: CREQ_SCHEDULER_GIVES_OTHERWISE
   :test_kind: error_path
   :coverage: partial

   An edit's history and hint each made on a branch of its own and each read
   otherwise: it runs again on each of the two, reading the other's text,
   and not once the loop is left.

   Catches: the step gone round for ever on passes nothing came back on.

.. test_case:: A step on every pass reads a note on the passes that have one
   :id: TEST_PASSES_TEXT_READ_ON_EACH_PASS_A_STEP_WAS_PASSED_BY
   :verifies: CREQ_SCHEDULER_GIVES_OTHERWISE
   :test_kind: positive
   :coverage: partial

   Three passes, a fork leading to a note on the second: the step after both
   waits for the fork, reads the text on the first and third and the note on
   the second, whichever is written first.

.. test_case:: A loop left on one ending of a step reads both endings of another, and what only one led to otherwise
   :id: TEST_PASSES_OUTCOME_JUDGED_ON_BOTH_ENDINGS_OF_A_STEP
   :verifies: CREQ_SCHEDULER_GIVES_OTHERWISE, CREQ_SCHEDULER_GIVES_WHICHEVER, CREQ_SCHEDULER_GIVES_THE_ENDING_TAKEN
   :test_kind: positive
   :coverage: full

   A step ends well or badly, two more read a good end alone, one after the
   other, and a last one reads which end it was and both of those otherwise,
   then goes round again or leaves the loop by an ending of its own: over
   four passes it is given that pass's three, or the texts.

.. test_case:: A step off a loop waits for its end before reading otherwise what one exit leads to
   :id: TEST_PASSES_TEXT_READ_ONCE_A_LOOP_HAS_ENDED_THE_OTHER_WAY
   :verifies: CREQ_SCHEDULER_GIVES_OTHERWISE, CREQ_SCHEDULER_READS_ENDED_LOOP
   :test_kind: error_path
   :coverage: full

   A report reads its task, there at once, and why a loop was left badly: it
   runs after the loop, with the reason or, left well, with the text; and
   with the text where the loop was never entered.

   Catches: the text read before the loop has ended; the report held for
   ever by a loop left the other way or never entered.

.. test_case:: What rounds never begun would have made is read otherwise
   :id: TEST_PASSES_TEXT_READ_WHERE_ROUNDS_WERE_NEVER_BEGUN
   :verifies: CREQ_SCHEDULER_GIVES_OTHERWISE, CREQ_SCHEDULER_READS_ROUNDS_ONCE_ENDED
   :test_kind: positive
   :coverage: partial

   Rounds entered on one branch of a fork: on it their reader is given their
   result, on the other the text.

.. test_case:: What came of each ending a list goes on at is read otherwise in a loop entered on another's exit
   :id: TEST_PASSES_ENDINGS_A_LIST_GOES_ON_AT_READ_OTHERWISE_IN_A_LATER_LOOP
   :verifies: CREQ_SCHEDULER_GIVES_OTHERWISE, CREQ_SCHEDULER_GIVES_ENDINGS_GONE_ON, CREQ_SCHEDULER_KEEPS_ORDERS_AT_ENDINGS, CREQ_SCHEDULER_READS_ENDED_LOOP
   :test_kind: positive
   :coverage: full

   Entered once a first loop has ended, a loop of three passes judges a list
   whose items end at three endings: gone through past a broken item, stopped
   at an unreadable one, and empty. A step reading each of the three endings
   otherwise is given that pass's items of each, a list of none among them,
   or the text for the endings that pass did not reach; a step after the
   broken ones runs where the list was gone through.

   Catches: the text read in place of an empty list, or the items of an
   earlier pass; the stopped list's reader waiting for it to be gone through.

.. test_case:: Rounds of a list nothing stops run after another loop, their endings met with another branch
   :id: TEST_PASSES_ROUNDS_NOTHING_STOPS_AFTER_AN_EXIT_RUN
   :verifies: CREQ_SCHEDULER_LIST_NEVER_STOPS, CREQ_SCHEDULER_READS_ROUNDS_ONCE_ENDED, CREQ_SCHEDULER_GIVES_WHICHEVER, CREQ_RUN_ENDS_ONCE_ROUNDS_HAVE
   :test_kind: positive
   :coverage: full

   Once a loop has ended, one branch goes through a list in rounds, each item
   ending at one of two endings it goes on at; a step reads what ended at one
   of them, or the other branch's guess, and what ended at the other
   otherwise. Ended by what the rounds answer, the run goes through every
   round and ends with the last answer.

   Catches: the list taken for a fork, and its rounds refused; every item
   given for one ending's; the run ended after the first round.

.. test_case:: Loops in a row are left on a branch that ends the run
   :id: TEST_PASSES_LOOPS_LEFT_ON_A_BRANCH_THAT_ENDS_THE_RUN
   :verifies: CREQ_RUN_ENDS_ON_A_BRANCH, CREQ_SCHEDULER_READS_ENDED_LOOP, CREQ_VALIDATOR_REPORTS_SHARED_SOURCES
   :test_kind: positive
   :coverage: full

   Two loops in a row, each also left badly or by a branch naming no
   instance, on which the run ends; the second's good way out leads to a
   router alone, one of whose branches ends the run too. Each of the five
   ways out ends the run at its own ending with what that way made, and each
   record resumes so. The step reading what either was left badly with is no
   defect for the branches that end the run, at once or further on.

   Catches: a branch ending the run taken for one forgotten.

.. test_case:: A binding read otherwise whose source its reader has no pass for is a defect
   :id: TEST_PASSES_OTHERWISE_ON_THE_WRONG_PASSES_REFUSED
   :verifies: CREQ_VALIDATOR_OTHERWISE_FITS
   :test_kind: error_path
   :coverage: full

   A hint made on a way back that does not name the edit reading it, a step
   on one branch reading what the other makes, and one off a loop reading
   what its passes make: each refused as an author reads it, with the passes
   of the source and of the step.

   Catches: a hint nobody reads passed; a source never made on the step's
   passes passed; one pass's context read for all.

.. test_case:: What is read otherwise is read beside every kind of source
   :id: TEST_READER_OTHERWISE_READ
   :verifies: CREQ_READER_READS_OTHERWISE, CREQ_READER_FAULT_LOCATED
   :test_kind: error_path
   :coverage: full

   Beside an output, a router's input with a first context, an ending and
   two sources, each read as written, and a binding with a first context
   alone has none. A string in its place, a table without ``text``, and
   ``otherwise`` beside ``failure`` are refused at their place.

   Catches: the key read past; the text taken for the first context.

.. test_case:: What is read otherwise is written after the first context, and read back
   :id: TEST_WRITER_OTHERWISE_WRITTEN
   :verifies: CREQ_WRITER_WRITES_OTHERWISE, CREQ_WRITER_UNWRITABLE_REFUSED
   :test_kind: error_path
   :coverage: full

   A document declaring it, written back unchanged, is the same text.
   Declared after a first context and beside several sources, each is
   written and reads back; dropped, the key goes; beside a failure taken
   alone it is refused.

   Catches: the text dropped on the way out, or written where the reader
   refuses it.

.. test_case:: What a binding reads otherwise is in the record, and the resumed step is given that very context
   :id: TEST_RECORD_OTHERWISE_RECORDED
   :verifies: CREQ_RECORD_HOLDS_OTHERWISE, CREQ_RUN_HOLDS_OTHERWISE
   :test_kind: positive
   :coverage: full

   A step passed by its note reads the text: the record names it by the
   step's instance and parameter in a table of its own, at the version every
   record has, and the resumed step is given the context under the recorded
   identifier. The record of a workflow declaring none holds no such table.

   Catches: the text left out; an empty table in every record.

.. test_case:: A record whose text read otherwise is not the workflow's is refused
   :id: TEST_RECORD_CHANGED_OTHERWISE_REFUSED
   :verifies: CREQ_RECORD_REFUSES_CHANGED_OTHERWISE
   :test_kind: error_path
   :coverage: full

   The workflow declaring another text or none since, the record holding
   another, and its table renamed to the first contexts': each refused naming
   the step's parameter, the last as a first context nothing declares. The
   record as taken resumes.

   Catches: the declared text given in place of the recorded one.

.. test_case:: An edit with a hint on one way back runs end to end through agconflo
   :id: TEST_COMMAND_HINT_ON_ONE_WAY_BACK_END_TO_END
   :verifies: FEAT_TEXT_READ_OTHERWISE, CREQ_VALIDATOR_OTHERWISE_FITS, CREQ_COMMAND_PRINTS_STRUCTURE
   :test_kind: positive
   :coverage: full

   The shape of ``EVD_LOOPS_IN_A_ROW_REFUSED``: ``agconflo check`` refuses it
   without ``otherwise``, and with it where the branch making the hint does
   not name the edit, saying that the hint would go unread. With both,
   ``--structure`` prints the text, the run gives the hint to the pass after
   it alone, and the finished record resumes to the same result.
