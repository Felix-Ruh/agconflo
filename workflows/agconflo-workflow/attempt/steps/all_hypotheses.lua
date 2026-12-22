-- Code, no model: every hypothesis of every kind, one said twice in the same words once, and first the defects
-- the work's tests met that stood before the change, for the review to test and file, and what a reader of an
-- edit still doubted when it went in.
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
local function add(hypotheses, kind)
  for _, hypothesis in ipairs(hypotheses:parts()) do
    local plain = hypothesis:render():lower():gsub("[%s%p]+", " ")
    if not said[plain] then
      said[plain] = true
      items[#items + 1] = sheet.make(host, { { "HYPOTHESIS", hypothesis }, { "KIND", kind } })
    end
  end
end
add(host.call("older_defects", {}), "a defect older than the change, met by a test")
local doubted = sheet.read(given.work)["WHAT A READER OF AN EDIT STILL DOUBTED WHEN IT WENT IN"]
if doubted then
  add(doubted, "a doubt left by a reader of an edit")
end
for _, kind in ipairs(KINDS) do
  add(given[kind[1]], kind[2])
end
return sheet.list(host, items)
