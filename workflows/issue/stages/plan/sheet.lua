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

local parts = {
  "APPROACH: " .. given.approach:render(),
  "REJECTED:\n" .. listed(given.rejected:render()),
  "CHANGES:\n" .. listed(given.changes:render()),
}
if given.requirements:render() ~= "" then
  parts[#parts + 1] = "REQUIREMENTS:\n" .. listed(given.requirements:render())
end
return host.text(host.output, table.concat(parts, "\n") .. "\n" .. table.concat({
  "POSITIVE:\n" .. listed(given.positive:render()),
  "CATCHING:\n" .. listed(given.catching:render()),
  "NEGATIVE:\n" .. listed(given.negative:render()),
  "PITFALLS:\n" .. listed(given.pitfalls:render()),
  "ASSUMED:\n" .. listed(given.assumed:render()),
}, "\n"))
