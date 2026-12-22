-- Code, no model: what one item came to.
local given, host = ...
local sheet = require('sheet')

return sheet.make(host, { { "ITEM", sheet.read(given.item).ITEM }, { "MATTERS", given.matters }, { "ALSO", given.also } })
