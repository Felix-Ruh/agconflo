// A rule's grammatical subject must be an agent: "An agent", or "An agent"
// followed by words saying which one.
//
// Why: a rule obliges the agent working on Agconflo (DEC_RULE_IS_A_NEED_TYPE).
// A rule whose subject is Agconflo, or anything else, is a requirement of the
// product or an obligation on someone else, filed where a step of work will
// read it as its own.
//
// The subject is found by position, as in subject_agreement.cypher: the part
// of the statement before " shall ", which the one-obligation rule makes
// unique, and within it what follows the opening clause of an EARS pattern -
// after "When ...", "While ...", "Where ...", "If ..., then" or
// "While ..., when ...". Those clauses cannot hold a comma, so each ends at
// the first ", ". An agent named in a clause or in the response does not make
// it the subject; docs-selftest/fixtures/gate_rule_subject.rst has both.
MATCH (r:rule)
WHERE r.statement IS NOT NULL
  AND NOT (split(r.statement, " shall ")[0]
           =~ "(An agent|(When|While|Where|If) [^,]+(, when [^,]+)?, (then )?An agent)( [^,]*)?")
RETURN r.id AS offender, r.statement AS statement
