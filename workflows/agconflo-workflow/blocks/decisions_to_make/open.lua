-- Code, no model: a decision for each difference between text and code that the issue does not settle
-- (DEC_FOUND_BY_ONE_JUDGED_BY_ANOTHER).
local given, host = ...
local sheet = require('sheet')

local open = {}
for _, item in ipairs(given.settled:parts()) do
  local difference = sheet.read(item)
  if difference["THE ISSUE SETTLES IT"]:render() == "NO" then
    open[#open + 1] = "Which of the two is to hold, what the project's text says or what its code does, and what does "
      .. "this change do about it? " .. difference.DIFFERENCE:render()
  end
end
return sheet.list(host, open)
