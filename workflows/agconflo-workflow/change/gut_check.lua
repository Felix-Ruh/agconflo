local given, host = ...
local ask = require('ask')
local sheet = require('sheet')

local work = sheet.read(given.work)
if sheet.read(given.item).COMMIT then
  return sheet.make(host, { { "VERDICT", "FINE" }, { "WHY", "a first attempt made it, and a reader let it by then" } })
end
local verdict = ask.ask(host, {
  form = "verdict",
  why = "what is wrong and where, or what makes it right",
  limit = 1200,
  options = {
    { "FINE", "nothing is obviously wrong" },
    { "WRONG", "something is, and it can be named" },
  },
  issue = given.issue,
  rules = given.rules_review,
  facts = {
    { "The change that was to be made", sheet.read(given.item).WHAT },
    { "What was tried for it, the latest last", work.HISTORY },
    { "The edit", work.EDIT },
    { "What it changed in the project", work.DIFF },
  },
  question = [[Is anything in this edit obviously wrong? Only what a careful reader sees at once from what is
    shown: a condition turned around, a case forgotten, a name that does not match, something left half done or
    done twice. The project builds with it, and tests and a review follow, so doubts and matters of taste are no
    reason.]],
})
return sheet.make(host, { { "VERDICT", verdict.word }, { "WHY", verdict.why } })
