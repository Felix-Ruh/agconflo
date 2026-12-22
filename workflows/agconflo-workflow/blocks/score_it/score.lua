-- Code, no model: a hypothesis with both its marks.
local given, host = ...
local sheet = require('sheet')

local hypothesis = sheet.read(given.hypothesis)
return sheet.make(host, {
  { "HYPOTHESIS", hypothesis.HYPOTHESIS },
  { "KIND", hypothesis.KIND },
  { "LIKELIHOOD", given.likelihood },
  { "HARM", given.harm },
})
