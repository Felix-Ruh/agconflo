local given, host = ...
local ask = require('ask')
local sheet = require('sheet')

return sheet.list(host, ask.ask(host, {
  form = "list",
  item = "a file's path from the project's folder, a colon, and what in it decides the behaviour",
  least = 1,
  issue = given.issue,
  rules = given.rules_gather,
  facts = { { "What the issue asks for", given.asked } },
  question = [[Which files hold the code that decides the behaviour the issue is about? Only the files
    where that behaviour is decided, not every file that mentions it, and no tests. Look before you
    answer, and name nothing you have not opened and seen.]],
}))
