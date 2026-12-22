-- Code, no model: what the last attempt came to: VERDICT is true, false or unsettled.
local given, host = ...
local sheet = require('sheet')

local what = sheet.read(given.what)
local tries = given.tried:parts()
local last = sheet.read(tries[#tries])
local shown = last.SHOWN:render()
return sheet.make(host, {
  { "VERDICT", (shown == "true" or shown == "false") and shown or "unsettled" },
  { "CLAIM", what.CLAIM },
  { "COMMAND", last.COMMAND },
  { "EXPECTED", last.EXPECTED },
  { "SEEN", last.SEEN or last.WHY },
  { "ATTEMPTS", tostring(#tries) },
  { "OUTPUT", last.OUTPUT },
})
