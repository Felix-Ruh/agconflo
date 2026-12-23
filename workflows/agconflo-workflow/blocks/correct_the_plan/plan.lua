-- Code, no model: the plan with its corrected parts, what was measured of its claims, now and for a first attempt, and which
-- of them were not tried and why.
local given, host = ...
local sheet = require('sheet')

local plan = sheet.read(given.plan)
local corrected, measured, left = {}, plan.MEASURED and sheet.items(plan.MEASURED) or {}, {}
corrected.APPROACH = given.approach
for _, part in ipairs(given.corrected:parts()) do
  local fields = sheet.read(part)
  corrected[fields.PART:render()] = fields.READS
end
for _, result in ipairs(given.results:parts()) do
  local fields = sheet.read(result)
  if fields["NOT TRIED"] then
    left[#left + 1] = fields.CLAIM:render() .. " Why not: " .. fields["NOT TRIED"]:render()
  else
    measured[#measured + 1] = fields.VERDICT:render() .. ": " .. fields.CLAIM:render() .. " Seen: "
      .. fields.SEEN:render() .. " " .. fields.EVIDENCE:render()
  end
end
local fields = {}
for _, name in ipairs({ "APPROACH", "DECISIONS", "CHANGES", "REQUIREMENTS", "TESTS", "PITFALLS" }) do
  fields[#fields + 1] = { name, corrected[name] or plan[name] }
end
fields[#fields + 1] = { "MEASURED", sheet.list(host, measured) }
fields[#fields + 1] = { "NOT TRIED, AS THE PLAN DOES NOT DEPEND ON IT", #left > 0 and sheet.list(host, left) or nil }
fields[#fields + 1] = { "WHAT WAS WRONG IN A FIRST ATTEMPT", plan["WHAT WAS WRONG IN A FIRST ATTEMPT"] }
return sheet.make(host, fields)
