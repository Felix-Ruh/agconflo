-- Code, no model: this attempt added to those before it, and whether another is made: while none has
-- settled the claim and one is left, unless the command was given, which would only show the same again.
local given, host = ...
local sheet = require('sheet')

local ATTEMPTS = 3 -- DEC_EXPERIMENT_ATTEMPTS

local shown = given.shown:render()
local tries = sheet.items(given.tried)
tries[#tries + 1] = sheet.make(host, {
  { "ATTEMPT", tostring(#tries + 1) },
  { "COMMAND", given.command },
  { "EXPECTED", given.expected },
  { "SHOWN", shown ~= "" and shown or "nothing: it broke down" },
  { shown ~= "" and "SEEN" or "WHY", shown ~= "" and given.seen or given.carried_out },
  { "OUTPUT", sheet.clip(given.ran:render(), 3000) },
})
local settled = shown == "true" or shown == "false"
local done = settled or #tries >= ATTEMPTS or sheet.read(given.what).COMMAND ~= nil
return sheet.list(host, tries), done and "done" or "again"
