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
    { "EXPERIMENT", "it broke down or tested something else" },
    { "INTENDED", "what it saw is so and is no defect: the intent asks for it, or nothing about it is wrong" },
    { "CODE", "the code really does what the hypothesis says, and should not" },
  },
  issue = given.issue,
  rules = given.rules_review,
  facts = {
    { "What the change is meant to do", sheet.read(given.change)["WHAT IT IS MEANT TO DO"] },
    { "The hypothesis, its experiment and what that showed", given.seen },
  },
  question = [[The experiment says the hypothesis holds. Is that so, and is it a defect, measured by the intent: what the
    issue asks for and what the project says should happen? That this change was planned so is neither. The experiment is
    wrong where it broke down or tested something else. What it saw is intended where the intent asks for it, or where
    nothing about it is wrong. The code is wrong where it really does what the hypothesis says and should not.]],
})
if verdict.word == "INTENDED" then
  return sheet.make(host, { { "NO DEFECT", verdict.why } }), "experiment_wrong"
end
return host.text(host.output, verdict.why), verdict.word == "EXPERIMENT" and "experiment_wrong" or "code_wrong"
