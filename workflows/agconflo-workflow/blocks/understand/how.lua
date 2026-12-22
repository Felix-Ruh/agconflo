local given, host = ...
local ask = require('ask')

return ask.step(host, {
  form = "paragraph",
  limit = 2500,
  issue = given.issue,
  rules = given.rules_gather,
  facts = { { "What the issue asks for", given.asked }, { "The files that decide it", given.files } },
  question = [[How does the project produce, today, the behaviour the issue describes? Name the file, the
    function and the line that decide it, and say what they do. Look before you answer, and state nothing
    you have not seen in the files.]],
  look = "Write each name of the code between backquotes, as it stands there.",
})
