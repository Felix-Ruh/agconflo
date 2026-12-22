local given, host = ...
local sheet = require('sheet')
local tried = require('tried')

local fixes = { "FIXES", tostring((tonumber(sheet.field(given.fixed, "FIXES")) or 0) + 1) }
-- What the experiment saw is as it should be: no other experiment is made, and the hypothesis is no defect.
local intended = sheet.read(given.why)["NO DEFECT"]
if intended then
  return sheet.make(host, { { "NO DEFECT", intended }, fixes })
end
local command = tried.command(host, {
  issue = given.issue,
  rules = given.rules_test,
  facts = { { "The hypothesis, its experiment and what that showed", given.seen }, { "Why the experiment is wrong", given.why } },
  question = [[Which command tests the same hypothesis rightly? The one you run last with try is taken, word for word: it
    is run once more by itself on a fresh copy of the project and has to print what it finds; it must be able to come
    out either way; and it must not repeat the fault named here. Answer with what its output shows.]],
})
return sheet.make(host, {
  { "COMMAND", command },
  fixes,
  { "WHY", given.why },
})
