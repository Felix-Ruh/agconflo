-- What an experiment or research found, recorded as evidence in the project's graph where it has one.
local sheet = require('sheet')
local M = {}

-- The id `found` is recorded by, or why there is none. An experiment that settled nothing is no evidence
-- (DEC_EVERY_RESULT_IS_EVIDENCE).
function M.record(host, found)
  if found.VERDICT and found.VERDICT:render() == "unsettled" then
    return "(no evidence: its experiment settled nothing)"
  end
  local how, body = "research", nil
  if found.COMMAND then
    how = "experiment"
    body = "The claim: " .. found.CLAIM:render()
      .. "\n\nThe command, run on a copy of the project:\n\n" .. found.COMMAND:render()
      .. "\n\nExpected before it ran: " .. found.EXPECTED:render()
      .. "\n\nWhat it showed of the claim: " .. found.VERDICT:render()
  else
    body = "The question: " .. found.QUESTION:render() .. "\n\nWhat each page read says:\n\n" .. found.SAID:render()
  end
  for _, name in ipairs(host.uses) do
    if name == "record_evidence" then
      return host.call("record_evidence", {
        title = found.CLAIM or found.QUESTION,
        observation = found.SEEN or found.ANSWER,
        body = body,
        how = how,
      }):render():match("%S+") or "(not recorded)"
    end
  end
  return "(not recorded)"
end

return M
