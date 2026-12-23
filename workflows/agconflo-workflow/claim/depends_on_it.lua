local given, host = ...
local ask = require('ask')
local sheet = require('sheet')
local NOT_ASKED_FOR = require('told').NOT_ASKED_FOR

local what = sheet.read(given.what)
local tried = { { "CLAIM", what.CLAIM }, { "ABOUT", what.ABOUT } }
-- What nobody asks for and the change brings is what trying it before it is built is for (DEC_TRIED_WHERE_THE_PLAN_DEPENDS_ON_IT).
if what.CLAIM:render():sub(1, #NOT_ASKED_FOR) == NOT_ASKED_FOR then
  return sheet.make(host, tried), "yes"
end
local verdict = ask.ask(host, {
  form = "verdict",
  why = "what would read otherwise and in which of the two cases, or why nothing would",
  options = {
    { "YES", "something in the plan depends on it" },
    { "NO", "the plan is carried out as it is either way" },
  },
  issue = given.issue,
  rules = given.rules_plan,
  facts = { { "The plan", given.plan }, { "The claim", what.CLAIM } },
  question = [[An experiment will show this claim to be true or to be false. Does this plan depend on which? Go through its approach,
    changes, requirements, tests and pitfalls, once as if the claim had come out true and once as if it had come out
    false. It is YES where in one of the two cases something in them would have to read otherwise. It is NO where the
    plan would be carried out word for word as it is in both: where the claim only says that something is done
    elsewhere in the same way, where it says again what a decision of the plan names as shown by an experiment, or
    where the plan makes what it speaks of itself.]],
})
if verdict.word == "YES" then
  return sheet.make(host, tried), "yes"
end
return sheet.make(host, { { "CLAIM", what.CLAIM }, { "NOT TRIED", verdict.why } }), "no"
