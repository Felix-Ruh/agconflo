=============================
Decisions about the Rust code
=============================

Choices about how the Rust source is written that hold across its crates,
recorded here rather than in the comments that used to carry them
(``STKH_REASONS_IN_THE_GRAPH``). Each is followed, in the code, by a marker on
the items it shapes.

.. dec:: A failure type whose set is open is non-exhaustive
   :id: DEC_FAILURES_NON_EXHAUSTIVE
   :dec_status: accepted
   :decided_on: 2026-09-25
   :decided_in: PR_39
   :statement: Agconflo shall mark a public failure type non-exhaustive unless a decision fixes the set of its variants.

   Failures are values (``STKH_TYPED_FAILURE``), and a caller matches on them.
   Most sets are not finished: what can be found wrong with a script before it
   runs, what a script or a model call can do wrong, what a record or an
   output can get wrong, and the wiring shapes the component requirements
   still record as open. Marked non-exhaustive, a caller's match carries a
   case for what comes later, and adding a variant breaks nobody.

   A set a decision fixes is the exception, and marking it would contradict
   the decision: a run ends in exactly one of four ways
   (``DEC_RUN_ENDS_ONE_WAY``), so ``RunEnding`` is exhaustive, and a caller
   handling its four cases has handled everything.

.. dec:: The engine is written in Rust, as a Cargo workspace
   :id: DEC_ENGINE_IN_RUST
   :dec_status: accepted
   :decided_on: 2026-08-14
   :decided_in: PR_96
   :concerns: TOOL_CARGO
   :statement: Agconflo shall be written in Rust, as a Cargo workspace whose core is a library with a strict public API and whose frontends are crates depending on it.

   Stated as the planned shape in the README of the repository's first
   commit, ``3e5f20e``, and held since; recorded here on 2026-12-12 when that
   section left the README. The alternatives weighed then were not written
   down. ``DEC_BEHAVIOUR_OWN_CRATE`` and ``DEC_RUNNER_CRATES`` say which crate
   holds what, and a component's ``crate`` field where each part is.

.. dec:: The public API changes without warning before a release
   :id: DEC_API_CHANGES_WITHOUT_WARNING
   :dec_status: accepted
   :decided_on: 2026-08-14
   :decided_in: PR_96
   :statement: Agconflo's public API shall change without warning or deprecation until a release of it says otherwise.

   Stated in the README's status from the first commit, ``3e5f20e``:
   "Expect the public API to change without warning", breaking changes
   included; recorded here on 2026-12-12 when that section left the README.
   Force-pushes are another matter, refused by ``DEC_MAIN_IS_PROTECTED``.
   What the engine does today is what its feature requirements say, each
   traced to code and tests.
