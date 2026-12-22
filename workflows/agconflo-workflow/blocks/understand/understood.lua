-- Code, no model: the eight answers on one sheet.
local given, host = ...
local sheet = require('sheet')

return sheet.make(host, {
  { "ASKED", given.asked },
  { "KIND", given.kind },
  { "CLAIM", given.claim },
  { "HOW", given.how },
  { "FILES", given.files },
  { "CALLERS", given.callers },
  { "TESTS", given.tests },
  { "DOCS", given.docs },
})
