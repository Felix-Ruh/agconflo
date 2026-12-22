-- Code, no model: whether the test passed with the change and failed without it, by the status of running
-- it twice; one that proves nothing is written again, and taken out where no fix is left.
local given, host = ...
local sheet = require('sheet')

local FIXES = 2 -- DEC_BOARD_REVERT_PROOF_FIXES

local status, said = sheet.ran(given.results)
local tried, test = sheet.items(given.tried), sheet.read(given.test)
if status == 0 then
  return host.text(host.output, said), "yes"
end
tried[#tried + 1] = sheet.make(host, {
  { "TRIED", test.CASE },
  { "ITS COMMAND", test.COMMAND },
  { "WHY NONE WAS WRITTEN", test["WHY NONE WAS WRITTEN"] },
  { "WHAT IT SHOWED", sheet.clip(said, 4000) },
  { "NOTICED", sheet.field(given.test, "NOTICED"):find("%S") and test.NOTICED or nil },
})
if test.COMMIT and #tried <= FIXES then
  return sheet.list(host, tried), "no"
end
local commit = test.COMMIT and test.COMMIT:render():match("^%x+$")
if commit then
  host.call("take_out", { commit = commit })
end
return sheet.list(host, tried), "given_up"
