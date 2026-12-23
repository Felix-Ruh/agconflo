-- Code, no model: every hypothesis of every kind, one said twice in the same words once, and first the defects
-- known to stand before the change, for the review to test and file, what a reader of an edit still doubted when
-- it went in, and what the plan's experiments showed to come out otherwise unasked.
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
  { "done_quickly", "a quick way taken" },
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
add(given.apart, "a difference between text and code that the change leaves as it is")
local work, unasked = sheet.read(given.work), {}
if work["WHAT A READER OF AN EDIT STILL DOUBTED WHEN IT WENT IN"] then
  add(work["WHAT A READER OF AN EDIT STILL DOUBTED WHEN IT WENT IN"], "a doubt left by a reader of an edit")
end
for _, measured in ipairs(sheet.items(work["WHAT EXPERIMENTS SHOWED WHILE IT WAS PLANNED"])) do
  local _, after = measured:render():find("true: " .. require('told').NOT_ASKED_FOR, 1, true)
  unasked[#unasked + 1] = after and measured:render():sub(after + 1):match("^(.-) Seen: ")
end
add(sheet.list(host, unasked), "a regression, as an experiment showed of the plan")
for _, kind in ipairs(KINDS) do
  add(given[kind[1]], kind[2])
end
return sheet.list(host, items)
