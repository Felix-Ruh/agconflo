local given, host = ...
local ask = require('ask')
local forms = require('forms')
local names = require('names')
local sheet = require('sheet')

local part = sheet.read(given.part)
local name = part.PART:render()
local named = { CHANGES = "a file's path from the project's folder", REQUIREMENTS = "a requirement's id" }
-- What the part leaves out, as the step that wrote it was told.
local left_out = { CHANGES = "Tests and documents are no items of this part, whatever the approach says of them: other steps see to them." }
local may_go = name == "REQUIREMENTS" or name == "PITFALLS"
-- The items of the part as `text` has them, one on each line, or nothing and what is wrong with it.
local function items(text)
  if text == "" and may_go then
    return {}
  end
  return forms.list.read(text, { named = named[name], any_length = true })
end
local answer = ask.ask(host, {
  form = "passages",
  text = part.READS:render(),
  keeps = "Each line of this part is one item" .. (named[name] and ", which begins with " .. named[name] .. " and a colon" or "")
    .. ", and stays on one line." .. (left_out[name] and " " .. left_out[name] or ""),
  holds = function(text)
    local _, fault = items(text)
    if fault or name ~= "REQUIREMENTS" then
      return fault
    end
    return names.lacking(host, text)
  end,
  same = "nothing in this part has to change",
  issue = given.issue,
  rules = given.rules_plan,
  facts = {
    { "The plan's approach, as the experiments left it", part.APPROACH },
    { "What the experiments showed, each in a copy of the project that is gone since, with all it wrote", part.RESULTS },
    { "The part of the plan to give: " .. name, part.READS },
  },
  question = [[What has to read otherwise in this part of the plan for it to follow the approach as it now reads and to
    agree with what the experiments showed? The approach was held to these same results already: what it keeps to although a
    result speaks against it, or although a claim says that nobody asks for it, is settled, and this part keeps to it as
    well. Take each result by what was seen, not by the word it came out with. Change what either speaks against and what
    follows from that, and nothing else.]],
})
return sheet.make(host, {
  { "PART", part.PART },
  { "READS", answer == "SAME" and part.READS or sheet.list(host, (items(answer))) },
})
