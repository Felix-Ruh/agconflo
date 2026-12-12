local given, host = ...
local ask = require('ask')

return ask.step(host, {
  form = "yesno",
  facts = {
    { "The claim being checked", given.claim },
    { "The command that was run", given.command },
    { "Its exit status and output", given.output },
  },
  question = "Did the command carry out its experiment? Answer NO if it broke down for a reason "
    .. "that has nothing to do with the claim, so that its output says nothing about the claim "
    .. "either way: a typing mistake, a file or a tool that is not there, an error in the probe "
    .. "itself, nothing run at all. Answer YES if the experiment ran, whatever it showed.",
})
