local given, host = ...
local ask = require('ask')

return ask.step(host, {
  form = "word",
  options = {
    { "defect", "something does not do what it is meant to" },
    { "addition", "something that is not there yet is wanted" },
    { "change", "something that does what it was meant to is to do otherwise" },
    { "upkeep", "texts, tests or tools are to be put in order, and no behaviour changes" },
  },
  issue = given.issue,
  rules = given.rules_gather,
  facts = { { "What the issue asks for", given.asked } },
  question = [[Which kind of work does the issue ask for?]],
})
