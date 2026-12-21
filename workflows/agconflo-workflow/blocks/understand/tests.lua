local given, host = ...
local ask = require('ask')
local sheet = require('sheet')

return sheet.list(host, ask.ask(host, {
  form = "list",
  item = "a file's path from the project's folder, a colon, and the tests in it by their names",
  none = "no test exercises it",
  issue = given.issue,
  rules = given.rules_gather,
  facts = { { "What the issue asks for", given.asked }, { "The files that decide it", given.files } },
  question = [[Which existing tests exercise the behaviour the issue is about, or the code right around it?
    These are the tests a change could break, and the place new tests will go beside. Look before you
    answer, and name nothing you have not opened and seen.]],
}))
