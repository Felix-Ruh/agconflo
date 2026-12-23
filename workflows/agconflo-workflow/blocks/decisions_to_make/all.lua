-- Code, no model: every question to decide, first those that differences between the texts and the code leave open, each with
-- the ones before it.
local given, host = ...
local sheet = require('sheet')

local questions, items = sheet.items(given.open, given.decisions), {}
for at, question in ipairs(questions) do
  items[at] = sheet.make(host, {
    { "QUESTION", question },
    { "BEFORE IT", at > 1 and sheet.list(host, table.move(questions, 1, at - 1, 1, {})) or nil },
  })
end
return sheet.list(host, items)
