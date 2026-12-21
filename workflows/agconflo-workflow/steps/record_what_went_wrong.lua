-- Code, no model: why the change is wrong and the causes the run's own records support, recorded as evidence
-- in a pull request of its own.
local given, host = ...
local sheet = require('sheet')

local supported, others, why = {}, {}, ""
for _, item in ipairs(given.causes:parts()) do
  local cause = sheet.read(item)
  why = cause["WHY THE CHANGE IS WRONG"]:render()
  local line = "- " .. cause.CAUSE:render()
  if cause.SUPPORTED:render() == "YES" then
    supported[#supported + 1] = line .. " " .. cause.WHERE:render()
  else
    others[#others + 1] = line
  end
end
local body = "Why the change is wrong:\n\n" .. why .. "\n\nCauses the run's own records support:\n\n"
  .. (#supported > 0 and table.concat(supported, "\n") or "None.")
  .. "\n\nCauses named and not supported:\n\n" .. (#others > 0 and table.concat(others, "\n") or "None.")
local observation = #supported > 0 and "A run's change was found wrong; its records support: " .. supported[1]:sub(3)
  or "A run's change was found wrong, and its records support none of the causes named."
return host.text(host.output, host.call("record_in_its_own_pr", { observation = observation, body = body }):render())
