local given, host = ...
local ask = require('ask')
local sheet = require('sheet')

local seen, base = sheet.read(given.seen), sheet.read(given.base)
local older, why = base.VERDICT:render() == "true", nil
if older then
  local verdict = ask.ask(host, {
    form = "verdict",
    why = "the words of the issue it goes by, or that it says nothing of it",
    limit = 1000,
    options = {
      { "YES", "the issue asks for it, so it is this change's to put right" },
      { "NO", "the issue does not, so it is filed by itself" },
    },
    issue = given.issue,
    rules = given.rules_review,
    facts = { { "The defect and what an experiment showed of it", given.seen }, { "The same on the code before the change", given.base } },
    question = [[The defect was there before this change. Does the issue ask for it to be put right?]],
  })
  older = verdict.word == "NO"
  why = "It was there before the change. Does the issue ask for it to be put right? " .. verdict.word .. ": " .. verdict.why
elseif base.VERDICT:render() == "unsettled" then
  why = "Whether it was there before the change is not shown, as its experiment settled nothing there ("
    .. base.SEEN:render() .. "), so it is taken as the change's own."
else
  why = "It was not shown on the code before the change (there: " .. base.SEEN:render() .. "), so the change brought it."
end
return sheet.make(host, {
  { "FINDING", seen.CLAIM },
  { "WHY", given.why },
  { "THE COMMAND SHOWING IT", seen.COMMAND },
  { "WHAT IT SHOWED", seen.SEEN },
  { "WHOSE IT IS", why },
}), older and "yes" or "no"
