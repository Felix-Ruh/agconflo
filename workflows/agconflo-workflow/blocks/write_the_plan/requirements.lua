local given, host = ...
local names = require('names')

-- A project without a requirements graph has no requirement to change, which is asked of no model.
if not table.concat(host.calls, " "):find("graph", 1, true) then
  return require('sheet').list(host, {})
end
return require('again').part(host, given, "REQUIREMENTS", {
  form = "list",
  named = "a requirement's id",
  item = "how its wording has to read",
  none = "every requirement stays true as it is written",
  limit = 800,
  holds = function(items)
    return names.lacking(host, table.concat(items, "\n"))
  end,
  issue = given.issue,
  rules = given.rules_plan,
  facts = {
    { "What is known and decided", given.known },
    { "The approach", given.approach },
    { "The changes", given.changes },
  },
  question = [[Which requirements of the project's graph will not be true as they are written once this change is
    made, so that their wording has to change? Look each up in the graph by what it says, and name none whose
    wording stays true.]],
})
