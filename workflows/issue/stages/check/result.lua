-- Code, no model: the check's result, a line for each field, for the caller to read.
local given, host = ...
local attempts = require('attempts')

local all = attempts.read(given.tried:render())
local last = all[#all]
local verdict = "untested"
if last.shows == "true" then
  verdict = "confirmed"
elseif last.shows == "false" then
  verdict = "refuted"
end

local function one_line(s)
  return (s:gsub("%s*\n%s*", " "))
end

return host.text(host.output, table.concat({
  "VERDICT: " .. verdict,
  "CLAIM: " .. one_line(given.claim:render()),
  "COMMAND: " .. one_line(last.command),
  "EXPECTED: " .. one_line(last.expect),
  "OBSERVED: " .. one_line(last.observed),
  "ATTEMPTS: " .. #all,
}, "\n"))
