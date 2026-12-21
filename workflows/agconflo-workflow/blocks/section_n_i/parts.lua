-- Code, no model: each part of the project's form of an issue, a line "heading = what it asks" each, with the
-- finding it is to tell of.
local given, host = ...
local sheet = require('sheet')

local form = host.call("form_of_an_issue", {}):render()
local items = {}
for heading, asks in form:gmatch("([^\n=]+)=([^\n]+)") do
  items[#items + 1] = sheet.make(host, {
    { "HEADING", (heading:gsub("^%s+", ""):gsub("%s+$", "")) },
    { "ASKS", (asks:gsub("^%s+", ""):gsub("%s+$", "")) },
    { "FINDING", given.finding },
    { "TITLE", sheet.read(given.title).TITLE },
    { "FORM", form },
  })
end
if #items == 0 then
  error("the project's form of an issue names no part")
end
return sheet.list(host, items)
