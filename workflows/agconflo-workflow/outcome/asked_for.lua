local given, host = ...
local ask = require('ask')
local sheet = require('sheet')

local verdict = ask.ask(host, {
  form = "verdict",
  why = "the issue's own words that ask for it, or what they leave out",
  options = {
    { "YES", "you can quote the words of the issue that ask for this outcome with this kind of input" },
    { "NO", "they ask for it with another kind of input, or not at all" },
  },
  issue = given.issue,
  rules = given.rules_plan,
  facts = { { "What comes out otherwise", given.otherwise } },
  question = [[With a planned change something else comes out here than today. Do the issue's own words ask for that, with
    this kind of input? Go by its words alone, and not by whether the outcome could be lived with: that the issue does
    not speak of this kind of input is a NO.]],
})
return sheet.make(host, {
  { "OTHERWISE", given.otherwise },
  { "THE ISSUE ASKS FOR IT", verdict.word },
  { "WHY", verdict.why },
})
