local given, host = ...
local ask = require('ask')
local sheet = require('sheet')

return sheet.list(host, ask.ask(host, {
  form = "list",
  item = "a requirement's id, a colon, and how its wording has to read",
  none = "every requirement stays true as it is written",
  limit = 800,
  issue = given.issue,
  rules = given.rules_plan,
  facts = {
    { "What is known and decided", given.known },
    { "The approach", given.approach },
    { "The changes", given.changes },
  },
  question = [[Which requirements of the project's graph will not be true as they are written once this change is
    made, so that their wording has to change? Look each up in the graph by what it says, and name none whose
    wording stays true.]],
}))
