# Claude Code notes for Agconflo

Everything about working on Agconflo is in its requirements graph, the rules of an agent working in
a chat among them. Ask it for the activities of the work, then for the rules of the one you are in,
those for resuming after a compaction included:

    tools/ubc query cypher --project docs --strict 'MATCH (a:activity) RETURN a.id, a.title'
    tools/ubc query cypher --project docs --strict 'MATCH (r:rule)-[:during]->(a:activity {id: "ACT_RESUME"}) RETURN r.id, r.statement'

This file stays only until the migration of the working mode removes it
(Felix-Ruh/agconflo-issues#12).
