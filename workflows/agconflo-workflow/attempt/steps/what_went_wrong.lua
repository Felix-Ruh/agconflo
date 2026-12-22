local given, host = ...
local ask = require('ask')
local sheet = require('sheet')

local understood, plan, change = sheet.read(given.understood), sheet.read(given.plan), sheet.read(given.change)
local run = sheet.make(host, {
  { "WHY THE CHANGE IS WRONG", given.why },
  { "HOW THE ISSUE WAS READ", sheet.make(host, { { "ASKED", understood.ASKED }, { "CLAIM", understood.CLAIM }, { "HOW", understood.HOW } }) },
  { "THE PLAN, ITS DECISIONS AND WHAT WAS MEASURED OF IT", given.plan },
  { "WHAT WAS EDITED, AND WHAT READERS DOUBTED", change["THE COMMITS"] },
  { "THE CHANGE AS IT WENT TO THE TESTS", change["THE CHANGE"] },
})
local causes = ask.ask(host, {
  form = "list",
  item = "one sentence",
  least = 2,
  limit = 600,
  issue = given.issue,
  rules = given.rules_review,
  facts = { { "What this run saw and wrote down", run } },
  question = [[The change is wrong, for the reason given. Where in this run did it go wrong? Name the causes that could have
    led there, each as one sentence saying which step took what for true or left what out: how the issue was read, a fact
    not found, a claim not measured, a decision, the plan, an edit, a test. Name the likeliest first, and always "none of
    these" as the last.]],
})
local items = {}
for _, cause in ipairs(causes) do
  items[#items + 1] = sheet.make(host, { { "CAUSE", cause }, { "RUN", run } })
end
return sheet.list(host, items)
