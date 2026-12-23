-- Code, no model: the finished change as the kinds of review read it, its tests and their kinds among the commits.
local given, host = ...
local sheet = require('sheet')

local change, doubts = sheet.read(given.change), {}
for _, commit in ipairs(change["THE COMMITS"]:parts()) do
  doubts[#doubts + 1] = sheet.read(commit)["LEFT WITH A READER'S DOUBT"]
end
return sheet.make(host, {
  { "WHAT IT IS MEANT TO DO", change["WHAT IT IS MEANT TO DO"] },
  { "WHAT EXPERIMENTS SHOWED WHILE IT WAS PLANNED", change["WHAT EXPERIMENTS SHOWED WHILE IT WAS PLANNED"] },
  { "WHAT EACH ITEM IT TOUCHES HELD BEFORE", given.facts },
  { "WHAT A READER OF AN EDIT STILL DOUBTED WHEN IT WENT IN", #doubts > 0 and sheet.list(host, doubts) or nil },
  { "ITS COMMITS, EACH WITH ITS KIND", host.call("commits_of_the_work", {}) },
  { "THE CHANGE", host.call("diff_of_the_work", {}) },
})
