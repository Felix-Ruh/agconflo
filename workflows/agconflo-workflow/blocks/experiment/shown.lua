local given, host = ...
local ask = require('ask')
local sheet = require('sheet')

local what = sheet.read(given.what)
return ask.step(host, {
  form = "word",
  options = {
    { "true", "the output shows that the claim holds" },
    { "false", "the output shows that the claim does not hold" },
    { "unclear", "the output does not settle it" },
  },
  rules = given.rules_test,
  facts = {
    { "The claim", what.CLAIM },
    { "The command that was run", given.command },
    { "What was expected before it ran", given.expected },
    { "Its exit status and output", given.ran },
    { "What was seen in it", given.seen },
  },
  question = [[What does the output show about the claim? Go by the output, not by what the code looks like
    it should do. If the result is surprisingly clean, ask first whether the experiment could have come
    out the other way at all.]],
})
