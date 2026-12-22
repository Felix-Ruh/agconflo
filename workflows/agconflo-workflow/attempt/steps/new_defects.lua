local given, host = ...

return require('suspect').list(host, given, [[Which cases and inputs does the new code itself handle wrongly? Think of
  what it does with nothing, with one and with many, with a failure halfway, with two things at once, with text that holds
  what it does not expect. Each is one hypothesis: a sentence stating the defect as if it were there, so that an
  experiment can show it to be true or false, naming the input and what goes wrong.]])
