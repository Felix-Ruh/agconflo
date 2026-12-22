local given, host = ...

return require('suspect').list(host, given, [[What does this change make slower or larger where code runs often or on much
  data? Think of what runs for each item, each request, each start. Each is one hypothesis: a sentence stating the cost as
  if it were there, so that an experiment measuring before and after can show it to be true or false, naming what is run
  and on how much.]])
