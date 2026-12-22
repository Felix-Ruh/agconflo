local given, host = ...
local ask = require('ask')
local sheet = require('sheet')

local written = sheet.read(given.written)
if not written.EDIT then
  return host.text(host.output, "")
end
return ask.step(host, {
  form = "line",
  none = "it showed none",
  limit = 800,
  issue = given.issue,
  rules = given.rules_test,
  facts = {
    { "The change", given.change },
    { "The kind of case", written.KIND },
    { "The case", written.CASE },
    { "Its test, as the edit adding it", written.EDIT },
  },
  question = [[Did writing this test show another case of the same kind that the list of cases misses and that
    could really go wrong? Only a case of this kind, and only one that no listed case and no existing test
    shows.]],
})
