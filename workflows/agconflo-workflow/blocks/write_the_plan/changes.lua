local given, host = ...
local ask = require('ask')
local sheet = require('sheet')

return sheet.list(host, ask.ask(host, {
  form = "list",
  named = "a file's path from the project's folder",
  item = "what is changed there, each name of the code between backquotes",
  least = 1,
  limit = 800,
  issue = given.issue,
  rules = given.rules_plan,
  facts = { { "What is known and decided", given.known }, { "The approach", given.approach } },
  question = [[Which changes does this approach need, in the order they have to be made? Each is one change to
    one file that leaves the project building. Leave out tests and documents: other steps see to them. What a
    first attempt made stands in the project: name only what is to be changed from there.]],
}))
