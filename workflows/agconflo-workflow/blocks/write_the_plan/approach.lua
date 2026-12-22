local given, host = ...

return require('again').part(host, given, "APPROACH", {
  form = "paragraph",
  limit = 2500,
  issue = given.issue,
  rules = given.rules_plan,
  facts = { { "What is known and decided", given.known } },
  question = [[How will the change be made? Say what will work differently, where in the code that is decided,
    and why there, following the decisions made and nothing against them. Where the caller has said what to
    keep, plan around it. Where a first attempt was found wrong, plan so that this cannot be found of the
    second.]],
  look = "Write each name of the code between backquotes, as it stands there.",
})
