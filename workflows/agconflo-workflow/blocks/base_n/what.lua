-- Code, no model: the claim and the command of the experiment made, the copy it runs in put back to the
-- code before the change.
local given, host = ...
local sheet = require('sheet')

local seen = sheet.read(given.seen)
return sheet.make(host, {
  { "CLAIM", seen.CLAIM },
  { "ABOUT", sheet.make(host, {
    { "ITS EXPERIMENT IS MADE AGAIN ON THE CODE BEFORE THE CHANGE; WITH THE CHANGE IT SHOWED", seen.SEEN },
    { "WHAT THAT WAS JUDGED TO BE", given.why },
  }) },
  { "COMMAND", "git checkout -q --detach refs/agconflo/base && { " .. seen.COMMAND:render() .. "\n}" },
})
