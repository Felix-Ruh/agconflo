-- Code, no model: each difference found between the project's texts and the code the change is about.
local given, host = ...
local sheet = require('sheet')

return sheet.list(host, sheet.items(sheet.read(given.understood).DIFFERS))
