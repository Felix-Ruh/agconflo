-- Code, no model: every suspicion on a line of its own, the same sentence only once.
local given, host = ...
local ask = require('ask')

local all, seen = {}, {}
for _, lens in ipairs({ given.regress, given.wrong, given.edges, given.seen, given.hollow }) do
  for _, item in ipairs(ask.lines(lens:render())) do
    local key = item:lower()
    if not seen[key] then
      seen[key] = true
      all[#all + 1] = item
    end
  end
end
return host.text(host.output, table.concat(all, "\n"))
