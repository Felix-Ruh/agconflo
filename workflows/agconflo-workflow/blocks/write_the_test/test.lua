-- Code, no model: one test as the steps after it read it, the command running it first.
local given, host = ...
local sheet = require('sheet')

local written = sheet.read(given.written)
-- What earlier tries at this test noticed stands beside what this one did.
local noticed = given.noticed
if written["NOTICED BEFORE"] then
  noticed = host.compose(host.output, { written["NOTICED BEFORE"], given.noticed }, "\n")
end
return sheet.make(host, {
  { "COMMAND", given.command },
  { "COMMIT", written.COMMIT },
  { "KIND", written.KIND },
  { "FILE", written.FILE },
  { "CASE", written.CASE },
  { "NOTICED", noticed },
  { "WHY NONE WAS WRITTEN", written["WHY NONE WAS WRITTEN"] },
})
