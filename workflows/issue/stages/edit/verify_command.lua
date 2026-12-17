-- Code, no model: the check runs only on an edit that was applied (DEC_EDIT_APPLIED_BY_ITS_STATUS).
local given, host = ...
local blocks = require('blocks')
if blocks.ran(given.applied) == 0 then
  return host.compose(host.output, { given.verify }, "")
end
return host.text(host.output, "true")
