=================================
Fixture: gate_superseded_followed
=================================

.. The fixture for the superseded-followed Cypher gate in scripts/gates/. Every
   need here is valid by every schema rule, so this file's golden records no
   diagnostics.

   Every need whose id contains _BAD_ must be reported, and no other. The
   controls follow a decision that stands, supersede one, or name a superseded
   one in their text; the offenders follow one, as code and as a decision, one
   of them beside a decision that stands.

.. pull_request:: The pull request the decisions here were made in
   :id: PR_1
   :issues: Felix-Ruh/agconflo-issues#1

   Its plan.

.. evd:: What the decisions rest on
   :id: EVD_SF
   :evd_kind: measurement
   :observed_on: 2026-12-28
   :observation: The later way took half the time.

.. dec:: The way of the first day
   :id: DEC_SF_OLD
   :dec_status: superseded
   :decided_on: 2026-12-27
   :decided_in: PR_1
   :supported_by: EVD_SF
   :statement: Agconflo shall go the first way.

.. dec:: The way since
   :id: DEC_SF_NEW
   :dec_status: accepted
   :decided_on: 2026-12-28
   :decided_in: PR_1
   :supersedes: DEC_SF_OLD
   :supported_by: EVD_SF
   :statement: Agconflo shall go the later way.

.. dec:: A decision telling of the first day
   :id: DEC_SF_TELLS
   :dec_status: accepted
   :decided_on: 2026-12-28
   :decided_in: PR_1
   :supported_by: EVD_SF
   :statement: Agconflo shall measure both ways.

   ``DEC_SF_OLD`` had not been measured.

.. trace:: Code going the later way
   :id: TRACE_SF_NEW
   :follows: DEC_SF_NEW
   :code_url: https://example.invalid/src/lib.rs#L1

.. trace:: Code still going the first way
   :id: TRACE_SF_BAD_OLD
   :follows: DEC_SF_OLD
   :code_url: https://example.invalid/src/lib.rs#L2

.. trace:: Code that says it goes both ways
   :id: TRACE_SF_BAD_BOTH
   :follows: DEC_SF_NEW, DEC_SF_OLD
   :code_url: https://example.invalid/src/lib.rs#L3

.. dec:: A decision narrowing the first way
   :id: DEC_SF_BAD_REFINES
   :dec_status: accepted
   :decided_on: 2026-12-28
   :decided_in: PR_1
   :refines: DEC_SF_OLD
   :supported_by: EVD_SF
   :statement: Agconflo shall go the first way at night.
