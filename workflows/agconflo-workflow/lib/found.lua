-- What is known of the work before anything is decided, as one sheet for each step that asks of it.
local sheet = require('sheet')
local M = {}

function M.so_far(host, understood, pull_request, why, shown, facts)
  local fields = sheet.read(understood)
  return sheet.make(host, {
    { "PULL REQUEST", pull_request },
    { "ASKED", fields.ASKED },
    { "WHY SOMETHING HAS TO CHANGE", why },
    { "HOW IT WORKS TODAY", fields.HOW },
    { "WHAT AN EXPERIMENT SHOWED OF IT", shown },
    { "WHAT EACH ITEM IT TOUCHES HOLDS", facts },
  })
end

return M
