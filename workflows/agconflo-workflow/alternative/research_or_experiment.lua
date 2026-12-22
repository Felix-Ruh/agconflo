local given, host = ...
local ask = require('ask')
local sheet = require('sheet')

local verdict = ask.ask(host, {
  form = "verdict",
  why = "what exactly to find out, in one sentence",
  limit = 1000,
  options = {
    { "EXPERIMENT", "running something here settles it; then the claim to show true or false" },
    { "RESEARCH", "only facts from elsewhere do; then the one question whose answer is needed" },
  },
  issue = given.issue,
  rules = given.rules_plan,
  facts = { { "The decision and the alternative", given.alternative } },
  question = [[What would tell whether this alternative is a good answer to its decision: an experiment on this
    project, or facts to be found elsewhere, such as in the documentation of a tool, a library or a standard?
    Prefer an experiment wherever running something here can settle it: what a tool or a library this project uses
    does is tried here with the inputs in question, and not read about. Name exactly what to find out: for an
    experiment, one claim that it can show to be true or false; for research, the one question whose answer is
    needed.]],
})
local experiment = verdict.word == "EXPERIMENT"
return sheet.make(host, {
  { experiment and "CLAIM" or "QUESTION", verdict.why },
  { "ABOUT", given.alternative },
}), experiment and "experiment" or "research"
