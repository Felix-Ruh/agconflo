-- Code, no model: what a change may touch and nobody has looked at yet, an item each: first what
-- "understand" named and the files naming what it says decides the behaviour, then what the items
-- looked at turned up.
local given, host = ...
local names = require('names')
local sheet = require('sheet')

local listed, items = {}, {}
local function add(item)
  local about = sheet.about(item)
  if about ~= "" and not listed[about] then
    listed[about] = true
    items[#items + 1] = item
  end
end

local looked_at = given.seen:parts()
for _, seen in ipairs(looked_at) do
  listed[sheet.about(sheet.field(seen, "ITEM"))] = true
end
if #looked_at > 0 then
  for _, seen in ipairs(looked_at) do
    local also = sheet.read(seen).ALSO
    for _, item in ipairs(also and also:parts() or {}) do
      add(item:render())
    end
  end
  return sheet.list(host, items)
end

local understood = sheet.read(given.understood)
for _, name in ipairs({ "FILES", "CALLERS", "TESTS", "DOCS" }) do
  for _, item in ipairs(understood[name]:parts()) do
    add(item:render())
  end
end
for _, found in ipairs(names.found(host, understood.HOW:render() .. "\n" .. understood.FILES:render())) do
  add(found)
end
return sheet.list(host, items)
