local given, host = ...
local ask = require('ask')
local sheet = require('sheet')

local understood = sheet.read(given.understood)
local verdict = ask.ask(host, {
  form = "verdict",
  why = "the two lines, or the one that both are",
  options = {
    { "YES", "the line that has to be altered is the one that makes the difference" },
    { "NO", "it is another line, which can stay as it is" },
  },
  issue = given.issue,
  rules = given.rules_plan,
  facts = {
    { "How the code behaves today", understood.HOW },
    { "The files that decide it", understood.FILES },
    { "The difference", given.difference },
  },
  question = [[A text of this project and its code differ here, and the issue does not say which of the two is to hold.
    Does the code the difference lies in have to be altered for what the issue asks? Go by where the code stands: name
    the line that has to be altered for the issue, and the line that makes the difference. YES if they are the same,
    whatever altering it for the difference as well would mean; NO if the one can be altered and the other stays as it
    is.]],
})
-- What has to be altered anyway is decided now; the rest is for the review to test and to file by itself
-- (DEC_DIFFERENCE_LEFT_AS_IT_IS_IS_FILED).
if verdict.word == "YES" then
  return host.text(host.output, "Which of the two is to hold, what the project's text says or what its code does, and what "
    .. "does this change do about it? " .. given.difference:render()), "yes"
end
return host.text(host.output, given.difference:render()), "no"
