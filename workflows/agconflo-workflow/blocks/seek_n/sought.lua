-- Code, no model: a finding's title and the words to search for.
local given, host = ...
local sheet = require('sheet')

return sheet.make(host, { { "TITLE", given.title }, { "WORDS", given.words } })
