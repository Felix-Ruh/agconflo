-- What the steps planning a change share.
local ask = require('ask')
local sheet = require('sheet')
local M = {}

-- The heading over what the steps before the plan found (DEC_OWN_IDEA_IS_NOT_DECIDED).
M.FOUND_SO_FAR = "What the steps before this one found. A way to make the change that it names is only their idea: "
  .. "nobody has decided it"

-- The part `name` of a plan as `spec` asks for it, `given.known` holding what it is made from: anew, or on a second
-- attempt with the plan before in sight, whose part may stay by the word SAME (DEC_UNCHANGED_PART_SAID_IN_ONE_WORD).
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
