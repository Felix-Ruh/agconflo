local given, host = ...
local ask = require('ask')
local sheet = require('sheet')

return ask.step(host, {
  form = "paragraph",
  limit = 2000,
  issue = given.issue,
  rules = given.rules_gather,
  facts = { { "The item", sheet.read(given.item).ITEM } },
  question = [[Look at this one item. What in it bears on what the issue asks: what it does today, what it
    promises to others, and what would have to stay true of it once the issue is done? Say what you saw
    there, with the line or the need it stands in, and name each other file and need it leads you to that
    bears on the issue as well. If nothing in it bears on the issue, say so.]],
})
