-- Code, no model: the check runs only on an edit that was applied.
local given, host = ...
local blocks = require('blocks')
local _, said = blocks.ran(given.applied:render())
if said:find("^applied: ") then
  return host.compose(host.output, { given.verify }, "")
end
return host.text(host.output, "true")
