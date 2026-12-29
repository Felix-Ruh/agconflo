local given, host = ...
local ask = require('ask')
local cases = require('cases')
local sheet = require('sheet')

return cases.noticed(host, given.noticed) or sheet.list(host, ask.ask(host, {
  form = "list",
  item = "one wrong input or failure and the right way to fail",
  none = "nothing wrong can reach it that is not tested already",
  limit = 800,
  issue = given.issue,
  rules = given.rules_test,
  facts = { { "The change", given.change }, { "The cases this work has tested so far", cases.tested(host) } },
  question = [[Which wrong inputs or failing situations can reach the changed behaviour, and how should each
    fail? Each is one wrong input or failure and the right way to fail: which error is given, what is left
    unchanged, what still works afterwards. The right way is what the issue asks and the project's texts say
    should happen, not what the code does now.]],
}))
