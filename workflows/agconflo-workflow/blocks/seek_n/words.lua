local given, host = ...
local ask = require('ask')
local sheet = require('sheet')

local words = ask.ask(host, {
  form = "list",
  item = "one word",
  least = 2,
  most = 6,
  limit = 40,
  rules = given.rules_record,
  facts = { { "The finding", given.finding } },
  question = [[Which words would an existing issue about the same defect hold? A few single words, the most telling first,
    none of them a word that most issues of this project hold.]],
})
return host.text(host.output, table.concat(words, " "))
