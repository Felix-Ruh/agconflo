local given, host = ...
local ask = require('ask')

if given.usable:render() ~= "yes" then
  return host.text(host.output, "unclear")
end

return ask.step(host, {
  form = "choice",
  options = {
    { "true", "the output shows that the claim holds" },
    { "false", "the output shows that the claim does not hold" },
    { "unclear", "the output does not settle it" },
  },
  facts = {
    { "The claim being checked", given.claim },
    { "The command that was run", given.command },
    { "What was expected before it ran", given.expect },
    { "Its exit status and output", given.output },
  },
  question = "What does the output show about the claim? Go by the output, not by what the code "
    .. "looks like it should do. If the result is surprisingly clean, ask first whether the "
    .. "experiment could have come out the other way at all.",
})
