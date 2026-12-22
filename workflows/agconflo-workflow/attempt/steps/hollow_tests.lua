local given, host = ...

return require('suspect').list(host, given, [[Which of the new or changed tests would pass with the change taken out, or
  passes or fails for another reason than the one it names? A test of what was always right may pass without the change:
  hold each to what it says it shows. Each is one hypothesis: a sentence stating the defect as if it were there, so that an
  experiment can show it to be true or false, naming the test.]])
