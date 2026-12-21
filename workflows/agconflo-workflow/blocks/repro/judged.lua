-- Code, no model: whether the experiment showed what the issue says is the case now.
local given, host = ...
local sheet = require('sheet')

local result = sheet.read(given.result)
local shown = result.VERDICT:render() == "true"
return sheet.make(host, {
  { "VERDICT", result.VERDICT },
  { "CLAIM", result.CLAIM },
  { "COMMAND", result.COMMAND },
  { "EXPECTED", result.EXPECTED },
  { "SEEN", result.SEEN },
  { "ATTEMPTS", result.ATTEMPTS },
}), shown and "shown" or "not_shown"
