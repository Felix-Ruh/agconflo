-- Code, no model: the plan with its corrected parts, and what was measured of its claims.
local given, host = ...
local sheet = require('sheet')

local corrected, measured = {}, {}
for _, part in ipairs(given.corrected:parts()) do
  local fields = sheet.read(part)
  corrected[fields.PART:render()] = fields.READS
end
for _, result in ipairs(given.results:parts()) do
  local fields = sheet.read(result)
  measured[#measured + 1] = fields.VERDICT:render() .. ": " .. fields.CLAIM:render()
end
local plan, fields = sheet.read(given.plan), {}
for _, name in ipairs({ "APPROACH", "DECISIONS", "CHANGES", "REQUIREMENTS", "TESTS", "PITFALLS" }) do
  fields[#fields + 1] = { name, corrected[name] or plan[name] }
end
fields[#fields + 1] = { "MEASURED", sheet.list(host, measured) }
return sheet.make(host, fields)
