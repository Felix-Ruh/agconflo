local given, host = ...
local ask = require('ask')
local attempts = require('attempts')

-- Whether this step changes the requirements graph through the need nodes (DEC_ISSUE_WORKFLOW_NEED_NODES).
local graph = false
for _, name in ipairs(host.calls) do
  graph = graph or name == "need_set"
end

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
  none = graph and "you made the change through the need nodes alone and no file changes" or nil,
  tools = host.calls,
  look = " Before you answer, read the file with read, so that the lines you FIND are copied "
    .. "from the file as it stands now."
    .. (graph and (" The project's requirements graph is changed with need_set, need_insert, "
      .. "need_link and need_delete alone, never by an edit of its documents. Each answers with the "
      .. "graph's check, which a need just inserted fails until the others fill it in.") or ""),
})
