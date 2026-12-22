local given, host = ...
local ask = require('ask')
local sheet = require('sheet')

local written = sheet.read(given.written)
if not written.EDIT then
  return host.text(host.output, "")
end
-- The case of each test the work holds, of every kind, this one's among them.
local tested = {}
for case in host.call("commits_of_the_work", {}):render():gmatch("wip [%a ]+ test: ([^\n]+)") do
  tested[#tested + 1] = "- " .. case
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
    { "The cases tested so far, this one among them", table.concat(tested, "\n") },
  },
  question = [[Did writing this test show another case of the same kind that this change could make come out wrong?
    Only one whose outcome depends on what was changed, and only one that none of the cases tested so far shows.
    Say the case and its outcome, and nothing about the tests.]],
})
