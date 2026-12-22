local given, host = ...
local ask = require('ask')

return ask.step(host, {
  form = "paragraph",
  limit = 600, -- DEC_TEXTS_AS_SHORT_AS_THE_PROJECTS
  issue = given.issue,
  rules = given.rules_commit,
  facts = { { "The change and what led to it", given.known } },
  question = [[What was wrong or missing before this change, and what did the experiment show of it? Two or three
    sentences for someone who reads the history a year from now and has seen neither the plan nor the run.]],
})
