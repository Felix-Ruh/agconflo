-- Code, no model: each question once, with the words of those that repeat it, so that no way named in one of them is lost.
local given, host = ...
local sheet = require('sheet')

local first, wordings, items = {}, {}, {}
for at, item in ipairs(given.asked:parts()) do
  local asked = sheet.read(item)
  first[at] = asked.REPEATS and first[tonumber(asked.REPEATS:render())] or at
  wordings[first[at]] = wordings[first[at]] or {}
  table.insert(wordings[first[at]], asked.QUESTION:render())
end
for at = 1, #first do
  if first[at] == at then
    items[#items + 1] = table.concat(wordings[at], "\n\nThe same is asked in these words too: ")
  end
end
return sheet.list(host, items)
