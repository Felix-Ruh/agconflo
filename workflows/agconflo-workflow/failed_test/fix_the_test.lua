local given, host = ...
local cases = require('cases')
local sheet = require('sheet')

local test = sheet.read(given.test)
local why = sheet.read(given.why)
local case, kind = test.CASE:render(), "fix"
-- One showing a defect older than the change is taken out, by code where its commit can be, the defect noted.
if why["STOOD BEFORE"] then
  host.call("note_older", { case = case, defect = why.WHY })
  local commit = test.COMMIT:render():match("^%x+$")
  if commit and host.call("take_out", { commit = commit }):render():find("^taken out") then
    return sheet.make(host, { { "COMMAND", "" }, { "KIND", test.KIND }, { "CASE", case }, { "TAKEN OUT", why.WHY } })
  end
  kind = "taken out"
end
local written = sheet.read(cases.write(host, {
  issue = given.issue,
  rules = given.rules_test,
  facts = { { "The test, and what it printed", given.test }, { "Why it is wrong", given.why } },
  question = [[Set this one test right, as one edit to one file: it is to test the same case, and to expect what the
    intent says should happen. Where what it shows stood before the change, take the test out instead. Read the
    test as it stands now before you answer. Do not weaken it until it passes, and do not change the code under
    test.]],
}, kind, case))
return sheet.make(host, {
  { "COMMAND", test.COMMAND },
  { "COMMIT", written.COMMIT },
  { "KIND", test.KIND },
  { "FILE", written.FILE or test.FILE },
  { "CASE", test.CASE },
  { "WHY NONE WAS WRITTEN", written["WHY NONE WAS WRITTEN"] },
})
