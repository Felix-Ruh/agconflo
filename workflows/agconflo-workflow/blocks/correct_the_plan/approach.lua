local given, host = ...
local ask = require('ask')
local sheet = require('sheet')

local approach = sheet.read(given.plan).APPROACH
-- A plan resting on nothing that was tried stays as it is.
if #given.shown:parts() == 0 then
  return host.compose(host.output, { approach }, "")
end
local answer = ask.ask(host, {
  form = "passages",
  text = approach:render(),
  beside = given.plan:render(),
  same = "no result speaks against anything in the approach itself",
  issue = given.issue,
  rules = given.rules_plan,
  facts = {
    { "The whole plan", given.plan },
    { "What the experiments showed", given.shown },
    { "The approach as it reads now", approach },
  },
  question = [[What has to read otherwise in the approach of this plan for it to agree with everything the experiments
    showed? Take each result by what was seen, not by the word it came out with: a claim worded as a doubt speaks against
    the plan where it is true. Where the change makes something come out otherwise that neither the issue nor a decision
    of the plan nor one the project holds already asks for, or rests on what a result shows to be otherwise, the approach
    changes so that it does not; that the plan had left it out, or that the outcome could be lived with, is no reason. A
    claim that says nobody asks for its outcome was judged by words that may have missed a decision of the project: before
    the approach changes for it, look up how the project has decided the same kind of outcome before, and follow that.
    Change what a result speaks against and what follows from that, and nothing else. What replaces it says how the change
    is made, as the approach does, and not what was wrong. Only the approach changes here, as it stands under its own
    heading: each other part of the plan, its tests among them, is set right by a step of its own after this one.]],
})
if answer == "SAME" then
  return host.compose(host.output, { approach }, "")
end
return host.text(host.output, (answer:gsub("%s*\n%s*", " ")))
