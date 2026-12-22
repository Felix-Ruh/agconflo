-- Code, no model: every decision to make, those of the differences first.
local given, host = ...
local sheet = require('sheet')

return sheet.list(host, sheet.items(given.open, given.decisions))
