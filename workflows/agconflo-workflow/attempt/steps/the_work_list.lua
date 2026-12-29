-- Code, no model: everything to be edited, an item each, in the order it is done: the record of each decision and of each
-- requirement's change, its wording, each change of the code, then each text these make untrue. What a first attempt made,
-- but for the texts, comes with its commit and is not made again (DEC_MADE_CHANGE_STANDS).
local given, host = ...
local names = require('names')
local sheet = require('sheet')

local plan, understood = sheet.read(given.plan), sheet.read(given.understood)
local offered = {}
for _, name in ipairs(host.uses) do
  offered[name] = true
end

local items, commits, earlier = {}, {}, sheet.read(given.found).MADE
for _, made in ipairs(earlier and earlier:parts() or {}) do
  local fields = sheet.read(made)
  if fields.KIND:render() ~= "text" then
    commits[fields.WHAT:render()] = fields.COMMIT
  end
end
local function add(kind, what, about, test, replaces, form)
  local text = type(what) == "string" and what or what:render()
  items[#items + 1] = sheet.make(host, { { "KIND", kind }, { "WHAT", what }, { "COMMIT", commits[text] }, { "ABOUT", about }, { "TEST", test },
    { "REPLACES", replaces }, { "FORM", form } })
end

local decided = offered.record_of_a_decision and host.call("record_of_a_decision", {}):render() or ""
if decided ~= "" then
  for _, item in ipairs(plan.DECISIONS:parts()) do
    add("record", "Record in the requirements graph this one decision the plan made. " .. decided .. "\n\n" .. item:render())
  end
end

local record = offered.record_of_a_change and host.call("record_of_a_change", {}):render() or ""
local reworded, judged = {}, {}
local function changes(requirement, why)
  local id = requirement:match("%u[%u%d]*_[%u%d_]+") or requirement
  reworded[id] = true
  if record ~= "" then
    add("record", "Record why " .. id .. " changes, before it does. " .. record .. "\nHow it is to read: " .. requirement
      .. "\nBy what right: " .. why)
  end
  add("requirement", "Change the wording of " .. id .. " in the requirements graph, and nothing else: " .. requirement)
end
for _, reason in ipairs(given.reasons:parts()) do
  local fields = sheet.read(reason)
  judged[fields.REQUIREMENT:render():match("%u[%u%d]*_[%u%d_]+") or ""] = true
  if fields.RIGHT:render() ~= "SAME" then
    changes(fields.REQUIREMENT:render(), fields.RIGHT:render() .. ", " .. fields.WHY:render())
  end
end
local rulings = given.rulings:parts()
for at, allowed in ipairs(given.allowed:parts()) do
  changes(sheet.field(allowed, "REQUIREMENT"), "the caller's ruling: " .. (rulings[at] and rulings[at]:render() or "allowed"))
end

for _, change in ipairs(plan.CHANGES:parts()) do
  add("change", change)
end

local texts = sheet.apart()
local function text(item)
  if not texts.holds(item) then
    texts.add(item)
  end
end
for _, item in ipairs(understood.DOCS:parts()) do
  texts.add(item:render())
end
local changed = plan.CHANGES:render()
for _, found in ipairs(names.found(host, changed)) do
  if found:match("%.%a+:") and (found:match("%.md:") or found:match("%.rst:") or found:match("%.txt:")) then
    text(found)
  end
end
if offered.needs_naming then
  local asked = table.concat(names.of(changed), "\n")
  if asked ~= "" then
    for _, need in ipairs(host.call("needs_naming", { names = asked }):parts()) do
      text(need:render())
    end
  end
end
-- Of the needs named, which keep their words, which of those are decisions, and which say what a test shows.
local abouts, sorts = {}, {}
for _, item in ipairs(texts.items) do
  abouts[#abouts + 1] = sheet.about(item)
end
if offered.kept_or_test then
  local asked = table.concat(abouts, "\n") .. "\n" .. plan.REQUIREMENTS:render()
  for _, found in ipairs(host.call("kept_or_test", { ids = asked }):parts()) do
    local id, sort = found:render():match("^(%S+) (%S+)$")
    sorts[id] = sort
  end
end
local successor = offered.record_of_a_successor and host.call("record_of_a_successor", {}):render() or ""
-- What the plan has read otherwise and no step has judged, as it is no requirement, goes with how it is to read: a decision that
-- stands gets another in its place, and what else keeps its words stays (DEC_SUCCESSOR_WRITTEN_IN_ONE_ANSWER).
for _, item in ipairs(plan.REQUIREMENTS:parts()) do
  local named = item:render()
  local id = named:match("%u[%u%d]*_[%u%d_]+")
  if id and not reworded[id] and not judged[id] then
    if sorts[id] == "decision" and successor ~= "" then
      add("record", "Record what takes the place of " .. id .. ".\nHow it is to read: " .. named, nil, nil, id, successor)
    elseif sorts[id] ~= "kept" then
      add("text", "Make this text read as the plan has it, and leave the rest of it as it is: " .. named)
    end
    reworded[id] = true
  end
end
for at, item in ipairs(texts.items) do
  local about = abouts[at]
  if not reworded[about] and (not sorts[about] or sorts[about] == "test") then
    add("text", "Where this change makes it untrue, make it true again, and leave it alone where it does not: " .. item,
      about:match("^%u[%u%d]*_[%u%d_]+$"), sorts[about] == "test" and "yes" or nil)
  end
end
return sheet.list(host, items)
