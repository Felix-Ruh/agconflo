-- Code, no model: the requirements whose wording the plan says changes, held to the graph, then those the
-- markers beside the code it changes name; an item each, "ID: why it is listed".
local given, host = ...
local sheet = require('sheet')

local plan = sheet.read(given.plan)
local offered = {}
for _, name in ipairs(host.uses) do
  offered[name] = true
end

local ids, how = {}, {}
for _, item in ipairs(plan.REQUIREMENTS:parts()) do
  local text = item:render()
  local id = text:match("%u[%u%d]*_[%u%d_]+")
  if id and not how[id] then
    ids[#ids + 1] = id
    how[id] = text
  end
end
if offered.markers_in then
  for _, marked in ipairs(host.call("markers_in", { changes = plan.CHANGES }):parts()) do
    local id = marked:render():match("%u[%u%d]*_[%u%d_]+")
    if id and not how[id] then
      ids[#ids + 1] = id
      how[id] = id .. ": the code the plan changes is marked as meeting it; the plan does not say that its wording changes"
    end
  end
end

local items = {}
if offered.requirements_among and #ids > 0 then
  for _, one in ipairs(host.call("requirements_among", { ids = table.concat(ids, "\n") }):parts()) do
    items[#items + 1] = how[one:render():match("[%w_]+")]
  end
end
return sheet.list(host, items)
