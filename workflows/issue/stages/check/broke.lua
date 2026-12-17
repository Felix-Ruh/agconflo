-- Code, no model: add an attempt whose command broke down to the ones before it.
local given, host = ...
local attempts = require('attempts')

return host.text(host.output, attempts.add(given.tried:render(), {
  command = given.command:render(),
  expect = given.expect:render(),
  usable = given.usable:render(),
  shows = "unclear",
  observed = "the command broke down before it could show anything",
  output = given.output:render(),
}))
