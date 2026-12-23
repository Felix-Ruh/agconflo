-- Code, no model: what the experiment on a claim of the plan showed, recorded in the project's graph where it has one,
-- and handed on with the id it has there; one that was not tried is handed on with the reason.
local given, host = ...
local sheet = require('sheet')

local found = sheet.read(given.found)
if found["NOT TRIED"] then
  return sheet.make(host, { { "CLAIM", found.CLAIM }, { "NOT TRIED", found["NOT TRIED"] } })
end
return sheet.make(host, {
  { "VERDICT", found.VERDICT },
  { "CLAIM", found.CLAIM },
  { "COMMAND", found.COMMAND },
  { "SEEN", found.SEEN },
  { "EVIDENCE", require('evidence').record(host, found) },
})
