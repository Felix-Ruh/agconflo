local given, host = ...
local cases = require('cases')

return cases.write(host, {
  issue = given.issue,
  rules = given.rules_test,
  none = "a test of this one case stands in the project already",
  facts = {
    { "The change", given.change },
    { "The cases this work has tested so far", cases.tested(host) },
    { "The case to test", given.case },
  },
  question = [[Write the test of this one case as one edit to one file: valid input, and the outcome it should
    have. Put it beside the tests it belongs with and write it as they are written, after reading them. Do not
    change the code under test, and do not make the test agree with the code where the code is wrong.]],
}, "positive test", given.case:render())
