-- Code, no model: one test as the steps after it read it, the command running it first.
local given, host = ...
local sheet = require('sheet')

local written = sheet.read(given.written)
return sheet.make(host, {
  { "COMMAND", given.command },
  { "COMMIT", written.COMMIT },
  { "KIND", written.KIND },
  { "FILE", written.FILE },
  { "CASE", written.CASE },
  { "NOTICED", given.noticed },
  { "WHY NONE WAS WRITTEN", written["WHY NONE WAS WRITTEN"] },
})
