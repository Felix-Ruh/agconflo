local given, host = ...
local ask = require('ask')

return ask.step(host, {
  form = "line",
  limit = 800,
  issue = given.text,
  rules = given.rules_gather,
  question = [[What does the issue ask for? One sentence, in your own words, that names the behaviour
    wanted. Leave out how it might be done.]],
})
