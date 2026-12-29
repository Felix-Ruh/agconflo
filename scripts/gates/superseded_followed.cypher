// Nothing but its successor points at a superseded decision (DEC_NOTHING_FOLLOWS_A_SUPERSEDED_DECISION).
MATCH (n)-[r]->(d:dec)
WHERE d.dec_status = "superseded" AND type(r) <> "supersedes"
RETURN DISTINCT n.id AS offender, d.id AS superseded
