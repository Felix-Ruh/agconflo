local given, host = ...
local ask = require('ask')
local sheet = require('sheet')

local understood = sheet.read(given.understood)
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
    -- What it holds the alternatives to stands before what differs with each decision.
    facts = {
      { "What the project's texts say of it", understood.DOCS },
      { "What was seen in each file, test, text and need it touches", given.facts },
      { "The decision", decision },
      { "What was found out of each alternative", given.evidence },
    },
    question = [[Which alternative is the right one to build? Choose one. Hold each to what the issue asks and to
      what the project's texts, requirements and decisions promise, by what was measured or found of it, and also for
      the cases nobody tried. Name what it would leave wrong, worked around or for later, and what it would build that
      none of them asks for. The one that leaves nothing of the first is taken, however much more work it is, and
      among several such the one that builds nothing of the second. That a way is smaller or quicker, that another
      comes close to it, or that the experiments came out alike for both, is no reason for it. Say of each other
      alternative the one concrete thing it would leave wrong or build unasked, or what was measured against it.]],
  }) },
  { "EVIDENCE", table.concat(records, ", ") },
})
