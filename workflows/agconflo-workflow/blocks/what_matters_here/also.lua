local given, host = ...
local ask = require('ask')
local sheet = require('sheet')

return sheet.list(host, ask.ask(host, {
  form = "list",
  item = "a file's path from the project's folder or a need's id, a colon, and why it bears on the issue",
  none = "it led you to nothing else that does",
  issue = given.issue,
  rules = given.rules_gather,
  facts = { { "The item", given.item }, { "What in it bears on the issue", given.matters } },
  question = [[Which other files, tests, documents or needs did this item lead you to that also bear on
    what the issue asks and are not among those already listed? Name only what this item points to, by a
    call, a reference, a link or a shared name.]],
}))
