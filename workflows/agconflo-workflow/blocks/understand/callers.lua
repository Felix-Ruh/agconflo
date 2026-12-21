local given, host = ...
local ask = require('ask')
local sheet = require('sheet')

return sheet.list(host, ask.ask(host, {
  form = "list",
  item = "a file's path from the project's folder, a colon, and what there uses the code",
  none = "nothing else uses it",
  issue = given.issue,
  rules = given.rules_gather,
  facts = {
    { "What the issue asks for", given.asked },
    { "The files that decide it", given.files },
    { "How the code behaves today", given.how },
  },
  question = [[Which other places in the project call, read or depend on the code that will have to change,
    so that a change could alter what they do? Search for its names, and name nothing you have not
    seen.]],
}))
