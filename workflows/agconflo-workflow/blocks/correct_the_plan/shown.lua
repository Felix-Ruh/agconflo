-- Code, no model: every result of an experiment on the plan's claims, whatever its claim came out as
-- (DEC_EVERY_RESULT_IS_EVIDENCE).
local given, host = ...
local sheet = require('sheet')

local shown = {}
for _, result in ipairs(given.results:parts()) do
  local fields = sheet.read(result)
  if not fields["NOT TRIED"] then
    shown[#shown + 1] = sheet.make(host, {
      { "THE CLAIM", fields.CLAIM },
      { "CAME OUT", fields.VERDICT },
      { "WHAT WAS SEEN", fields.SEEN },
      { "SHOWN BY", fields.COMMAND },
    })
  end
end
return sheet.list(host, shown)
