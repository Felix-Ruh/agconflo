-- Code, no model: add this attempt to the ones before it.
local given, host = ...
local attempts = require('attempts')

return host.text(host.output, attempts.add(given.tried:render(), {
  command = given.command:render(),
  expect = given.expect:render(),
  usable = given.usable:render(),
  shows = given.shows:render(),
  observed = given.observed:render(),
  output = given.output:render(),
}))
