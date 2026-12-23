-- Code, no model: each rule of the activities the change went through that no gate holds, each decision the markers
-- nearest to what it changed name, and each it made that no marker names, "ID: its statement"; none without a graph.
local given, host = ...
local sheet = require('sheet')

local listed, items = {}, {}
for _, name in ipairs(host.uses) do
  for _, need in ipairs(host.call(name, {}):parts()) do
    local text = need:render()
    if name == "unmarked" then
      text = text .. " (Decided for this change, and no marker of the code names it.)"
    end
    if not listed[sheet.about(text)] then
      listed[sheet.about(text)] = true
      items[#items + 1] = text
    end
  end
end
return sheet.list(host, items)
