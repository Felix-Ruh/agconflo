local given, host = ...
local ask = require('ask')
local cases = require('cases')
local sheet = require('sheet')

return cases.noticed(host, given.noticed) or sheet.list(host, ask.ask(host, {
  form = "list",
  item = "one input or situation and its outcome",
  none = "the tests there are show all of it",
  limit = 800,
  issue = given.issue,
  rules = given.rules_test,
  facts = { { "The change", given.change }, { "The cases this work has tested so far", cases.tested(host) } },
  question = [[Which cases show that the change does what it is meant to, with valid input and the outcome that
    input should have? Each is one input or situation and its outcome. Leave out what an existing test already
    shows, and what the other kinds of test see to: the extremes, wrong input, and proof that a test needs the
    change.]],
}))
