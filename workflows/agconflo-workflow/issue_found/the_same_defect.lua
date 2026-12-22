local given, host = ...
local ask = require('ask')

local verdict = ask.ask(host, {
  form = "verdict",
  limit = 1000,
  options = {
    { "YES", "putting one right would put the other right too" },
    { "NO", "it is about something else" },
  },
  rules = given.rules_record,
  facts = { { "The finding", given.finding }, { "The issue", given.issue_text } },
  question = [[Is this issue about the same defect as the finding? The same only where putting one right would put the
    other right too.]],
})
local issue = given.issue_text:render():match("^[^\n]*")
return host.text(host.output, issue .. ": " .. verdict.why), verdict.word == "YES" and "the_same" or "another"
