-- Code, no model: what the experiment is to settle, with the caller's hint and what was tried before it.
local given, host = ...
local sheet = require('sheet')

local understood = sheet.read(given.understood)
local about = { { "HOW IT WORKS TODAY", understood.HOW }, { "TESTS THAT TOUCH IT", understood.TESTS } }
if given.hint:render() ~= "" then
  about[#about + 1] = { "HOW THE CALLER SAYS IT CAN BE SHOWN", given.hint }
  about[#about + 1] = { "WHAT WAS TRIED BEFORE THE CALLER SAID SO", given.tried }
end
return sheet.make(host, { { "CLAIM", understood.CLAIM }, { "ABOUT", sheet.make(host, about) } })
