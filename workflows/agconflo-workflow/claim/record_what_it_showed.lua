-- Code, no model: what the experiment on a claim of the plan showed, recorded in the project's graph where it has one,
-- and handed on with the id it has there.
local given, host = ...
local sheet = require('sheet')

local found = sheet.read(given.found)
return sheet.make(host, {
  { "VERDICT", found.VERDICT },
  { "CLAIM", found.CLAIM },
  { "COMMAND", found.COMMAND },
  { "SEEN", found.SEEN },
  { "EVIDENCE", require('evidence').record(host, found) },
})
