local given, host = ...
local ask = require('ask')
local sheet = require('sheet')

local verdict = ask.ask(host, {
  form = "verdict",
  why = "the place in the change that breaks it and how, or why it is kept",
  limit = 1000,
  options = {
    { "YES", "the change breaks it at a place you can name" },
    { "NO", "it is kept, or says nothing about what was changed" },
  },
  issue = given.issue,
  rules = given.rules_review,
  facts = { { "The change", given.work }, { "The rule or decision", given.rule } },
  question = [[Does the change break this one rule or decision? YES only where you can name the place in the change
    that breaks it. A rule that says nothing about what was changed is not broken.]],
})
if verdict.word == "YES" then
  return host.text(host.output, "The change breaks " .. sheet.about(given.rule:render()) .. ": " .. verdict.why), "broken"
end
return host.text(host.output, verdict.why), "kept_to"
