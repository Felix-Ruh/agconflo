local given, host = ...
local ask = require('ask')
local sheet = require('sheet')

local part = sheet.read(given.part)
local text = ask.ask(host, {
  form = "paragraph",
  limit = 900, -- DEC_TEXTS_AS_SHORT_AS_THE_PROJECTS
  rules = given.rules_record,
  facts = {
    { "The finding", part.FINDING },
    { "The issue's title", part.TITLE },
    { "Every part of its form", part.FORM },
    { "The part to write: " .. part.HEADING:render(), part.ASKS },
  },
  question = [[Write this one part of the issue about the finding. Say only what the experiment showed and what follows
    from it, each thing once, plainly enough for someone who has not seen this work, and nothing that the other parts ask
    for.]],
})
return host.text(host.output, "**" .. part.HEADING:render() .. "** " .. text)
