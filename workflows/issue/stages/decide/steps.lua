-- The two steps of deciding whether the run changes the project, each told apart by its output type.
local given, host = ...
local ask = require('ask')

local steps = {}

local function facts()
  return {
    { "The task", given.task },
    { "What is known of the code", given.facts },
    { "What an experiment showed before any change", given.shown },
  }
end

function steps.decision()
  return {
    form = "choice",
    options = {
      { "CHANGE", "doing what the task asks changes the project's files" },
      { "NONE", "the project already does what is asked, or the task asks for no change" },
    },
    facts = facts(),
    question = "Does doing what the task asks need any change to the project's files: its "
      .. "code, its tests, its documents or its requirements?",
  }
end

function steps.why()
  local all = facts()
  all[#all + 1] = { "The answer given", given.decision }
  return {
    form = "line",
    limit = 400,
    facts = all,
    question = "Why is that the answer? One sentence naming the fact shown above that settles it.",
  }
end

return ask.step(host, steps[host.output]())
