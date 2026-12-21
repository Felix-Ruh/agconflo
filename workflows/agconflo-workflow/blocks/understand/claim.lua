local given, host = ...
local ask = require('ask')

return ask.step(host, {
  form = "line",
  limit = 800,
  issue = given.issue,
  rules = given.rules_gather,
  facts = { { "What the issue asks for", given.asked }, { "How the code behaves today", given.how } },
  question = [[State, as one sentence that an experiment could show to be true or false of the project as it
    stands today, what the issue says is the case now and wants changed: what is done, with what input, and
    what happens. For a defect, that is the defect. Describe today's behaviour only, not the behaviour
    wanted.]],
})
