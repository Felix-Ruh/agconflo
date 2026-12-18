-- Apply one edit, as `ask`'s form "edit" wrote it, by the workflow's own tool, which changes the file
-- only if the text to find stands in it exactly once and says what it did (DEC_FILE_EDIT_APPLIED_BY_THE_RUST_TOOL).
local ask = require('ask')
local hidden = require('hidden')
local M = {}

local function quoted(s)
  return "'" .. s:gsub("'", "'\\''") .. "'"
end
M.quoted = quoted

-- The command that applies `edit` in the project folder, refusing the graph's folder where there is one.
function M.command(edit)
  if edit == "NONE" then
    return "echo 'applied: no file edit; the change was made through the need nodes'"
  end
  local path, find, put = ask.edit_parts(edit)
  if not path then
    return "echo 'refused: the edit could not be read'; exit 3"
  end
  local refuse = hidden ~= "" and ("--refuse " .. quoted(hidden) .. " ") or ""
  return "cd project && workflow-edit file " .. refuse .. quoted(path) .. " " .. quoted(find) .. " " .. quoted(put)
end

function M.path(edit)
  if edit == "NONE" then
    return "the requirements graph"
  end
  local path = ask.edit_parts(edit)
  return path or "?"
end

return M
