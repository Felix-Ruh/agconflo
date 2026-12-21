local given, host = ...
local ask = require('ask')
local sheet = require('sheet')

local part = sheet.read(given.part)
local name = part.PART:render()
local paragraph = name == "APPROACH"
local answer = ask.ask(host, {
  form = paragraph and "paragraph" or "list",
  limit = paragraph and 2500 or 800,
  item = "written as the items of this part are written now",
  none = (name == "REQUIREMENTS" or name == "PITFALLS") and "nothing of this part is left" or nil,
  issue = given.issue,
  rules = given.rules_plan,
  facts = {
    { "The whole plan", part.PLAN },
    { "What the experiments showed", part.RESULTS },
    { "The part of the plan to give: " .. name, part.READS },
  },
  question = [[How does this part of the plan read once it agrees with what the experiments showed? Change what a
    result contradicts and what follows from that, and leave everything else word for word as it is.]],
})
return sheet.make(host, {
  { "PART", part.PART },
  { "READS", paragraph and answer or sheet.list(host, answer) },
})
