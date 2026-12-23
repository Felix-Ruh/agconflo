-- What the kinds of review share: a list of hypotheses about the change, as many as found.
local ask = require('ask')
local sheet = require('sheet')
local M = {}

-- The hypotheses answering `question`, each a sentence; `look` says how to use the tools offered.
function M.list(host, given, question, look)
  return sheet.list(host, ask.ask(host, {
    form = "list",
    item = "one hypothesis, a sentence",
    none = "you find none that could really be so",
    limit = 800,
    issue = given.issue,
    rules = given.rules_review,
    facts = { { "The change", given.work } },
    question = question,
    look = look,
    -- One the model broke off is worth no experiment.
    holds = function(hypotheses)
      for _, hypothesis in ipairs(hypotheses) do
        if not hypothesis:find("%s") then
          return "an item was no sentence: " .. hypothesis
        end
      end
    end,
  }))
end

return M
