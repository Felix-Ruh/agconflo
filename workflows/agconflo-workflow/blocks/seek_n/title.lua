local given, host = ...
local ask = require('ask')

return ask.step(host, {
  form = "line",
  limit = 120,
  rules = given.rules_record,
  facts = { { "The finding", given.finding } },
  question = [[What is the title of an issue about this finding? A few plain words that name what goes wrong and where,
    so that someone searching for it finds it.]],
})
