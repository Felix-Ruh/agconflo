local given, host = ...
local ask = require('ask')

return ask.step(host, {
  form = "line",
  facts = {
    { "The claim being checked", given.claim },
    { "The command that was run", given.command },
    { "Its exit status and output", given.output },
  },
  question = "What did the output show? One sentence that states what was seen, with the values "
    .. "that matter quoted from the output, and no judgement of the claim.",
})
