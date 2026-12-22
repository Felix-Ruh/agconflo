-- Code, no model: the tests that failed, each with what it printed and how often it was fixed; none is the
-- way on to the review.
local given, host = ...
local sheet = require('sheet')

local failed, passed = {}, 0
for _, result in ipairs(given.results:parts()) do
  local text = result:render()
  if text:match("^FAILED") then
    local fields = {}
    for name, value in text:match("^(.-)\nOUTPUT:\n"):gmatch("\n(%u+): ([^\n]*)") do
      fields[#fields + 1] = { name, value }
    end
    fields[#fields + 1] = { "OUTPUT", text:match("\nOUTPUT:\n(.*)$") }
    failed[#failed + 1] = sheet.make(host, fields)
  else
    passed = passed + 1
  end
end
if #failed == 0 then
  return host.text(host.output, passed .. " of " .. passed .. " passed"), "none"
end
return sheet.list(host, failed), "failed"
