-- Code, no model: the edit committed where the gut check found nothing, or has refused often enough; else
-- its verdict added to the history the next try is given.
local given, host = ...
local sheet = require('sheet')

local REFUSALS = 2 -- DEC_BOARD_GUT_CHECK_REFUSALS

local work, item, verdict = sheet.read(given.work), sheet.read(given.item), sheet.read(given.verdict)
local history, refusals = sheet.items(work.HISTORY), 0
if verdict.VERDICT:render() == "WRONG" then
  history[#history + 1] = sheet.make(host, { { "REFUSED BY A READER OF THE EDIT", verdict.WHY } })
end
for _, entry in ipairs(history) do
  if sheet.read(entry)["REFUSED BY A READER OF THE EDIT"] then
    refusals = refusals + 1
  end
end
if verdict.VERDICT:render() == "WRONG" and refusals < REFUSALS then
  return sheet.list(host, history), "no"
end
local commit = item.COMMIT and item.COMMIT:render()
  or host.call("commit_the_edit", { kind = item.KIND, what = item.WHAT }):render():match("%x+") or ""
return sheet.make(host, {
  { "COMMIT", commit ~= "" and commit or "(nothing had to change)" },
  { "KIND", item.KIND },
  { "WHAT", item.WHAT },
  { "LEFT WITH A READER'S DOUBT", verdict.VERDICT:render() == "WRONG" and verdict.WHY or nil },
}), "yes"
