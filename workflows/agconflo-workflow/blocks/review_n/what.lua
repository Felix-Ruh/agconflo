-- Code, no model: the hypothesis as the claim to settle, by the command that sets a wrong experiment right
-- where there is one.
local given, host = ...
local sheet = require('sheet')

local hypothesis = sheet.read(given.hypothesis)
return sheet.make(host, {
  { "CLAIM", hypothesis.HYPOTHESIS },
  { "ABOUT", sheet.make(host, {
    { "A REVIEW OF A CHANGE SUSPECTS IT, AS", hypothesis.KIND },
    { "THE CHANGE, WHICH IS IN THE PROJECT", given.change },
  }) },
  { "COMMAND", sheet.read(given.fixed).COMMAND },
})
