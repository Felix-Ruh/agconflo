local given, host = ...
local ask = require('ask')
local attempts = require('attempts')

local facts = {
  { "The claim to check", given.claim },
  { "What it is about", given.about },
}
if given.tried:render() ~= "" then
  facts[#facts + 1] = {
    "Earlier attempts, which settled nothing",
    host.text("note", attempts.told(given.tried:render())),
  }
end

return ask.step(host, {
  form = "command",
  facts = facts,
  question = "Find one command that, run now, shows whether the claim is true of the project as "
    .. "it stands. The command you answer with is then run once more by itself, and its output is "
    .. "all that the next step sees, so it must print what it finds. It must be able to come out "
    .. "either way: a command that would print the same whether the claim is true or false shows "
    .. "nothing. Reading the code is not an experiment; run the code.",
  look = " Before you answer you may run commands with the tool, to read the code and to try things "
    .. "out; a small throwaway file may be written if the experiment needs one, under a name "
    .. "starting with `probe_`.",
})
