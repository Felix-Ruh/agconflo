local given, host = ...
local ask = require('ask')
local sheet = require('sheet')

local cause = sheet.read(given.cause)
local verdict = ask.ask(host, {
  form = "verdict",
  why = "the place that shows it, or why none does",
  limit = 1000,
  options = {
    { "YES", "a place in the run's own records shows it" },
    { "NO", "none does" },
  },
  issue = given.issue,
  rules = given.rules_review,
  facts = { { "What this run saw and wrote down", cause.RUN }, { "The cause", cause.CAUSE } },
  question = [[Does what this run saw and wrote down support this one cause? Go by its own records shown here. YES only
    where you can name the place that shows it.]],
})
return sheet.make(host, {
  { "CAUSE", cause.CAUSE },
  { "SUPPORTED", verdict.word },
  { "WHERE", verdict.why },
  { "WHY THE CHANGE IS WRONG", sheet.read(cause.RUN)["WHY THE CHANGE IS WRONG"] },
})
