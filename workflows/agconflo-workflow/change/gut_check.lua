local given, host = ...
local ask = require('ask')
local sheet = require('sheet')

local work, item = sheet.read(given.work), sheet.read(given.item)
if item.COMMIT then
  return sheet.make(host, { { "VERDICT", "FINE" }, { "WHY", "a first attempt made it, and a reader let it by then" } })
end
local facts = {
  { "The change that was to be made", item.WHAT },
  { "What was tried for it, the latest last", work.HISTORY },
  { "The edit", work.EDIT },
  { "What it changed in the project", work.DIFF },
}
if item.WRITTEN then
  table.insert(facts, 2, { "What was done for it", item.WRITTEN })
end
-- What stands since an earlier change is not missing from this one (DEC_GUT_CHECK_SHOWN_EARLIER_CHANGES).
local before = item.KIND:render() == "change" and host.call("made_before", {}):render() or ""
if before ~= "" then
  table.insert(facts, 3, { "What the changes before this one made of the code, which stands in the project", before })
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
  facts = facts,
  question = [[Is anything in this edit obviously wrong? Only what a careful reader sees at once from what is
    shown: a condition turned around, a case forgotten, a name that does not match, something left half done or
    done twice. The project builds with it, and tests and a review follow, so doubts and matters of taste are no
    reason.]],
})
return sheet.make(host, { { "VERDICT", verdict.word }, { "WHY", verdict.why } })
