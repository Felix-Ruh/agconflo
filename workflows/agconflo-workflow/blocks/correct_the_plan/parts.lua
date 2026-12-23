-- Code, no model: each further part of the plan beside the results and the approach as these left it; none where
-- nothing was tried.
local given, host = ...
local sheet = require('sheet')

local items, plan = {}, sheet.read(given.plan)
if #given.shown:parts() > 0 then
  for _, name in ipairs({ "CHANGES", "REQUIREMENTS", "TESTS", "PITFALLS" }) do
    items[#items + 1] = sheet.make(host, {
      { "PART", name },
      { "READS", plan[name] },
      { "APPROACH", given.approach },
      { "RESULTS", given.shown },
    })
  end
end
return sheet.list(host, items)
