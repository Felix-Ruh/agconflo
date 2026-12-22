local given, host = ...
local ask = require('ask')
local sheet = require('sheet')

local ways = ask.ask(host, {
  form = "list",
  item = "what would be done, in one sentence",
  least = 2,
  issue = given.issue,
  rules = given.rules_plan,
  facts = { { require('again').FOUND_SO_FAR, given.known }, { "The decision", given.decision } },
  question = [[Which ways could this one decision reasonably go? Name the real alternatives, each as what would
    be done, two at least, and among them the simplest that could work. Leave out what a decision or a rule
    of the project already excludes.]],
})
local items = {}
for _, way in ipairs(ways) do
  items[#items + 1] = sheet.make(host, { { "DECISION", given.decision }, { "ALTERNATIVE", way } })
end
return sheet.list(host, items)
