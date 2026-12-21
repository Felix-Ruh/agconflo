local given, host = ...
local ask = require('ask')

return ask.step(host, {
  form = "word",
  options = {
    { "severe", "work or data is lost, or something wrong is taken for right" },
    { "real", "something people use stops working, or misleads them" },
    { "slight", "it is noticed and costs little" },
    { "none", "nobody would be worse off" },
  },
  rules = given.rules_review,
  facts = { { "The change", given.work }, { "The hypothesis", given.hypothesis } },
  question = [[If this hypothesis were true, how much harm would it do to whoever uses or works on the project?]],
})
