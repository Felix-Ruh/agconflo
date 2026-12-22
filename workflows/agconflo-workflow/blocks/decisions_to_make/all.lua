-- Code, no model: every decision to make, first those the differences between the project's texts and its code leave open.
local given, host = ...
local sheet = require('sheet')

return sheet.list(host, sheet.items(given.open, given.decisions))
