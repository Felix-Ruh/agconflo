local given, host = ...
local ask = require('ask')
local sheet = require('sheet')

local understood = sheet.read(given.understood)
return sheet.list(host, ask.ask(host, {
  form = "list",
  item = "one sentence: what a text says, with where it says so, and what the code does instead, with an input showing it",
  none = "the code does all they say, word for word",
  limit = 800,
  rules = given.rules_gather,
  facts = {
    { "How the code behaves today", understood.HOW },
    { "The files that decide it", understood.FILES },
    { "What the project's texts say of it", understood.DOCS },
    { "What was seen in each file, test, text and need it touches", given.facts },
  },
  question = [[Where does this code do otherwise than the project's texts say? Read both, take each thing the texts
    promise, and hold every word of it against what the code does: what is counted and how, where a limit lies, in
    which order, what comes out for nothing, for much and for unusual input, what happens on a failure. This is only to
    be found out and not to be judged: name each difference, however small, whether or not it matters to anyone and
    whether or not it should be changed.]],
}))
