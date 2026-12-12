-- The attempts of one check, and when no further one is made.
local blocks = require('blocks')
local M = {}

local MOST = 3

function M.add(tried, attempt)
  return blocks.add(tried, {
    { "command", attempt.command },
    { "expect", attempt.expect },
    { "usable", attempt.usable },
    { "shows", attempt.shows },
    { "observed", attempt.observed },
    { "output", blocks.clip(attempt.output, 1500) },
  })
end

M.read = blocks.read

-- Settled when the last attempt showed the claim true or false, or no attempt is left.
function M.settled(attempts)
  local last = attempts[#attempts]
  if last and (last.shows == "true" or last.shows == "false") then
    return true
  end
  return #attempts >= MOST
end

-- What a later attempt is told of the earlier ones.
function M.told(tried)
  local lines = {}
  for n, attempt in ipairs(blocks.read(tried)) do
    lines[#lines + 1] = "Attempt " .. n .. ": `" .. attempt.command .. "`"
    if attempt.usable ~= "yes" then
      lines[#lines + 1] = "It broke down before it could show anything. Its output:\n" .. attempt.output
    else
      lines[#lines + 1] = "It ran, but its output did not settle the claim: " .. attempt.observed
    end
  end
  return table.concat(lines, "\n")
end

return M
