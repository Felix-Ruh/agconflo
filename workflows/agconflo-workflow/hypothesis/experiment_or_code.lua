local given, host = ...
local ask = require('ask')
local sheet = require('sheet')

-- How often an experiment is fixed before what it shows is taken as so.
local FIXES = 3 -- DEC_BOARD_EXPERIMENT_FIXES

local fixed = tonumber(sheet.field(given.fixed, "FIXES")) or 0
if fixed >= FIXES then
  return host.text(host.output, "The experiment was set right " .. fixed .. " times and shows it still, so it is taken as so."),
    "code_wrong"
end
local verdict = ask.ask(host, {
  form = "verdict",
  why = "what is wrong in it, and what the intent says",
  limit = 1500,
  options = {
    { "EXPERIMENT", "it broke down, tested something else, or saw what the intent asks for" },
    { "CODE", "the code really does what the hypothesis says, and should not" },
  },
  issue = given.issue,
  rules = given.rules_review,
  facts = {
    { "What the change is meant to do", sheet.read(given.change)["WHAT IT IS MEANT TO DO"] },
    { "The hypothesis, its experiment and what that showed", given.seen },
  },
  question = [[The experiment says the hypothesis holds. Is that so, measured by the intent: what the issue asks for and
    what the project says should happen? The experiment is wrong where it broke down, where it tested something else, or
    where what it saw is what the intent asks for. The code is wrong where it really does what the hypothesis says and
    should not.]],
})
return host.text(host.output, verdict.why), verdict.word == "EXPERIMENT" and "experiment_wrong" or "code_wrong"
