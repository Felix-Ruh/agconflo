-- The command of an experiment as the model tried it, which a step asking for one offers `try` and uses `tried` for
-- (DEC_COMMAND_TAKEN_AS_TRIED).
local ask = require('ask')
local M = {}

-- The command run last with `try` while spec's question was answered, word for word; asked again where none was. The
-- answer itself, one sentence on what its output shows, goes no further.
function M.command(host, spec)
  host.call("tried", {}) -- One tried before this step is not its answer.
  local command = ""
  spec.form, spec.limit = "line", 800
  spec.holds = function()
    local last = host.call("tried", {}):render()
    command = last ~= "" and last or command
    if command == "" then
      return "no command was run with try, and the one run there last is taken as the answer", true
    end
  end
  ask.ask(host, spec)
  return command
end

return M
