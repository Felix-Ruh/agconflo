-- Code, no model: the hypotheses by likelihood times harm, equal ones as they were found; the first go on.
local given, host = ...
local sheet = require('sheet')

local TESTED = 20 -- DEC_BOARD_HYPOTHESES_TESTED

local LIKELIHOOD = { certain = 4, likely = 3, possible = 2, unlikely = 1 }
local HARM = { severe = 3, real = 2, slight = 1, none = 0 }

local scored = {}
for at, item in ipairs(given.scores:parts()) do
  local fields = sheet.read(item)
  scored[at] = { at = at, item = item, score = LIKELIHOOD[fields.LIKELIHOOD:render()] * HARM[fields.HARM:render()] }
end
table.sort(scored, function(one, other)
  return one.score > other.score or (one.score == other.score and one.at < other.at)
end)
local items = {}
for at = 1, math.min(#scored, TESTED) do
  items[at] = scored[at].item
end
return sheet.list(host, items)
