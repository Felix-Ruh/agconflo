local given, host = ...
local ask = require('ask')
local sheet = require('sheet')

local records, decision = {}, nil
for _, item in ipairs(given.evidence:parts()) do
  local evidence = sheet.read(item)
  decision = decision or sheet.read(evidence.ABOUT).DECISION
  records[#records + 1] = evidence.EVIDENCE:render()
end
return sheet.make(host, {
  { "DECISION", decision },
  { "DECIDED", ask.ask(host, {
    form = "paragraph",
    limit = 2500,
    issue = given.issue,
    rules = given.rules_plan,
    facts = { { "The decision", decision }, { "What was found out of each alternative", given.evidence } },
    question = [[Which alternative does the evidence support? Choose one. Go by what was measured or found, and
      where the evidence is even, choose the simpler. Say of each other alternative the one concrete reason
      why it lost.]],
  }) },
  { "EVIDENCE", table.concat(records, ", ") },
})
