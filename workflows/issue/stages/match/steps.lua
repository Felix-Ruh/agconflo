-- The one step of the match stage: which issue found, if any, reports the same defect?
local given, host = ...
local ask = require('ask')

return ask.step(host, {
  form = "line",
  limit = 20,
  facts = {
    { "A defect found while working on the project, and what an experiment showed", given.finding },
    { "The issues the tracker's search found for it, each its number and title, then the start of its text", given.found },
  },
  question = "Does one of these issues report the same defect, so that one fix would settle both? "
    .. "Answer with its number alone, as 41, or with the word NEW if none does.",
})
