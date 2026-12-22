local given, host = ...

return require('suspect').list(host, given, [[What worked before this change and could break because of it? Think of
  whoever calls, reads or depends on what was changed, of inputs the old code handled, and of what else shares its
  state. What the issue asks to be otherwise is meant to change and is none. Each is one hypothesis: a sentence stating
  the defect as if it were there, so that an experiment can show it to be true or false, naming what is done and what
  goes wrong.]])
