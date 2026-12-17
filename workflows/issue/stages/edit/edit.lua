local given, host = ...
local ask = require('ask')
local attempts = require('attempts')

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
  question = "Write the one edit that makes this change, and only this change. Use the tool only "
    .. "to read and to try things out in throwaway files named `probe_*`: do not change the "
    .. "project's files with it, your answer is the change. Write code the way the file around it "
    .. "is written. A comment says what the code does, not what was changed or why.",
  look = " Before you answer, read the file with the tool (for example `cd project && cat -n "
    .. "FILE`, or `sed -n '10,40p' FILE` for a part of it), so that the lines you FIND are copied "
    .. "from the file as it stands now.",
})
