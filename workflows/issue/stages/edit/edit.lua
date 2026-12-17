local given, host = ...
local ask = require('ask')
local attempts = require('attempts')
local offered = require('offered')

local facts = {
  { "The change to make", given.change },
  { "What it is part of", given.about },
}
if given.tried:render() ~= "" then
  facts[#facts + 1] = {
    "Earlier attempts at this change",
    host.text("note", attempts.told(given.tried:render())),
  }
end

return ask.step(host, {
  form = "edit",
  facts = facts,
  question = "Write the one edit that makes this change, and only this change: your answer is "
    .. "the change, and nothing else changes the project. Write code the way the file around it "
    .. "is written. A comment says what the code does, not what was changed or why.",
  tools = offered,
  look = " Before you answer, read the file with read, so that the lines you FIND are copied "
    .. "from the file as it stands now.",
})
