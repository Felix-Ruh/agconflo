-- Code, no model: add this attempt to the ones before it.
local given, host = ...
local attempts = require('attempts')

return host.text(host.output, attempts.add(given.tried:render(), {
  edit = given.edit:render(),
  applied = given.applied:render(),
  verified = given.verified:render(),
}))
