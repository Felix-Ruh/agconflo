local given, host = ...
local ask = require('ask')
local sheet = require('sheet')

return sheet.list(host, ask.ask(host, {
  form = "list",
  item = "a file's path from the project's folder or a need's id, a colon, and what it says of the behaviour",
  none = "no text describes it",
  issue = given.issue,
  rules = given.rules_gather,
  facts = { { "What the issue asks for", given.asked }, { "The files that decide it", given.files } },
  question = [[Which documents, needs of the requirements graph, comments, usage messages or examples in the
    project describe the behaviour the issue is about, so that they have to be kept true when it changes?
    Look before you answer, and name nothing you have not seen.]],
}))
