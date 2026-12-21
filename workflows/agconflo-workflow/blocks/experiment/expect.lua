local given, host = ...
local ask = require('ask')
local sheet = require('sheet')

local what = sheet.read(given.what)
return ask.step(host, {
  form = "line",
  limit = 800,
  rules = given.rules_test,
  facts = { { "The claim", what.CLAIM }, { "The command that will be run", given.command } },
  question = [[The command has not been run yet. What will its output show if the claim is true, and what
    if the claim is false? Name both in the one sentence.]],
})
