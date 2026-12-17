local given, host = ...
local ask = require('ask')
local attempts = require('attempts')
local offered = require('offered')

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

-- The looking nodes and try, which this step alone offers (DEC_ISSUE_WORKFLOW_EXPERIMENT_TRIES).
local tools = {}
for _, name in ipairs(offered) do
  tools[#tools + 1] = name
end
tools[#tools + 1] = "try"

return ask.step(host, {
  form = "command",
  facts = facts,
  question = "Find one command that, run now, shows whether the claim is true of the project as "
    .. "it stands. The command you answer with is then run once by itself on a copy of the "
    .. "project, and its output is all that the next step sees, so it must print what it finds. "
    .. "It must be able to come out either way: a command that would print the same whether the "
    .. "claim is true or false shows nothing. Reading the code is not an experiment; run the "
    .. "code. The command may write a small throwaway file if the experiment needs one, under a "
    .. "name starting with `probe_`.",
  tools = tools,
  look = " Read the code before you answer, and run your command with try first unless it is "
    .. "plain that it runs and prints what it should.",
})
