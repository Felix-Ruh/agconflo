local given, host = ...
local ask = require('ask')
local sheet = require('sheet')

local item, plan = sheet.read(given.item), sheet.read(given.approach)
-- What a first attempt made already is not asked for again, nor what was written for the item before a reader has refused it.
if item.COMMIT or item.WRITTEN and #given.history:parts() == 0 then
  return host.text(host.output, "NONE")
end
local facts = {
  { "The approach it is part of", plan.APPROACH },
  { "What could go wrong", plan.PITFALLS },
  { "The one change to make", item.WHAT },
}
if item.FOUND then
  facts[#facts + 1] = { "What a reader of this text found the change to do to it", item.FOUND }
end
if item.WRITTEN then
  facts[#facts + 1] = { "The form of such a decision", item.FORM }
  facts[#facts + 1] = { "What was done for it", item.WRITTEN }
end
-- What the change decided is shown to each change of code until a marker names it.
for _, name in ipairs(host.uses) do
  local left = name == "unmarked" and item.KIND:render() == "change" and host.call(name, {}):render() or ""
  if left ~= "" then
    facts[#facts + 1] = { "Decided for this change and named by no marker of the code yet", left }
  end
end
if #given.history:parts() > 0 then
  facts[#facts + 1] = { "What was tried so far, the latest last; what was applied is in the project now", given.history }
end
if given.hint:render() ~= "" then
  facts[#facts + 1] = { "What the caller says to try", given.hint }
end

return ask.step(host, {
  form = "edits",
  none = "nothing is left to do, or the change was to the requirements graph and you made it with its tools",
  issue = given.issue,
  rules = given.rules_implement,
  facts = facts,
  question = [[Make this one change, and only this change, with every edit it takes: in each place and file that has to
    change with it for the project to build again, the tests that stand among them. Read each file as it stands now, and
    search for every use of what you change, before you answer. Code that follows a decision or meets a requirement says
    so in its marker, as this project marks its code, those decided for this change among them. Where earlier tries are shown, what of them was applied is
    in the project now: go on from there, and say something different from what already failed: their faults are told with
    them. Where the change is to the requirements graph, make it with the graph's own tools and answer NONE. If the change
    is already made, answer NONE.]],
  look = "Copy the lines you FIND from the file as read shows it now, without its line numbers. The project's "
    .. "requirements graph is changed with need_set, need_insert, need_link and need_delete alone, never by an "
    .. "edit of its documents; each answers with the graph's check, which a need just inserted fails until the "
    .. "others fill it in.",
})
