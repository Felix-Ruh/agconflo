local given, host = ...

return require('suspect').list(host, given, [[What did an earlier fix or decision ensure here that this change may have
  undone? Look at the history of the changed lines and at the decisions the code there follows. Each is one hypothesis: a
  sentence stating the defect as if it were there, so that an experiment can show it to be true or false, naming what was
  ensured and how it no longer holds.]])
