wrap returns a line longer than the width it was given

`wrap("hello world", 10)` returns the single line `"hello world"`, which has 11 characters. Both
words fit a line of 10 on their own, so the result should be the two lines `"hello"` and
`"world"`. The same happens whenever two words together are exactly as long as the width.

Expected: no line is longer than the width, except a line holding one word that is itself longer
than the width.
