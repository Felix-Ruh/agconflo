-- The attempts of one edit, and when no further one is made.
local blocks = require('blocks')
local edit = require('edit')
local M = {}

local MOST = 3

function M.add(tried, attempt)
  local _, applied = blocks.ran(attempt.applied)
  local status, verified = blocks.ran(attempt.verified)
  local done = applied:find("^applied: ") ~= nil
  return blocks.add(tried, {
    { "file", edit.path(attempt.edit) },
    { "edit", attempt.edit },
    { "applied", done and "yes" or "no" },
    { "said", blocks.one_line(applied) },
    { "passed", (done and status == 0) and "yes" or "no" },
    { "check", done and blocks.clip(verified, 3000) or "" },
  })
end

M.read = blocks.read

function M.settled(attempts)
  local last = attempts[#attempts]
  if last and last.applied == "yes" and last.passed == "yes" then
    return true
  end
  return #attempts >= MOST
end

-- What a later attempt is told of the earlier ones.
function M.told(tried)
  local lines = {}
  for n, attempt in ipairs(blocks.read(tried)) do
    if attempt.applied ~= "yes" then
      lines[#lines + 1] = "Attempt " .. n .. " was not applied, so the file is unchanged. " .. attempt.said
        .. "\nThe edit was:\n" .. attempt.edit
    else
      lines[#lines + 1] = "Attempt " .. n .. " was applied to " .. attempt.file .. " and is in the file now, "
        .. "but the check then failed. Give an edit that corrects what is there. The check's output:\n"
        .. attempt.check
    end
  end
  return table.concat(lines, "\n\n")
end

return M
