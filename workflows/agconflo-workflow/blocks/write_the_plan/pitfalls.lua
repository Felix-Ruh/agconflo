local given, host = ...
local ask = require('ask')
local sheet = require('sheet')

return sheet.list(host, ask.ask(host, {
  form = "list",
  item = "one failure and what prevents it",
  none = "nothing could",
  limit = 800,
  issue = given.issue,
  rules = given.rules_plan,
  facts = {
    { "What is known and decided", given.known },
    { "The approach", given.approach },
    { "The changes", given.changes },
  },
  question = [[What could go wrong in making this change, and what would prevent it? Each is one concrete failure
    this project could suffer, with what to do about it.]],
}))
