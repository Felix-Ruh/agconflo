-- Code, no model: the hypothesis as the claim to settle, by the command that sets a wrong experiment right
-- where there is one; or what it came to, where the experiment before showed what is intended.
local given, host = ...
local sheet = require('sheet')

local hypothesis, fixed = sheet.read(given.hypothesis), sheet.read(given.fixed)
if fixed["NO DEFECT"] then
  return sheet.make(host, {
    { "VERDICT", "true, and no defect" },
    { "CLAIM", hypothesis.HYPOTHESIS },
    { "SEEN", "It is so, and it is no defect: " .. fixed["NO DEFECT"]:render() },
  }), "no"
end
return sheet.make(host, {
  { "CLAIM", hypothesis.HYPOTHESIS },
  { "ABOUT", sheet.make(host, {
    { "A REVIEW OF A CHANGE SUSPECTS IT, AS", hypothesis.KIND },
    { "THE CHANGE, WHICH IS IN THE PROJECT", given.change },
  }) },
  { "COMMAND", fixed.COMMAND },
}), "yes"
