local given, host = ...
local ask = require('ask')

local verdict = ask.ask(host, {
  form = "verdict",
  options = {
    { "CHANGE", "something in the repository has to change" },
    { "NOTHING", "the project does already what the issue asks, or should not" },
  },
  limit = 1200,
  issue = given.issue,
  rules = given.rules_plan,
  facts = {
    { "What the experiment showed of the project today", given.shown },
    { "What was seen in each file, test, text and need the issue touches", given.facts },
  },
  question = [[Does anything in the repository have to change for what the issue asks? Go by what the
    experiment showed and by the facts gathered, not by the issue's own account of itself. Say what has to be
    otherwise and leave out how that is done, which is decided later.]],
})
return host.text(host.output, verdict.why), verdict.word == "CHANGE" and "change" or "nothing"
