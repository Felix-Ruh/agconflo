-- The one step of the section stage: one section of the issue, answering the question the profile gives for it.
local given, host = ...
local ask = require('ask')

return ask.step(host, {
  form = "line",
  limit = 700,
  facts = {
    { "A defect found while working on the project, and what an experiment showed", given.finding },
    { "The title of the issue reporting it", given.title },
  },
  question = given.question:render() .. " Answer in one to three sentences on one line, from what is "
    .. "shown here alone: name the code and the input, and quote what the experiment showed where it "
    .. "is asked for.",
})
