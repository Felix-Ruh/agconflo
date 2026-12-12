local given, host = ...
local ask = require('ask')

return ask.step(host, {
  form = "line",
  facts = {
    { "The claim to check", given.claim },
    { "The command that will be run", given.command },
  },
  question = "The command has not been run yet. What will its output show if the claim is true, "
    .. "and what if the claim is false? Name both in the one sentence.",
})
