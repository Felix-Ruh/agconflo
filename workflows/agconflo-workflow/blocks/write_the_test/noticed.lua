local given, host = ...
local ask = require('ask')
local cases = require('cases')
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
    { "The cases tested so far, this one among them", cases.tested(host) },
  },
  question = [[Did writing this test show another case of the same kind that this change could make come out
    wrong? Only one whose outcome depends on what was changed, and only one that none of the cases tested so far
    shows. Say the case and its outcome, which is what the issue asks and the project's texts say should happen,
    not what the code does now, and nothing about the tests.]],
})
