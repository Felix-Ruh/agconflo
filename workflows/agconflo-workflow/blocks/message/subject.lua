local given, host = ...
local ask = require('ask')

return ask.step(host, {
  form = "line",
  limit = 72,
  exact = true,
  issue = given.issue,
  rules = given.rules_commit,
  facts = { { "The change and what led to it", given.known } },
  question = [[What is the subject of the commit that makes this change? A capitalised imperative that says in plain words
    what changed, of at most 72 characters, with no prefix, no tag and no full stop.]],
  holds = function(line)
    if line:find("%.$") then
      return "it ended in a full stop"
    elseif not line:find("^%u") then
      return "it did not begin with a capital letter"
    end
  end,
})
