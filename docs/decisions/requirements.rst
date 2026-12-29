====================================
Decisions about writing requirements
====================================

How requirements are written, as distinct from the tool that checks them. The
decisions filed beside the toolchain were forced by measured tool behaviour;
these are judgements about the material itself, made once there was material to
judge.

.. dec:: The six EARS patterns stand
   :id: DEC_EARS_SIX_PATTERNS
   :dec_status: accepted
   :decided_on: 2026-09-18
   :decided_in: PR_5
   :supported_by: EVD_EARS_FIRST_DISTRIBUTION
   :statement: Agconflo's requirements project shall keep the six EARS patterns as the only values of ears_pattern.

   The value set was provisional until real requirements existed to judge it
   against, and deliberately left alone until then. The first feature has now
   been written through every level, and nothing in it argues for a change: no
   statement was hard to classify, none fitted two patterns, and none needed a
   pattern that is missing. So the set is kept, including the absence of a
   separate value for quality attributes: a ``constraint`` statement is
   grammatically a ubiquitous one, so no rule could tell the two apart, where
   each of the six is known by its opener - none, While, When, Where, If and
   then, While and when. A quality attribute is ``ubiquitous``, held by the
   smell rules rather than by a grammar.

   The field is ``ears_pattern`` rather than ``pattern`` because a rule reads
   ``properties.ears_pattern.const`` beside ``properties.statement.pattern``,
   where ``pattern`` is JSON Schema's own keyword.

   What the evidence does not show is that the other five are right. It shows
   they were not needed yet, and that is thinner than it looks: a value type has
   no triggers and no states, so a feature about one was never going to use
   ``event`` or ``state``. The prediction made before writing - mostly
   ubiquitous, a few event, at most one unwanted - was wrong for a reason worth
   knowing. The component requirements list their failure modes in their bodies
   rather than stating each as an ``unwanted`` requirement, so the one pattern
   written for failures had no occasion here. That convention will keep
   ``unwanted`` rare wherever it is followed.

   Kept rather than settled. The question reopens the first time a statement
   cannot be classified, and should be asked again once a feature with real
   triggers and states - the scheduler, a person taking part in a run - has been
   written. If a pattern is still unused then, that is evidence; now it is not.

.. dec:: A requirement changes only for its own parents
   :id: DEC_REQUIREMENT_ANSWERS_TO_ITS_PARENTS
   :dec_status: accepted
   :decided_on: 2026-09-24
   :decided_in: PR_30
   :supported_by: EVD_AMENDMENTS_CAME_SIDEWAYS
   :statement: Agconflo's requirements project shall change an existing requirement only when its parents change or when it is found wrong against its own parents.

   This is what the V in the metamodel means, stated so that it cannot be
   worked around one feature at a time. A requirement is derived from its
   parents and verified by its own test cases; a change made for some other
   requirement's feature re-scopes it without its parents having asked, and
   everything below it - its derived requirements, its code, its tests - then
   answers to a need nobody traced.

   Measured, that is what had been happening (``EVD_AMENDMENTS_CAME_SIDEWAYS``):
   five of the first six statements ever changed were changed for a feature
   under another stakeholder requirement. Each had the same flaw, a statement
   naming the mechanisms of its day as the only ones, so the rule for writing a
   requirement and the rule for changing one are the same rule seen from two
   ends. A statement that claims no more than its parents need leaves nothing
   for an unrelated feature to collide with.

   Three alternatives were rejected.

   Amending as each feature needs was the practice until now, and it is the
   one measured above. Every such amendment was reviewed and argued, and every
   argument was the new feature's rather than the requirement's own parent's.

   Freezing requirements outright was the second. It would make an over-claim
   found against the requirement's own parent impossible to correct, which is a
   defect kept for the sake of a rule, and it gives a new feature no answer but
   to work around a requirement known to be wrong.

   A new identifier for every revision was the third. It keeps each version
   whole, and it breaks every link below the requirement on each revision,
   pushing the change onto requirements that did not change. A recorded change
   request gives the same history without that.

   When neither the existing requirement nor the new work can give way, two
   stakeholder requirements conflict, and that is resolved at the stakeholder
   level - by the stakeholder - before anything below it moves.

.. dec:: A change to a requirement is recorded with its impact analysis
   :id: DEC_REQUIREMENT_CHANGES_RECORDED
   :dec_status: accepted
   :decided_on: 2026-09-24
   :decided_in: PR_31
   :supported_by: EVD_CHANGE_CHECK_FIRES
   :statement: Agconflo's requirements project shall record every change to an existing requirement as a decision supported by the impact analysis it rests on.

   A change request is carried out by a procedure (``RULE_CHANGE_NAMED_IN_THE_PLAN``
   and the rules after it), and the record is what makes the procedure auditable after the
   pull request is squashed: which requirement, the old and new statement, what
   raised it, which justification applied, and a verdict on every need the
   impact analysis found.

   It is a ``dec`` in ``decisions/changes.rst`` because a change to a
   requirement is a choice the project made and must not re-litigate, which is
   what a decision is. The impact analysis is an ``evd``, dated and
   re-runnable, because it is a measurement of the graph at that moment:
   ``scripts/impact.sh`` walks four directions - the parents, everything linked
   below, what shares a component or an architecture, and every mention in
   prose - and a later reader can run it again to see what has moved since.

   A need type of its own, with a link from the record to the requirement it
   amends, was the alternative. It would make "every change ever made to this
   requirement" one query instead of a text search, and it costs a new type, a
   new link, their rules, fixtures and golden files before a single record
   exists to show what the type needs to hold. Deferred rather than rejected:
   the text reference is the cheaper start, and the first time it fails to find
   a record is the evidence for the link.

   Commit bodies alone were the other, and lose twice: a squash merge folds them
   into one description, and nothing in the graph can reach them.

   What a machine can hold of this is held by ``scripts/change-records.sh``, in
   the commit hook and in CI: a changed statement, pattern, verification method,
   stakeholder or placing link on an existing requirement, or its removal, fails
   unless the same range adds a line to ``decisions/changes.rst`` naming it
   (``EVD_CHANGE_CHECK_FIRES``). That a record exists is checked; whether its
   analysis stands on the requirement's own parents is the review's.

.. dec:: A level exists only where it carries a decision of its own
   :id: DEC_A_LEVEL_CARRIES_A_DECISION
   :dec_status: accepted
   :decided_on: 2026-08-17
   :decided_in: PR_93
   :concerns: TOOL_UBC
   :statement: Agconflo's requirements metamodel shall have a level only where that level carries a decision the level above it cannot.

   A descending chain from what someone wants to the code that does it, and
   back up from the tests that check it. A ``stkh_req`` says whose goal it is,
   a ``feat_req`` how the behaviour will be verified, a ``feat_arch`` which
   components a feature decomposes into, a ``comp_req`` the one component a
   behaviour is allocated to. A level that cannot name such a field is not a
   level, which is why there is no detailed-design level below ``comp_req``:
   in Rust the type system is the detailed design, and a need restating a
   trait signature restates it by construction.

   Beside the chain, not on it: a ``dec`` records a choice not to be
   re-litigated, carrying a ``statement`` so that the wording rules hold it as
   they hold a requirement, an ``evd`` the measurement one rests on, carrying its finding
   in ``observation`` so that the wording rules written for statements do not
   fire on an honest "faster"; ``impl`` and ``test_run``, which nobody writes,
   come from code markers and the test report; the knowledge of the work,
   ``rule``, ``activity`` and ``tool`` (``DEC_RULE_IS_A_NEED_TYPE``); the
   development workflows with their ``flaw`` and ``stopgap`` needs
   (``DEC_WORKFLOW_KNOWLEDGE_IN_THE_GRAPH``); and ``usage``, how a workflow
   is written (``DEC_USAGE_IS_A_NEED_TYPE``).
   ``docs/ubproject.toml`` declares them and ``tools/ubc query cypher
   --project docs --strict --schema`` lists them with their counts. A field
   or a link is declared there once for every type; which type must carry it,
   which types it may join and how many is a schema rule of
   ``docs/schemas.json``.

.. dec:: No link dangles when it is written
   :id: DEC_NO_LINK_DANGLES
   :dec_status: accepted
   :decided_on: 2026-08-17
   :decided_in: PR_93
   :concerns: TOOL_UBC
   :statement: Agconflo's requirements metamodel shall have every link name a need that exists when the link is written.

   Most links manage it by pointing up the V, from the concrete to the
   abstract written first. The decision links manage it the other way -
   evidence is recorded before the decision resting on it, a superseded
   decision exists before its successor - so a link belongs on whichever need
   was written second. The guarantee is the absence of dangling references,
   not a direction, and ``allow_dead_links`` stays false so a broken
   reference is a diagnostic.

   ``supported_by`` and ``supersedes`` are optional: a decision often rests on
   reasoning rather than a measurement, and requiring evidence would block
   writing one down before its evidence existed.

.. dec:: Every need carries a stable, well-formed id its author chose
   :id: DEC_IDS_CHOSEN_AND_WELL_FORMED
   :dec_status: accepted
   :decided_on: 2026-08-16
   :decided_in: PR_100
   :concerns: TOOL_UBC
   :supported_by: EVD_UBC_ID_GENERATED_BY_DEFAULT, EVD_UBC_DEFAULT_ID_REGEX_UNANCHORED, EVD_UBC_PREFIX_NOT_ENFORCED
   :statement: Agconflo's requirements project shall refuse a need whose id is missing or is not its type's prefix followed by capitals, digits and underscores to its end.

   An id generated from a need's content changes when its text does, and
   every link to it breaks with it (``EVD_UBC_ID_GENERATED_BY_DEFAULT``), so
   ``id_required`` is true. ``id_regex`` is anchored at both ends, where the
   default accepts trailing text (``EVD_UBC_DEFAULT_ID_REGEX_UNANCHORED``),
   and stays general: a need's type is not visible to it, so each type's
   prefix is a schema rule of its own (``EVD_UBC_PREFIX_NOT_ENFORCED``). Each
   type has a prefix of its own, none the beginning of another's, as
   ``COMP_`` for a component and ``CREQ_`` for a requirement allocated to one.

.. dec:: A statement is one line of 20 to 240 characters
   :id: DEC_STATEMENT_ONE_BOUNDED_LINE
   :dec_status: accepted
   :decided_on: 2026-08-17
   :decided_in: PR_100
   :concerns: TOOL_UBC
   :supported_by: EVD_UBC_FIELD_VALUE_KEEPS_NEWLINE
   :statement: Agconflo's requirements project shall hold a statement and an observation to one line of 20 to 240 characters.

   The bounds guard against a placeholder and a pasted paragraph, and are no
   measure of quality: "Agconflo shall stop." is 20 characters, the
   shortest legitimate EARS sentence, and 240 is about forty words. One line,
   because a wrapped value keeps its newline and fails every anchored grammar
   rule with a baffling message (``EVD_UBC_FIELD_VALUE_KEEPS_NEWLINE``), and
   because these values are rendered into prompts, where a break inside a
   sentence is noise. An observation is held by rules of its own, the rules
   for a statement selecting on that field.

.. dec:: A component is a need a component requirement names as its subject
   :id: DEC_COMPONENT_IS_ITS_REQUIREMENTS_SUBJECT
   :dec_status: accepted
   :decided_on: 2026-08-17
   :decided_in: PR_100
   :statement: Agconflo's requirements metamodel shall hold each component as a need whose title is the grammatical subject of every component requirement allocated to it.

   A component is an object rather than a level: nothing is derived from it,
   requirements are allocated to it. As a need, ``allocated_to`` can be held
   to one component by type, and a requirement's subject compared with the
   component's title, which ``scripts/gates/subject_agreement.cypher`` does;
   a requirement merely restating its parent names something else.

.. dec:: A goal's stakeholder is a user, an agent or the maintainer
   :id: DEC_STAKEHOLDER_THREE_VALUES
   :dec_status: accepted
   :decided_on: 2026-08-17
   :decided_in: PR_100
   :statement: Agconflo's requirements metamodel shall name a stakeholder requirement's stakeholder as user, agent or maintainer.

   Someone running workflows, a model operating or authoring them, someone
   working on Agconflo: chosen to exclude one another rather than to cover
   everyone. Agents are the graph's primary readers, and goals held for them
   are real. A split of the maintainer into author and contributor was
   dropped: both maintain, and a value set nobody can apply unambiguously is
   worse than a coarser one.

.. dec:: A feature requirement says the kind of evidence that settles it
   :id: DEC_VERIFICATION_METHOD_IS_A_KIND
   :dec_status: accepted
   :decided_on: 2026-08-17
   :decided_in: PR_100
   :statement: Agconflo's requirements metamodel shall record for a feature requirement whether test, analysis, review or demonstration settles it, and leave the test itself to a test case.

   Choosing how a behaviour will be shown to hold is a decision about the
   behaviour, which a goal is not concrete enough to have
   (``DEC_A_LEVEL_CARRIES_A_DECISION``); which test does it is the
   ``test_case`` that ``verifies`` it.

.. dec:: A field whose values are decided elsewhere is free text
   :id: DEC_FREE_TEXT_WHERE_DECIDED_ELSEWHERE
   :dec_status: accepted
   :decided_on: 2026-08-17
   :decided_in: PR_100
   :statement: Agconflo's requirements metamodel shall give no fixed value set to a field whose values another file or a tool decides.

   A component's ``crate`` follows the workspace members in ``Cargo.toml``,
   and an enum of them would have to change in step with it; ``code_url`` is
   written by codelinks alone, and a pattern on it would be a rule with a
   fixture of its own guarding nobody's writing. ``pinned_in`` and ``path``
   name files and folders the repository holds.

.. dec:: How fully a test case verifies is a field
   :id: DEC_COVERAGE_IS_A_FIELD
   :dec_status: accepted
   :decided_on: 2026-08-17
   :decided_in: PR_100
   :concerns: TOOL_UBC
   :supported_by: EVD_UBC_NETWORK_BACK_IS_AND
   :statement: Agconflo's requirements metamodel shall say whether a test case verifies its requirement fully or in part in a field and not by two link types.

   Two link types, ``fully_verifies`` beside ``partially_verifies``, were the
   alternative: a rule over a requirement's verification would then name two
   link keys, which ``network_back`` reads as both
   (``EVD_UBC_NETWORK_BACK_IS_AND``), so no rule could be written. One link
   and a field keep every rule to one link key.

.. dec:: A decision carries whether it is current
   :id: DEC_DECISIONS_CARRY_THEIR_STATUS
   :dec_status: superseded
   :decided_on: 2026-08-18
   :decided_in: PR_100
   :statement: Agconflo's requirements metamodel shall mark each decision accepted, superseded or rejected.

   The project has reversed itself more than once - the Python toolchain,
   the obligation living in a need's body, the detailed-design level - and a
   graph presenting a superseded decision as current would be worse than one
   that never recorded it.

   Superseded on 2026-12-18 by ``DEC_DECISIONS_PROPOSED_UNTIL_APPROVED``,
   which adds ``proposed``.

.. dec:: A decision is proposed until the maintainer approves it
   :id: DEC_DECISIONS_PROPOSED_UNTIL_APPROVED
   :dec_status: accepted
   :decided_on: 2026-12-18
   :decided_in: PR_132
   :supersedes: DEC_DECISIONS_CARRY_THEIR_STATUS
   :statement: Agconflo's requirements metamodel shall mark each decision proposed, accepted, superseded or rejected.

   A plan's decisions are written into the graph before the maintainer has
   approved them (``DEC_PULL_REQUEST_IS_A_NEED_TYPE``), and the graph must
   not present them as taken: ``proposed`` until approved, then
   ``accepted``, dated the day of the approval and quoting it. The reason of
   ``DEC_DECISIONS_CARRY_THEIR_STATUS`` holds as it was written; this
   decision adds the one value.

.. dec:: Evidence says how it was obtained
   :id: DEC_EVIDENCE_SAYS_HOW_OBTAINED
   :dec_status: accepted
   :decided_on: 2026-08-18
   :decided_in: PR_100
   :statement: Agconflo's requirements metamodel shall record of each piece of evidence whether it was measured, prototyped, read in a vendor's documentation or cited.

   How evidence was obtained is how it can be checked again. The four kinds
   exclude one another and rank by strength: something run here beats a
   throwaway prototype, which beats what a vendor says of its own product,
   which beats a citation.

.. dec:: A decision and evidence are dated in fields of their own
   :id: DEC_DATED_IN_FIELDS_OF_THEIR_OWN
   :dec_status: accepted
   :decided_on: 2026-08-18
   :decided_in: PR_100
   :statement: Agconflo's requirements metamodel shall date a decision by when it was taken in decided_on and evidence by when it was observed in observed_on.

   When a decision was taken is not when it was committed, and is the date
   that orders a ``supersedes`` chain. Evidence goes stale - nearly all of it
   was measured against one pinned ``ubc`` - and a finding with no date can
   be neither checked again nor retired. Two fields, not one shared ``dated``,
   because they mean different things and the graph's readers are agents,
   who read a field by its name. A date's pattern refuses as an enum does
   (``RULE_ENUM_IS_A_RULE``).

.. dec:: A requirement restated is named by the statement of its record
   :id: DEC_RESTATED_REQUIREMENT_NAMED_BY_A_STATEMENT
   :dec_status: accepted
   :decided_on: 2026-12-28
   :decided_in: PR_204
   :refines: DEC_REQUIREMENT_CHANGES_RECORDED
   :supported_by: EVD_RESTATED_BESIDE_ANOTHERS_RECORD
   :concerns: TOOL_SH
   :statement: Agconflo's requirements project shall refuse a change to the statement of an existing requirement unless the same range adds a change record whose own statement names that requirement.

   A record gives a verdict on every neighbour of the requirement it is about, so
   its body names them all, most of them to say that they hold as they stand. Taken
   for a record of theirs, it lets each of them be restated without a word of why.

   What else governs a requirement, its links and its pattern among it, may go on
   being named anywhere in a record: such a field mostly follows a change that is
   recorded, and the verdict on it is where that is said.

   The alternatives lose:

   - **The same asked of every governed field.** It refuses what follows a recorded
     change and is told there.
   - **A line of its own form in the body**, such as "Amends". Two of the 96 records
     have it, and nothing would hold the others to it.
   - **A link from the record to the requirement**, which
     ``DEC_REQUIREMENT_CHANGES_RECORDED`` defers. It would hold the same, at the cost
     of a link, its rules and 94 records to give it to.

   Accepted on 2026-12-28 with ``PR_204``, by the maintainer's word for the
   chat it was made in: "I also allow you again to push and merge anything you
   want in this chat if you think it's good enough".

.. dec:: Nothing follows a superseded decision but the one in its place
   :id: DEC_NOTHING_FOLLOWS_A_SUPERSEDED_DECISION
   :dec_status: accepted
   :decided_on: 2026-12-29
   :decided_in: PR_207
   :supported_by: EVD_FOLLOWED_WHAT_WAS_SUPERSEDED
   :concerns: TOOL_UBC
   :statement: Agconflo's requirements project shall refuse a link to a superseded decision other than the one of the decision that supersedes it.

   Code that follows a decision says why it is as it is. Where that decision has been
   superseded, the reader is led to what no longer holds, and nobody sees that the
   code was not looked at when it was. A text may go on naming the old decision, as
   it tells of its day.

   The alternatives lose:

   - **Kept to by hand**, as until now. It held for 69 superseded decisions, each
     superseded by who knew the code; a step of a workflow is told by a check.
   - **A report.** No link of the kind is ever right.

   Accepted on 2026-12-29 with ``PR_207``: the maintainer had the box explained
   once more, with its main risk, was asked whether it may go on the board, into the
   running task and into ``main``, and said "ok yes".
