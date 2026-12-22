local given, host = ...
local ask = require('ask')
local sheet = require('sheet')

local plan = sheet.read(given.plan)
local verdict = ask.ask(host, {
  form = "verdict",
  why = "the words that ask for it, or what they leave out",
  options = {
    { "YES", "you can quote the words that ask for this outcome with this kind of input" },
    { "NO", "they ask for it with another kind of input, or not at all" },
  },
  issue = given.issue,
  rules = given.rules_plan,
  facts = {
    { "The decisions made for this change, each from what was tried", plan.DECISIONS },
    { "What was wrong with a first attempt, which this one puts right", plan["WHAT WAS WRONG IN A FIRST ATTEMPT"] or "" },
    { "What comes out otherwise", given.otherwise },
  },
  question = [[With a planned change something else comes out here than today. Do the issue's own words ask for that,
    with this kind of input, or those of a decision made for this change, or of what was found wrong with a first
    attempt? Go by these words alone, and not by whether the outcome could be lived with: that none of them speaks of
    this kind of input is a NO.]],
})
return sheet.make(host, {
  { "OTHERWISE", given.otherwise },
  { "IT IS ASKED FOR", verdict.word },
  { "WHY", verdict.why },
})
