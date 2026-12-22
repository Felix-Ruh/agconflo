local given, host = ...
local ask = require('ask')
local sheet = require('sheet')

local what = sheet.read(given.what)
-- The command of an experiment made again, or set right by the step before.
if what.COMMAND then
  return host.text(host.output, what.COMMAND:render())
end

local facts = { { "The claim", what.CLAIM }, { "What it is about", what.ABOUT } }
if #given.tried:parts() > 0 then
  facts[#facts + 1] = { "Earlier attempts, which settled nothing", given.tried }
end

return ask.step(host, {
  form = "command",
  limit = 8000,
  issue = given.issue,
  rules = given.rules_test,
  facts = facts,
  question = [[Find one command that, run now, shows whether the claim is true of the project as it
    stands. Where the claim is said of a change not made yet, the command makes that change on the copy first,
    and shows what comes out before it and after. The command you answer with is then run once by itself on a
    copy of the project, and its output is all that the next step sees, so it must print what it finds. It
    must be able to come out either way: a command that would print the same whether the claim is true or
    false shows nothing.
    Reading the code is not an experiment; run the code. Only a claim about the text itself, what stands
    where or how often, is settled by a command printing that text. Look first at what the requirements
    graph says has been measured or decided about this. The command may write a small throwaway file if
    the experiment needs one, under a name that starts with the word probe.]],
  look = "Read the code before you answer, and run your command with try first unless it is plain that it "
    .. "runs and prints what it should.",
})
