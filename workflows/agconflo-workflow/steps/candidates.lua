-- Code, no model: what a change may touch and nobody has looked at yet, an item each with the names of all listed so
-- far (DEC_ITEM_HANDED_WITH_THE_NAMES_LISTED): first what "understand" named and the files naming what it says decides
-- the behaviour, then what the items looked at turned up.
local given, host = ...
local names = require('names')
local sheet = require('sheet')

local listed = sheet.apart()
local looked_at, done, names_listed = given.seen:parts(), {}, {}
for _, seen in ipairs(looked_at) do
  local name = sheet.about(sheet.field(seen, "ITEM"))
  done[name] = true
  names_listed[#names_listed + 1] = name
end

-- The items, each that only marks a place in a file under that file and those the project does not have left out, where
-- its profile can tell (DEC_MARKER_LOOKED_AT_WITH_ITS_FILE).
local function placed(items)
  if #items == 0 or not table.concat(host.uses, " "):find("place_of", 1, true) then
    return items
  end
  local whats = {}
  for at, item in ipairs(items) do
    whats[at] = (sheet.about(item))
  end
  local places, out = host.call("place_of", { names = table.concat(whats, "\n") }):parts(), {}
  for at, item in ipairs(items) do
    local place = #places == #items and places[at]:render() or whats[at]
    if place ~= "-" then
      out[#out + 1] = place == whats[at] and item or place .. ": " .. item
    end
  end
  return out
end

local function handed()
  for _, item in ipairs(listed.items) do
    names_listed[#names_listed + 1] = (sheet.about(item))
  end
  local items = {}
  for at, item in ipairs(listed.items) do
    items[at] = sheet.make(host, { { "ITEM", item }, { "LISTED", table.concat(names_listed, ", ") } })
  end
  return sheet.list(host, items)
end
if #looked_at > 0 then
  local turned_up = {}
  for _, seen in ipairs(looked_at) do
    local also = sheet.read(seen).ALSO
    for _, item in ipairs(also and also:parts() or {}) do
      turned_up[#turned_up + 1] = item:render()
    end
  end
  for _, item in ipairs(placed(turned_up)) do
    if not done[sheet.about(item)] then
      listed.add(item)
    end
  end
  return handed()
end

local understood, named = sheet.read(given.understood), {}
for _, name in ipairs({ "FILES", "CALLERS", "TESTS", "DOCS" }) do
  for _, item in ipairs(understood[name]:parts()) do
    named[#named + 1] = item:render()
  end
end
for _, item in ipairs(placed(named)) do
  listed.add(item)
end
for _, found in ipairs(names.found(host, understood.HOW:render() .. "\n" .. understood.FILES:render())) do
  if not listed.holds(found) then
    listed.add(found)
  end
end
return handed()
