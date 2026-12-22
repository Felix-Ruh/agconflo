local given, host = ...
local ask = require('ask')
local sheet = require('sheet')

return sheet.list(host, ask.ask(host, {
  form = "list",
  item = "one question",
  none = "nothing is left to decide",
  issue = given.issue,
  rules = given.rules_plan,
  facts = {
    { require('told').FOUND_SO_FAR, given.known },
    { "Listed already, each to be decided", #given.open:parts() > 0 and given.open or nil },
  },
  question = [[Which decisions does this change need before it can be built? A decision is a point where the
    work could reasonably be done in more than one way and the choice changes what users see, what the code
    promises, what it costs, or how hard it is to change later. Decided is only what the issue's
    own text, a rule or a decision in the requirements graph says: look there, and leave that out, with what is
    listed already. Write each as a question that names what is to be chosen.]],
}))
