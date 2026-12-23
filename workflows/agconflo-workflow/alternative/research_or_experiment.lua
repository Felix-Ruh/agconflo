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
  facts = {
    { "What was seen in each file, test, text and need it touches", given.facts },
    { "The decision and the alternative", given.alternative },
  },
  question = [[What would tell whether this alternative is a good answer to its decision: an experiment on this
    project, or facts to be found elsewhere, such as in the documentation of a tool, a library or a standard?
    Prefer an experiment wherever running something here can settle it: what a tool or a library this project uses
    does is tried here with the inputs in question, and not read about. Name exactly what to find out: for an
    experiment, one claim that it can show to be true or false; for research, the one question whose answer is
    needed. An experiment tries the alternative itself. Where it alters a text alone, the claim is that the text, as
    it would read then, is true, for an input that could prove it false. Where it alters code, it is one shell command,
    run once on a copy of the project, that alters one place of the code, by some twenty lines at most, and shows what
    comes out then: so the claim is not the whole alternative but the one thing in it that would sink it if it were
    false: the one change that brings it about, one input, what comes out then, and at most that the tests of that
    place still pass. Leave out what else the alternative takes, such as other files, a version, a text or a second
    case, and what every way to decide this would have to do as well. What the decision says already of the project
    today is known, and tells the alternatives apart in nothing.]],
})
local experiment = verdict.word == "EXPERIMENT"
return sheet.make(host, {
  { experiment and "CLAIM" or "QUESTION", verdict.why },
  { "ABOUT", given.alternative },
}), experiment and "experiment" or "research"
