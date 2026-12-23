-- Code, no model: the plan with its corrected parts, and what was measured of its claims, now and for a first attempt.
local given, host = ...
local sheet = require('sheet')

local plan = sheet.read(given.plan)
local corrected, measured = {}, plan.MEASURED and sheet.items(plan.MEASURED) or {}
corrected.APPROACH = given.approach
for _, part in ipairs(given.corrected:parts()) do
  local fields = sheet.read(part)
  corrected[fields.PART:render()] = fields.READS
end
for _, result in ipairs(given.results:parts()) do
  local fields = sheet.read(result)
  measured[#measured + 1] = fields.VERDICT:render() .. ": " .. fields.CLAIM:render() .. " Seen: "
    .. fields.SEEN:render() .. " " .. fields.EVIDENCE:render()
end
local fields = {}
for _, name in ipairs({ "APPROACH", "DECISIONS", "CHANGES", "REQUIREMENTS", "TESTS", "PITFALLS" }) do
  fields[#fields + 1] = { name, corrected[name] or plan[name] }
end
fields[#fields + 1] = { "MEASURED", sheet.list(host, measured) }
fields[#fields + 1] = { "WHAT WAS WRONG IN A FIRST ATTEMPT", plan["WHAT WAS WRONG IN A FIRST ATTEMPT"] }
return sheet.make(host, fields)
