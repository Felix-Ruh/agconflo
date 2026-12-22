local given, host = ...
local ask = require('ask')
local sheet = require('sheet')

local item = sheet.read(given.item)
return sheet.list(host, ask.ask(host, {
  form = "list",
  named = "a file's path from the project's folder or a need's id",
  item = "why it bears on the issue",
  none = "it led you to nothing else that does",
  issue = given.issue,
  rules = given.rules_gather,
  facts = {
    { "The item", item.ITEM },
    { "What in it bears on the issue", given.matters },
    { "Already listed, each looked at by itself", item.LISTED },
  },
  question = [[Which other files, tests, documents or needs did this item lead you to that also bear on
    what the issue asks and are not among those already listed, nor a part of one, such as a test or a
    marker in a file listed? Name only what this item points to, by a call, a reference, a link or a shared
    name.]],
}))
