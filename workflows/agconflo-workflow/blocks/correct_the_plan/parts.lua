-- Code, no model: each part of the plan with the results showing a claim of it to be wrong; none where
-- no result does.
local given, host = ...
local sheet = require('sheet')

local wrong = {}
for _, result in ipairs(given.results:parts()) do
  local fields = sheet.read(result)
  if fields.VERDICT:render() == "false" then
    wrong[#wrong + 1] = sheet.make(host, {
      { "THE PLAN CLAIMED", fields.CLAIM },
      { "WHICH IS NOT SO", fields.SEEN },
      { "SHOWN BY", fields.COMMAND },
    })
  end
end
local items = {}
if #wrong > 0 then
  local plan = sheet.read(given.plan)
  for _, name in ipairs({ "APPROACH", "CHANGES", "REQUIREMENTS", "TESTS", "PITFALLS" }) do
    items[#items + 1] = sheet.make(host, {
      { "PART", name },
      { "READS", plan[name] },
      { "RESULTS", sheet.list(host, wrong) },
      { "PLAN", given.plan },
    })
  end
end
return sheet.list(host, items)
