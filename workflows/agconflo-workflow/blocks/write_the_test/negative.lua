local given, host = ...
local cases = require('cases')

return cases.write(host, {
  issue = given.issue,
  rules = given.rules_test,
  none = "a test of this one case stands in the project already and expects what should happen in it",
  facts = {
    { "The change", given.change },
    { "The cases this work has tested so far", cases.tested(host) },
    { "The case to test", given.case },
  },
  question = [[Write the test of this one wrong input or failure as one edit to one file. It asserts which
    failure occurs, not only that one does, and how things stand after it. Put it beside the tests it belongs
    with and write it as they are written, after reading them. Do not change the code under test, and do not
    make the test agree with the code where the code is wrong: where the case says that it is, or the issue or
    the project's texts do, the test expects what should happen and fails, and another step puts the code right.
    What this work's own tests expect rules on nothing.]],
}, "negative test", given.case:render())
