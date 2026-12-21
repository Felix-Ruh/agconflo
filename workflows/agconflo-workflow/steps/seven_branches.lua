-- Code, no model: the finished change as the kinds of review read it, its tests and their kinds among the commits.
local given, host = ...
local sheet = require('sheet')

local change = sheet.read(given.change)
return sheet.make(host, {
  { "WHAT IT IS MEANT TO DO", change["WHAT IT IS MEANT TO DO"] },
  { "WHAT EACH ITEM IT TOUCHES HELD BEFORE", given.facts },
  { "ITS COMMITS, EACH WITH ITS KIND", host.call("commits_of_the_work", {}) },
  { "THE CHANGE", host.call("diff_of_the_work", {}) },
})
