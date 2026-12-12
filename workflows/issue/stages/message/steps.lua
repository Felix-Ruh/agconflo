-- The sentences of the commit message, one for each step. A step is told apart by the type of
-- context it makes, which is its own.
local given, host = ...
local ask = require('ask')

local steps = {}

function steps.subject()
  return {
    form = "line",
    limit = 72,
    facts = { { "The task", given.task }, { "The change, as a diff", given.diff } },
    question = "Write the subject line of the commit: at most 72 characters, saying what the "
      .. "software does differently now, as an instruction (\"Rename the logs of a folder whose "
      .. "name has a space\"). It starts with a capital letter and has no full stop at its end. "
      .. "No issue number, no file name unless the change is about that file.",
  }
end

function steps.problem()
  return {
    form = "line",
    limit = 500,
    facts = {
      { "The task", given.task },
      { "What an experiment showed before the change", given.shown },
    },
    question = "What was wrong or missing before the change, and how did it show? One "
      .. "sentence in the past tense, with the input and the result that the experiment "
      .. "measured. Say nothing of the fix.",
  }
end

function steps.change()
  return {
    form = "line",
    limit = 500,
    facts = {
      { "The task", given.task },
      { "The plan", given.plan },
      { "The change, as a diff", given.diff },
    },
    question = "What was changed, and why does that put it right? One sentence in the present "
      .. "tense that a reader of the code in a year would want. Go by the diff: say only what "
      .. "it does. No counts of tests and no results of runs: those are added from measurements.",
  }
end

return ask.step(host, steps[host.output]())
