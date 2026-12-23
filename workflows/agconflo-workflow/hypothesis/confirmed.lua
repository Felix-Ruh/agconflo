-- Code, no model: whether the experiment showed the hypothesis to hold; one it left unsettled is let go, and so is one
-- that holds and is no defect.
local given, host = ...
local sheet = require('sheet')

local verdict = sheet.field(given.seen, "VERDICT")
return host.compose(host.output, given.seen:parts(), "\n\n"), verdict == "true" and "yes" or "no"
