-- Code, no model: what was found out of one alternative, recorded in the project's graph where it has
-- one, and handed on with the id it has there.
local given, host = ...
local sheet = require('sheet')

local found = sheet.read(given.found)
return sheet.make(host, {
  { "EVIDENCE", require('evidence').record(host, found) },
  { "ABOUT", given.alternative },
  { "ASKED", found.CLAIM or found.QUESTION },
  { "FOUND", found.SEEN or found.ANSWER },
  { "THE CLAIM IS", found.VERDICT },
})
