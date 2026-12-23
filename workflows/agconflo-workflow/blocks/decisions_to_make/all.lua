-- Code, no model: every decision to make, first those that differences between the texts and the code leave open.
local given, host = ...
local sheet = require('sheet')

return sheet.list(host, sheet.items(given.open, given.decisions))
