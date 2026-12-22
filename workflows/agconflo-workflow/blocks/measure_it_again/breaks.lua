local given, host = ...
local ask = require('ask')
local sheet = require('sheet')

return sheet.list(host, ask.ask(host, {
  form = "list",
  item = "one sentence: what is done, with which input, and what comes out with the change made",
  none = "it can alter nothing but what the issue asks to be otherwise",
  limit = 800,
  issue = given.issue,
  rules = given.rules_plan,
  facts = { { "The plan", given.plan } },
  question = [[What comes out right today that this planned change could make come out wrong? Go through the kinds of
    input the code takes today, those first of which the project's texts promise something, and work out for each what
    comes out before the change and what after it. Each case is one sentence saying what still comes out right with the
    change made, which an experiment can show to be true or false by making the change on a copy. Leave out what the
    issue asks to be otherwise, and do not leave a case out because the plan does.]],
}))
