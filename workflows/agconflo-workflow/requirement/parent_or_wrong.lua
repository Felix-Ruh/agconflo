local given, host = ...
local ask = require('ask')
local sheet = require('sheet')

local plan = sheet.read(given.plan)
local verdict = ask.ask(host, {
  form = "verdict",
  why = "why, naming the parent it is judged by",
  limit = 1200,
  options = {
    { "PARENT", "a need it is derived from changes, or has changed, and it has to follow" },
    { "WRONG", "it is wrong for the needs it is derived from, whatever the work at hand" },
    { "SAME", "its wording stays true, so it does not change" },
    { "NEITHER", "it would have to change, and by neither of these rights" },
  },
  issue = given.issue,
  rules = given.rules_author_need,
  facts = {
    { "The requirement and how the plan would have it read", given.requirement },
    { "The plan's approach", plan.APPROACH },
    { "Every requirement the plan changes, this one among them", plan.REQUIREMENTS },
    { "Its impact", given.impact },
  },
  question = [[By what right would this requirement's wording change? Judge it against the needs it is derived
    from and against nothing else: that the work at hand would be easier is no reason. Its impact lists what it
    answers to and what depends on it.]],
})
return sheet.make(host, {
  { "REQUIREMENT", given.requirement },
  { "RIGHT", verdict.word },
  { "WHY", verdict.why },
}), verdict.word == "NEITHER" and "neither" or "reason"
