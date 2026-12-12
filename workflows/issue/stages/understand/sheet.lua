-- Code, no model: the stage's answers as one sheet, a labelled part for each.
local given, host = ...
local ask = require('ask')

local function listed(text)
  local items = ask.lines(text)
  if #items == 0 then
    return "- (none)"
  end
  return "- " .. table.concat(items, "\n- ")
end

return host.text(host.output, table.concat({
  "ASKED: " .. given.asked:render(),
  "KIND: " .. given.kind:render(),
  "CLAIM: " .. given.claim:render(),
  "HOW: " .. given.how:render(),
  "FILES:\n" .. listed(given.files:render()),
  "USERS:\n" .. listed(given.users:render()),
  "TESTS:\n" .. listed(given.tests:render()),
  "DOCS:\n" .. listed(given.docs:render()),
}, "\n"))
