local given, host = ...
local ask = require('ask')
local sheet = require('sheet')

return sheet.list(host, ask.ask(host, {
  form = "list",
  item = "one question",
  none = "nothing is left to decide",
  issue = given.issue,
  rules = given.rules_plan,
  facts = { { "What is known", given.known } },
  question = [[Which decisions does this change need before it can be built? A decision is a point where the
    work could reasonably be done in more than one way and the choice changes what users see, what the code
    promises, what it costs, or how hard it is to change later. Look in the requirements graph for what has
    been decided already, and leave that out. Write each as a question that names what is to be chosen.]],
}))
