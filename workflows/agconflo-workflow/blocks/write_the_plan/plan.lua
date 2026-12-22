-- Code, no model: the plan's parts on one sheet, the decisions it follows among them.
local given, host = ...
local sheet = require('sheet')

local known = sheet.read(given.known)
return sheet.make(host, {
  { "APPROACH", given.approach },
  { "DECISIONS", known.DECIDED },
  { "CHANGES", given.changes },
  { "REQUIREMENTS", given.requirements },
  { "TESTS", given.tests },
  { "PITFALLS", given.pitfalls },
})
