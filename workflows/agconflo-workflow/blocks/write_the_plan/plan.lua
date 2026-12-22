-- Code, no model: the plan's parts on one sheet, the decisions it follows among them; on a second attempt with the
-- changes that stand, what was measured before, and what was wrong.
local given, host = ...
local sheet = require('sheet')

local known = sheet.read(given.known)
local wrong, changes, listed = known["WHAT WAS WRONG IN A FIRST ATTEMPT"], {}, {}
local function list(change)
  if not listed[change] then
    changes[#changes + 1], listed[change] = change, true
  end
end
local stands = known["WHAT THAT ATTEMPT MADE, WHICH STANDS IN THE PROJECT"]
for _, made in ipairs(stands and stands:parts() or {}) do
  local fields = sheet.read(made)
  if fields.KIND:render() == "change" then
    list(fields.WHAT:render())
  end
end
for _, change in ipairs(given.changes:parts()) do
  list(change:render())
end
return sheet.make(host, {
  { "APPROACH", given.approach },
  { "DECISIONS", known.DECIDED },
  { "CHANGES", sheet.list(host, changes) },
  { "REQUIREMENTS", given.requirements },
  { "TESTS", given.tests },
  { "PITFALLS", given.pitfalls },
  { "MEASURED", wrong and sheet.read(known["THE PLAN BEFORE"]).MEASURED },
  { "WHAT WAS WRONG IN A FIRST ATTEMPT", wrong },
})
