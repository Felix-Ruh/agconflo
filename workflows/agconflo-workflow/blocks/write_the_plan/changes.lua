local given, host = ...
local ask = require('ask')
local sheet = require('sheet')

return sheet.list(host, ask.ask(host, {
  form = "list",
  named = "the path of the file the change is mainly in, from the project's folder",
  item = "the whole change, in every file it goes through, each name of the code between backquotes",
  least = 1,
  limit = 1600,
  issue = given.issue,
  rules = given.rules_plan,
  facts = { { "What is known and decided", given.known }, { "The approach", given.approach } },
  question = [[Which changes does this approach need, in the order they have to be made? One change is what has to go
    in together for the project to build and to pass its own checks of the code: what it adds, with the code that
    first uses it, in as many files as that takes. What can go in after it is a change of its own. Leave out tests
    and documents: other steps see to them. What a first attempt made stands in the project: name only what is to be
    changed from there.]],
}))
