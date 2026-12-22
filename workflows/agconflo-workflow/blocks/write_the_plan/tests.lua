local given, host = ...
local ask = require('ask')
local sheet = require('sheet')

return sheet.list(host, ask.ask(host, {
  form = "list",
  item = "one behaviour and what shows it",
  least = 1,
  limit = 800,
  issue = given.issue,
  rules = given.rules_plan,
  facts = {
    { "What is known and decided", given.known },
    { "The approach", given.approach },
    { "The changes", given.changes },
  },
  question = [[What will have to be shown by tests before this change can be trusted? Name behaviours, not test
    functions: what works now that did not, what must fail and how, and what must stay as it is.]],
}))
