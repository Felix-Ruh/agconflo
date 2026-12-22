local given, host = ...
local cases = require('cases')
local sheet = require('sheet')

local facts = { { "The change", given.change }, { "The case to test", given.case } }
local tries = given.tried:parts()
if #tries > 0 then
  facts[#facts + 1] = { "Earlier tries, the last of which is in the project now, and what each showed", given.tried }
end
return cases.write(host, {
  issue = given.issue,
  rules = given.rules_test,
  facts = facts,
  question = [[Write the test of this one case as one edit to one file, so that it passes with the change and fails
    when the change is taken out, failing by its assertion and not because something no longer builds. Put it
    beside the tests it belongs with and write it as they are written, after reading them. Do not change the
    code under test. Where an earlier try is shown, it proved nothing: its two results say why.]],
  before = #tries > 0 and sheet.read(tries[#tries]) or nil,
}, "revert proof test", given.case:render())
