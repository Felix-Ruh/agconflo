-- One part of a plan asked for: anew, or on a second attempt with the plan before in sight, whose part may stay as it is
-- by the word SAME (DEC_UNCHANGED_PART_SAID_IN_ONE_WORD).
local ask = require('ask')
local sheet = require('sheet')
local M = {}

-- The part `name` as `spec` asks for it, `given.known` holding what the plan is made from.
function M.part(host, given, name, spec)
  local known = sheet.read(given.known)
  local before = known["WHAT WAS WRONG IN A FIRST ATTEMPT"] and sheet.read(known["THE PLAN BEFORE"])[name]
  if before then
    spec.same = "this part of the plan before stays as it is, what was wrong lying elsewhere"
  end
  local answer = ask.ask(host, spec)
  if answer == "SAME" then
    return host.compose(host.output, { before }, "")
  end
  return type(answer) == "table" and sheet.list(host, answer) or host.text(host.output, answer)
end

return M
