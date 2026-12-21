-- Code, no model: what the plan is made from, and on a plan made again what the caller says to keep.
local given, host = ...
local sheet = require('sheet')

local understood = sheet.read(given.understood)
local again = given.keep:render() ~= ""
return sheet.make(host, {
  { "ASKED", understood.ASKED },
  { "HOW IT WORKS TODAY", understood.HOW },
  { "WHAT AN EXPERIMENT SHOWED OF IT", given.shown },
  { "WHAT EACH ITEM IT TOUCHES HOLDS", given.facts },
  { "DECIDED", given.decided },
  { "WHAT THE CALLER SAYS TO KEEP, WHICH THE PLAN BEFORE DID NOT", again and given.keep or nil },
  { "THE PLAN BEFORE", again and given.before or nil },
})
