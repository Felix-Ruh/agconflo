-- Code, no model: what the message is written from.
local given, host = ...
local sheet = require('sheet')

local plan = sheet.read(given.plan)
return sheet.make(host, {
  { "WHAT AN EXPERIMENT SHOWED BEFORE THE CHANGE", given.shown },
  { "THE PLAN'S APPROACH", plan.APPROACH },
  { "WHAT WAS DECIDED", plan.DECISIONS },
  { "THE CHANGE", sheet.read(given.change)["THE CHANGE"] },
  { "THE CHECKS ON ITS FINAL STATE", sheet.clip(given.gate:render(), 1500) },
})
