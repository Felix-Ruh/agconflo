local given, host = ...
local ask = require('ask')
local sheet = require('sheet')

local ways = ask.ask(host, {
  form = "list",
  item = "what would be done, in one sentence beginning with what to do",
  least = 2,
  issue = given.issue,
  rules = given.rules_plan,
  facts = { { require('told').FOUND_SO_FAR, given.known }, { "The decision", given.decision } },
  question = [[Which ways could this one decision reasonably go? Name the real alternatives, two at least, among them
    the one that does all that the issue asks and the project promises, whole and cleanly, and nothing beyond it, each
    so that it could be carried out from its sentence alone and without the others. Leave out what a decision or a rule
    of the project already excludes. Which of them is best is not asked: each is tried by itself after this, and one is
    chosen then by what that showed. So say of none that it is the simplest, better, weaker or ruled out, and add no
    line that is not a way to go.]],
})
local items = {}
for _, way in ipairs(ways) do
  items[#items + 1] = sheet.make(host, { { "DECISION", given.decision }, { "ALTERNATIVE", way } })
end
return sheet.list(host, items)
