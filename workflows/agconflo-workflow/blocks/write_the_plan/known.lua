-- Code, no model: what the plan is made from, and on a plan made again what the caller says to keep, or what showed a
-- first attempt to be wrong and what of it stands.
local given, host = ...
local sheet = require('sheet')

local understood = sheet.read(given.understood)
local again, first = given.keep:render() ~= "", sheet.read(given.found)
return sheet.make(host, {
  { "ASKED", understood.ASKED },
  { "HOW IT WORKS TODAY", understood.HOW },
  { "WHAT AN EXPERIMENT SHOWED OF IT", given.shown },
  { "WHAT EACH ITEM IT TOUCHES HOLDS", given.facts },
  { "DECIDED", given.decided },
  { "WHAT THE CALLER SAYS TO KEEP, WHICH THE PLAN BEFORE DID NOT", again and given.keep or nil },
  { "WHAT WAS WRONG IN A FIRST ATTEMPT", first["FOUND WRONG"] },
  { "WHAT THAT ATTEMPT MADE, WHICH STANDS IN THE PROJECT", first.MADE },
  { "THE PLAN BEFORE", again and given.before or first.PLAN },
})
