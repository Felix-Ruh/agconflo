-- Code, no model: why the change is wrong and the causes the run's own records support, written into the
-- project's graph and put up in a pull request of its own.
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
host.call("write_wrong_turn", { observation = why, body = body })
return host.text(host.output, host.call("record_in_its_own_pr", {}):render())
