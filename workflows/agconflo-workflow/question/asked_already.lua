local given, host = ...
local ask = require('ask')
local sheet = require('sheet')

local asked = sheet.read(given.question)
if not asked["BEFORE IT"] then
  return sheet.make(host, { { "QUESTION", asked.QUESTION } })
end
local before, options = {}, {}
for at, question in ipairs(asked["BEFORE IT"]:parts()) do
  before[at] = at .. ". " .. question:render()
  options[at] = { tostring(at), "it is question " .. at .. " again" }
end
options[#options + 1] = { "NEW", "it is still open when they are answered" }
local verdict = ask.ask(host, {
  form = "verdict",
  options = options,
  issue = given.issue,
  rules = given.rules_plan,
  facts = { { "The questions listed before it", table.concat(before, "\n\n") }, { "The question", asked.QUESTION } },
  question = [[Is this question asked already by one of those listed before it? It is asked already if whoever answers that
    one has answered this one as well, though it is put in other words or names more ways to go. It is NEW if it would still
    be open then, also where both speak of the same code or the same case.]],
})
return sheet.make(host, {
  { "QUESTION", asked.QUESTION },
  { "REPEATS", verdict.word ~= "NEW" and verdict.word or nil },
  { "WHY", verdict.why },
})
