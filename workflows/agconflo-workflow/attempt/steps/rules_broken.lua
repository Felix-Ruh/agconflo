local given, host = ...

return require('suspect').list(host, given, [[Which rules or decisions of the project does this change break? Look for
  them in the requirements graph by what the change touches. Each is one hypothesis: a sentence stating the breach as if
  it were there, so that an experiment can show it to be true or false, naming the rule or the decision by its id and
  where it is broken.]])
