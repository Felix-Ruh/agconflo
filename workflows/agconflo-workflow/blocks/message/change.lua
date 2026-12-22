local given, host = ...
local ask = require('ask')

return ask.step(host, {
  form = "paragraph",
  issue = given.issue,
  rules = given.rules_commit,
  facts = { { "The change and what led to it", given.known }, { "What the message says of the time before", given.problem } },
  question = [[What does this change do about it, and why this way? Two to four sentences: what works differently now, and
    the reason the decisions give for doing it so. Leave out what the diff says by itself.]],
})
