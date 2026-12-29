-- What takes the place of a decision that stands and is to read otherwise: one this work recorded, or one written here, which code
-- then puts there (DEC_SUCCESSOR_WRITTEN_IN_ONE_ANSWER). The item goes on with what was written.
local given, host = ...
local ask = require('ask')
local sheet = require('sheet')

local item, plan = sheet.read(given.item), sheet.read(given.approach)
local old = item.REPLACES:render()
local facts = {
  { "The approach it is part of", plan.APPROACH },
  { "What could go wrong", plan.PITFALLS },
  { "The decision as it stands", host.call("need_text", { id = old }) },
  { "What this work recorded so far, each by its id", host.call("recorded_here", {}) },
  { "What is to be recorded", item.WHAT },
  { "The form of such a decision", item.FORM },
}
local said = ask.ask(host, {
  form = "parts",
  parts = {
    { "ID", "its id, another than " .. old, 90 },
    { "TITLE", "its title, one short sentence", 160 },
    { "STATEMENT", "what it decides, in one sentence", 600 },
    { "EVIDENCE", "the ids of what this work measured that speaks for it, with a blank between them, or nothing", 400, true },
    { "BODY", "why it is so: each reason that still holds, what is to read otherwise, and each alternative set aside", 5000 },
  },
  alone = "a decision this work recorded says all of that already",
  issue = given.issue,
  rules = given.rules_record,
  facts = facts,
  question = [[What takes the place of this decision, so that it reads as the plan has it? Where a decision this work
    recorded says so already, name that one, as a second would say the same twice. Otherwise write the one that takes its
    place. Whoever follows it reads it alone: give every reason of the old one that still holds, in its words and with what
    it rests on, every alternative the old one set aside, and what is to read otherwise in its place. Only what holds no
    more is left to the old one. Write of the matter alone: what you answer is put into the project for you, dated, linked
    as the old one is, and followed by what followed it.]],
  holds = function(answer)
    local status, came = sheet.ran(host.call("supersede", { old = old, id = answer.ID, title = answer.TITLE,
      statement = answer.STATEMENT, evidence = answer.EVIDENCE, body = answer.BODY }))
    return status ~= 0 and came or nil, true
  end,
})
-- One named alone is shown with its words, as the edit is of its links alone.
local written = said.ID .. " takes the place of " .. old .. " and is in the project, linked by code, " .. (said.BODY ~= ""
  and "as it was written for that." or "its words as this work recorded them earlier, when a reader let them by:\n\n"
  .. host.call("need_text", { id = said.ID }):render())
return sheet.make(host, { { "KIND", item.KIND }, { "WHAT", item.WHAT }, { "FORM", item.FORM }, { "WRITTEN", written } })
