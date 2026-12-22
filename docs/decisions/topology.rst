==================================
Decisions about storing a workflow
==================================

How a workflow and the node types it is built from are written down, as
distinct from what a workflow is made of, which ``decisions/workflow`` settles.
These are the choices the loading slice is written against.

Unlike the decisions about what a workflow is, the first two here rest on
measurements, and ``evidence/topology`` holds them. Each was taken against a
named release, so re-opening either starts with re-measuring it. The next two are
judgements that follow from decisions already taken. The fifth rests on
measurements again, taken when the writer was about to be built on them, and
the sixth and seventh are judgements made so that a workflow can be held to
what it was built from. The eighth, a judgement too, is how an instance names
the instances it comes after.

.. dec:: Topology is stored as TOML
   :id: DEC_TOPOLOGY_IN_TOML
   :dec_status: accepted
   :decided_on: 2026-09-21
   :decided_in: PR_13
   :supported_by: EVD_TOML_KEEPS_UNKNOWN_KEYS, EVD_TOML_REFUSES_DUPLICATE_KEYS, EVD_TOML_EDIT_KEEPS_COMMENTS, EVD_FORMATS_LOCATE_FAULTS, EVD_JSON_KEEPS_LAST_DUPLICATE, EVD_RON_FLATTEN_REFUSES_STRUCTS, EVD_SERDE_YAML_DEPRECATED
   :statement: Agconflo shall store workflow topology and node type declarations as TOML documents.

   ``STKH_TOPOLOGY_AS_DATA`` names three things data is for: a graph checked
   before anything runs, an editor round-tripping a document without losing what
   it did not understand, and a machine changing it structurally. A fourth comes
   from ``STKH_MACHINE_AUTHORING``: a fault reported well enough for a model to
   correct itself. TOML is the one format measured doing all four. It keeps keys
   the model does not name, refuses a repeated name at the line and column where
   it repeats, locates every other fault the same way, and through ``toml_edit``
   an edit keeps every comment and line it did not touch.

   Three formats lost, each on a measurement rather than a preference:

   - **RON**, the notation written for Rust's own data model. Its struct syntax
     is refused outright once unknown keys are kept, so preserving them means
     writing RON as maps - JSON with trailing commas - and it then keeps the last
     of two duplicate names without a word.
   - **JSON**, which does most of what is asked, and silently keeps the last of
     two instances under one name or two bindings for one parameter. An instance
     disappearing without a report is the failure a validator exists to prevent,
     and recovering it would mean owning a map deserializer. That tool calls
     speak JSON decides nothing: an agent changes a workflow through tools acting
     on the model, and which text the model is stored as is the server's business.
   - **YAML**, whose serde crate of record is marked deprecated.

   The repository already writes its own configuration in TOML - the Cargo
   manifests, ``ubproject.toml``, the nextest and rustfmt settings - so a reader
   of this project already reads it.

   Two costs are accepted. Deep nesting is verbose in TOML, and a workflow is
   deliberately shallow - instances, their bindings, their parameters. And a
   repeated name is a fault in the text rather than a wiring defect, so it stops
   the load before validation and is reported alone. That is the one place a
   document gets refused for less than everything wrong with it, and it is the
   document being unreadable rather than the workflow being wrong.

   The measurements are of toml 1.1.6 and toml_edit 0.25.15. An implementation
   pins those exactly or re-measures first.

.. dec:: Every name is a table key
   :id: DEC_NAMES_AS_KEYS
   :dec_status: accepted
   :decided_on: 2026-09-21
   :decided_in: PR_13
   :supported_by: EVD_TOML_REFUSES_DUPLICATE_KEYS, EVD_TOML_ORDER_NEEDS_FEATURE, EVD_JSON_KEEPS_LAST_DUPLICATE
   :statement: Agconflo shall store each instance, binding, node type and parameter under its name as a table key.

   A name written twice is then a repeated key, and the parser refuses it at the
   line and column where it repeats. Two instances sharing one name - one of the
   shapes ``CREQ_VALIDATOR_BINDING_RESOLVES`` once left open - cannot be read from
   a document at all. Nor can a parameter bound twice, which
   ``DEC_BINDING_BY_PORT`` already says cannot happen, nor a parameter declared
   twice by one node type. Within one of a type's lists that is a repeated key;
   across its required and optional lists, which are two tables, the parser sees
   nothing wrong, and the reader refuses it instead
   (``CREQ_READER_FAULT_LOCATED``).

   The in-memory model is unchanged and still holds lists, because a definition
   built by other means can still carry any of those shapes. The validator
   reports the first two for that reason (``CREQ_VALIDATOR_INSTANCE_NAMED_ONCE``,
   ``CREQ_VALIDATOR_PARAMETER_BOUND_ONCE``).

   One cost is not optional to pay. Parameters are ordered
   (``DEC_DECLARED_PARAMETERS``), and a table keyed by name hands its keys on in
   the order written only when the parser is built with its ``preserve_order``
   feature and read into an order-keeping map. Without the feature the order is
   alphabetical and nothing says so (``EVD_TOML_ORDER_NEEDS_FEATURE``). An
   implementation reading through ``toml`` has to pin the feature - one reading
   through toml_edit has none to pin (``EVD_TOML_EDIT_KEEPS_ORDER``) - and either
   way a test has to read back a declaration written out of alphabetical order,
   because nothing else would notice.

   Arrays of tables, each entry carrying a ``name``, were the alternative. They
   keep order for free, and a repeated name passes the parser - which would need a
   check of its own and would leave the shape readable.

.. dec:: Node types live in documents of their own
   :id: DEC_TYPES_IN_OWN_DOCUMENTS
   :dec_status: accepted
   :decided_on: 2026-09-21
   :decided_in: PR_13
   :statement: Agconflo shall read node type declarations from documents of their own rather than from the workflows that use them.

   ``DEC_TWO_LAYERS`` at the level of files: a node type is defined once and
   used by as many workflows as want it. A workflow document names the types its
   instances are of, and never carries one.

   Which type documents are read is the caller's to say. There is deliberately no
   search path, directory convention or registry yet - each of those is a policy
   with requirements of its own, and none is needed to read a workflow.

   An instance of a type that none of the documents declares is not a fault in
   the text. It reads, and the validator reports it with everything else wrong
   with that workflow, as it already does. A type declared by two documents is
   the question this raises that TOML cannot answer, since the repetition spans
   two documents, and it is a requirement of its own.

   Declaring types inside each workflow was the alternative, and it is the one
   ``DEC_TWO_LAYERS`` turned down: every workflow using a type repeats it, and
   the copies drift.

.. dec:: A workflow names its output with one optional key
   :id: DEC_ONE_OUTPUT_KEY
   :dec_status: accepted
   :decided_on: 2026-09-21
   :decided_in: PR_13
   :statement: Agconflo shall read a workflow's designated output from one optional key naming a single instance.

   Designating two outputs becomes unwritable, which is stronger than reporting
   it. Designating none is an absent key, and it is deliberately not a fault in
   the text: the document reads, and the validator reports the signature defect
   together with every wiring defect beside it, as
   ``FEAT_WIRING_ALL_DEFECTS`` requires. A required key would refuse the
   document for its signature before its wiring was examined, which is the round
   trip that requirement exists to prevent.

   The in-memory model keeps its list of designated outputs. A definition built by
   other means - by an agent through tool calls, say - can still designate
   several, and the validator still refuses that.

   An array of outputs was the alternative. It keeps writable a defect the format
   can simply rule out.

.. dec:: A document keeps its own order
   :id: DEC_DOCUMENT_KEEPS_ITS_ORDER
   :dec_status: accepted
   :decided_on: 2026-09-21
   :decided_in: PR_14
   :supported_by: EVD_TOML_EDIT_TABLES_KEEP_PLACE, EVD_TOML_EDIT_WHOLE_TABLES
   :statement: Agconflo shall keep the order a workflow document gives its instances and bindings when writing a definition into it.

   An instance or binding the document already holds stays where it is written,
   and one the definition adds is appended after the others. So a definition
   written into a document and read back has the same instances and bindings, but
   in the document's order rather than its own, and "reads back as itself"
   (``FEAT_TOPOLOGY_WRITES``) compares them by name.

   Following the definition's order was the alternative, and it cannot be done
   in general. TOML writes a table's own keys before any of its sub-tables, so an
   instance written inline under ``[instances]`` always comes before one written
   as an ``[instances.x]`` header, whatever order a definition asks for - and
   reordering the keys of a document does not move the header tables it already
   holds (``EVD_TOML_EDIT_TABLES_KEEP_PLACE``). The order could only ever be
   followed for some documents, which makes it a promise nothing could rely on.

   Placing an added instance after the one before it in the definition, rather
   than at the end, was the narrower alternative. It can be done where a document
   writes every instance the same way (``EVD_TOML_EDIT_TABLES_KEEP_PLACE``), and
   not where it mixes the two. What it buys is where a new block lands in the
   text, which an editor with its own view of the graph does not need and a person
   can move.

   Nothing is lost by it. Instances and bindings are keyed by name
   (``DEC_NAMES_AS_KEYS``), and neither order carries meaning: which node runs
   when follows from the control graph, which the bindings imply
   (``DEC_IMPLIED_CONTROL_EDGES``), rather than from where a node is written, and
   a binding names its parameter. The order that does carry meaning is a node type's
   parameters (``DEC_DECLARED_PARAMETERS``), and those are in type documents,
   which are not written here.

.. dec:: An instance and a binding carry a label the engine reads and runs by nothing
   :id: DEC_LABEL_ON_INSTANCES_AND_BINDINGS
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_155
   :statement: Agconflo shall read a label written as the text of a label key on an instance's table or a binding's table, keep it with that instance or binding, and run by nothing it says.

   So that a workflow can be held to what it was built from element by
   element, as the one development workflow to its planning board
   (``DEC_PLANNING_BOARD_IS_THE_REQUIREMENT``), each element says what it
   builds, and the engine, which reads it, prints it with the structure
   (``DEC_STRUCTURE_PRINTED_BY_CHECK``). A binding written as a plain name
   is labelled in its table form, ``{ from = "x", label = "..." }``. The
   label is any text: the engine knows nothing of what it names
   (``RULE_ENGINE_KNOWS_NO_WORKFLOW``).

   The alternatives lose:

   - **A comment naming the need.** Nothing reads a comment, so a check
     would have to read the documents again itself, and could read them
     otherwise than the engine does.
   - **A key the engine passes over, as it does any other.** The writer
     keeps such keys, but nothing carries them to a check: the structure
     printed holds what the engine read.
   - **A key named for a requirements graph, as ``need``.** The engine would
     know of the graph that one workflow is checked against.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: A workflow document's sections are read apart from the definition a run follows
   :id: DEC_SECTIONS_READ_APART
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_156
   :statement: Agconflo shall read a workflow document's sections and each instance's section apart from the workflow definition a run follows, checking and printing them without running by them.

   A section groups instances as a person draws them, a phase or a group
   of a planning board, and nothing a run does depends on it. Read apart,
   the run model every run, record and resume rests on is unchanged, and
   the writer, which keeps every key it does not read
   (``CREQ_WRITER_KEEPS_UNREAD``), keeps them as written.

   The alternatives lose:

   - **Sections in the definition.** Every place a definition is built
     would carry them, the writer would have to write them, and a run would
     hold what it never uses.
   - **A workflow invoked for each section.** Each binding crossing a
     section would become a parameter, a binding to it and an output
     (``DEC_BOARD_PHASE_IS_A_SECTION``).
   - **A document for each section.** A workflow is one document, and a
     section within a section would still need a key.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: An instance names the instances it comes after in a list of its own, apart from its bindings
   :id: DEC_ORDER_WRITTEN_AS_AFTER
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_158
   :statement: Agconflo shall read the instances an instance comes after from an after array on its table, each entry a name or a table of from and label, and hold them apart from its bindings.

   An order fills no parameter, and a binding is keyed by the parameter it
   fills (``DEC_NAMES_AS_KEYS``). Held apart in the definition as well,
   each place that walks an instance's bindings goes on finding parameters
   alone, and the places an order has to reach are named where it is built:
   the passes, the cycles, a router's edges, readiness and the writer. An
   entry is labelled as a binding is (``DEC_LABEL_ON_INSTANCES_AND_BINDINGS``),
   in its table form.

   The alternatives lose:

   - **A binding with no parameter.** A binding's key is its parameter, so
     an order would need a made-up one, which a type could declare.
   - **A binding marked as an order in the definition.** The engine's code
     reads a binding's parameter in more than forty places, among them the
     checks of declared and repeated parameters, the record's inputs and
     the writer's table; each would have to pass an order over, and one
     that did not would hand a step an order as an input or refuse it as
     undeclared.
   - **A table keyed by the instance, as** ``after = { a = {} }``. It says
     no more than the array for an order without a label, and reads as a
     binding.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".
