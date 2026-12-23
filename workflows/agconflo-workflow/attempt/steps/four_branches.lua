-- Code, no model: the change as it stands and what it is meant to do, for the four kinds of test.
local given, host = ...
local sheet = require('sheet')

local plan = sheet.read(given.plan)
return sheet.make(host, {
  { "WHAT IT IS MEANT TO DO", plan.APPROACH },
  { "WHAT THE TESTS HAVE TO SHOW", plan.TESTS },
  { "WHAT EXPERIMENTS SHOWED WHILE IT WAS PLANNED", plan.MEASURED },
  { "WHAT WAS WRONG IN A FIRST ATTEMPT, WHICH A TEST HAS TO SHOW RIGHT NOW", plan["WHAT WAS WRONG IN A FIRST ATTEMPT"] },
  { "THE COMMITS", given.commits },
  { "THE CHANGE", host.call("diff_of_the_work", {}) },
})
