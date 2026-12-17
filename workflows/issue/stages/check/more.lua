-- Code, no model: another attempt, or the result.
local given, host = ...
local attempts = require('attempts')

if attempts.settled(attempts.read(given.tried:render())) then
  host.route({ "result" })
else
  host.route({ "experiment", "tally", "broke" })
end
