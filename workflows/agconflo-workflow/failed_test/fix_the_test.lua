local given, host = ...
local cases = require('cases')
local sheet = require('sheet')

local test = sheet.read(given.test)
local written = sheet.read(cases.write(host, {
  issue = given.issue,
  rules = given.rules_test,
  facts = { { "The test, and what it printed", given.test }, { "Why it is wrong", given.why } },
  question = [[Set this one test right, as one edit to one file: it is to test the same case, and to expect what the
    intent says should happen. Read the test as it stands now before you answer. Do not weaken it until it
    passes, and do not change the code under test.]],
}, "fix", test.CASE:render()))
return sheet.make(host, {
  { "COMMAND", test.COMMAND },
  { "COMMIT", written.COMMIT },
  { "KIND", test.KIND },
  { "FILE", written.FILE or test.FILE },
  { "CASE", test.CASE },
  { "WHY NONE WAS WRITTEN", written["WHY NONE WAS WRITTEN"] },
})
