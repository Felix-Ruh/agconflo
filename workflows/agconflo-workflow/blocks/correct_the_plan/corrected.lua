local given, host = ...
local ask = require('ask')
local sheet = require('sheet')

local part = sheet.read(given.part)
local name = part.PART:render()
local named = { CHANGES = "a file's path from the project's folder", REQUIREMENTS = "a requirement's id" }
local answer = ask.ask(host, {
  form = "list",
  limit = 800,
  named = named[name],
  item = named[name] and "written as in this part now" or "written as the items of this part are written now",
  none = (name == "REQUIREMENTS" or name == "PITFALLS") and "nothing of this part is left" or nil,
  same = "nothing in this part has to change",
  issue = given.issue,
  rules = given.rules_plan,
  facts = {
    { "The plan's approach, as the experiments left it", part.APPROACH },
    { "What the experiments showed", part.RESULTS },
    { "The part of the plan to give: " .. name, part.READS },
  },
  question = [[How does this part of the plan read once it follows the approach as it now reads and agrees with what the
    experiments showed? Take each result by what was seen, not by the word it came out with. Change what either speaks
    against and what follows from that, and leave everything else word for word as it is.]],
})
return sheet.make(host, {
  { "PART", part.PART },
  { "READS", answer == "SAME" and part.READS or sheet.list(host, answer) },
})
