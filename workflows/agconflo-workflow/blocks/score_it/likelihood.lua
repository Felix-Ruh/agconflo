local given, host = ...
local ask = require('ask')

return ask.step(host, {
  form = "word",
  options = {
    { "certain", "what is shown of the change already proves it" },
    { "likely", "it is more likely true than not" },
    { "possible", "it could be, and nothing shown speaks against it" },
    { "unlikely", "something shown speaks against it" },
  },
  rules = given.rules_review,
  facts = { { "The change", given.work }, { "The hypothesis", given.hypothesis } },
  question = [[How likely is it that this hypothesis is true, going by the change itself?]],
})
