local given, host = ...
local ask = require('ask')
local cases = require('cases')
local sheet = require('sheet')

return cases.noticed(host, given.noticed) or sheet.list(host, ask.ask(host, {
  form = "list",
  item = "one extreme but valid case and its outcome",
  none = "it meets none that is not tested already",
  limit = 800,
  issue = given.issue,
  rules = given.rules_test,
  facts = { { "The change", given.change }, { "The cases this work has tested so far", cases.tested(host) } },
  question = [[Which valid but extreme cases does the changed behaviour meet, and what should happen in each?
    Such as nothing at all, one, very many, the first and the last, the longest and the shortest, the same thing
    twice, two things at once. Only what can really reach this code. Each is one case and its outcome: what the
    issue asks and the project's texts say should happen, not what the code does now.]],
}))
