local given, host = ...
local ask = require('ask')
local sheet = require('sheet')

return sheet.list(host, ask.ask(host, {
  form = "list",
  item = "one question",
  none = "nothing is left to decide",
  issue = given.issue,
  rules = given.rules_plan,
  facts = { { require('again').FOUND_SO_FAR, given.known } },
  question = [[Which decisions does this change need before it can be built? A decision is a point where the
    work could reasonably be done in more than one way and the choice changes what users see, what the code
    promises, what it costs, or how hard it is to change later. Where the code this change touches does
    otherwise than the project's texts say, which of the two is to hold is a decision too, whether the issue
    speaks of it or not. Decided is only what the issue's own text, a rule or a decision in the requirements
    graph says: look there, and leave that out. Write each as a question that names what is to be chosen.]],
}))
