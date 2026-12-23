local given, host = ...
local ask = require('ask')
local sheet = require('sheet')

return sheet.list(host, ask.ask(host, {
  form = "list",
  item = "one sentence that is true or false of the project today",
  none = "it rests on nothing an experiment could show to be wrong",
  limit = 800,
  issue = given.issue,
  rules = given.rules_plan,
  facts = { { "The plan", given.plan } },
  question = [[Which claims and counts does this plan rest on that an experiment on the project could show to be
    wrong? Each as one sentence that is true or false of the project as it stands. Each names what is done
    and what comes out, or what is counted and how many, so that a run of it prints a yes or a no; what is right,
    meant, enough, likely or used elsewhere is for no experiment to say. Leave out what an experiment has already
    shown, what a look at the file shows, such as what a line of it says, and what only the finished change could
    show.]],
}))
