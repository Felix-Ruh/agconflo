local given, host = ...
local ask = require('ask')
local sheet = require('sheet')

local claims = ask.ask(host, {
  form = "list",
  item = "one sentence that is true or false of the project today",
  none = "it rests on nothing an experiment could show to be wrong",
  limit = 800,
  issue = given.issue,
  rules = given.rules_plan,
  facts = { { "The plan", given.plan } },
  question = [[Which claims and counts does this plan rest on that an experiment on the project could show to be
    wrong? Each as one sentence that is true or false of the project as it stands. Leave out what an
    experiment has already shown, what a look at the file shows, such as what a line of it says, and what
    only the finished change could show.]],
})
local items = {}
for _, claim in ipairs(claims) do
  items[#items + 1] = sheet.make(host, {
    { "CLAIM", claim },
    { "ABOUT", sheet.make(host, { { "A PLAN RESTS ON IT, WHOSE APPROACH IS", sheet.read(given.plan).APPROACH } }) },
  })
end
return sheet.list(host, items)
