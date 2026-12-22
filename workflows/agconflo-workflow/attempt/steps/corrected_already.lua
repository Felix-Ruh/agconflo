-- Code, no model: a change found wrong goes round once, with what was found, its plan and what was made by it, or is taken
-- as wrong.
local given, host = ...
local sheet = require('sheet')

local CORRECTIONS = 1 -- DEC_BOARD_ONE_CORRECTION

local corrected = given.found:render() == "" and 0 or 1
if corrected >= CORRECTIONS then
  return host.compose(host.output, given.why:parts(), "\n\n"), "yes"
end
return sheet.make(host, {
  { "FOUND WRONG", given.why },
  { "PLAN", given.plan },
  { "MADE", given.made },
}), "no"
