-- Whether the change touches one item of the work list. A need of the graph listed as a text is held to what the changes of the code
-- made; any other item goes on to be edited unasked (DEC_TEXT_HELD_TO_THE_CHANGE_FIRST).
local given, host = ...
local ask = require('ask')
local sheet = require('sheet')

local item, offered = sheet.read(given.item), table.concat(host.uses, " ")
local function touched(found)
  return sheet.make(host, { { "KIND", item.KIND }, { "WHAT", item.WHAT }, { "COMMIT", item.COMMIT }, { "FOUND", found } }), "yes"
end
local text = item.ABOUT and offered:find("need_text", 1, true) and host.call("need_text", { id = item.ABOUT }):render() or ""
if text == "" then
  return touched()
end
local verdict = ask.ask(host, {
  form = "verdict",
  why = "the words of the text it is about and what makes them so, or why neither is the case",
  limit = 1200,
  options = {
    { "UNTRUE", "a sentence of it, or a ground it gives, does not hold any more once this change is made" },
    { "SHORT", "every sentence still holds, but the text sets out what a thing holds, does or counts, or which part does what, and "
      .. "what this change adds to just that is missing from it" },
    { "HOLDS", "neither" },
  },
  issue = given.issue,
  rules = given.rules_implement,
  facts = {
    { "What the changes of the code made, which stand in the project", host.call("made_before", {}) },
    { "The text", text },
  },
  question = [[What does this change do to this text? Look first for a sentence that does not hold any more, and for a ground the
    text gives that is gone. Then look whether the text is the place where the project sets out what the change adds
    to, so that a reader relying on it would now be missing something. A promise that the change only keeps better,
    and a test that goes on showing what it showed, still hold. A decision tells what was decided on its day: the
    version it moved to then is no fault of it now.]],
})
if verdict.word == "HOLDS" then
  return sheet.make(host, { { "KIND", item.KIND }, { "WHAT", item.WHAT }, { "WHY IT STAYS", verdict.why } }), "no"
end
return touched(verdict.word .. ": " .. verdict.why)
