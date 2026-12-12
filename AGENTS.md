# Working on Agconflo

The working mode is in the requirements graph, one rule to a need. Ask it for the activities of the
work, then for the rules of the one you are in:

    tools/ubc query cypher --project docs --strict 'MATCH (a:activity) RETURN a.id, a.title'
    tools/ubc query cypher --project docs --strict 'MATCH (r:rule)-[:during]->(a:activity {id: "ACT_PLAN"}) RETURN r.id, r.statement'

This file stays only until the migration of the working mode removes it
(Felix-Ruh/agconflo-issues#12).
