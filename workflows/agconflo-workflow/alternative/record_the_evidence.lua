-- Code, no model: what was found out of one alternative, recorded in the project's graph where it has
-- one, and handed on with the id it has there.
local given, host = ...
local sheet = require('sheet')

local found = sheet.read(given.found)
local asked = found.CLAIM or found.QUESTION
local seen = found.SEEN or found.ANSWER
local how, body = "research", nil
if found.COMMAND then
  how = "experiment"
  body = "The claim: " .. found.CLAIM:render() .. "\n\nThe command, run on a copy of the project:\n\n" .. found.COMMAND:render()
    .. "\n\nExpected before it ran: " .. found.EXPECTED:render() .. "\n\nWhat it showed of the claim: " .. found.VERDICT:render()
else
  body = "The question: " .. found.QUESTION:render() .. "\n\nWhat each page read says:\n\n" .. found.SAID:render()
end

local id = "(not recorded)"
for _, name in ipairs(host.uses) do
  if name == "record_evidence" then
    id = host.call("record_evidence", { title = asked, observation = seen, body = body, how = how }):render():match("%S+") or id
  end
end
return sheet.make(host, {
  { "EVIDENCE", id },
  { "ABOUT", given.alternative },
  { "ASKED", asked },
  { "FOUND", seen },
  { "THE CLAIM IS", found.VERDICT },
})
