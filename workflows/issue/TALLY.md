# Tally sheet

Every defect of this workflow that a round has found, fixed or not. `LEARNING.md` says how it is
used: a finding is entered whether or not it will be fixed, a defect seen again gets the round
added, and each round fixes the one worst open defect on the whole sheet.

Rounds so far: **F1**, the first whole run, on the fixture `rotate` (2026-12-12; a trial while
the workflow was built, not an issue of the project). It is the source of every entry below;
`ROUNDS.md` has its record.

| # | defect | seen in | state |
|---|---|---|---|
| 1 | **The review puts right what the change did not break.** A confirmed suspicion is treated as a defect of the change; nothing asks whether it was already so before it. Behaviour the task never mentioned gets changed, and the project's checks pass. | F1 | open, **first target** |
| 2 | Files a step wrote for an experiment end up in the commit: a step that writes an edit can also write in the clone, everything is staged, and the clean-up goes by a file name. | F1 | open |
| 3 | No test is shown to fail without the main change: a change is taken out by applying its patch backwards, which fails once a later edit touched the same lines, and the tests meant to catch the defect are never run on the unfixed code when they are written. | F1 | open |
| 4 | A verdict can contradict its own observation: one judgement decides, and nothing cross-checks it. | F1 (1 of 20 checks) | open |
| 5 | A fix that only edits a test is treated as code: it is given a test of its own and a revert proof, neither of which makes sense for it. | F1 | open |
| 6 | The plan's assumptions (good when true) are checked in one list with the review's suspicions (bad when true), and counted and handled alike. | F1 | open |
| 7 | Suspicions that say the same thing in other words are each checked. | F1 (5 of 20) | open |
| 8 | The review is not told what each new test is for, so a test that must pass with and without the change is reported as unable to detect the defect. | F1 | open |
| 9 | Some questions are too wide for one step: a review question over the whole change needed up to 21,974 tokens of thinking, and 18 such calls made 40 % of the run's output. The thinking was real work, not a loop (94 to 100 % of its sentences distinct), so the answer is a smaller question, not a limit on thinking. | F1 | open |
| 14 | The limit of 30 model calls for a step ends steps that are still working: four steps were ended by it, one after 32 minutes, and their work was lost. | F1 (4 steps) | open |
| 15 | The review's questions are not centred on what the change changed. Only one of its five asks what the change broke; "unusual inputs" and "what a user sees" invite weaknesses that were there before, and those became most of the suspicions. | F1 | open, belongs to 1 |
| 16 | A fix made in review is not reviewed itself: the list of suspicions is made once, before any fix, so nothing asks what a fix changed or broke. | F1 (three fixes changed behaviour, none was looked at again) | open, belongs to 1 |
| 10 | An edit with a sentence before or after the edit block is refused and, after three tries, fails its stage. | F1 (1 of 19 edits) | open |
| 11 | The commit message's count of suspicions counts the lines of a file that also holds other lines. | F1 | open |
| 12 | After a fix made in review, the documents that describe the behaviour are not looked at again. | F1 | open |
| 13 | The review is out of proportion to the change: twenty suspicions and close to three hours for two characters. | F1 | open |

## Why 1 is the first target

The others cost time or weaken the evidence. This one changes what the software does in ways
nobody asked for, under a commit subject that says something else, with every check passing. The
maintainer on 2026-12-12: "thats the single most problematic thing when using smaller LLM models
and should be very high, if not at the very top to be an improvement target".

What the review is for, in his words the same day: "there should be a quite large part of
hypothesis be dedicated to find regressions like that. That's the main thing it's for. New bugs
and regressions." So the fix of 1 has three parts, which 15 and 16 name with it:

- most of the review's questions ask what the change broke or newly got wrong, each as a
  difference between before and after;
- a confirmed suspicion is tried on the project as it was before the change, and only what is
  new with the change is put right; what was there before is reported as found on the way;
- every fix made in review is reviewed the same way, since a fix is a change and can regress.
