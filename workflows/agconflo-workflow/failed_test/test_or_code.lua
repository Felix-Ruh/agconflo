local given, host = ...
local ask = require('ask')
local sheet = require('sheet')

-- How often a test is fixed before it is taken as right.
local FIXES = 3 -- DEC_BOARD_TEST_FIXES

local test = sheet.read(given.test)
local fixed = tonumber(test.FIXES and test.FIXES:render() or "") or 0
local word, why = "CODE", "The test was set right " .. fixed .. " times and fails still, so the code is taken as wrong."
if fixed < FIXES then
  local verdict = ask.ask(host, {
    form = "verdict",
    why = "what is wrong in it, and what the intent says should happen",
    limit = 1500,
    options = {
      { "TEST", "it expects what the intent does not say, or fails for a reason of its own" },
      { "CODE", "the code does not do what the intent says" },
    },
    issue = given.issue,
    rules = given.rules_test,
    facts = { { "The change and what it is meant to do", given.change }, { "The test that fails", given.test } },
    question = [[This test fails. Which of the two is wrong, measured by the intent: what the issue asks for and
      what the plan says should happen? The test is wrong where it expects something the intent does not say, or
      where it fails for a reason of its own. The code is wrong where it does not do what the intent says.]],
  })
  word, why = verdict.word, verdict.why
end
return sheet.make(host, {
  { "WHY", why },
  { "THE TEST", test.CASE },
  { "ITS COMMAND", test.COMMAND },
  { "WHAT IT PRINTED", test.OUTPUT },
}), word == "TEST" and "test_wrong" or "code_wrong"
