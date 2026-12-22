local given, host = ...
local ask = require('ask')
local sheet = require('sheet')

-- How often a test is fixed before it is taken as right.
local FIXES = 3 -- DEC_BOARD_TEST_FIXES

local test = sheet.read(given.test)
local fixed = tonumber(test.FIXES and test.FIXES:render() or "") or 0
local word, why = "CODE", "The test was set right " .. fixed .. " times and fails still, so the code is taken as wrong."
if fixed < FIXES then
  local options = {
    { "TEST", "it expects what the intent does not say, or fails for a reason of its own" },
    { "CODE", "the code does not do what the intent says, and this change is at fault" },
  }
  -- Whether it fails without the change as well; the project's gate is no test of its own to run so.
  local before = "It could not be run there."
  if test.KIND:render() ~= "gate" then
    local status, said = sheet.ran(host.call("run_before", { test = given.test }))
    if status == 0 then
      before = "It passes there."
    elseif status ~= 125 then
      before = "It fails there too (exit status " .. status .. "):\n" .. said
      options[3] = { "OLDER", "what it shows is a defect that was there before this change, and the issue does not ask "
        .. "for it to be put right" }
    end
  end
  local verdict = ask.ask(host, {
    form = "verdict",
    why = "what is wrong, as one sentence that is true of it as it stands, and what the intent says should happen",
    limit = 1500,
    options = options,
    issue = given.issue,
    rules = given.rules_test,
    facts = {
      { "The change and what it is meant to do", given.change },
      { "The test that fails", given.test },
      { "The same test on the code without this change", before },
    },
    question = [[This test fails. Which of the two is wrong, measured by the intent: what the issue asks for and
      what the project's own texts say should happen? What this change was planned to do counts only where both
      are silent. The test is wrong where it expects something the intent does not say, or where it fails for a
      reason of its own. The code is wrong where it does not do what the intent says. What was so before this
      change, and the issue does not ask for, is no fault of the change.]],
  })
  word, why = verdict.word, verdict.why
end
return sheet.make(host, {
  { "WHY", why },
  { "STOOD BEFORE", word == "OLDER" and "yes" or nil },
  { "THE TEST", test.CASE },
  { "ITS COMMAND", test.COMMAND },
  { "WHAT IT PRINTED", test.OUTPUT },
}), word == "CODE" and "code_wrong" or "test_wrong"
