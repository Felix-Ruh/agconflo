local given, host = ...
local ask = require('ask')

return ask.step(host, {
  form = "paragraph",
  limit = 600, -- DEC_TEXTS_AS_SHORT_AS_THE_PROJECTS
  issue = given.issue,
  rules = given.rules_commit,
  facts = { { "The change and what led to it", given.known }, { "What the message says of the time before", given.problem } },
  question = [[What does this change do about it, and why this way? Two to four sentences: what works differently now, and
    the reason the decisions give for doing it so. Leave out what the diff says by itself and what the message says of the
    time before already, and speak of the project, never of the plan, the run or the rules it keeps.]],
})
