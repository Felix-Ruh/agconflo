local given, host = ...
local ask = require('ask')
local sheet = require('sheet')

local written = sheet.read(given.written)
if not written.COMMIT then
  return host.text(host.output, "")
end
return ask.step(host, {
  form = "command",
  rules = given.rules_test,
  facts = {
    { "The test, as the edit adding or changing it", written.EDIT },
    { "The case, whose test stands in the project already", not written.EDIT and written.CASE or nil },
    { "The command that ran it before this edit", written["RAN BEFORE BY"] },
  },
  question = [[Which command runs this one test and no other, and exits 0 when it passes and with another status
    when it fails? Take it from how this project runs its tests.]],
  look = "Look at how the project's own scripts run its tests.",
})
