local given, host = ...
local ask = require('ask')
local sheet = require('sheet')

local written = sheet.read(given.written)
if not written.COMMIT then
  return host.text(host.output, "")
end
local facts = {
  written.EDIT and { "The test, as the edit adding or changing it", written.EDIT }
    or { "The case, whose test stands in the project already", written.CASE },
}
if written["RAN BEFORE BY"] then
  facts[#facts + 1] = { "The command that ran it before this edit", written["RAN BEFORE BY"] }
end
return ask.step(host, {
  form = "command",
  rules = given.rules_test,
  facts = facts,
  question = [[Which command runs this one test and no other, and exits 0 when it passes and with another status
    when it fails? Take it from how this project runs its tests.]],
  look = "Look at how the project's own scripts run its tests.",
})
