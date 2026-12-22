-- Code, no model: each rule of the activities the change went through that no gate holds, and each decision
-- the markers nearest to what it changed name, "ID: its statement"; none where the project has no graph.
local given, host = ...
local sheet = require('sheet')

local listed, items = {}, {}
for _, name in ipairs(host.uses) do
  for _, need in ipairs(host.call(name, {}):parts()) do
    local text = need:render()
    if not listed[sheet.about(text)] then
      listed[sheet.about(text)] = true
      items[#items + 1] = text
    end
  end
end
return sheet.list(host, items)
