-- Code, no model: every hypothesis of every kind, one said twice in the same words once.
local given, host = ...
local sheet = require('sheet')

local KINDS = {
  { "regressions", "a regression" },
  { "undone", "an earlier fix undone" },
  { "new_defects", "a new defect" },
  { "what_users_see", "what users see" },
  { "rules_broken", "a rule broken" },
  { "hollow_tests", "a hollow test" },
  { "cost", "a cost" },
  { "broken", "a rule broken" },
}

local said, items = {}, {}
for _, kind in ipairs(KINDS) do
  for _, hypothesis in ipairs(given[kind[1]]:parts()) do
    local plain = hypothesis:render():lower():gsub("[%s%p]+", " ")
    if not said[plain] then
      said[plain] = true
      items[#items + 1] = sheet.make(host, { { "HYPOTHESIS", hypothesis }, { "KIND", kind[2] } })
    end
  end
end
return sheet.list(host, items)
