-- The two steps of the seek stage, each told apart by its output type.
local given, host = ...
local ask = require('ask')

local steps = {}

function steps.title()
  return {
    form = "line",
    limit = 100,
    facts = { { "A defect found while working on the project, and what an experiment showed", given.finding } },
    question = "Write the title of an issue reporting this defect: the defect as a plain statement "
      .. "of what goes wrong (\"A revert proof whose run failed is counted as caught\"), at most 100 "
      .. "characters, no full stop at its end.",
  }
end

function steps.words()
  return {
    form = "line",
    limit = 80,
    facts = {
      { "A defect found while working on the project, and what an experiment showed", given.finding },
      { "Its title", given.title },
    },
    question = "Which two to four words would an issue reporting the same defect hold? Give them "
      .. "separated by spaces, the most telling first: names from the code, not words every issue has.",
  }
end

return ask.step(host, steps[host.output]())
