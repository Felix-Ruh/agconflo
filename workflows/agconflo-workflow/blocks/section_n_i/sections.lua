-- Code, no model: the parts of the issue, then the experiment as it was run and the issues held against it.
local given, host = ...
local sheet = require('sheet')

local finding, parts = sheet.read(given.finding), sheet.items(given.sections)
parts[#parts + 1] = host.text("text", "**How it was shown.** By a run of the project's workflow, on the code before its change "
  .. "and with it:\n\n```\n" .. finding["THE COMMAND SHOWING IT"]:render() .. "\n```\n\n" .. finding["WHAT IT SHOWED"]:render())
if #given.compared:parts() > 0 then
  parts[#parts + 1] = host.text("text", "**Looked at and about something else.**\n\n- "
    .. given.compared:render():gsub("\n+", "\n- "))
end
return host.compose(host.output, parts, "\n\n")
