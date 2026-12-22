local given, host = ...
local ask = require('ask')
local sheet = require('sheet')

local verdict = ask.ask(host, {
  form = "verdict",
  why = "the issue's own words that say it, or what they leave open",
  options = {
    { "YES", "you can quote the words of the issue that say it" },
    { "NO", "it says nothing of this difference, or speaks of something beside it" },
  },
  issue = given.issue,
  rules = given.rules_plan,
  facts = { { "The difference", given.difference } },
  question = [[A text of this project and its code differ here. Do the issue's own words say which of the two is to
    hold? Go by its words alone and not by what would be a small change: that the issue does not speak of it is a NO.]],
})
-- What the issue leaves open is a decision (DEC_FOUND_BY_ONE_JUDGED_BY_ANOTHER).
if verdict.word == "NO" then
  return host.text(host.output, "Which of the two is to hold, what the project's text says or what its code does, and what "
    .. "does this change do about it? " .. given.difference:render()), "open"
end
return sheet.make(host, { { "DIFFERENCE", given.difference }, { "THE ISSUE SETTLES IT", verdict.why } }), "settled"
