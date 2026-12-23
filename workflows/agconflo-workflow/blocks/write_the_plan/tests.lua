local given, host = ...

return require('again').part(host, given, "TESTS", {
  form = "list",
  item = "one behaviour and what shows it",
  least = 1,
  limit = 800,
  issue = given.issue,
  rules = given.rules_plan,
  facts = {
    { "What is known and decided", given.known },
    { "The approach", given.approach },
    { "The changes", given.changes },
  },
  question = [[What will have to be shown by tests before this change can be trusted? Name behaviours, not test
    functions: what works now that did not, what must fail and how, and what must stay as it is. Where a
    first attempt was found wrong, what was wrong is one of them.]],
})
