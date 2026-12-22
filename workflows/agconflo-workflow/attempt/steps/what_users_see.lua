local given, host = ...

return require('suspect').list(host, given, [[What does a user see of this change that is wrong, misleading or no longer
  true: a message, an exit status, a file, a document, an example, a need of the requirements graph? Each is one
  hypothesis: a sentence stating the defect as if it were there, so that an experiment can show it to be true or false,
  naming what is shown and what is true.]])
