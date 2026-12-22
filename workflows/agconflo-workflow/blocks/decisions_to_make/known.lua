-- Code, no model: what is known of the work before anything is decided.
local given, host = ...
local sheet = require('sheet')

local understood = sheet.read(given.understood)
return sheet.make(host, {
  { "PULL REQUEST", given.pull_request },
  { "ASKED", understood.ASKED },
  { "WHY SOMETHING HAS TO CHANGE", given.why },
  { "HOW IT WORKS TODAY", understood.HOW },
  { "WHAT AN EXPERIMENT SHOWED OF IT", given.shown },
  { "WHAT EACH ITEM IT TOUCHES HOLDS", given.facts },
})
