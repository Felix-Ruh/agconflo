// A usage shows its example in a code block (DEC_USAGE_IS_A_NEED_TYPE).
MATCH (u:usage)
WHERE u.content IS NULL OR NOT u.content CONTAINS ".. code-block::"
RETURN u.id AS offender
