local given, host = ...
local ask = require('ask')
local sheet = require('sheet')

local written = sheet.read(given.written)
if not written.EDIT then
  return host.text(host.output, "")
end
return ask.step(host, {
  form = "command",
  rules = given.rules_test,
  facts = { { "The test, as the edit adding it", written.EDIT } },
  question = [[Which command runs this one test and no other, and exits 0 when it passes and with another status
    when it fails? Take it from how this project runs its tests.]],
  look = "Look at how the project's own scripts run its tests.",
})
