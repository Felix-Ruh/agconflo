-- Code, no model: each claim with what its experiment has to know: the plan resting on it, and for what comes out
-- otherwise with the planned change that change, which the copy it is tried on does not hold yet
-- (DEC_TRIED_WHERE_THE_PLAN_DEPENDS_ON_IT), and whether the issue or a decision asks for it.
local given, host = ...
local sheet = require('sheet')

local plan, items = sheet.read(given.plan), {}
for _, claim in ipairs(given.claims:parts()) do
  items[#items + 1] = sheet.make(host, {
    { "CLAIM", claim },
    { "ABOUT", sheet.make(host, { { "A PLAN RESTS ON IT, WHOSE APPROACH IS", plan.APPROACH } }) },
  })
end
for _, item in ipairs(given.asked_for:parts()) do
  local otherwise = sheet.read(item)
  local asked = otherwise["IT IS ASKED FOR"]:render() == "YES"
  items[#items + 1] = sheet.make(host, {
    { "CLAIM", (asked and "" or require('told').NOT_ASKED_FOR) .. otherwise.OTHERWISE:render() },
    { "ABOUT", sheet.make(host, {
      { "IT IS SAID OF THE PROJECT TODAY AND WITH A PLANNED CHANGE, NOT OR NOT ALL MADE IN IT YET, WHOSE APPROACH IS",
        plan.APPROACH },
      { "THE EDITS OF THAT CHANGE", plan.CHANGES },
    }) },
  })
end
return sheet.list(host, items)
