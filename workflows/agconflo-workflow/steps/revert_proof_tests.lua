local given, host = ...
local ask = require('ask')
local cases = require('cases')
local sheet = require('sheet')

return cases.noticed(host, given.noticed) or sheet.list(host, ask.ask(host, {
  form = "list",
  item = "one input or situation, what happened before and what happens now",
  none = "the change alters no behaviour a test could see",
  limit = 800,
  issue = given.issue,
  rules = given.rules_test,
  facts = { { "The change", given.change } },
  question = [[Which cases came out wrong before this change and come out right with it, so that a test of them
    fails when the change is taken out? Each is one input or situation, what happened before and what happens
    now.]],
}))
