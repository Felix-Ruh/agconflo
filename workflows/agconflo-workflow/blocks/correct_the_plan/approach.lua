local given, host = ...
local ask = require('ask')
local sheet = require('sheet')

local approach = sheet.read(given.plan).APPROACH
-- A plan resting on nothing that was tried stays as it is.
if #given.shown:parts() == 0 then
  return host.compose(host.output, { approach }, "")
end
local answer = ask.ask(host, {
  form = "paragraph",
  limit = 2500,
  same = "no result speaks against anything in it",
  issue = given.issue,
  rules = given.rules_plan,
  facts = {
    { "The whole plan", given.plan },
    { "What the experiments showed", given.shown },
    { "The approach as it reads now", approach },
  },
  question = [[How does the approach of this plan read once it agrees with everything the experiments showed? Take each
    result by what was seen, not by the word it came out with: a claim worded as a doubt speaks against the plan where
    it is true. Where the change makes something come out otherwise that neither the issue nor a decision of the plan
    asks for, or rests on what a result shows to be otherwise, the approach changes so that it does not; that the plan
    had left it out, or that the outcome could be lived with, is no reason. Change what a result speaks against and
    what follows from that, and leave everything else word for word as it is.]],
})
if answer == "SAME" then
  return host.compose(host.output, { approach }, "")
end
return host.text(host.output, answer)
