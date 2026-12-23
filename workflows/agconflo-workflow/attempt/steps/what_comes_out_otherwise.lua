local given, host = ...
local ask = require('ask')
local sheet = require('sheet')

return sheet.list(host, ask.ask(host, {
  form = "list",
  item = "one sentence: an input, what comes out for it today, and what comes out with the change made",
  none = "for every input the same comes out as today",
  limit = 800,
  rules = given.rules_plan,
  facts = { { "The plan", given.plan } },
  question = [[For which inputs does something else come out with this planned change than comes out today? Go through the
    kinds of input this code takes, the usual and the unusual, and work out for each what comes out today and what comes
    out with the change. Name each kind for which the two differ, by one input of it with both outcomes. This is only to
    be found out and not to be judged: name it whether or not it is meant, whether or not either outcome is wrong, and
    whatever the plan says of it.]],
}))
