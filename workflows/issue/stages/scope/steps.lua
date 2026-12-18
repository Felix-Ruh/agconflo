-- The one step of the scope stage: does the task ask for this older defect to be put right?
local given, host = ...
local ask = require('ask')

return ask.step(host, {
  form = "yesno",
  facts = {
    { "The task", given.task },
    { "A defect the code had before this change as well, and what an experiment showed", given.finding },
  },
  question = "Does the task ask for this defect to be put right? YES only if putting it right is "
    .. "part of what the task asks; NO if it is another defect the work came across.",
})
