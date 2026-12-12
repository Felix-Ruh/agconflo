=========================
Rules of asking the graph
=========================

How an agent asks the requirements graph, and what makes an answer look
right while it is not.

.. rule:: The graph is asked before the files
   :id: RULE_GRAPH_BEFORE_THE_FILES
   :during: ACT_GATHER, ACT_QUERY_GRAPH
   :derived_from: STKH_GRAPH_QUERIED_FIRST
   :follows: DEC_GRAPH_ASKED_THROUGH_UBC
   :supported_by: EVD_GRAPH_TELLS_LINK_FROM_MENTION
   :concerns: TOOL_UBC
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: review
   :statement: An agent shall ask the requirements graph a question it can answer before searching the files the graph is built from.

   ``tools/ubc query cypher --project docs --strict '<query>'``, run from the
   repository's root. Need types are labels, links are relationships, fields
   are properties, a need's body is ``n.content``; ``--schema`` lists them
   with their counts. Other files are for what the graph does not hold - a
   function's body, a file that is no need; the graph's own documents are read
   only to edit them (``RULE_GRAPH_FILES_READ_ONLY_TO_EDIT``). Queries this
   repository has asked, each seen to return rows:

   - ``MATCH (n) WHERE n.id = "STKH_GRAPH_QUERIED_FIRST" RETURN n.title, n.statement, n.content``
   - ``MATCH (n) WHERE any(f IN [n.title, n.statement, n.observation, n.content] WHERE f CONTAINS "setuid") RETURN n.id, n.type``
   - ``MATCH (a)-[r]->(d) WHERE d.id = "DEC_STEP_USER_NEVER_ROOT" RETURN a.id, type(r)``
   - ``MATCH (r:test_run)-[:executes]->(t:test_case)-[:verifies]->(c:comp_req)-[:allocated_to]->(k:comp) WHERE k.id = "COMP_SANDBOX" RETURN c.id, t.id, r.test_outcome``
   - ``MATCH (r:rule)-[:during]->(a:activity) WHERE a.id = "ACT_RECORD" RETURN r.id, r.statement``
   - ``MATCH (n)-[:concerns]->(t:tool) WHERE t.id = "TOOL_UBC" RETURN n.id, n.type``

   ``sh scripts/impact.sh <ID>`` asks the questions of a change - up, down,
   sideways - and searches the files for prose naming it.

.. rule:: A document of the graph is read only to edit it
   :id: RULE_GRAPH_FILES_READ_ONLY_TO_EDIT
   :during: ACT_RESUME, ACT_GATHER, ACT_QUERY_GRAPH, ACT_PLAN, ACT_AUTHOR_NEED, ACT_CHANGE_METAMODEL, ACT_REVIEW
   :derived_from: STKH_GRAPH_QUERIED_FIRST
   :refines: RULE_GRAPH_BEFORE_THE_FILES
   :follows: DEC_GRAPH_ASKED_THROUGH_UBC
   :supported_by: EVD_CHAT_AGENT_SEARCHED_THE_FILES
   :concerns: TOOL_UBC, TOOL_CLAUDE_CODE
   :ears_pattern: ubiquitous
   :audience: all
   :authority: never
   :checked: review
   :statement: An agent shall read or search a document of the requirements graph only to edit it.

   The maintainer's words of 2026-12-13, of reading a file before editing it
   against every other look into the graph's files: "before editing the one
   is legitemite, all others aren't".

   A document of the graph is an ``.rst`` file under ``docs/``. Reading,
   ``grep``, ``sed``, ``awk``, an editor's search and a script parsing the
   files are all looks into it. Every other question is a query: where a need
   is, ``RETURN n.docname``; what its body says, ``n.content``; whether a
   word is anywhere, ``CONTAINS`` (``RULE_SEARCH_TEXT_WITH_CONTAINS``);
   whether ids exist, ``WHERE n.id IN [...]``. Editing reads the part it
   changes, right before the change. In a Claude Code session a hook refuses
   a shell search or read of these documents
   (``DEC_GRAPH_FILES_GUARDED_BY_A_HOOK``); a read with the Read tool is the
   agent's to keep to an edit.

.. rule:: Every query is strict and its rows are counted
   :id: RULE_QUERY_STRICT_AND_COUNTED
   :during: ACT_QUERY_GRAPH
   :derived_from: STKH_GRAPH_QUERIED_FIRST
   :follows: DEC_GRAPH_ASKED_THROUGH_UBC
   :supported_by: EVD_CYPHER_EMPTY_UNLESS_STRICT
   :concerns: TOOL_UBC
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: review
   :statement: An agent shall pass --strict to every query of the graph and read the count of rows it answers.

   Without ``--strict`` a label or property the graph lacks answers no rows
   and exit 0; with it, exit 1. A well-formed query matching nothing still
   answers no rows and exit 0, which only the count shows.

.. rule:: An empty answer is believed after a control returns rows
   :id: RULE_CONTROL_BEFORE_AN_EMPTY_ANSWER
   :during: ACT_QUERY_GRAPH, ACT_GATHER, ACT_REVIEW
   :derived_from: STKH_GRAPH_QUERIED_FIRST
   :supported_by: EVD_CYPHER_EMPTY_UNLESS_STRICT, EVD_ABSENT_PROPERTY_IS_NULL
   :concerns: TOOL_UBC
   :ears_pattern: event
   :audience: all
   :authority: do
   :checked: review
   :statement: When a query answers no rows, An agent shall run a control query that should return rows before believing the empty answer.

   A query naming the wrong property, a regex that cannot match, a property
   absent from every need: each answers nothing, exactly as a true negative
   does.

.. rule:: Text is searched with CONTAINS or a (?s) regex
   :id: RULE_SEARCH_TEXT_WITH_CONTAINS
   :during: ACT_QUERY_GRAPH
   :derived_from: STKH_GRAPH_QUERIED_FIRST
   :supported_by: EVD_REGEX_STOPS_AT_A_LINE_BREAK, EVD_CONTENT_IS_THE_BODY
   :concerns: TOOL_UBC
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: review
   :statement: An agent shall search a need's text with CONTAINS or with a regular expression opened with (?s).

   Every body spans lines, and ``.`` does not cross a line break: ``".*nobody.*"``
   matched nothing where ``"(?s).*nobody.*"`` matched 45 needs. ``CONTAINS``
   keeps case; ``toLower(...)`` or ``(?is)`` does not.

.. rule:: A Cypher regex matches the whole value
   :id: RULE_CYPHER_REGEX_WHOLE_VALUE
   :during: ACT_QUERY_GRAPH, ACT_CHANGE_METAMODEL
   :derived_from: STKH_GRAPH_QUERIED_FIRST
   :supported_by: EVD_CYPHER_REGEX_WHOLE_VALUE
   :concerns: TOOL_UBC
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: review
   :statement: An agent shall write a Cypher regular expression to match the whole value and without a word boundary.

   ``=~`` matches the whole value, so a part is ``.*part.*``, and ``\b``
   matches nothing. A pattern copied from ``schemas.json``, which searches,
   answers no rows here.

.. rule:: A missing field is found by a schema rule, not by Cypher
   :id: RULE_MISSING_FIELD_BY_A_SCHEMA_RULE
   :during: ACT_QUERY_GRAPH, ACT_CHANGE_METAMODEL
   :derived_from: STKH_GRAPH_QUERIED_FIRST
   :supported_by: EVD_ABSENT_PROPERTY_IS_NULL
   :concerns: TOOL_UBC
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: review
   :statement: An agent shall find a need lacking a field with a required rule of schemas.json and never with a Cypher test of the field.

   An absent property is null, so the need drops out of a test and of its
   negation alike.

.. rule:: A scoped query is run from inside its project
   :id: RULE_SCOPED_QUERY_FROM_ITS_PROJECT
   :during: ACT_QUERY_GRAPH, ACT_CHANGE_METAMODEL
   :derived_from: STKH_GRAPH_QUERIED_FIRST
   :supported_by: EVD_INCLUDE_RESOLVES_FROM_THE_CWD
   :concerns: TOOL_UBC
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: review
   :statement: An agent shall run a query narrowed by a source.include override from inside the project it narrows.

   The override resolves against the current directory, so from anywhere else
   it names no file and the query answers over no needs, cleanly.
   ``scripts/cypher-gates.sh`` runs each scoped query that way, and a scoped
   gate is proved on a planted offender before it is trusted.

.. rule:: JSON is asked for only by a script
   :id: RULE_JSON_ONLY_FOR_A_SCRIPT
   :during: ACT_QUERY_GRAPH
   :derived_from: STKH_GRAPH_QUERIED_FIRST
   :concerns: TOOL_UBC
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: review
   :statement: An agent shall ask the graph for JSON only where a script reads the answer.

   The table ends with its count, ``5 rows returned.`` or ``0 rows
   returned.``, and prints a body in a column of its own with its line breaks;
   JSON drops the count a reader needs.

.. rule:: When ubc cannot run, the files are searched and it is said
   :id: RULE_SAY_WHEN_UBC_CANNOT_RUN
   :during: ACT_QUERY_GRAPH, ACT_GATHER
   :derived_from: STKH_GRAPH_QUERIED_FIRST
   :concerns: TOOL_UBC
   :ears_pattern: unwanted
   :audience: all
   :authority: do
   :checked: review
   :statement: If ubc cannot run, then An agent shall say so and search the files instead.

   Its licence grant is checked over the network and cached for a few days,
   and a binary blocked by policy fails to run while it looks installed.

.. rule:: The requirements project is checked whole
   :id: RULE_CHECK_WITHOUT_A_PATH
   :during: ACT_AUTHOR_NEED, ACT_CHANGE_METAMODEL, ACT_REVIEW, ACT_COMMIT
   :derived_from: STKH_SELF_HOSTING
   :supported_by: EVD_CHECK_PATH_ONLY_FILTERS
   :concerns: TOOL_UBC
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: review
   :statement: An agent shall check whether the requirements project is clean by running ubc check from docs with no path.

   ``( cd docs && ../tools/ubc check --deny warning )``. A path filters what
   is reported and leaves the rest out, so a check given one says nothing
   about the project.
