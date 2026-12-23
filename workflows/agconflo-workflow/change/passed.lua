-- Code, no model: whether the edit was applied and builds, else whether it is tried again; this try is added
-- to the history, after the hint it was made on.
local given, host = ...
local sheet = require('sheet')

local TRIES = 3 -- DEC_BOARD_EDIT_TRIES

local applied, said = sheet.ran(given.applied)
local built, printed = sheet.ran(given.checked)
local history = sheet.items(given.history)
if given.hint:render() ~= "" then
  history[#history + 1] = sheet.make(host, { { "THE CALLER SAID", given.hint } })
end
local tries = 1
for at = #history, 1, -1 do
  if not sheet.read(history[at]).TRIED then
    break
  end
  tries = tries + 1
end
local passed = applied == 0 and built == 0
history[#history + 1] = sheet.make(host, {
  { "TRIED", given.edit },
  { "APPLIED", (applied == 0 and "yes, and it is in the project now: " or "no, so the file is as it was: ") .. said },
  { "THE BUILD AND THE GRAPH'S CHECK", applied == 0 and (built == 0 and "passed" or "failed: " .. sheet.clip(printed, 30000)) or nil },
})
if passed then
  return sheet.make(host, {
    { "EDIT", given.edit },
    { "DIFF", host.call("diff_now", {}) },
    { "HISTORY", sheet.list(host, history) },
  }), "yes"
end
return sheet.list(host, history), tries >= TRIES and "none" or "again"
