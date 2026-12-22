local given, host = ...
local ask = require('ask')
local sheet = require('sheet')

local command = ask.ask(host, {
  form = "command",
  issue = given.issue,
  rules = given.rules_test,
  facts = { { "The hypothesis, its experiment and what that showed", given.seen }, { "Why the experiment is wrong", given.why } },
  question = [[Which command tests the same hypothesis rightly? It is run once by itself on a copy of the project and has
    to print what it finds; it must be able to come out either way; and it must not repeat the fault named here. Run it
    before you answer.]],
})
return sheet.make(host, {
  { "COMMAND", command },
  { "FIXES", tostring((tonumber(sheet.field(given.fixed, "FIXES")) or 0) + 1) },
  { "WHY", given.why },
})
