-- Code, no model: what a change may touch and nobody has looked at yet, an item each: first what
-- "understand" named and the files naming what it says decides the behaviour, then what the items
-- looked at turned up.
local given, host = ...
local names = require('names')
local sheet = require('sheet')

local listed = sheet.apart()
local looked_at, done = given.seen:parts(), {}
for _, seen in ipairs(looked_at) do
  done[sheet.about(sheet.field(seen, "ITEM"))] = true
end
if #looked_at > 0 then
  for _, seen in ipairs(looked_at) do
    local also = sheet.read(seen).ALSO
    for _, item in ipairs(also and also:parts() or {}) do
      if not done[sheet.about(item:render())] then
        listed.add(item:render())
      end
    end
  end
  return sheet.list(host, listed.items)
end

local understood = sheet.read(given.understood)
for _, name in ipairs({ "FILES", "CALLERS", "TESTS", "DOCS" }) do
  for _, item in ipairs(understood[name]:parts()) do
    listed.add(item:render())
  end
end
for _, found in ipairs(names.found(host, understood.HOW:render() .. "\n" .. understood.FILES:render())) do
  if not listed.holds(found) then
    listed.add(found)
  end
end
return sheet.list(host, listed.items)
