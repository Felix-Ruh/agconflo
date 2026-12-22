local given, host = ...
local ask = require('ask')
local sheet = require('sheet')

local what = sheet.read(given.what)
return ask.step(host, {
  form = "line",
  limit = 800,
  rules = given.rules_test,
  facts = {
    { "The claim", what.CLAIM },
    { "The command that was run", given.command },
    { "Its exit status and output", given.ran },
  },
  question = [[What did the output show? One sentence that states what was seen, with the values that
    matter quoted from the output, and no judgement of the claim.]],
})
