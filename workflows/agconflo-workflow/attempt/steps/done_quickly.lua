local given, host = ...

return require('suspect').list(host, given, [[Where does this change get past what was to be done in place of doing it,
  so that something still comes out wrong or will once the code is changed again? That is: the cause stands and only its
  sign is put away; the one case of the issue is named in the code so that it alone comes out right; a part of the
  project is copied where it could be used, so that one copy can be put right without the other; a check or a test that
  stood before is loosened or taken out. Look at the code and at the tests that stood before, and not at the new tests,
  which are asked about by themselves. What could be shorter, nicer or better named is none, and most changes have none.
  Each is one hypothesis: a sentence stating the defect as if it were there, so that an experiment can show it to be
  true or false, naming the place and an input or a later change for which it comes out wrong.]])
