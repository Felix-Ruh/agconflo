-- Code, no model: each claim with what its experiment has to know: the plan resting on it, and for one about the
-- planned change that change, which the copy it is tried on does not hold yet (DEC_PLANNED_CHANGE_TRIED_FIRST).
local given, host = ...
local sheet = require('sheet')

local plan, items = sheet.read(given.plan), {}
for _, claim in ipairs(given.claims:parts()) do
  items[#items + 1] = sheet.make(host, {
    { "CLAIM", claim },
    { "ABOUT", sheet.make(host, { { "A PLAN RESTS ON IT, WHOSE APPROACH IS", plan.APPROACH } }) },
  })
end
for _, claim in ipairs(given.breaks:parts()) do
  items[#items + 1] = sheet.make(host, {
    { "CLAIM", claim },
    { "ABOUT", sheet.make(host, {
      { "IT IS SAID OF THE PROJECT WITH A PLANNED CHANGE, NOT OR NOT ALL MADE IN IT YET, WHOSE APPROACH IS",
        plan.APPROACH },
      { "THE EDITS OF THAT CHANGE", plan.CHANGES },
    }) },
  })
end
return sheet.list(host, items)
