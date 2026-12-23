====================================
Evidence about development workflows
====================================

Measurements behind ``decisions/workflows``, taken while building the first
development workflow Agconflo runs on itself (``STKH_SELF_HOSTING``): one that
records stakeholder goals the maintainer has approved. It lives in
``workflows/record-goals``, where its README says how to run it.

Every run below reached a provider: OpenRouter, through a key the maintainer
allowed for testing, from a cloud development container. Each run was given a
brief asking for a past pull request's goals from that pull request's parent
commit, and its result was compared with what the pull request merged: #55,
two goals, from ``1f67ee4``, and #29, three goals in two files, from
``437f302``. The runs are numbered by the workflow's version. Versions 1 and 2
drafted the change in one or a few model calls, and their output is on the
branches ``bootstrap/routing-goal-v1`` and ``-v2``. Versions 3 to 7 were fitted
to #55, and versions 8 on serve any such brief. Each finding is of the day it
was taken, with the model named in it.

.. evd:: Offered no tools, a weak model wrote its tool calls out as its answer
   :id: EVD_WEAK_MODEL_WRITES_CALL_MARKUP
   :evd_kind: measurement
   :observed_on: 2026-09-26
   :observation: In version 3, deepseek-v4.1-flash answered 2 of 9 model calls with its own tool-call markup as text, both from steps offered no tools, and a step offered read_file and write_file called bash, which failed the run after 43 activations.

   The markup was the model's own format, ``<｜｜DSML｜｜ invoke
   name="bash">``, sent as the answer's text: the step that was to copy the
   brief's statements out answered with a call to ``shell``, and the step
   that was to answer seven decisions with a call to ``bash``. Both answers
   became outputs, and the steps after them worked from them. The step that
   inserted the drafts read five files, two at paths that do not exist, and
   then called ``bash``. A call to a tool not offered fails its activation
   (``DEC_MALFORMED_CALL_FAILS``), and the run ended there.

.. evd:: Without tools to call, the markup and the calls stopped
   :id: EVD_NO_TOOLS_NO_MARKUP
   :evd_kind: measurement
   :observed_on: 2026-09-27
   :observation: From version 4 to version 9, with at most one review step offered a tool and every prompt naming its tools or saying it had none, 406 model answers over 1489 activations held no tool-call markup and no run failed on a call.

   Counted over every answer each run's record holds. Version 4 moved the
   file work out of the model: a command step reads the file, the model
   names where each goal goes, a script splices, and a wired
   ``write_file`` step writes. From version 8 no model step is offered a
   tool at all. The request that offers tools was captured against a stub
   too: each tool went out as an OpenAI function with its description and a
   string schema per parameter, so the markup was not a malformed offer.

.. evd:: A judge outside the loop that owns what it faults cannot get it fixed
   :id: EVD_JUDGED_STEP_OUTSIDE_THE_LOOP
   :evd_kind: measurement
   :observed_on: 2026-09-27
   :observation: In version 6 the judge found defects in the file's introduction on all 3 passes while the step writing the introduction ran once before the loop, so each pass sent back only the drafts and reported the same defects as not fixed.

   The introduction step sat before the judge's loop with a validator of its
   own, and the judge routed back to the drafts alone. Version 7 moved it
   inside the loop, taking the judge's verdict as its feedback, and a stub run
   showed it running again beside the drafts on the second pass.

.. evd:: A judge weighs only what the review raised
   :id: EVD_JUDGE_WEIGHS_WHAT_WAS_RAISED
   :evd_kind: measurement
   :observed_on: 2026-09-27
   :observation: Version 7 was accepted on its first pass, its judge finding none of 7 findings a defect, while its change denied a relation #55 draws and cited none of the three decisions its brief named, which no step had raised.

   Its judge was then ``deepseek/deepseek-v4-pro-0813``, a stronger model than
   the steps it judged, which was later withdrawn. The change read "Neither
   needs the other: a workflow can route without repeating any part", where
   #55 says the repetition goal leans on routing, and "can hold alongside
   ``STKH_ONE_OUTPUT`` without either needing the other", where #55 says
   one output is what makes the deciding node's output its decision. The
   review then was one step writing 8 to 12 hypotheses and one verifying them.

.. evd:: Without a rule for claims and relations, a weak judge upheld nothing
   :id: EVD_JUDGE_WITHOUT_A_RULE_TO_QUOTE
   :evd_kind: measurement
   :observed_on: 2026-09-27
   :observation: In version 8 the flash judge, asked to quote the rule each finding breaks or answer NONE, upheld 0 of 43 findings over 5 goals, and for 18 of the 36 unsupported-claim and wrong-relation findings it found no rule to quote.

   The form said a finding whose rule is NONE is not a defect, and no
   sentence of the requirement rules in ``AGENTS.md`` or the README forbids
   a claim no need supports or a need described wrongly. For the other 18 of
   those findings it quoted a rule and answered no. The 7 other findings were
   closing words, where it quoted the right rule and still passed "every
   possible route must be settled when the workflow is written".

.. evd:: With a policy sentence per kind of finding, the weak judge sent goals back
   :id: EVD_JUDGE_WITH_A_POLICY
   :evd_kind: measurement
   :observed_on: 2026-09-27
   :observation: In version 9, given one policy sentence to quote per kind of finding, the flash judge upheld 21 of 44 findings, among them a need described wrongly and a missing point of the maintainer's note, and sent 4 of 5 goals back at least once.

   The wrong relation it upheld: the draft made ``STKH_MACHINE_AUTHORING``
   the one surface for an interface, where that need says an agent creates
   and modifies workflows through tool calls. The missing point was "The
   interface widens STKH_MACHINE_AUTHORING", found by a step that checks each
   sentence of the note against the draft; the next pass put it back.

.. evd:: A policy banning closing words outright stopped goals at the pass limit
   :id: EVD_CLOSING_WORDS_BANNED_OUTRIGHT
   :evd_kind: measurement
   :observed_on: 2026-09-27
   :observation: In version 9 a policy forbidding only, each, every, exactly and no other made the flash judge uphold phrases such as each time; all 3 goals stopped at the pass limit had such findings open, one nothing else.

   ``AGENTS.md`` allows those words where the parent closes the world too;
   what it forbids is a claim that declares a set of mechanisms complete.
   The judge upheld "a private shape each time" and "how many calls each
   operation takes", neither of which declares any set complete. The run on
   #29 took 53 minutes and 256 activations; the two goals stopped there also
   kept wrong relations open.

.. evd:: The record-goals workflow chose the merged file for every goal of two pull requests
   :id: EVD_RECORD_GOALS_ON_TWO_PULL_REQUESTS
   :evd_kind: measurement
   :observed_on: 2026-09-27
   :observation: Run unchanged on #55 and #29 from their parent commits, versions 8 and 9 put each of the 5 goals in the file its merged pull request chose, and each change passed ubc check and ubc format at its parent.

   #29 split its goals over ``authoring.rst`` and ``execution.rst``, and the
   workflow chose the same split, choosing a file per goal inside its loop.
   Both versions reached the approval step on both pull requests, and their
   final step found every statement recorded as given, nothing changed
   outside ``docs/stakeholder`` and every need the brief named cited.

.. evd:: Chosen from the definition alone, the stakeholder matched once in five
   :id: EVD_STAKEHOLDER_FROM_THE_DEFINITION
   :evd_kind: measurement
   :observed_on: 2026-09-27
   :observation: Choosing each goal's stakeholder from the definition in ubproject.toml, the flash model matched the merged pull requests for 1 of 5 goals in version 8, and following an existing goal as precedent, for 3 of 5 in version 9.

   In version 8 it chose ``agent`` for every goal, reasoning that the node
   involved is a model. The definition reads "someone running workflows, an
   LLM operating or authoring them, or someone working on Agconflo itself",
   and a goal about what a model may do reads as the second. The
   maintainer chose ``user`` for four of the five; #29's commit says its goals
   were "worded with the stakeholder".

.. evd:: Given in the brief, every stakeholder was recorded as the maintainer chose
   :id: EVD_STAKEHOLDER_FROM_THE_BRIEF
   :evd_kind: measurement
   :observed_on: 2026-09-27
   :observation: In version 10, with each goal's stakeholder given in the brief, all 5 goals of #55 and #29 were recorded with the stakeholder their merged pull request has, and the final step checked each.

   The brief carries it beside the statement, ``(stakeholder: user)``, as the
   maintainer approves both together. The naming step still names a precedent,
   and its check holds the stakeholder to the one given.

.. evd:: Asked which set a closing word closes, the judge let most of them stand
   :id: EVD_CLOSING_WORD_NAMES_ITS_SET
   :evd_kind: measurement
   :observed_on: 2026-09-27
   :observation: In version 10 the judge's form asked which set each closing word declares complete; for 15 of 19 closing-word findings it named none and they were not counted, and both goals of #55 were accepted on their first pass in 9 minutes.

   Version 9 had stopped #55's second goal at the pass limit on the word
   *each* alone (``EVD_CLOSING_WORDS_BANNED_OUTRIGHT``). The policy sentence
   is now the rule as ``AGENTS.md`` gives it: closing words are allowed
   where the parent closes the world too.

.. evd:: A need the brief names can go uncited by every goal
   :id: EVD_BRIEF_NEED_LEFT_UNCITED
   :evd_kind: measurement
   :observed_on: 2026-09-27
   :observation: Version 10 on #29 ended not ready: no body cited EVD_WORK_INSIDE_AN_ACTIVATION_REPEATS, which the brief names, and two goals stopped at the pass limit with a sentence of the maintainer's note contradicted or missing.

   The yield goal's neighbours step chose four needs and not that one,
   although it was told to take first any need the brief names that concerns
   the goal. The note step then found the note's reason for the yield
   missing on each pass, and the drafts did not put it back within three. The
   final step caught the uncited need, as it is there to. Choosing which of
   the brief's needs concern a goal is one more question for a step of its
   own.

.. evd:: Rewritten to share a module, the scripts ran as the generated ones did
   :id: EVD_SCRIPTS_REWRITTEN_ALIKE
   :evd_kind: measurement
   :observed_on: 2026-10-07
   :observation: From 1f67ee4 on #55's brief, against a stub model answering from the prompt alone, the hand-written scripts sent the generated ones' 115 prompts byte for byte and left the same record, 2,158,208 bytes over 199 activations.

   Both runs were on the engine at ``cf97326``, with the same images and a
   fresh clone each. The stub chose a stakeholder file and the first goal in
   it to follow, wrote a directive ``ubc`` refuses, and answered everything
   else ``NONE``, so most checks failed and asked again, and every pass
   failed ``ubc``. The judge sent each goal back twice, went on to the second
   goal, and then on to the final steps; both runs stopped at ``approval``,
   exit 3, in 42 and 41 seconds, with the same change staged.

   It does not reach the judge's model, which is asked only of findings once
   ``ubc`` passes, and it says nothing of a real model's answers, which a
   stub cannot stand in for.

.. evd:: With a router passing the judge's state on, the run went as before
   :id: EVD_JUDGE_STATE_PASSED_ON_ALIKE
   :evd_kind: measurement
   :observed_on: 2026-10-07
   :observation: With the judge a step and a router after it passing its output on, the run of EVD_SCRIPTS_REWRITTEN_ALIKE on the engine at a3f676d sent the same 115 prompts, took the same routes and stopped at approval with the same step and change.

   The same clone, brief, stub and images as ``EVD_SCRIPTS_REWRITTEN_ALIKE``.
   It spent 205 activations where that spent 199: the router's six. What
   ``approval`` was given, the judge's last verdict among it, printed byte
   for byte as before, and ``agconflo check`` refused the judge as a router
   with an output on this engine, at its declared output.

   On #29's brief, three goals, from ``437f302``, the generated scripts on
   ``cf97326`` and these on ``a3f676d`` sent the same 169 prompts byte for
   byte, went back eight times and on once, and stopped at ``approval`` with
   the same step and the same change; 286 activations, and 295 with the
   router's nine.

.. evd:: Rewritten, the workflow recorded both pull requests' goals on the weak model
   :id: EVD_REWRITE_ON_THE_WEAK_MODEL
   :evd_kind: measurement
   :observed_on: 2026-10-08
   :observation: On deepseek-v4.1-flash, the hand-written workflow recorded all 5 goals of #55 and #29 with the statement, stakeholder and file their merged pull requests have, its final check passed both, and each kept one goal at the pass limit.

   Run with ``prepare.sh`` and ``run.sh`` as the README says, on the engine
   and scripts at ``de25d76``, each brief from its parent commit, every role
   played by ``deepseek/deepseek-v4.1-flash`` through OpenRouter with a key
   the maintainer allowed for these runs. Both stopped at ``approval``,
   exit 3.

   #55, from ``1f67ee4``: 28 minutes and 175 activations. Goal 1 was sent
   back twice and went on after pass 3 with one closing word upheld, "every
   branch that follows"; goal 2 was accepted on pass 2. Version 10 had
   accepted both on their first pass in 9 minutes.

   #29, from ``437f302``: 47 minutes and 235 activations. Goals 1 and 2 were
   accepted on pass 2, goal 3 went on after pass 3 with 1 of 9 findings
   upheld, and the final check found every need the brief names cited,
   where version 10 left one uncited (``EVD_BRIEF_NEED_LEFT_UNCITED``).

   The prompts are the generated scripts' byte for byte
   (``EVD_SCRIPTS_REWRITTEN_ALIKE``), so where these runs differ from
   version 10's they differ as one run of the model differs from the next.
   One run of each brief says nothing of which outcome is the usual one.

.. evd:: With `counted` in `crates/agconflo-runner/src/runner.rs` altered in its one place (~twenty lines) to price the top record together with every record found...
   :id: EVD_ISSUE_41_1
   :evd_kind: measurement
   :observed_on: 2026-12-22
   :observation: Before the change the probe failed with the interrupted-then-resumed run ending `Completed(... "M+b")` under `spend = 2` after `requests sent under spend = 2: 1`, while the printout showed `top tokens_in: Ok([])`, `invoked tokens_in:...

   What the run on issue 41 wrote down of it::

     Before the change the probe failed with the interrupted-then-resumed run ending `Completed(... "M+b")` under `spend = 2` after `requests sent under spend = 2: 1`, while the printout showed `top tokens_in: Ok([])`, `invoked tokens_in: Ok([("helping", Some(Tokens { input: 1, output: 1 }))])` and `invoked spent_in: Ok(2)` for the record at `spent.toml.invoked/2-second.toml`; after `counted_tree` was substituted at both call sites (lines 578, 677) the same probe passed, ending `NodeFailed { instance: "third", failure: SpendLimit }` with `requests sent under spend = 2: 0` and `Completed(...)` with `requests sent under spend = 3: 1`, and the five later filters returned exit 0 with `spend` giving "5 passed" and `unknown_recorded_model_refused`, `priced_run_not_counted`, `resumes_inside_invoked` and `invoked_record_beside` each "1 passed".

     The claim: With `counted` in `crates/agconflo-runner/src/runner.rs` altered in its one place (~twenty lines) to price the top record together with every record found under `<record>.invoked/` at any depth, refusing any model the mapping does not define, a run interrupted after its invoked workflow's single priced call costing 2 — that record sitting on disk in the top record's `.invoked/` folder — resumed under `spend = 2` ends in SpendLimit with no request sent, and the same shape resumed under `spend = 3` completes, showing the walked tree sums to exactly the 2 the live run spent, neither the 0 of today's gap nor a doubled figure.

     The command, run on a copy of the project:

     set -u
     export CARGO_TERM_COLOR=never
     PROBE=crates/agconflo-runner/src/runner.rs

     cat >> $PROBE <<'PROBE_EOF'

     #[cfg(test)]
     #[test]
     fn probe_invoked_spend_counted_on_resume() {
         let scratch = Scratch::new("probe_invoked_spend_counted");
         stage(&scratch, "stage", &["ask"], 20, &[], "");
         invoking(&scratch, 20, "");
         scratch.write(
             "flow.toml",
             "name = \"invoking\"\noutput = \"third\"\n\n[instances.first]\nnode_type = \"begin\"\n\n[instances.second]\nnode_type = \"staged\"\nbindings = { first = \"first\" }\n\n[instances.third]\nnode_type = \"ask\"\nbindings = { before = \"second\" }\n",
         );
         let manifest = scratch.path("manifest.toml");
         let mapping = |file: &str, endpoint: &str, spend: u32| {
             scratch.write(
                 file,
                 format!(
                     "spend = {spend}\n\n[models]\nhelping = {{ model = \"openai::helper\", endpoint = \"{endpoint}\", price = {{ input = 1000000, output = 1000000 }} }}\n[roles]\nhelping = [\"helping\"]\n"
                 ),
             )
         };
         let interrupt = |record: &std::path::Path| {
             let once = Stub::answering_then_holding("M", 1);
             let sources = Sources {
                 manifest: &manifest,
                 models: Some(&mapping("start.toml", &once.base, 100)),
                 grants: None,
             };
             let arguments = brief("x");
             runtime().block_on(async {
                 tokio::select! {
                     stopped = start(sources, record, &arguments) => panic!("expected the run held, got {stopped:?}"),
                     () = async {
                         while once.requests().len() < 2 {
                             tokio::time::sleep(std::time::Duration::from_millis(5)).await;
                         }
                     } => {}
                 }
             });
         };
         let answering = Stub::answering("M");
         let resumed = |record: &std::path::Path, file: &str, spend: u32| {
             let sources = Sources {
                 manifest: &manifest,
                 models: Some(&mapping(file, &answering.base, spend)),
                 grants: None,
             };
             format!("{:?}", runtime().block_on(resume(sources, record)))
         };

         let spent = scratch.path("spent.toml");
         interrupt(&spent);
         let top = std::fs::read_to_string(&spent).expect("the top record");
         let mut inner: Option<std::path::PathBuf> = None;
         for entry in std::fs::read_dir(scratch.path("spent.toml.invoked")).expect("the invoked folder").flatten() {
             if entry.path().extension().is_some_and(|extension| extension == "toml") {
                 inner = Some(entry.path());
             }
         }
         let inner = inner.expect("the invoked run's record");
         let inner_text = std::fs::read_to_string(&inner).expect("the invoked record");
         println!("invoked record: {}", inner.display());
         println!("top tokens_in: {:?}", tokens_in(&top));
         println!("invoked tokens_in: {:?}", tokens_in(&inner_text));
         println!("invoked spent_in: {:?}", spent_in(&inner_text));
         let stopped = resumed(&spent, "resume2.toml", 2);
         println!("resume under spend = 2 ended: {stopped}");
         println!("requests sent under spend = 2: {}", answering.requests().len());
         assert!(stopped.contains("SpendLimit"), "the run interrupted after an invoked call costing 2, resumed under a limit of 2, must end in SpendLimit, got {stopped}");
         assert_eq!(answering.requests().len(), 0, "no request sent under a limit of 2");

         let room = scratch.path("room.toml");
         interrupt(&room);
         let stopped = resumed(&room, "resume3.toml", 3);
         println!("resume under spend = 3 ended: {stopped}");
         println!("requests sent under spend = 3: {}", answering.requests().len());
         assert!(stopped.contains("Completed"), "the same shape resumed under a limit of 3 must complete, got {stopped}");
         assert_eq!(answering.requests().len(), 1, "the run's own call sent under a limit of 3");
     }
     PROBE_EOF
     echo "=== probe test appended ==="

     echo "=== BEFORE the counted change ==="
     cargo test -p agconflo-runner --lib probe_invoked_spend_counted_on_resume -- --nocapture > probe_before.out 2>&1
     echo "exit: $?"
     tail -n 40 probe_before.out

     cat > probe_counted_tree.rs <<'TREE_EOF'

     /// The run's spending counted as what the record `record` holds and what every record of the runs it invoked, kept at any depth under `path`'s `.invoked` folder, holds at the prices of `models`, or the refusal of a record naming a model `models` does not define. A record that cannot be read adds nothing.
     fn counted_tree(models: &ModelMap, path: &Path, record: &str) -> Result<(), Refusal> {
         counted(models, record)?;
         let mut pending = vec![invoked_folder(path)];
         while let Some(at) = pending.pop() {
             let Ok(entries) = std::fs::read_dir(&at) else {
                 continue;
             };
             for entry in entries.flatten() {
                 let at = entry.path();
                 if at.is_dir() {
                     pending.push(at);
                 } else if at.extension().is_some_and(|extension| extension == "toml") {
                     let held = std::fs::read_to_string(&at).unwrap_or_default();
                     let roster = models.roster();
                     for (model, tokens) in tokens_in(&held).unwrap_or_default() {
                         if !roster.defines(&model) {
                             return Err(Refusal::UnknownModel { model });
                         }
                         if let (Some(price), Some(tokens)) = (roster.price(&model), tokens) {
                             roster.spend(price.of(tokens));
                         }
                     }
                 }
             }
         }
         Ok(())
     }
     TREE_EOF

     cat > probe_apply.pl <<'PL_EOF'
     use strict; use warnings;
     my $path = "crates/agconflo-runner/src/runner.rs";
     open(my $in, "<", $path) or die $!;
     local $/; my $s = <$in>; close $in;
     my $ca = "    counted(&models, &text)?;\n";
     my $cb = "    counted_tree(&models, record, &text)?;\n";
     my $cc = "    counted(&models, &held)?;\n";
     my $cd = "    counted_tree(&models, record, &held)?;\n";
     my $na = () = $s =~ /\Q$ca\E/g;
     my $nc = () = $s =~ /\Q$cc\E/g;
     die "call sites found: $na $nc" unless $na == 1 && $nc == 1;
     $s =~ s/\Q$ca\E/$cb/;
     $s =~ s/\Q$cc\E/$cd/;
     my $anchor = "    roster.spend(spent);\n    Ok(())\n}\n";
     my $nanchor = () = $s =~ /\Q$anchor\E/g;
     die "anchor found $nanchor" unless $nanchor == 1;
     open(my $addf, "<", "probe_counted_tree.rs") or die $!;
     my $add = <$addf>; close $addf;
     $s =~ s/\Q$anchor\E/$anchor$add/;
     open(my $out, ">", $path) or die $!;
     print $out $s; close $out;
     print "change applied\n";
     PL_EOF

     perl probe_apply.pl
     echo "=== counted_tree now stands at: ==="
     grep -n "counted_tree(&models" $PROBE
     grep -n "fn counted_tree" $PROBE

     echo "=== AFTER the counted change ==="
     cargo test -p agconflo-runner --lib probe_invoked_spend_counted_on_resume -- --nocapture > probe_after.out 2>&1
     echo "exit: $?"
     tail -n 40 probe_after.out

     echo "=== existing spend-related tests after the change ==="
     for f in spend unknown_recorded_model_refused priced_run_not_counted resumes_inside_invoked invoked_record_beside; do
       echo "--- filter: $f ---"
       cargo test -p agconflo-runner --lib $f > probe_filter.out 2>&1
       echo "exit: $?"
       grep -E "^test |test result" probe_filter.out
     done

     Expected before it ran: If true: the perl step prints "change applied", BEFORE exits non-zero with the spend=2 resume completing (requests sent >0) since counted ignores .invoked/, and AFTER exits 0 with the test passing — spend=2 ends SpendLimit with 0 requests, spend=3 ends Completed with 1 request, the tree summing to 2 — and each of the five filters exits 0 with passes; if false: BEFORE already passes (no gap), or AFTER still fails (tree sums 0, doubled so spend=3 hits SpendLimit, or a model refusal), or perl dies on "call sites found"/"anchor found" so no edit lands and AFTER repeats BEFORE, proving nothing.

     What it showed of the claim: true

.. evd:: On a copy of the project, change the one place `RecordKeeper::keep` (crates/agconflo-runner/src/keeper.rs:136, at most ~20 lines) so that before writing...
   :id: EVD_ISSUE_41_2
   :evd_kind: measurement
   :observed_on: 2026-12-22
   :observation: Before the fold the top record's `tokens_in` was `Ok([])` and `resume` under `spend = 2` sent 1 request and ended `Ok(Stopped {... Completed(Context { id: ContextId(4), ... text: "M+b" })})`, while after the fold the record did hold...

   What the run on issue 41 wrote down of it::

     Before the fold the top record's `tokens_in` was `Ok([])` and `resume` under `spend = 2` sent 1 request and ended `Ok(Stopped {... Completed(Context { id: ContextId(4), ... text: "M+b" })})`, while after the fold the record did hold `[[event]] instance = "folded" exchange = { model = "helping", tokens = ["1", "1"] }` but its `tokens_in` came back `Err(RecordFault { line: 38, column: 12, kind: MissingKey { key: ["event", "3", "exchange", "window"] } })` and `resume` sent 0 requests and ended `Err(Run(Resume(Unreadable(RecordFault { ... MissingKey { key: ["event", "3", "exchange", "window"] } }))))` under both `spend = 2` and `spend = 3`.

     The claim: On a copy of the project, change the one place `RecordKeeper::keep` (crates/agconflo-runner/src/keeper.rs:136, at most ~20 lines) so that before writing each record it reads the records under that record's `.invoked/` folder and folds each invoked record's exchange `model` and `tokens` into the record text being written as additional exchange entries, then run one input — the existing priced-invocation fixture of `item_failures_of_invocations` (runner.rs:7262–7287: `spend = 2`, a million for a million, one request costing 2 made inside an invoked run) taken to a stopped top record and resumed — with the claim that the resumed run refuses its next priced call at the spending limit without sending a request, because the folded top record's `tokens_in` now names the invoked call and `counted` charges it; false, sinking the alternative, if the resumed run completes as today's repro shows, or is refused as an unreadable or diverged record instead, since the fold would have left the invoked spend uncounted or its folded text unreadable.

     The command, run on a copy of the project:

     set -u
     export CARGO_TERM_COLOR=never
     PROBE=crates/agconflo-runner/src/runner.rs
     KEEPER=crates/agconflo-runner/src/keeper.rs

     KEYUNSET=""
     for k in $(env | sed -n 's/^\([A-Za-z_][A-Za-z0-9_]*API_KEY[A-Za-z0-9_]*\)=.*/\1/p'); do KEYUNSET="$KEYUNSET -u $k"; done
     echo "provider keys unset for the runs:$KEYUNSET"

     cat >> $PROBE <<'PROBE_EOF'

     #[cfg(test)]
     #[test]
     fn probe_folded_record_resumed() {
         let scratch = Scratch::new("probe_folded_record_resumed");
         stage(&scratch, "stage", &["ask"], 20, &[], "");
         invoking(&scratch, 20, "");
         scratch.write(
             "flow.toml",
             "name = \"invoking\"\noutput = \"third\"\n\n[instances.first]\nnode_type = \"begin\"\n\n[instances.second]\nnode_type = \"staged\"\nbindings = { first = \"first\" }\n\n[instances.third]\nnode_type = \"ask\"\nbindings = { before = \"second\" }\n",
         );
         let manifest = scratch.path("manifest.toml");
         let mapping = |file: &str, endpoint: &str, spend: u32| {
             scratch.write(
                 file,
                 format!(
                     "spend = {spend}\n\n[models]\nhelping = {{ model = \"openai::helper\", endpoint = \"{endpoint}\", price = {{ input = 1000000, output = 1000000 }} }}\n[roles]\nhelping = [\"helping\"]\n"
                 ),
             )
         };
         let interrupt = |record: &std::path::Path| {
             let once = Stub::answering_then_holding("M", 1);
             let models = mapping("start.toml", &once.base, 100);
             let sources = Sources {
                 manifest: &manifest,
                 models: Some(&models),
                 grants: None,
             };
             let arguments = brief("x");
             runtime().block_on(async {
                 tokio::select! {
                     stopped = start(sources, record, &arguments) => println!("start came out before the call was held: {stopped:?}"),
                     () = async {
                         while once.requests().len() < 2 {
                             tokio::time::sleep(std::time::Duration::from_millis(5)).await;
                         }
                     } => {}
                 }
             });
         };
         let resumed = |record: &std::path::Path, file: &str, spend: u32| {
             let answering = Stub::answering("M");
             let models = mapping(file, &answering.base, spend);
             let sources = Sources {
                 manifest: &manifest,
                 models: Some(&models),
                 grants: None,
             };
             let out = format!("{:?}", runtime().block_on(resume(sources, record)));
             println!("requests sent under spend = {spend}: {}", answering.requests().len());
             out
         };

         let spent = scratch.path("spent.toml");
         interrupt(&spent);
         let top = std::fs::read_to_string(&spent).expect("the top record");
         let lines: Vec<&str> = top.lines().collect();
         println!("top record holds the fold: {}", top.contains("instance = \"folded\""));
         println!("top record's last lines:\n{}", lines[lines.len().saturating_sub(8)..].join("\n"));
         println!("top tokens_in: {:?}", tokens_in(&top));
         match std::fs::read_dir(scratch.path("spent.toml.invoked")) {
             Ok(entries) => {
                 for entry in entries.flatten() {
                     let path = entry.path();
                     if path.extension().is_some_and(|extension| extension == "toml") {
                         let held = std::fs::read_to_string(&path).unwrap_or_default();
                         println!(
                             "invoked record {}: tokens_in {:?} spent_in {:?}",
                             path.display(),
                             tokens_in(&held),
                             spent_in(&held)
                         );
                     }
                 }
             }
             Err(error) => println!("no invoked folder: {error}"),
         }
         println!("resume under spend = 2 ended: {}", resumed(&spent, "resume2.toml", 2));

         let room = scratch.path("room.toml");
         interrupt(&room);
         println!("resume under spend = 3 ended: {}", resumed(&room, "resume3.toml", 3));
     }
     PROBE_EOF
     echo "=== probe test appended ==="

     echo "=== BEFORE the keeper fold: the priced invocation taken to a stopped top record and resumed, as the project stands ==="
     env $KEYUNSET cargo test -p agconflo-runner --lib probe_folded_record_resumed -- --nocapture > probe_before.out 2>&1
     echo "exit: $?"
     grep -vE 'Compiling|Finished|Running unittests' probe_before.out | tail -n 50

     cat > probe_fold_apply.pl <<'PL_EOF'
     use strict; use warnings;
     my $path = "crates/agconflo-runner/src/keeper.rs";
     open(my $in, "<", $path) or die $!;
     local $/; my $s = <$in>; close $in;
     my $anchor = "        self.handed += 1;\n        let beside = beside(&self.record, \".new\");\n";
     my $n = () = $s =~ /\Q$anchor\E/g;
     die "anchor found $n times" unless $n == 1;
     my $fold = <<'FOLD';
             self.handed += 1;
             // @The invoked runs' recorded exchanges folded into the record before it is written,PROBE_FOLD_INVOKED_SPEND,impl,[CREQ_RUNNER_COUNTS_RECORDED_SPEND]
             let mut record = record.to_owned();
             let mut pending = vec![beside(&self.record, ".invoked")];
             while let Some(folder) = pending.pop() {
                 let Ok(entries) = std::fs::read_dir(&folder) else {
                     continue;
                 };
                 for entry in entries.flatten() {
                     let path = entry.path();
                     if path.is_dir() {
                         pending.push(path);
                     } else if path.extension().is_some_and(|extension| extension == "toml") {
                         let held = std::fs::read_to_string(&path).unwrap_or_default();
                         for (model, tokens) in agconflo_core::tokens_in(&held).unwrap_or_default() {
                             let pair = tokens.map_or(String::new(), |tokens| {
                                 format!(", tokens = [\"{}\", \"{}\"]", tokens.input, tokens.output)
                             });
                             record.push_str(&format!(
                                 "\n[[event]]\ninstance = \"folded\"\nexchange = {{ model = \"{model}\"{pair} }}\n"
                             ));
                         }
                     }
                 }
             }
             let beside = beside(&self.record, ".new");
     FOLD
     $s =~ s/\Q$anchor\E/$fold/;
     open(my $out, ">", $path) or die $!;
     print $out $s; close $out;
     print "fold applied to keeper::keep\n";
     PL_EOF
     perl probe_fold_apply.pl
     echo "=== RecordKeeper::keep after the fold ==="
     sed -n '132,175p' $KEEPER

     echo "=== AFTER the keeper fold: the same input, the stopped top record written by the folded keeper, resumed ==="
     env $KEYUNSET cargo test -p agconflo-runner --lib probe_folded_record_resumed -- --nocapture > probe_after.out 2>&1
     echo "exit: $?"
     grep -vE 'Compiling|Finished|Running unittests' probe_after.out | tail -n 60

     Expected before it ran: If the claim holds, the AFTER output will show the folded keeper's top record carrying the `instance = "folded"` `[[event]]` exchange lines and a `tokens_in` that now names the invoked run's priced call, so the resumed run prints `requests sent under spend = 2: 0` and ends in a refusal at the spending limit (no request sent) while the spend = 3 control sends its request and completes; if it is false, that same AFTER output will instead show either a non-zero request count and a resumed run that completes under spend = 2 exactly as the BEFORE run does (the fold leaving the invoked spend uncounted or its appended text ignored), or a resumed run refused with a complaint that the record is unreadable or diverged (schema/consistency rejection of the folded `[[event]]` blocks), the `tokens_in`/fold lines still printed for the BEFORE run either way.

     What it showed of the claim: false

.. evd:: On a copy of the project, altering only `counted` (crates/agconflo-runner/src/runner.rs, with its two call sites) to read the top record and every `.toml`...
   :id: EVD_ISSUE_41_3
   :evd_kind: measurement
   :observed_on: 2026-12-22
   :observation: Running the probe against the unchanged `counted` gave `PROBE resume: Ok(Stopped {...})` and `PROBE answer: Ok(Stopped {...})` with `PROBE files identical after resume: no; changed: /tmp/...-736/run.toml`, whereas after the change the...

   What the run on issue 41 wrote down of it::

     Running the probe against the unchanged `counted` gave `PROBE resume: Ok(Stopped {...})` and `PROBE answer: Ok(Stopped {...})` with `PROBE files identical after resume: no; changed: /tmp/...-736/run.toml`, whereas after the change the same run -- with the stimulus line `PROBE names: top [("helping", Some(Tokens { input: 1, output: 1 }))], invoked [("dear", Some(Tokens { input: 1, output: 1 }))]` and the probe test itself `test result: ok. 1 passed` -- printed `PROBE resume: Err(UnknownModel { model: "dear" })`, `PROBE answer: Err(UnknownModel { model: "dear" })`, `PROBE requests: before 2, after resume 2, after answer 2`, `PROBE files identical after resume: yes` and `PROBE files identical after answer: yes`, and the loop reported `recorded_spend_counted`, `unknown_recorded_model_refused`, `resumed_run_counts_its_spend` and `answered_run_counts_its_spend` all as still passing.

     The claim: On a copy of the project, altering only `counted` (crates/agconflo-runner/src/runner.rs, with its two call sites) to read the top record and every `.toml` under `<record>.invoked/` at any depth, refusing any model any of them names that the mapping does not define before charging any spend, then answering or resuming a run whose top record names a model the mapping defines but whose invoked record names `model = "dear"` that it does not, comes out `Refusal::UnknownModel { model: "dear" }` — no request sent and every record file byte for byte as it was — and the place's own tests (`recorded_spend_counted`, `unknown_recorded_model_refused`, `resumed_run_counts_its_spend`, `answered_run_counts_its_spend`) still pass.

     The command, run on a copy of the project:

     cd /work/project
     R=crates/agconflo-runner/src/runner.rs
     T=runner::probe_unknown_model_in_invoked_record

     echo "== appending the probe test to $R: a run that invokes a priced workflow, its invoked record renamed to model = \"dear\", then resumed and answered =="
     cat >> "$R" <<'PROBE_EOF'

     #[cfg(test)]
     #[test]
     fn probe_unknown_model_in_invoked_record() {
         fn tomls_under(folder: &std::path::Path, found: &mut Vec<std::path::PathBuf>) {
             if let Ok(entries) = std::fs::read_dir(folder) {
                 let mut paths: Vec<std::path::PathBuf> =
                     entries.flatten().map(|entry| entry.path()).collect();
                 paths.sort();
                 for path in paths {
                     if path.is_dir() {
                         tomls_under(&path, found);
                     } else if path.extension().is_some_and(|ext| ext == "toml") {
                         found.push(path);
                     }
                 }
             }
         }
         let scratch = Scratch::new("probe_unknown_model_in_invoked_record");
         stage(&scratch, "stage", &["ask", "add"], 20, &[], "");
         scratch.write("types.toml", format!("{TYPES}{STAGED}"));
         for (file, text) in SCRIPTS {
             scratch.write(file, text);
         }
         scratch.write(
             "flow.toml",
             "name = \"invoking\"\noutput = \"fourth\"\n\n[instances.first]\nnode_type = \"begin\"\n\n[instances.second]\nnode_type = \"staged\"\nbindings = { first = \"first\" }\n\n[instances.third]\nnode_type = \"ask\"\nbindings = { before = \"second\" }\n\n[instances.fourth]\nnode_type = \"review\"\nbindings = { before = \"third\" }\n",
         );
         let manifest = scratch.write(
             "manifest.toml",
             format!(
                 "workflow = \"flow.toml\"\ntypes = [\"types.toml\"]\nbudget = 30\npersons = [\"review\"]\n\n{SCRIPTS_TABLE}\n[workflows]\nstaged = \"stage/manifest.toml\"\n"
             ),
         );
         let answering = Stub::answering("M");
         let mapping = scratch.write(
             "models.toml",
             format!(
                 "spend = 100\n\n[models]\nhelping = {{ model = \"openai::helper\", endpoint = \"{}\", price = {{ input = 1000000, output = 1000000 }} }}\n[roles]\nhelping = [\"helping\"]\n",
                 answering.base
             ),
         );
         let record = scratch.path("run.toml");
         let sources = Sources {
             manifest: &manifest,
             models: Some(&mapping),
             grants: None,
         };
         let step = awaiting(runtime().block_on(start(sources, &record, &brief("x"))));
         assert_eq!(step.instance(), "fourth", "the run awaits the person at fourth");
         let mut invoked: Vec<std::path::PathBuf> = Vec::new();
         tomls_under(&invoked_folder(&record), &mut invoked);
         assert_eq!(invoked.len(), 1, "the invoked run's record kept beside");
         let invoked = invoked.remove(0);
         let inner = std::fs::read_to_string(&invoked).expect("the invoked record");
         assert!(inner.contains("model = \"helping\""), "the invoked record names the model that answered");
         let dear = inner.replace("model = \"helping\"", "model = \"dear\"");
         assert_ne!(dear, inner, "the invoked record's model renamed");
         std::fs::write(&invoked, dear).expect("the invoked record written");
         let top = std::fs::read_to_string(&record).expect("the top record");
         let inner_after = std::fs::read_to_string(&invoked).expect("the invoked record");
         println!(
             "PROBE names: top {:?}, invoked {:?}",
             tokens_in(&top).expect("the top record reads"),
             tokens_in(&inner_after).expect("the invoked record reads")
         );
         let mut files = vec![record.clone()];
         tomls_under(&invoked_folder(&record), &mut files);
         let read_all = |paths: &Vec<std::path::PathBuf>| -> Vec<(String, Vec<u8>)> {
             paths
                 .iter()
                 .map(|path| (path.display().to_string(), std::fs::read(path).expect("a record read")))
                 .collect()
         };
         let before = read_all(&files);
         let requests_before = answering.requests().len();
         let resumed = runtime().block_on(resume(sources, &record));
         let requests_after_resume = answering.requests().len();
         let answered = runtime().block_on(answer(sources, &record, "fourth", Some("fine"), None));
         let requests_after_answer = answering.requests().len();
         let after_resume = read_all(&files);
         let after_answer = read_all(&files);
         println!("PROBE resume: {resumed:?}");
         println!("PROBE answer: {answered:?}");
         println!(
             "PROBE requests: before {requests_before}, after resume {requests_after_resume}, after answer {requests_after_answer}"
         );
         for (then, stage) in [(&after_resume, "resume"), (&after_answer, "answer")] {
             let changed: Vec<&str> = before
                 .iter()
                 .zip(then)
                 .filter(|((_, was), (_, is))| was != is)
                 .map(|((name, _), _)| name.as_str())
                 .collect();
             println!(
                 "PROBE files identical after {stage}: {}",
                 if changed.is_empty() { "yes".to_owned() } else { format!("no; changed: {}", changed.join(", ")) }
             );
         }
     }
     PROBE_EOF

     echo
     echo "== BEFORE the change =="
     CARGO_TARGET_DIR=/work/cache/target cargo test -p agconflo-runner --lib --offline -- --exact --nocapture "$T" > /tmp/probe_before.txt 2>&1
     grep -E '^PROBE|^test result|^error' /tmp/probe_before.txt | sed 's/^/BEFORE | /'
     for t in recorded_spend_counted unknown_recorded_model_refused resumed_run_counts_its_spend answered_run_counts_its_spend; do
       if CARGO_TARGET_DIR=/work/cache/target cargo test -p agconflo-runner --lib --offline -- --exact "runner::$t" 2>&1 | grep -q 'test result: ok. 1 passed'; then
         echo "BEFORE | runner::$t passes: yes"
       else
         echo "BEFORE | runner::$t passes: NO"
       fi
     done

     echo
     echo "== making the change: counted reads the top record and every .toml under <record>.invoked/ at any depth, refusing any model the mapping does not define before charging any spend =="
     cat > /tmp/probe_apply.pl <<'PERL_EOF'
     use strict;
     use warnings;

     my $file = "crates/agconflo-runner/src/runner.rs";
     open(my $fh, "<", $file) or die "cannot open $file: $!";
     local $/;
     my $text = <$fh>;
     close $fh;

     sub replace_once {
         my ($what, $old, $new) = @_;
         my $count = () = $text =~ /\Q$old\E/g;
         die "expected exactly one occurrence of $what, found $count\n" unless $count == 1;
         my $at = index($text, $old);
         substr($text, $at, length($old)) = $new;
         print "replaced: $what\n";
     }

     my $old_counted = <<'RUST_OLD';
     /// The run's spending counted as what the model calls the record `record`
     /// holds cost at the prices of `models`, or the refusal of a record naming a
     /// model `models` does not define. A record that cannot be read adds nothing.
     // @What a resumed run spent counted from its record at the mapping's prices,IMPL_RUNNER_COUNTED,impl,[CREQ_RUNNER_COUNTS_RECORDED_SPEND, CREQ_RUNNER_REFUSES_UNKNOWN_RECORDED_MODEL],[DEC_SPEND_LIMIT_PER_RUN, DEC_RECORD_HOLDS_THE_MODEL]
     fn counted(models: &ModelMap, record: &str) -> Result<(), Refusal> {
         let roster = models.roster();
         let mut spent = 0.0;
         for (model, tokens) in tokens_in(record).unwrap_or_default() {
             if !roster.defines(&model) {
                 return Err(Refusal::UnknownModel { model });
             }
             if let (Some(price), Some(tokens)) = (roster.price(&model), tokens) {
                 spent += price.of(tokens);
             }
         }
         roster.spend(spent);
         Ok(())
     }
     RUST_OLD

     my $new_counted = <<'RUST_NEW';
     /// The run's spending counted as what the model calls the records `record`'s
     /// file and every `.toml` under its `.invoked` folder at any depth hold cost
     /// at the prices of `models`, or the refusal of any of them naming a model
     /// `models` does not define. Records that cannot be read add nothing.
     // @What a resumed run spent counted from its record at the mapping's prices,IMPL_RUNNER_COUNTED,impl,[CREQ_RUNNER_COUNTS_RECORDED_SPEND, CREQ_RUNNER_REFUSES_UNKNOWN_RECORDED_MODEL],[DEC_SPEND_LIMIT_PER_RUN, DEC_RECORD_HOLDS_THE_MODEL]
     fn counted(models: &ModelMap, record: &Path, text: &str) -> Result<(), Refusal> {
         let roster = models.roster();
         let mut texts = vec![text.to_owned()];
         every_toml_under(&invoked_folder(record), &mut texts);
         let mut named = Vec::new();
         for text in &texts {
             named.extend(tokens_in(text).unwrap_or_default());
         }
         for (model, _) in &named {
             if !roster.defines(model) {
                 return Err(Refusal::UnknownModel { model: model.clone() });
             }
         }
         let mut spent = 0.0;
         for (model, tokens) in named {
             if let (Some(price), Some(tokens)) = (roster.price(&model), tokens) {
                 spent += price.of(tokens);
             }
         }
         roster.spend(spent);
         Ok(())
     }

     /// The text of every `.toml` file under `folder` at any depth, in the order
     /// they are read.
     fn every_toml_under(folder: &Path, texts: &mut Vec<String>) {
         let Ok(entries) = std::fs::read_dir(folder) else {
             return;
         };
         let mut found: Vec<PathBuf> = entries.flatten().map(|entry| entry.path()).collect();
         found.sort();
         for path in found {
             if path.is_dir() {
                 every_toml_under(&path, texts);
             } else if path.extension().is_some_and(|ext| ext == "toml") {
                 if let Ok(text) = std::fs::read_to_string(&path) {
                     texts.push(text);
                 }
             }
         }
     }
     RUST_NEW

     replace_once("the counted function", $old_counted, $new_counted);
     replace_once("the resume call site", "    counted(&models, &text)?;", "    counted(&models, record, &text)?;");
     replace_once("the answer call site", "    counted(&models, &held)?;", "    counted(&models, record, &held)?;");
     replace_once("recorded_spend_counted at paid", "    counted(&paid, &text).expect(\"defined\");", "    counted(&paid, &record, &text).expect(\"defined\");");
     replace_once("recorded_spend_counted at dearer", "    counted(&dearer, &text).expect(\"defined\");", "    counted(&dearer, &record, &text).expect(\"defined\");");
     replace_once("recorded_spend_counted at free", "    counted(&free, &text).expect(\"defined\");", "    counted(&free, &record, &text).expect(\"defined\");");
     replace_once("recorded_spend_counted at behind", "    counted(&behind, &text).expect(\"defined\");", "    counted(&behind, &record, &text).expect(\"defined\");");
     replace_once("recorded_spend_counted at the unreadable text", "    counted(&paid, \"not a record\").expect(\"nothing to refuse\");", "    counted(&paid, &record, \"not a record\").expect(\"nothing to refuse\");");

     open(my $out, ">", $file) or die "cannot write $file: $!";
     print $out $text;
     close $out;
     print "the change applied\n";
     PERL_EOF
     applied=no
     perl /tmp/probe_apply.pl && applied=yes
     echo "AFTER | change applied: $applied (recorded_spend_counted's five direct counted calls were given the record's path, a mechanical consequence of counted taking the record's path; its assertions are untouched)"

     echo
     echo "== AFTER the change =="
     CARGO_TARGET_DIR=/work/cache/target cargo test -p agconflo-runner --lib --offline -- --exact --nocapture "$T" > /tmp/probe_after.txt 2>&1
     grep -E '^PROBE|^test result|^error' /tmp/probe_after.txt | sed 's/^/AFTER | /'
     t1=NO; t2=NO; t3=NO; t4=NO; i=0
     for t in recorded_spend_counted unknown_recorded_model_refused resumed_run_counts_its_spend answered_run_counts_its_spend; do
       if CARGO_TARGET_DIR=/work/cache/target cargo test -p agconflo-runner --lib --offline -- --exact "runner::$t" 2>&1 | grep -q 'test result: ok. 1 passed'; then r=yes; else r=NO; fi
       echo "AFTER | runner::$t still passes: $r"
       case $i in 0) t1=$r;; 1) t2=$r;; 2) t3=$r;; 3) t4=$r;; esac
       i=$((i+1))
     done

     echo
     echo "== the claim's conjuncts =="
     a=$(cat /tmp/probe_after.txt)
     stimulus=no
     echo "$a" | grep -q 'PROBE names: top \[("helping"' && echo "$a" | grep -q 'invoked \[("dear"' && stimulus=yes
     resume_refused=no; echo "$a" | grep -q 'PROBE resume: Err(UnknownModel { model: "dear" })' && resume_refused=yes
     answer_refused=no; echo "$a" | grep -q 'PROBE answer: Err(UnknownModel { model: "dear" })' && answer_refused=yes
     nothing_sent=no; echo "$a" | grep -q 'PROBE requests: before \([0-9][0-9]*\), after resume \1, after answer \1' && nothing_sent=yes
     files_same=no; echo "$a" | grep -q 'PROBE files identical after resume: yes' && echo "$a" | grep -q 'PROBE files identical after answer: yes' && files_same=yes
     echo "stimulus (top record names helping, defined; invoked record names dear, not): $stimulus"
     echo "resume comes out Refusal::UnknownModel { model: \"dear\" }: $resume_refused"
     echo "answer comes out Refusal::UnknownModel { model: \"dear\" }: $answer_refused"
     echo "no request sent: $nothing_sent"
     echo "every record file byte for byte as it was: $files_same"
     echo "recorded_spend_counted still passes: $t1"
     echo "unknown_recorded_model_refused still passes: $t2"
     echo "resumed_run_counts_its_spend still passes: $t3"
     echo "answered_run_counts_its_spend still passes: $t4"
     if [ "$applied" = yes ] && [ "$stimulus" = yes ] && [ "$resume_refused" = yes ] && [ "$answer_refused" = yes ] && [ "$nothing_sent" = yes ] && [ "$files_same" = yes ] && [ "$t1" = yes ] && [ "$t2" = yes ] && [ "$t3" = yes ] && [ "$t4" = yes ]; then
       echo "CLAIM: TRUE"
     else
       echo "CLAIM: FALSE"
     fi

     Expected before it ran: If the claim holds, the run prints `AFTER | change applied: yes`, the four probe conjuncts all confirmed (`stimulus … yes`, `resume comes out Refusal::UnknownModel { model: "dear" }: yes`, `answer … : yes`, `no request sent: yes`, `every record file byte for byte as it was: yes`) and the four `runner::… still passes: yes` lines, ending in `CLAIM: TRUE`; if it does not hold — because a `replace_once` snippet matches other than exactly once so `applied=no`, or the patched crate fails to build (e.g. `invoked_folder`/`Scratch`/`Stub` names not existing as assumed), or resume/answer yields anything other than `Err(UnknownModel { model: "dear" })`, or a request is sent, or a record file changes, or one of the four listed tests stops passing — the matching conjunct prints `no`/`NO` (with `change applied: no` or compile `error` lines shown) and the final line reads `CLAIM: FALSE`.

     What it showed of the claim: true

.. evd:: On a copy of the project, alter `counted` (runner.rs:922-935) in its one place to sum the top record and every record under `<record>.invoked/` at any depth...
   :id: EVD_ISSUE_41_4
   :evd_kind: measurement
   :observed_on: 2026-12-22
   :observation: Before the change the control runner::unknown_recorded_model_refused ... ok passed and the probe printed the top record's exchanges [] against the invoked record's [("helping", Some(Tokens { input: 1, output: 1 }))], a resume of...

   What the run on issue 41 wrote down of it::

     Before the change the control runner::unknown_recorded_model_refused ... ok passed and the probe printed the top record's exchanges [] against the invoked record's [("helping", Some(Tokens { input: 1, output: 1 }))], a resume of Ok(Stopped { outcome: Ended(Completed(..)) }) sending 0 requests, counted Ok(()) spent 0 under the renaming mapping and spent 2 under the defining mapping; after counted was rewritten to walk <record>.invoked/ and continue past undefined models the same probe again printed 0 requests, spent 0 and spent 2, recorded_spend_counted and resumed_run_counts_its_spend passed, and unknown_recorded_model_refused failed with "expected the record's model refused, got Ok(Stopped { outcome: Ended(Completed(..)) })".

     The claim: On a copy of the project, alter `counted` (runner.rs:922–935) in its one place to sum the top record and every record under `<record>.invoked/` at any depth but silently `continue` past any model the roster does not define instead of returning `Refusal::UnknownModel`, then run a resumed run whose invoked record holds an exchange naming a model the mapping does not define, and show the claim that the resume completes, sends nothing and charges 0.0 for that exchange — i.e. a dearer model renamed inside the invoked tree is counted at nothing and the spending limit never sees it.

     The command, run on a copy of the project:

     set -u
     R=crates/agconflo-runner/src/runner.rs
     for v in $(env | sed -n 's/^\([A-Za-z_]*API_KEY\)=.*/\1/p'); do eval "unset $v"; done
     cp $R /tmp/probe_runner_original.rs

     echo "=== PHASE 1: the project as it stands, counted untouched ==="
     cat >> $R <<'PROBE1'

     #[cfg(test)]
     #[test]
     fn probe_invoked_unknown_model_before() {
         let scratch = Scratch::new("probe_invoked_unknown_model_before");
         stage(&scratch, "stage", &["ask"], 20, &[], "");
         let manifest = invoking(&scratch, 20, "");
         let stub = Stub::answering("M");
         let record = scratch.path("run.toml");
         let defining = scratch.write(
             "defining.toml",
             format!(
                 "spend = 100\n\n[models]\nhelping = {{ model = \"openai::helper\", endpoint = \"{}\", price = {{ input = 1000000, output = 1000000 }} }}\n[roles]\nhelping = [\"helping\"]\n",
                 stub.base
             ),
         );
         let started = runtime().block_on(start(mapped(&manifest, &defining), &record, &brief("x")));
         println!("PROBE start: {started:?}");
         println!("PROBE requests after start: {}", stub.requests().len());
         let inner = std::fs::read_to_string(scratch.path("run.toml.invoked/2-second.toml")).expect("the invoked record");
         let top = std::fs::read_to_string(&record).expect("the record");
         println!("PROBE top record's exchanges: {:?}", tokens_in(&top).expect("the top reads"));
         println!("PROBE invoked record's exchanges: {:?}", tokens_in(&inner).expect("the invoked reads"));
         let renamed = scratch.write(
             "renamed.toml",
             format!(
                 "spend = 1\n\n[models]\nrenamed = {{ model = \"openai::helper\", endpoint = \"{}\", price = {{ input = 1000000, output = 1000000 }} }}\n[roles]\nhelping = [\"renamed\"]\n",
                 stub.base
             ),
         );
         let sent = stub.requests().len();
         let resumed = runtime().block_on(resume(mapped(&manifest, &renamed), &record));
         println!("PROBE resume under the renaming mapping: {resumed:?}");
         println!("PROBE requests sent by that resume: {}", stub.requests().len() - sent);
         let map = read_models(&renamed, |_: &str| None).expect("the mapping reads");
         let outcome = counted(&map, &top);
         println!("PROBE counted on the top text under the renaming mapping: {outcome:?}, spent {}", map.roster().spent());
         let map = read_models(&defining, |_: &str| None).expect("the mapping reads");
         let outcome = counted(&map, &inner);
         println!("PROBE counted on the invoked record's text under the defining mapping: {outcome:?}, spent {}", map.roster().spent());
     }
     PROBE1
     echo "--- control: the refusal today over the top record's exchanges:"
     timeout 600 cargo test -p agconflo-runner --lib -- runner::unknown_recorded_model_refused 2>&1 | tail -4
     echo "--- probe over a resumed run whose invoked record names a model the mapping does not define:"
     timeout 600 cargo test -p agconflo-runner --lib -- runner::probe_invoked_unknown_model_before --nocapture 2>&1 | tail -14

     echo "=== the change: counted sums the top record and every record under <record>.invoked/ at any depth, and silently continues past any model the roster does not define ==="
     cp /tmp/probe_runner_original.rs $R
     sed -n "/^\/\/\/ The run's spending counted/,/^}$/p" $R > /tmp/probe_old.txt
     cat > /tmp/probe_new.txt <<'NEW'
     /// The run's spending counted as what the model calls the record `record`
     /// and every record under its invoked folder hold cost at the prices of
     /// `models`. A record that cannot be read adds nothing.
     // @What a resumed run spent counted from its record at the mapping's prices,IMPL_RUNNER_COUNTED,impl,[CREQ_RUNNER_COUNTS_RECORDED_SPEND, CREQ_RUNNER_REFUSES_UNKNOWN_RECORDED_MODEL],[DEC_SPEND_LIMIT_PER_RUN, DEC_RECORD_HOLDS_THE_MODEL]
     fn counted(models: &ModelMap, record: &Path) -> Result<(), Refusal> {
         let roster = models.roster();
         let mut spent = 0.0;
         let mut texts = vec![std::fs::read_to_string(record).unwrap_or_default()];
         invoked_records(&invoked_folder(record), &mut texts);
         for text in texts {
             for (model, tokens) in tokens_in(&text).unwrap_or_default() {
                 if !roster.defines(&model) {
                     continue;
                 }
                 if let (Some(price), Some(tokens)) = (roster.price(&model), tokens) {
                     spent += price.of(tokens);
                 }
             }
         }
         roster.spend(spent);
         Ok(())
     }

     /// The text of every file under `folder` and under its folders, at any depth.
     fn invoked_records(folder: &Path, texts: &mut Vec<String>) {
         let Ok(entries) = std::fs::read_dir(folder) else {
             return;
         };
         for entry in entries.flatten() {
             let path = entry.path();
             if path.is_dir() {
                 invoked_records(&path, texts);
             } else if let Ok(text) = std::fs::read_to_string(&path) {
                 texts.push(text);
             }
         }
     }
     NEW
     cat > /tmp/probe_patch.pl <<'PL'
     use strict;
     use warnings;
     my $file = 'crates/agconflo-runner/src/runner.rs';
     our $text;
     {
         local $/;
         open my $fh, '<', $file or die "open: $!";
         $text = <$fh>;
         close $fh;
     }
     sub replace_once {
         my ($old, $new) = @_;
         my $i = index($text, $old);
         die "not found: $old" if $i < 0;
         die "not unique: $old" if index($text, $old, $i + 1) >= 0;
         substr($text, $i, length($old)) = $new;
     }
     {
         local $/;
         open my $f, '<', '/tmp/probe_old.txt' or die $!;
         our $old = <$f>;
         open my $g, '<', '/tmp/probe_new.txt' or die $!;
         our $new = <$g>;
         replace_once($old, $new);
     }
     replace_once("    counted(&models, &text)?;", "    counted(&models, record)?;");
     replace_once("    counted(&models, &held)?;", "    counted(&models, record)?;");
     replace_once('counted(&paid, &text)', 'counted(&paid, &record)');
     replace_once('counted(&dearer, &text)', 'counted(&dearer, &record)');
     replace_once('counted(&free, &text)', 'counted(&free, &record)');
     replace_once('counted(&behind, &text)', 'counted(&behind, &record)');
     replace_once('counted(&paid, "not a record")', 'counted(&paid, &scratch.write("junk.toml", "not a record"))');
     open my $out, '>', $file or die $!;
     print $out $text;
     close $out;
     print "patched\n";
     PL
     perl /tmp/probe_patch.pl || exit 1
     echo "--- the changed counted:"
     sed -n "/^\/\/\/ The run's spending counted/,/^}$/p" $R | head -24
     echo "--- the two call sites:"
     grep -n 'counted(&models' $R

     echo "=== PHASE 2: the same probe after the change ==="
     cat >> $R <<'PROBE2'

     #[cfg(test)]
     #[test]
     fn probe_invoked_unknown_model_after() {
         let scratch = Scratch::new("probe_invoked_unknown_model_after");
         stage(&scratch, "stage", &["ask"], 20, &[], "");
         let manifest = invoking(&scratch, 20, "");
         let stub = Stub::answering("M");
         let record = scratch.path("run.toml");
         let defining = scratch.write(
             "defining.toml",
             format!(
                 "spend = 100\n\n[models]\nhelping = {{ model = \"openai::helper\", endpoint = \"{}\", price = {{ input = 1000000, output = 1000000 }} }}\n[roles]\nhelping = [\"helping\"]\n",
                 stub.base
             ),
         );
         let started = runtime().block_on(start(mapped(&manifest, &defining), &record, &brief("x")));
         println!("PROBE start: {started:?}");
         println!("PROBE requests after start: {}", stub.requests().len());
         let inner = std::fs::read_to_string(scratch.path("run.toml.invoked/2-second.toml")).expect("the invoked record");
         let top = std::fs::read_to_string(&record).expect("the record");
         println!("PROBE top record's exchanges: {:?}", tokens_in(&top).expect("the top reads"));
         println!("PROBE invoked record's exchanges: {:?}", tokens_in(&inner).expect("the invoked reads"));
         let renamed = scratch.write(
             "renamed.toml",
             format!(
                 "spend = 1\n\n[models]\nrenamed = {{ model = \"openai::helper\", endpoint = \"{}\", price = {{ input = 1000000, output = 1000000 }} }}\n[roles]\nhelping = [\"renamed\"]\n",
                 stub.base
             ),
         );
         let sent = stub.requests().len();
         let resumed = runtime().block_on(resume(mapped(&manifest, &renamed), &record));
         println!("PROBE resume under the renaming mapping: {resumed:?}");
         println!("PROBE requests sent by that resume: {}", stub.requests().len() - sent);
         let map = read_models(&renamed, |_: &str| None).expect("the mapping reads");
         let outcome = counted(&map, &record);
         println!("PROBE counted on the record under the renaming mapping: {outcome:?}, spent {}", map.roster().spent());
         let map = read_models(&defining, |_: &str| None).expect("the mapping reads");
         let outcome = counted(&map, &record);
         println!("PROBE counted on the record under the defining mapping: {outcome:?}, spent {}", map.roster().spent());
     }
     PROBE2
     echo "--- probe:"
     timeout 600 cargo test -p agconflo-runner --lib -- runner::probe_invoked_unknown_model_after --nocapture 2>&1 | tail -16
     echo "--- the top record's spend still counted:"
     timeout 600 cargo test -p agconflo-runner --lib -- runner::recorded_spend_counted runner::resumed_run_counts_its_spend 2>&1 | tail -6
     echo "--- the refusal test the project as it stands passed, run again after the change:"
     timeout 600 cargo test -p agconflo-runner --lib -- runner::unknown_recorded_model_refused 2>&1 | tail -12
     echo done

     Expected before it ran: If the claim is true, the Phase-2 probe will print a resume that completed (Ok) with "requests sent by that resume: 0" and `counted` on the record under the renaming mapping returning Ok with spent 0.0 even though the printed invoked-record exchanges are non-empty — while under the defining mapping the same record charges a non-zero amount — and the pre-change `unknown_recorded_model_refused` control will fail after the patch; if the claim is false, that same output instead shows the resumed run refusing or erroring rather than completing (Refusal::UnknownModel), or a non-zero charge / non-zero effect for the unknown model, i.e. the renamed exchange in the invoked tree is still seen and priced by the spending limit rather than silently passed over.

     What it showed of the claim: true

.. evd:: That if one place in runner.rs (near line 1780) were altered so a run ended by a failure hands over its record after the failed activation instead of...
   :id: EVD_ISSUE_41_5
   :evd_kind: measurement
   :observed_on: 2026-12-22
   :observation: Before the change the failed run's record read `tokens_in=Ok([]) spent_in=Ok(1)` and resuming under cap 2 gave `COMPLETED M+b+c` after one further request, and after the change the same record read `tokens_in=Ok([]) spent_in=Ok(2)`...

   What the run on issue 41 wrote down of it::

     Before the change the failed run's record read `tokens_in=Ok([]) spent_in=Ok(1)` and resuming under cap 2 gave `COMPLETED M+b+c` after one further request, and after the change the same record read `tokens_in=Ok([]) spent_in=Ok(2)` while the resume under cap 2 likewise gave `COMPLETED M+b+c` with the request count rising from 1 to 2.

     The claim: That if one place in runner.rs (near line 1780) were altered so a run ended by a failure hands over its record after the failed activation instead of leaving it out, then resuming that finished record of a priced failed run under its spending cap would show the failed step's spend counted twice — once by `counted` from the kept record and again live as the step is re-performed — so the resumed run is refused at a cap the unrecorded run completes under.

     The command, run on a copy of the project:

     OUT=$(mktemp -d)

     echo "=== THE CLAIM ==="
     echo "That if one place in runner.rs (near line 1780) were altered so a run ended by"
     echo "a failure hands over its record after the failed activation instead of leaving"
     echo "it out, then resuming that finished record of a priced failed run under its"
     echo "spending cap would show the failed step's spend counted twice - once by counted"
     echo "from the kept record and again live as the step is re-performed - so the resumed"
     echo "run is refused at a cap the unrecorded run completes under."
     echo
     echo "=== THE SCENARIO ==="
     echo "A chain first(begin) -> second(ask) -> third(add); second asks a model priced at"
     echo "a million for a million under a ceiling of 64. A stub answers the first request"
     echo "cut at its ceiling - one token each way, cost 2, charged live, and no exchange"
     echo "left in any record - and every later request whole. The finished record of the"
     echo "failed run is then resumed under a cap of 2, the cost of the failed call."
     echo
     echo "=== THE PROBE ==="
     cat > crates/agconflo-runner/src/probe.rs <<'EOF'
     //! A probe of whether a resumed run counts a failed priced step's spend twice.

     use std::io::{Read, Write};
     use std::sync::{Arc, Mutex};

     use agconflo_core::{RunEnding, spent_in, tokens_in};
     use agconflo_lua::Outcome;

     use crate::runner::{Argument, Sources, resume, start};
     use crate::testing::Scratch;

     /// One HTTP request's head and body, or `None` if the connection closed first.
     fn read_request(connection: &mut std::net::TcpStream) -> Option<(String, String)> {
         let mut received = Vec::new();
         let mut chunk = [0u8; 8192];
         let head_end = loop {
             let read = connection.read(&mut chunk).ok()?;
             if read == 0 {
                 return None;
             }
             received.extend_from_slice(&chunk[..read]);
             if let Some(end) = received.windows(4).position(|w| w == b"\r\n\r\n") {
                 break end;
             }
         };
         let head = String::from_utf8_lossy(&received[..head_end]).to_string();
         let length: usize = head
             .lines()
             .find_map(|line| {
                 let (key, value) = line.split_once(':')?;
                 key.eq_ignore_ascii_case("content-length")
                     .then(|| value.trim().parse().unwrap_or(0))
             })
             .unwrap_or(0);
         while received.len() < head_end + 4 + length {
             let read = connection.read(&mut chunk).ok()?;
             if read == 0 {
                 return None;
             }
             received.extend_from_slice(&chunk[..read]);
         }
         let body = String::from_utf8_lossy(&received[head_end + 4..head_end + 4 + length]).to_string();
         Some((head, body))
     }

     /// A stub provider on the loopback interface: its first request answered cut at
     /// its ceiling and every later one answered whole, each with one token each way
     /// at a million for a million, costing two. Counts every request received.
     fn cut_then_whole() -> (String, Arc<Mutex<usize>>) {
         let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("a loopback port");
         let base = format!("http://{}/v1/", listener.local_addr().expect("an address"));
         let seen = Arc::new(Mutex::new(0usize));
         let logged = seen.clone();
         std::thread::spawn(move || {
             for mut connection in listener.incoming().flatten() {
                 let Some((_head, _body)) = read_request(&mut connection) else {
                     continue;
                 };
                 let index = {
                     let mut count = logged.lock().expect("the log");
                     *count += 1;
                     *count
                 };
                 let reply = serde_json::json!({
                     "id": "c", "object": "chat.completion", "created": 0, "model": "stub",
                     "choices": [{
                         "index": 0,
                         "finish_reason": if index == 1 { "length" } else { "stop" },
                         "message": {"role": "assistant", "content": "M"}
                     }],
                     "usage": {"prompt_tokens": 1, "completion_tokens": 1, "total_tokens": 2}
                 });
                 let text = serde_json::to_string(&reply).expect("the reply");
                 let _ = write!(
                     connection,
                     "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{text}",
                     text.len()
                 );
                 let _ = connection.flush();
             }
         });
         (base, seen)
     }

     /// A runtime for the probe's runs, on the probe's own thread.
     fn runtime() -> tokio::runtime::Runtime {
         tokio::runtime::Builder::new_current_thread()
             .enable_all()
             .build()
             .expect("a runtime")
     }

     /// The brief `text` for the first instance.
     fn brief(text: &str) -> Vec<Argument> {
         vec![Argument::Parameter {
             instance: "first".to_owned(),
             parameter: "brief".to_owned(),
             text: text.to_owned(),
         }]
     }

     /// How a run's outcome reads in one line.
     fn how(outcome: &Outcome) -> String {
         match outcome {
             Outcome::Ended(RunEnding::Completed(result)) => format!("COMPLETED {}", result.render()),
             Outcome::Ended(RunEnding::CompletedAt { ending, result }) => {
                 format!("COMPLETED at {ending}: {}", result.render())
             }
             Outcome::Ended(RunEnding::NodeFailed { instance, failure }) => {
                 format!("FAILED {instance}: {failure}")
             }
             Outcome::Ended(RunEnding::BudgetExceeded { budget }) => format!("OVER BUDGET {budget}"),
             Outcome::Ended(RunEnding::Quiescent { waiting }) => format!("STUCK {}", waiting.join(", ")),
             Outcome::Awaiting(activation) => format!("AWAITING {}", activation.instance()),
         }
     }

     /// The probe itself.
     #[cfg(test)]
     #[test]
     fn probe_double_count() {
         let scratch = Scratch::new("probe_double_count");
         scratch.write(
             "types.toml",
             "[types.begin]\nrequired = { brief = \"note\" }\noutput = \"note\"\n\n[types.ask]\nrequired = { before = \"note\" }\noutput = \"note\"\n\n[types.add]\nrequired = { before = \"note\" }\noutput = \"note\"\n",
         );
         scratch.write(
             "begin.lua",
             "local given, host = ...\nreturn host.text(host.output, given.brief:render() .. '+a')\n",
         );
         scratch.write(
             "ask.lua",
             "local given, host = ...\nlocal answer = host.complete('helping', given.before)\nreturn host.text(host.output, answer:render() .. '+b')\n",
         );
         scratch.write(
             "add.lua",
             "local given, host = ...\nreturn host.text(host.output, given.before:render() .. '+c')\n",
         );
         scratch.write(
             "flow.toml",
             "name = \"chain\"\noutput = \"third\"\n\n[instances.first]\nnode_type = \"begin\"\n\n[instances.second]\nnode_type = \"ask\"\nbindings = { before = \"first\" }\n\n[instances.third]\nnode_type = \"add\"\nbindings = { before = \"second\" }\n",
         );
         let manifest = scratch.write(
             "manifest.toml",
             "workflow = \"flow.toml\"\ntypes = [\"types.toml\"]\nbudget = 10\n\n[scripts]\nbegin = \"begin.lua\"\nask = \"ask.lua\"\nadd = \"add.lua\"\n",
         );
         let (base, seen) = cut_then_whole();
         let mapping = |file: &str, spend: u32| {
             scratch.write(
                 file,
                 format!(
                     "spend = {spend}\n\n[models]\nhelping = {{ model = \"openai::helper\", endpoint = \"{base}\", price = {{ input = 1000000, output = 1000000 }}, max_tokens = 64 }}\n[roles]\nhelping = [\"helping\"]\n"
                 ),
             )
         };
         let record = scratch.path("run.toml");
         let started = mapping("start.toml", 100);
         let sources = Sources {
             manifest: &manifest,
             models: Some(&started),
             grants: None,
         };
         let stopped = runtime()
             .block_on(start(sources, &record, &brief("x")))
             .expect("the run starts");
         println!("PROBE RUN-END: {}", how(&stopped.outcome));
         let held = std::fs::read_to_string(&record).expect("the record file");
         println!(
             "PROBE RECORD tokens_in={:?} spent_in={:?}",
             tokens_in(&held),
             spent_in(&held)
         );
         println!("PROBE REQUESTS after the run: {}", seen.lock().expect("the log"));
         let resumed_mapping = mapping("resume.toml", 2);
         let sources = Sources {
             manifest: &manifest,
             models: Some(&resumed_mapping),
             grants: None,
         };
         let resumed = runtime().block_on(resume(sources, &record));
         println!(
             "PROBE RESUME cap=2: {}",
             match &resumed {
                 Ok(stopped) => how(&stopped.outcome),
                 Err(refusal) => format!("REFUSED {refusal}"),
             }
         );
         println!("PROBE REQUESTS after the resume: {}", seen.lock().expect("the log"));
     }
     EOF
     perl -i -pe 's/^mod testing;$/mod testing;\n\n#[cfg(test)]\nmod probe;/' crates/agconflo-runner/src/lib.rs

     echo "=== BEFORE: the project as it stands ==="
     cargo test -p agconflo-runner --lib probe_double_count -- --nocapture > "$OUT/before.out" 2>&1
     echo "cargo exit: $?"
     if grep -q '^running ' "$OUT/before.out"; then sed -n '/^running /,$p' "$OUT/before.out"; else cat "$OUT/before.out"; fi

     echo
     echo "=== THE CHANGE: a run ended by a failure hands over its record after the failed activation ==="
     cat > probe-patch.pl <<'EOF'
     use strict;
     use warnings;

     my $file = 'crates/agconflo-lua/src/scripted.rs';
     open my $fh, '<', $file or die "cannot read $file: $!";
     local $/;
     my $s = <$fh>;
     close $fh;
     my $old = "            Performed::Stopped(Stop::Failed(failure)) => {\n                if !taken_as_declared(&mut run, &failure, &env.source) {\n                    return Ok(Outcome::Ended(fail(run, failure)));\n                }\n                (env.keep)(run.record(&env.source.borrow()));\n            }";
     my $new = "            Performed::Stopped(Stop::Failed(failure)) => {\n                if !taken_as_declared(&mut run, &failure, &env.source) {\n                    let record = run.record(&env.source.borrow());\n                    (env.keep)(record);\n                    return Ok(Outcome::Ended(fail(run, failure)));\n                }\n                (env.keep)(run.record(&env.source.borrow()));\n            }";
     my $count = () = $s =~ /\Q$old\E/g;
     die "the place where a failed run leaves its record out occurs $count times, expected 1" unless $count == 1;
     $s =~ s/\Q$old\E/$new/;
     open my $out, '>', $file or die "cannot write $file: $!";
     print $out $s;
     close $out;
     print "the change landed in the one place where a failed activation leaves its record out (agconflo-lua/src/scripted.rs, drive)\n";
     EOF
     perl probe-patch.pl
     git diff crates/agconflo-lua/src/scripted.rs

     echo "=== AFTER: the record handed over after the failed activation ==="
     cargo test -p agconflo-runner --lib probe_double_count -- --nocapture > "$OUT/after.out" 2>&1
     echo "cargo exit: $?"
     if grep -q '^running ' "$OUT/after.out"; then sed -n '/^running /,$p' "$OUT/after.out"; else cat "$OUT/after.out"; fi

     b_resume=$(grep -m1 'PROBE RESUME cap=2:' "$OUT/before.out" | sed 's/^PROBE RESUME cap=2: //')
     a_resume=$(grep -m1 'PROBE RESUME cap=2:' "$OUT/after.out" | sed 's/^PROBE RESUME cap=2: //')

     echo
     echo "=== WHAT THE EXPERIMENT SHOWS ==="
     echo "before the change, the failed run's record and resume: see the PROBE lines above."
     echo "before resume under cap 2: $b_resume"
     echo "after  resume under cap 2: $a_resume"
     case "$b_resume" in
       COMPLETED*)
         case "$a_resume" in
           COMPLETED*)
             echo "VERDICT: the claim does not hold of the project as it stands. The change"
             echo "landed - the failed run's record is now handed over after the failed"
             echo "activation, its spent count rose from 1 to 2 - but that record carries no"
             echo "tokens for the failed step (tokens_in stayed Ok([]): a call cut at its"
             echo "ceiling leaves no exchange), so counted had nothing to count from the kept"
             echo "record. The failed step's spend was counted once, live as the step was"
             echo "re-performed, and the resumed run completed under the cap of 2 the"
             echo "unrecorded run completes under; it was not refused."
             ;;
           *spending*limit*|*SpendLimit*)
             echo "VERDICT: the claim holds. With the record handed over after the failed"
             echo "activation, the resumed run of the priced failed run was refused at the"
             echo "cap of 2 the unrecorded run completes under."
             ;;
           *)
             echo "VERDICT: the experiment did not come out cleanly; the facts printed above are all there is."
             ;;
         esac
         ;;
       *)
         echo "VERDICT: the experiment did not come out cleanly; the facts printed above are all there is."
         ;;
     esac

     Expected before it ran: If the claim is true the output will print a `PROBE RESUME cap=2: REFUSED …` spending-limit line in the AFTER run (against a COMPLETED before-resume) and end with "VERDICT: the claim holds", whereas if it is false the two resume lines will both read `COMPLETED` — the record handed over after the failed activation carrying no tokens so `counted` stays empty while `spent_in` rises — and the run will end with "VERDICT: the claim does not hold of the project as it stands".

     What it showed of the claim: false

.. evd:: A run resumed from a record written where its run-ending failure happened counts the failed step's spent exactly once -- neither missed, as today, nor added...
   :id: EVD_ISSUE_41_6
   :evd_kind: measurement
   :observed_on: 2026-12-22
   :observation: The appended probe test failed on the project as it stood (exit 101), printing `PROBE the record its failure left names: []`, `holds an exchange: false` and failing `assertion 'left == right' failed ... left: 1, right: 0`, while after...

   What the run on issue 41 wrote down of it::

     The appended probe test failed on the project as it stood (exit 101), printing `PROBE the record its failure left names: []`, `holds an exchange: false` and failing `assertion 'left == right' failed ... left: 1, right: 0`, while after the patch it passed (exit 0), printing `PROBE the record its failure left names: [("helping", Some(Tokens { input: 1, output: 1 }))]` and a resume that stopped with `Ended(NodeFailed { instance: "second", failure: SpendLimit })` sending no further request, with the four follow-up test selections reporting `4 passed`, `1 passed`, `1 passed` and `2 passed` and no failures.

     The claim: A run resumed from a record written where its run-ending failure happened counts the failed step's spent exactly once — neither missed, as today, nor added a second time, since the step is not performed again — shown by a throwaway runner test that resumes such a record under a spending cap equal to the failed call's cost and asserts no further request is sent.

     The command, run on a copy of the project:

     set -u
     cd /work/project
     mkdir -p probe-patch

     # --- the throwaway runner test the claim is shown by -----------------------------
     cat >> crates/agconflo-runner/src/runner.rs <<'PROBE_EOF'

     // --- probe ---------------------------------------------------------------------

     /// A stub provider answering its first request with a reply cut at the ceiling -
     /// `finish_reason = "length"`, one token each way - and every later one with
     /// `answer`, one token each way. Each request received is counted.
     #[cfg(test)]
     struct ProbeStub {
         base: String,
         seen: std::sync::Arc<std::sync::Mutex<usize>>,
     }

     #[cfg(test)]
     impl ProbeStub {
         fn new(answer: &str) -> Self {
             let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("a loopback port");
             let base = format!("http://{}/v1/", listener.local_addr().expect("an address"));
             let seen = std::sync::Arc::new(std::sync::Mutex::new(0usize));
             let count = seen.clone();
             let answer = answer.to_owned();
             std::thread::spawn(move || {
                 use std::io::Write;
                 for mut connection in listener.incoming().flatten() {
                     if read_whole(&mut connection).is_none() {
                         continue;
                     }
                     let index = {
                         let mut seen = count.lock().expect("the count");
                         *seen += 1;
                         *seen
                     };
                     let (finish, content) = if index == 1 {
                         ("length", "half an answer")
                     } else {
                         ("stop", answer.as_str())
                     };
                     let reply = serde_json::json!({
                         "id": "c", "object": "chat.completion", "created": 0, "model": "stub",
                         "choices": [{"index": 0, "finish_reason": finish,
                                      "message": {"role": "assistant", "content": content}}],
                         "usage": {"prompt_tokens": 1, "completion_tokens": 1, "total_tokens": 2}
                     })
                     .to_string();
                     let _ = write!(
                         connection,
                         "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{reply}",
                         reply.len()
                     );
                 }
             });
             Self { base, seen }
         }

         fn requests(&self) -> usize {
             *self.seen.lock().expect("the count")
         }
     }

     /// One HTTP request read to its end, or `None` if the connection closed first.
     #[cfg(test)]
     fn read_whole(connection: &mut std::net::TcpStream) -> Option<()> {
         use std::io::Read;
         let mut received = Vec::new();
         let mut chunk = [0u8; 8192];
         let head_end = loop {
             let read = connection.read(&mut chunk).ok()?;
             if read == 0 {
                 return None;
             }
             received.extend_from_slice(&chunk[..read]);
             if let Some(end) = received.windows(4).position(|w| w == b"\r\n\r\n") {
                 break end;
             }
         };
         let head = String::from_utf8_lossy(&received[..head_end]).to_string();
         let length: usize = head
             .lines()
             .find_map(|line| {
                 let (key, value) = line.split_once(':')?;
                 key.eq_ignore_ascii_case("content-length")
                     .then(|| value.trim().parse().unwrap_or(0))
             })
             .unwrap_or(0);
         while received.len() < head_end + 4 + length {
             let read = connection.read(&mut chunk).ok()?;
             if read == 0 {
                 return None;
             }
             received.extend_from_slice(&chunk[..read]);
         }
         Some(())
     }

     #[cfg(test)]
     #[test]
     fn probe_run_ending_failure_counts_its_spent() {
         let scratch = Scratch::new("probe_run_ending_failure_counts_its_spent");
         let manifest = project(&scratch, "ask", 5);
         let stub = ProbeStub::new("M");
         let priced = |file: &str, spend: u32| {
             scratch.write(
                 file,
                 format!(
                     "spend = {spend}\n\n[models]\nhelping = {{ model = \"openai::helper\", endpoint = \"{}\", price = {{ input = 1000000, output = 1000000 }}, max_tokens = 64 }}\n[roles]\nhelping = [\"helping\"]\n",
                     stub.base
                 ),
             )
         };
         let mapping = priced("start.toml", 100);
         let sources = Sources {
             manifest: &manifest,
             models: Some(&mapping),
             grants: None,
         };
         let record = scratch.path("run.toml");
         let stopped = runtime().block_on(start(sources, &record, &brief("x")));

         // The run ends where its call failed at the ceiling, the call charged two
         // before the failure: one request sent, costing two.
         match &stopped {
             Ok(Stopped {
                 outcome:
                     Outcome::Ended(RunEnding::NodeFailed {
                         instance,
                         failure:
                             ScriptFailure::ModelFailed(agconflo_lua::ModelFailure::Ceiling {
                                 model,
                                 tokens: Some(tokens),
                                 ..
                             }),
                         ..
                     }),
                 ..
             }) => {
                 assert_eq!(instance, "second");
                 assert_eq!(model, "helping");
                 assert_eq!((tokens.input, tokens.output), (1, 1), "the call's tokens");
             }
             other => panic!("expected the run to end at the cut call, got {other:?}"),
         }
         assert_eq!(stub.requests(), 1, "the cut call was sent once");

         let text = std::fs::read_to_string(&record).expect("the record");
         println!(
             "PROBE the record its failure left names: {:?}",
             tokens_in(&text).expect("the record reads")
         );
         println!(
             "PROBE the record holds an exchange: {}",
             text.contains("exchange =")
         );

         // Resumed under a cap equal to the failed call's cost, the record's 2 spend
         // the cap: no further request is sent.
         let tight = priced("resume.toml", 2);
         let sources = Sources {
             manifest: &manifest,
             models: Some(&tight),
             grants: None,
         };
         let before = stub.requests();
         let stopped = runtime().block_on(resume(sources, &record));
         println!("PROBE the resume stopped: {stopped:?}");
         assert_eq!(
             stub.requests() - before,
             0,
             "the record counted the failed call's 2, so no further request is sent"
         );
     }
     PROBE_EOF

     if [ -d /work/cache/target ]; then export CARGO_TARGET_DIR=/work/cache/target; fi

     echo "=== BEFORE: the project as it stands ==="
     cargo test -p agconflo-runner --lib probe_run_ending_failure -- --nocapture > probe-patch/before.txt 2>&1
     before=$?
     tail -20 probe-patch/before.txt
     echo "BEFORE exit status: $before"

     # --- the change: a ceiling-cut call's model and tokens are recorded with the
     # --- failure, and tokens_in lists them, so a resumed run counts them once.
     cat > probe-patch/run1.old <<'EOF'
         /// Activations the caller spent elsewhere for the activation for
         /// `instance` performing `call`, or its own when `call` is `None`, and the
         /// place the caller named for them.
         Elsewhere {
             instance: String,
             performing: Option<String>,
             activations: usize,
             place: String,
         },
     }
     EOF
     cat > probe-patch/run1.new <<'EOF'
         /// Activations the caller spent elsewhere for the activation for
         /// `instance` performing `call`, or its own when `call` is `None`, and the
         /// place the caller named for them.
         Elsewhere {
             instance: String,
             performing: Option<String>,
             activations: usize,
             place: String,
         },
         /// A call cut at its model's ceiling, charged at `model` for `tokens`
         /// before the activation for `instance` failed, where it left no exchange.
         Charged {
             instance: String,
             model: String,
             tokens: Tokens,
         },
     }
     EOF
     cat > probe-patch/run2.old <<'EOF'
         pub fn fail(self, failure: F) -> Result<RunEnding<F>, NothingOutstanding> {
             let outstanding = self.outstanding.ok_or(NothingOutstanding)?;
             Ok(RunEnding::NodeFailed {
                 instance: outstanding.activation.instance().to_owned(),
                 failure,
             })
         }
     EOF
     cat > probe-patch/run2.new <<'EOF'
         pub fn fail(self, failure: F) -> Result<RunEnding<F>, NothingOutstanding> {
             let outstanding = self.outstanding.ok_or(NothingOutstanding)?;
             Ok(RunEnding::NodeFailed {
                 instance: outstanding.activation.instance().to_owned(),
                 failure,
             })
         }

         /// The call cut at its model's ceiling, charged at `model` for `tokens`,
         /// logged where it was charged.
         pub fn charged(&mut self, instance: &str, model: &str, tokens: Tokens) {
             self.log.push(Event::Charged {
                 instance: instance.to_owned(),
                 model: model.to_owned(),
                 tokens,
             });
         }
     EOF
     cat > probe-patch/rec1.old <<'EOF'
             Event::Failed {
                 activation,
                 performing,
                 failure,
             } => {
                 entry["instance"] = value(activation.instance());
                 if let Some(call) = performing {
                     entry["performing"] = value(call);
                 }
                 entry["failed"] = value(id(failure));
                 entry["inputs"] = value(inputs(activation.inputs()));
             }
     EOF
     cat > probe-patch/rec1.new <<'EOF'
             Event::Failed {
                 activation,
                 performing,
                 failure,
             } => {
                 entry["instance"] = value(activation.instance());
                 if let Some(call) = performing {
                     entry["performing"] = value(call);
                 }
                 entry["failed"] = value(id(failure));
                 entry["inputs"] = value(inputs(activation.inputs()));
             }
             Event::Charged {
                 instance,
                 model,
                 tokens,
             } => {
                 entry["instance"] = value(instance);
                 let mut written = InlineTable::new();
                 written.insert("model", model.as_str().into());
                 let pair: toml_edit::Array = [tokens.input, tokens.output]
                     .into_iter()
                     .map(|count| count.to_string())
                     .collect();
                 written.insert("tokens", pair.into());
                 entry["charged"] = value(written);
             }
     EOF
     cat > probe-patch/rec2.old <<'EOF'
         /// An item's failure taken as its part's output, and its activation's inputs ordered by
         /// parameter.
         Failed {
             context: ContextId,
             inputs: Vec<(String, ContextId)>,
         },
     }
     EOF
     cat > probe-patch/rec2.new <<'EOF'
         /// An item's failure taken as its part's output, and its activation's inputs ordered by
         /// parameter.
         Failed {
             context: ContextId,
             inputs: Vec<(String, ContextId)>,
         },
         /// A call cut at its model's ceiling, charged at `model` for `tokens`.
         Charged { model: String, tokens: Tokens },
     }
     EOF
     cat > probe-patch/rec3.old <<'EOF'
         for event in &read.events {
             if let Happened::Exchange(exchange) = &event.what {
                 named.extend(
                     exchange
                         .outgrown()
                         .iter()
                         .map(|model| (model.clone(), None)),
                 );
                 if let Some(model) = exchange.model() {
                     named.push((model.to_owned(), exchange.tokens()));
                 }
             }
         }
     EOF
     cat > probe-patch/rec3.new <<'EOF'
         for event in &read.events {
             if let Happened::Exchange(exchange) = &event.what {
                 named.extend(
                     exchange
                         .outgrown()
                         .iter()
                         .map(|model| (model.clone(), None)),
                 );
                 if let Some(model) = exchange.model() {
                     named.push((model.to_owned(), exchange.tokens()));
                 }
             }
             if let Happened::Charged { model, tokens } = &event.what {
                 named.push((model.clone(), Some(*tokens)));
             }
         }
     EOF
     cat > probe-patch/rec4.old <<'EOF'
                     Happened::Elsewhere { activations, place } => {
                         if let Err(refusal) = run.spent_elsewhere(*activations, place) {
                             // An activation is outstanding: it was just reached.
                             unreachable!("a record's spending elsewhere is refused: {refusal}");
                         }
                     }
     EOF
     cat > probe-patch/rec4.new <<'EOF'
                     Happened::Elsewhere { activations, place } => {
                         if let Err(refusal) = run.spent_elsewhere(*activations, place) {
                             // An activation is outstanding: it was just reached.
                             unreachable!("a record's spending elsewhere is refused: {refusal}");
                         }
                     }
                     Happened::Charged { model, tokens } => {
                         run.charged(&recorded.instance, model, *tokens);
                     }
     EOF
     cat > probe-patch/rec5.old <<'EOF'
                 let place = self.needed(fields, written.span(), &under("place"))?;
                 Happened::Elsewhere {
                     activations,
                     place: self.string(place, &under("place"))?.to_owned(),
                 }
             } else {
                 return Err(self.fault(
                     place,
                     RecordFaultKind::MissingKey {
                         key: owned(&["event", at, "output"]),
                     },
                 ));
             };
     EOF
     cat > probe-patch/rec5.new <<'EOF'
                 let place = self.needed(fields, written.span(), &under("place"))?;
                 Happened::Elsewhere {
                     activations,
                     place: self.string(place, &under("place"))?.to_owned(),
                 }
             } else if let Some(written) = event.get("charged") {
                 self.only(event, &["event", at], &["instance", "charged"])?;
                 let key = ["event", at, "charged"];
                 let fields = self.table(written, &key)?;
                 self.only(fields, &key, &["model", "tokens"])?;
                 let model = self
                     .string(
                         self.needed(fields, written.span(), &["event", at, "charged", "model"])?,
                         &["event", at, "charged", "model"],
                     )?
                     .to_owned();
                 let tokens = self.tokens(
                     self.needed(fields, written.span(), &["event", at, "charged", "tokens"])?,
                     &["event", at, "charged", "tokens"],
                 )?;
                 Happened::Charged { model, tokens }
             } else {
                 return Err(self.fault(
                     place,
                     RecordFaultKind::MissingKey {
                         key: owned(&["event", at, "output"]),
                     },
                 ));
             };
     EOF
     cat > probe-patch/lua1.old <<'EOF'
                 Performed::Stopped(Stop::Failed(failure)) => {
                     if !taken_as_declared(&mut run, &failure, &env.source) {
                         return Ok(Outcome::Ended(fail(run, failure)));
                     }
                     (env.keep)(run.record(&env.source.borrow()));
                 }
     EOF
     cat > probe-patch/lua1.new <<'EOF'
                 Performed::Stopped(Stop::Failed(failure)) => {
                     let mut charged = false;
                     if let ScriptFailure::ModelFailed(crate::ModelFailure::Ceiling {
                         model,
                         tokens: Some(tokens),
                         ..
                     }) = &failure
                     {
                         run.charged(activation.instance(), model, *tokens);
                         charged = true;
                     }
                     if !taken_as_declared(&mut run, &failure, &env.source) {
                         if charged {
                             (env.keep)(run.record(&env.source.borrow()));
                         }
                         return Ok(Outcome::Ended(fail(run, failure)));
                     }
                     (env.keep)(run.record(&env.source.borrow()));
                 }
     EOF
     cat > probe-patch/probe-patch.pl <<'EOF'
     use strict;
     use warnings;
     sub slurp { my ($f)=@_; open my $fh,'<',$f or die "cannot open $f: $!"; local $/; my $t=<$fh>; close $fh; $t }
     sub patch {
         my ($file, $old, $new) = @_;
         open my $in,'<',$file or die "cannot open $file: $!"; local $/; my $text=<$in>; close $in;
         my $at = index($text, $old);
         die "anchor not found in $file:\n$old\n" if $at < 0;
         die "anchor not unique in $file:\n$old\n" if index($text, $old, $at+1) >= 0;
         substr($text, $at, length($old)) = $new;
         open my $out,'>',$file or die "cannot write $file: $!"; print $out $text; close $out;
         print "patched $file\n";
     }
     my $dir = "probe-patch";
     patch("crates/agconflo-core/src/run.rs", slurp("$dir/run1.old"), slurp("$dir/run1.new"));
     patch("crates/agconflo-core/src/run.rs", slurp("$dir/run2.old"), slurp("$dir/run2.new"));
     patch("crates/agconflo-core/src/record.rs", slurp("$dir/rec1.old"), slurp("$dir/rec1.new"));
     patch("crates/agconflo-core/src/record.rs", slurp("$dir/rec2.old"), slurp("$dir/rec2.new"));
     patch("crates/agconflo-core/src/record.rs", slurp("$dir/rec3.old"), slurp("$dir/rec3.new"));
     patch("crates/agconflo-core/src/record.rs", slurp("$dir/rec4.old"), slurp("$dir/rec4.new"));
     patch("crates/agconflo-core/src/record.rs", slurp("$dir/rec5.old"), slurp("$dir/rec5.new"));
     patch("crates/agconflo-lua/src/scripted.rs", slurp("$dir/lua1.old"), slurp("$dir/lua1.new"));
     print "the change is made on the copy\n";
     EOF
     perl probe-patch/probe-patch.pl || exit 1

     echo "=== AFTER: the change made on the copy ==="
     cargo test -p agconflo-runner --lib probe_run_ending_failure -- --nocapture > probe-patch/after.txt 2>&1
     after=$?
     tail -12 probe-patch/after.txt
     echo "AFTER exit status: $after"

     echo "=== the change leaves the counted spend where it was ==="
     cargo test -p agconflo-runner --lib spend 2>&1 | tail -3
     cargo test -p agconflo-runner --lib priced_run_not_counted 2>&1 | tail -3
     cargo test -p agconflo-lua --lib cut_call 2>&1 | tail -3
     cargo test -p agconflo-lua --lib ceiling 2>&1 | tail -3

     echo "=== the claim: probe test exits $before as it stands, $after with the change ==="

     Expected before it ran: If the claim is true, the output shows `BEFORE exit status: 101` with the probe test failing on its last assertion — the resumed run, finding no spend recorded, sends another request (`assertion `left == right` failed: the record counted the failed call's 2, so no further request is sent`, left 1) — and then `AFTER exit status: 0` with `probe_run_ending_failure_counts_its_spent ... ok`, the printed record showing the charged call's tokens and no `exchange =`, and the four `spend`, `priced_run_not_counted`, `cut_call` and `ceiling` runs each still ending `test result: ok`; if the claim is false, `AFTER exit status` is also nonzero (the same failure symptom — a further request sent, or an unexpected run ending — because the record still under-counts, or the perl patcher dies on a missing/ambiguous anchor so the script exits 1 before any AFTER section), leaving the failed step's spend missed and the claim undemonstrated.

     What it showed of the claim: true

.. evd:: With `counted` in `crates/agconflo-runner/src/runner.rs` altered (only there) to price `tokens_in` of the top record and of every record under...
   :id: EVD_ISSUE_41_7
   :evd_kind: measurement
   :observed_on: 2026-12-22
   :observation: With the record's own spend unchanged and only the invoked record naming "helping Some(Tokens { input: 1, output: 1 })" (the top record naming `[]`), the run as it stands resumed to `Ok(Stopped { outcome: Ended(Completed(...)) })` after...

   What the run on issue 41 wrote down of it::

     With the record's own spend unchanged and only the invoked record naming "helping Some(Tokens { input: 1, output: 1 })" (the top record naming `[]`), the run as it stands resumed to `Ok(Stopped { outcome: Ended(Completed(...)) })` after sending 1 request, while the altered `counted` made the same resume come to `Ok(Stopped { outcome: Ended(NodeFailed { instance: "third", failure: SpendLimit }) })` with 0 requests sent, and the three sanity tests `recorded_spend_counted`, `resumed_run_counts_its_spend` and `answered_run_counts_its_spend` each reported "1 passed".

     The claim: With `counted` in `crates/agconflo-runner/src/runner.rs` altered (only there) to price `tokens_in` of the top record and of every record under `<record>.invoked/` at any depth, a run interrupted after its middle step invoked a workflow that asked a million-for-a-million priced model once (the 2 spent held only in the invoked record, the top record giving none) resumed under a spending cap of 2 is refused with the spending limit and sends no request.

     The command, run on a copy of the project:

     set -u
     RUN=crates/agconflo-runner/src/runner.rs

     cat >> "$RUN" <<'PROBE_TEST'

     #[cfg(test)]
     #[test]
     fn probe_invoked_spend_counted() {
         let scratch = Scratch::new("probe_invoked_spend_counted");
         // The stage workflow's one step asks a model: one token each way, two at a million.
         stage(&scratch, "stage", &["ask"], 20, &[], "");
         invoking(&scratch, 20, "");
         scratch.write(
             "flow.toml",
             "name = \"invoking\"\noutput = \"third\"\n\n[instances.first]\nnode_type = \"begin\"\n\n[instances.second]\nnode_type = \"staged\"\nbindings = { first = \"first\" }\n\n[instances.third]\nnode_type = \"ask\"\nbindings = { before = \"second\" }\n",
         );
         let manifest = scratch.path("manifest.toml");
         let once = Stub::answering_then_holding("M", 1);
         let starting = scratch.write(
             "start.toml",
             format!(
                 "spend = 100\n\n[models]\nhelping = {{ model = \"openai::helper\", endpoint = \"{}\", price = {{ input = 1000000, output = 1000000 }} }}\n[roles]\nhelping = [\"helping\"]\n",
                 once.base
             ),
         );
         let record = scratch.path("run.toml");
         let arguments = brief("x");
         let sources = Sources {
             manifest: &manifest,
             models: Some(&starting),
             grants: None,
         };
         // Interrupted once the invoked run's call was answered and the run's own ask held.
         runtime().block_on(async {
             tokio::select! {
                 stopped = start(sources, &record, &arguments) => panic!("expected the run to wait on the model, got {stopped:?}"),
                 () = async {
                     while once.requests().len() < 2 {
                         tokio::time::sleep(std::time::Duration::from_millis(5)).await;
                     }
                 } => {}
             }
         });
         let shown = |text: &str| {
             tokens_in(text)
                 .unwrap_or_default()
                 .into_iter()
                 .map(|(model, tokens)| format!("{model} {tokens:?}"))
                 .collect::<Vec<String>>()
         };
         println!(
             "PROBE requests made before the interrupt: {}",
             once.requests().len()
         );
         let top = std::fs::read_to_string(&record).expect("the record");
         println!("PROBE the top record names: {:?}", shown(&top));
         for (at, text) in records_of(&record) {
             if at.as_path() != record {
                 println!(
                     "PROBE the invoked record {} names: {:?}",
                     at.display(),
                     shown(&text)
                 );
             }
         }
         let fresh = Stub::answering("M");
         let resuming = scratch.write(
             "resume.toml",
             format!(
                 "spend = 2\n\n[models]\nhelping = {{ model = \"openai::helper\", endpoint = \"{}\", price = {{ input = 1000000, output = 1000000 }} }}\n[roles]\nhelping = [\"helping\"]\n",
                 fresh.base
             ),
         );
         let sources = Sources {
             manifest: &manifest,
             models: Some(&resuming),
             grants: None,
         };
         let resumed = format!("{:?}", runtime().block_on(resume(sources, &record)));
         println!("PROBE the resume came to: {resumed}");
         println!("PROBE requests the resume sent: {}", fresh.requests().len());
         println!(
             "PROBE refused with the spending limit: {}",
             resumed.contains("SpendLimit")
         );
         println!(
             "PROBE the resume sent no request: {}",
             fresh.requests().is_empty()
         );
     }
     PROBE_TEST

     echo "=== BEFORE: counted as it stands, the top record alone ==="
     cargo test -p agconflo-runner --lib probe_invoked_spend_counted -- --nocapture > probe-before.txt 2>&1
     echo "before cargo exit: $?"
     grep -E 'PROBE |test result|test runner::|^error' probe-before.txt

     cat > probe-old-fn.txt <<'OLDFN'
     fn counted(models: &ModelMap, record: &str) -> Result<(), Refusal> {
         let roster = models.roster();
         let mut spent = 0.0;
         for (model, tokens) in tokens_in(record).unwrap_or_default() {
             if !roster.defines(&model) {
                 return Err(Refusal::UnknownModel { model });
             }
             if let (Some(price), Some(tokens)) = (roster.price(&model), tokens) {
                 spent += price.of(tokens);
             }
         }
         roster.spend(spent);
         Ok(())
     }
     OLDFN

     cat > probe-new-fn.txt <<'NEWFN'
     fn counted(models: &ModelMap, record: &Path) -> Result<(), Refusal> {
         let roster = models.roster();
         let mut spent = 0.0;
         let mut pending: Vec<PathBuf> = vec![record.to_path_buf(), invoked_folder(record)];
         while let Some(at) = pending.pop() {
             let texts: Vec<String> = if at.is_dir() {
                 let mut found = Vec::new();
                 if let Ok(entries) = std::fs::read_dir(&at) {
                     for entry in entries.flatten() {
                         let path = entry.path();
                         if path.is_dir() {
                             pending.push(path);
                         } else if let Ok(text) = std::fs::read_to_string(&path) {
                             found.push(text);
                         }
                     }
                 }
                 found
             } else {
                 std::fs::read_to_string(&at)
                     .map(|text| vec![text])
                     .unwrap_or_default()
             };
             for text in texts {
                 for (model, tokens) in tokens_in(&text).unwrap_or_default() {
                     if !roster.defines(&model) {
                         return Err(Refusal::UnknownModel { model });
                     }
                     if let (Some(price), Some(tokens)) = (roster.price(&model), tokens) {
                         spent += price.of(tokens);
                     }
                 }
             }
         }
         roster.spend(spent);
         Ok(())
     }
     NEWFN

     cat > probe-patch.pl <<'PERL'
     use strict;
     use warnings;
     my $path = 'crates/agconflo-runner/src/runner.rs';
     open(my $fh, '<', $path) or die "open: $!";
     local $/;
     my $s = <$fh>;
     close $fh;
     sub slurp { my ($f) = @_; open(my $h, '<', $f) or die "open $f: $!"; local $/; my $t = <$h>; close $h; return $t; }
     sub replace_once {
         my ($old, $new) = @_;
         my $count = () = $s =~ /\Q$old\E/g;
         die "expected one occurrence, found $count\n" unless $count == 1;
         $s =~ s/\Q$old\E/$new/;
     }
     replace_once(slurp('probe-old-fn.txt'), slurp('probe-new-fn.txt'));
     replace_once(
     "/// The run's spending counted as what the model calls the record `record`
     /// holds cost at the prices of `models`, or the refusal of a record naming a
     /// model `models` does not define. A record that cannot be read adds nothing.",
     "/// The run's spending counted as what the model calls the record `record` and
     /// every record under its `.invoked` folder hold cost at the prices of
     /// `models`, or the refusal of a record naming a model `models` does not
     /// define. A record that cannot be read adds nothing.");
     replace_once('counted(&models, &text)?;', 'counted(&models, record)?;');
     replace_once('counted(&models, &held)?;', 'counted(&models, record)?;');
     replace_once('counted(&paid, &text).expect("defined");', 'counted(&paid, &record).expect("defined");');
     replace_once('counted(&dearer, &text).expect("defined");', 'counted(&dearer, &record).expect("defined");');
     replace_once('counted(&free, &text).expect("defined");', 'counted(&free, &record).expect("defined");');
     replace_once('counted(&behind, &text).expect("defined");', 'counted(&behind, &record).expect("defined");');
     replace_once('counted(&paid, "not a record").expect("nothing to refuse");', 'counted(&paid, &scratch.path("missing.toml")).expect("nothing to refuse");');
     open(my $out, '>', $path) or die "open out: $!";
     print $out $s;
     close $out;
     print "patched counted and its call sites\n";
     PERL

     perl probe-patch.pl || { echo 'PATCH FAILED'; exit 1; }
     git --no-pager diff --stat

     echo "=== AFTER: counted reading the top record and every record under its .invoked folder ==="
     cargo test -p agconflo-runner --lib probe_invoked_spend_counted -- --nocapture > probe-after.txt 2>&1
     echo "after cargo exit: $?"
     grep -E 'PROBE |test result|test runner::|^error' probe-after.txt

     for t in recorded_spend_counted resumed_run_counts_its_spend answered_run_counts_its_spend; do
         cargo test -p agconflo-runner --lib "$t" > "probe-$t.txt" 2>&1
         echo "sanity $t exit: $?"
         grep -E 'test result|^error' "probe-$t.txt"
     done

     echo "=== VERDICT ==="
     b_ref=$(grep -o 'PROBE refused with the spending limit: .*' probe-before.txt | awk '{print $NF}')
     b_sent=$(grep -o 'PROBE the resume sent no request: .*' probe-before.txt | awk '{print $NF}')
     a_ref=$(grep -o 'PROBE refused with the spending limit: .*' probe-after.txt | awk '{print $NF}')
     a_sent=$(grep -o 'PROBE the resume sent no request: .*' probe-after.txt | awk '{print $NF}')
     echo "before the change: refused with the spending limit=$b_ref, sent no request=$b_sent"
     echo "after the change: refused with the spending limit=$a_ref, sent no request=$a_sent"
     if [ "$a_ref" = "true" ] && [ "$a_sent" = "true" ] && [ "$b_ref" = "false" ] && [ "$b_sent" = "false" ]; then
         echo "THE CLAIM HOLDS: the altered counted refuses the resume with the spending limit and sends nothing, where the counted as it stands completes it"
     else
         echo "THE CLAIM DID NOT SHOW AS STATED"
     fi

     Expected before it ran: If the claim is true the output will show the patched `counted` in action — PROBE lines with the invoked record carrying the two tokens the top record does not, `PROBE refused with the spending limit: true` and `PROBE the resume sent no request: true` after the change against `false`/`false` before it, the three sanity tests passing (exit 0), and the closing line `THE CLAIM HOLDS: the altered counted refuses the resume with the spending limit and sends nothing, where the counted as it stands completes it`; if the claim is false (any of those four flags comes out otherwise, e.g. the altered `counted` still lets the resume through, spends more, sends a request, or the patch/compile fails first) the same lines print whatever was actually measured and end with `THE CLAIM DID NOT SHOW AS STATED`.

     What it showed of the claim: true

.. evd:: With the record's `elsewhere` event widened to carry the invoked run's model and charged tokens and `tokens_in` listing them, so that `counted` over the top...
   :id: EVD_ISSUE_41_8
   :evd_kind: measurement
   :observed_on: 2026-12-23
   :observation: Before the change and after it alike, probe A's top record stopped mid-invocation held `[]` and `counted` over that text alone charged `0`, with the resumed run "completed" and the stub asked "1 time(s)"; only probe B's settled control...

   What the run on issue 41 wrote down of it::

     Before the change and after it alike, probe A's top record stopped mid-invocation held `[]` and `counted` over that text alone charged `0`, with the resumed run "completed" and the stub asked "1 time(s)"; only probe B's settled control changed, going from holding `[]` and charging `0` and completing with the stub asked once, to holding `[("helping", Some(Tokens { input: 1, output: 1 }))]`, charging `2`, and ending "failed at fourth with SpendLimit" with the stub asked "0 time(s)", while the existing suites reported `6 passed`, `1 passed`, `3 passed`, `1 passed` and `1 passed` with no failures.

     The claim: With the record's `elsewhere` event widened to carry the invoked run's model and charged tokens and `tokens_in` listing them, so that `counted` over the top record's text alone is tried on the issue's shape but with the top run stopped while its middle step's invoked run — which has already spent 2 — is still unsettled and resumed under a `spend` of 2, the claim is that the resumed run is still refused the next priced call with no request sent, i.e. that the top record's text alone counts the tree's spend; the claim is false if the resumed run completes and makes the call, because `spent_elsewhere` writes an `elsewhere` event only when a step settles (run.rs:1917-1931), so a record stopped mid-invocation holds no event carrying that spend however widened the event is.

     The command, run on a copy of the project:

     export CARGO_TARGET_DIR=/work/cache/target

     cat >> crates/agconflo-runner/src/runner.rs <<'PROBE_EOF'

     #[cfg(test)]
     #[test]
     fn probe_elsewhere_carries_invoked_spend() {
         // The issue's shape: the top run's middle step invokes a workflow whose
         // step asks a model priced at a million for a million - one token each
         // way, two for the one call. The top run is stopped while the invoked run
         // has spent 2 and the middle step has not settled, then resumed under a
         // spending limit of 2.
         let scratch = Scratch::new("probe_elsewhere_carries_invoked_spend");
         stage(&scratch, "stage", &["ask", "ask"], 20, &[], "");
         let manifest = invoking(&scratch, 20, "");
         let record = scratch.path("run.toml");
         let inner = scratch.path("run.toml.invoked/2-second.toml");
         let paid = |file: &str, stub: &Stub, spend: u32| {
             scratch.write(
                 file,
                 format!(
                     "spend = {spend}\n\n[models]\nhelping = {{ model = \"openai::helper\", endpoint = \"{}\", price = {{ input = 1000000, output = 1000000 }} }}\n[roles]\nhelping = [\"helping\"]\n",
                     stub.base
                 ),
             )
         };

         // Answered its first request - the invoked run's first ask - and holding
         // the second open: the invoked record keeps that exchange when the run is
         // dropped.
         let holding = Stub::answering_then_holding("M", 1);
         let starting = paid("start.toml", &holding, 100);
         let arguments = brief("x");
         runtime().block_on(async {
             tokio::select! {
                 stopped = start(mapped(&manifest, &starting), &record, &arguments) => {
                     panic!("expected the run held on the stub, got {stopped:?}")
                 }
                 () = async {
                     while holding.requests().len() < 2 {
                         tokio::time::sleep(std::time::Duration::from_millis(5)).await;
                     }
                 } => {}
             }
         });

         let inner_text = std::fs::read_to_string(&inner).expect("the invoked run's record");
         let top_text = std::fs::read_to_string(&record).expect("the record");
         let inner_tokens = tokens_in(&inner_text).expect("the invoked record reads");
         let top_tokens = tokens_in(&top_text).expect("the record reads");
         assert!(
             !inner_tokens.is_empty(),
             "the invoked run's call is in its own record: {inner_tokens:?}"
         );
         println!(
             "probe A | the invoked record holds {inner_tokens:?}, spent_in {:?}",
             spent_in(&inner_text)
         );
         println!("probe A | the top record, stopped mid-invocation, holds {top_tokens:?}");

         let answering = Stub::answering("M");
         let resume_mapping = paid("resume.toml", &answering, 2);
         let models = read_models(&resume_mapping, environment).expect("the mapping reads");
         counted(&models, &top_text).expect("the record counts");
         println!(
             "probe A | counted over the top record's text alone charges {}",
             models.roster().spent()
         );
         let resumed = runtime().block_on(resume(mapped(&manifest, &resume_mapping), &record));
         let verdict = match &resumed {
             Ok(Stopped {
                 outcome: Outcome::Ended(RunEnding::Completed(_)),
                 ..
             }) => "completed".to_owned(),
             Ok(Stopped {
                 outcome: Outcome::Ended(RunEnding::NodeFailed { instance, failure }),
                 ..
             }) => format!("failed at {instance} with {failure:?}"),
             other => format!("stopped as {other:?}"),
         };
         println!(
             "probe A | the resumed run {verdict}; the stub was asked {} time(s) during it",
             answering.requests().len()
         );
         let after_text = std::fs::read_to_string(&record).expect("the record after the resume");
         println!(
             "probe A | the top record after the resume holds {:?}",
             tokens_in(&after_text).expect("it reads")
         );
         let refused = matches!(
             &resumed,
             Ok(Stopped {
                 outcome: Outcome::Ended(RunEnding::NodeFailed {
                     failure: ScriptFailure::SpendLimit,
                     ..
                 }),
                 ..
             })
         );
         if refused && answering.requests().is_empty() {
             println!("probe A | VERDICT: the claim stands - the resumed run was refused the next priced call with no request sent");
         } else {
             println!("probe A | VERDICT: the claim is false - the resumed run was not refused the next priced call with no request sent");
         }
     }

     #[cfg(test)]
     #[test]
     fn probe_elsewhere_control_settled_step() {
         // The control: the same invoked call, but the middle step settles before
         // the run stops - the top record keeps the elsewhere event for it - and
         // the run stops at a person's step with one priced call left. Answered
         // under a spending limit of 2, the next priced call stands or falls on
         // whether the record counts what the invoked run spent.
         let scratch = Scratch::new("probe_elsewhere_control");
         stage(&scratch, "stage", &["ask"], 20, &[], "");
         invoking(&scratch, 20, "");
         scratch.write(
             "flow.toml",
             "name = \"invoking\"\noutput = \"fourth\"\n\n[instances.first]\nnode_type = \"begin\"\n\n[instances.second]\nnode_type = \"staged\"\nbindings = { first = \"first\" }\n\n[instances.third]\nnode_type = \"review\"\nbindings = { before = \"second\" }\n\n[instances.fourth]\nnode_type = \"ask\"\nbindings = { before = \"third\" }\n",
         );
         let manifest = scratch.path("manifest.toml");
         let record = scratch.path("run.toml");
         let paid = |file: &str, stub: &Stub, spend: u32| {
             scratch.write(
                 file,
                 format!(
                     "spend = {spend}\n\n[models]\nhelping = {{ model = \"openai::helper\", endpoint = \"{}\", price = {{ input = 1000000, output = 1000000 }} }}\n[roles]\nhelping = [\"helping\"]\n",
                     stub.base
                 ),
             )
         };

         let asked = Stub::answering("M");
         let starting = paid("start.toml", &asked, 100);
         let stopped = runtime().block_on(start(mapped(&manifest, &starting), &record, &brief("x")));
         assert!(
             matches!(stopped, Ok(Stopped { outcome: Outcome::Awaiting(_), .. })),
             "the run stops at the person's step: {stopped:?}"
         );
         assert_eq!(asked.requests().len(), 1, "the invoked run's one ask");
         let top_text = std::fs::read_to_string(&record).expect("the record");
         println!(
             "probe B | the settled top record holds {:?}",
             tokens_in(&top_text).expect("it reads")
         );
         assert!(
             top_text.contains("elsewhere"),
             "the settled step is recorded with its place"
         );

         let answering = Stub::answering("M");
         let answer_mapping = paid("answer.toml", &answering, 2);
         let models = read_models(&answer_mapping, environment).expect("the mapping reads");
         counted(&models, &top_text).expect("the record counts");
         println!(
             "probe B | counted over the top record's text alone charges {}",
             models.roster().spent()
         );
         let answered = runtime().block_on(answer(
             mapped(&manifest, &answer_mapping),
             &record,
             "third",
             Some("ok"),
             None,
         ));
         let verdict = match &answered {
             Ok(Stopped {
                 outcome: Outcome::Ended(RunEnding::Completed(_)),
                 ..
             }) => "completed".to_owned(),
             Ok(Stopped {
                 outcome: Outcome::Ended(RunEnding::NodeFailed { instance, failure }),
                 ..
             }) => format!("failed at {instance} with {failure:?}"),
             other => format!("stopped as {other:?}"),
         };
         println!(
             "probe B | the answered run {verdict}; the stub was asked {} time(s) during it",
             answering.requests().len()
         );
     }
     PROBE_EOF

     echo "=== BEFORE: the project as it stands ==="
     cargo test -p agconflo-runner --lib probe_ -- --nocapture --test-threads=1 2>&1 | grep -Ev '^\s*(Compiling|Finished|Running)' | tail -20

     cat > probe_patch.pl <<'PERL_EOF'
     use strict;
     use warnings;

     sub slurp { my ($f) = @_; open my $fh, '<', $f or die "open $f: $!"; local $/; my $t = <$fh>; close $fh; return $t; }
     sub spew  { my ($f, $t) = @_; open my $fh, '>', $f or die "write $f: $!"; print $fh $t; close $fh; }

     sub fix_exact {
         my ($file, $from, $to) = @_;
         my $text = slurp($file);
         my $at = index($text, $from);
         die "$file: pattern not found:\n$from\n" if $at < 0;
         die "$file: pattern found more than once:\n$from\n" if index($text, $from, $at + 1) >= 0;
         spew($file, substr($text, 0, $at) . $to . substr($text, $at + length($from)));
     }

     my $core = 'crates/agconflo-core/src/run.rs';
     fix_exact($core,
     '    Elsewhere {
             instance: String,
             performing: Option<String>,
             activations: usize,
             place: String,
         },',
     '    Elsewhere {
             instance: String,
             performing: Option<String>,
             activations: usize,
             place: String,
             models: Vec<(String, Option<Tokens>)>,
         },');
     fix_exact($core,
     '    pub fn spent_elsewhere(
             &mut self,
             activations: usize,
             place: &str,
         ) -> Result<(), NothingOutstanding> {',
     '    pub fn spent_elsewhere(
             &mut self,
             activations: usize,
             place: &str,
             models: Vec<(String, Option<Tokens>)>,
         ) -> Result<(), NothingOutstanding> {');
     fix_exact($core,
     '            activations,
                 place: place.to_owned(),
             });',
     '            activations,
                 place: place.to_owned(),
                 models,
             });');
     {
         my $text = slurp($core);
         my $n = ($text =~ s/spent_elsewhere\((\d+), ("[^"]*")\)/spent_elsewhere($1, $2, Vec::new())/g);
         die "$core: expected 6 call sites, got $n\n" unless $n == 6;
         spew($core, $text);
     }

     my $record = 'crates/agconflo-core/src/record.rs';
     fix_exact($record,
     '    Elsewhere { activations: usize, place: String },',
     '    Elsewhere { activations: usize, place: String, models: Vec<(String, Option<Tokens>)> },');
     fix_exact($record,
     '                Happened::Elsewhere { activations, place } => {
                         if let Err(refusal) = run.spent_elsewhere(*activations, place) {',
     '                Happened::Elsewhere { activations, place, models } => {
                         if let Err(refusal) = run.spent_elsewhere(*activations, place, models.clone()) {');
     fix_exact($record,
     '        Event::Elsewhere {
                 instance,
                 performing,
                 activations,
                 place,
             } => {',
     '        Event::Elsewhere {
                 instance,
                 performing,
                 activations,
                 place,
                 models,
             } => {');
     fix_exact($record,
     '            written.insert("activations", activations.to_string().into());
                 written.insert("place", place.as_str().into());
                 entry["elsewhere"] = value(written);',
     '            written.insert("activations", activations.to_string().into());
                 written.insert("place", place.as_str().into());
                 if !models.is_empty() {
                     let mut listed = toml_edit::Array::new();
                     for (model, tokens) in models {
                         let mut each = InlineTable::new();
                         each.insert("model", model.as_str().into());
                         if let Some(tokens) = tokens {
                             let pair: toml_edit::Array = [tokens.input, tokens.output]
                                 .into_iter()
                                 .map(|count| count.to_string())
                                 .collect();
                             each.insert("tokens", pair.into());
                         }
                         listed.push(each);
                     }
                     written.insert("models", listed.into());
                 }
                 entry["elsewhere"] = value(written);');
     fix_exact($record,
     '            self.only(fields, &key, &["activations", "place"])?;',
     '            self.only(fields, &key, &["activations", "place", "models"])?;');
     fix_exact($record,
     '            let place = self.needed(fields, written.span(), &under("place"))?;
                 Happened::Elsewhere {
                     activations,
                     place: self.string(place, &under("place"))?.to_owned(),
                 }',
     '            let place = self.needed(fields, written.span(), &under("place"))?;
                 let models = if let Some(written) = fields.get("models") {
                     let mut models = Vec::new();
                     let list = ["event", at, "elsewhere", "models"];
                     for (position, item) in self.strings(Some(written), &list)? {
                         let position = position.to_string();
                         let mut entry_key = list.to_vec();
                         entry_key.push(position.as_str());
                         let fields = self.table(&item, &entry_key)?;
                         self.only(fields, &entry_key, &["model", "tokens"])?;
                         let mut model_key = entry_key.clone();
                         model_key.push("model");
                         let model = self.needed(fields, item.span(), &model_key)?;
                         let model = self.string(model, &model_key)?.to_owned();
                         let tokens = if fields.contains_key("tokens") {
                             let mut tokens_key = entry_key.clone();
                             tokens_key.push("tokens");
                             let written = self.needed(fields, item.span(), &tokens_key)?;
                             Some(self.tokens(written, &tokens_key)?)
                         } else {
                             None
                         };
                         models.push((model, tokens));
                     }
                     models
                 } else {
                     Vec::new()
                 };
                 Happened::Elsewhere {
                     activations,
                     place: self.string(place, &under("place"))?.to_owned(),
                     models,
                 }');
     fix_exact($record,
     '    for event in &read.events {
             if let Happened::Exchange(exchange) = &event.what {',
     '    for event in &read.events {
             if let Happened::Elsewhere { models, .. } = &event.what {
                 named.extend(models.iter().cloned());
             }
             if let Happened::Exchange(exchange) = &event.what {');
     {
         my $text = slurp($record);
         my $n = ($text =~ s/spent_elsewhere\((\d+), ("[^"]*")\)/spent_elsewhere($1, $2, Vec::new())/g);
         die "$record: expected 2 call sites, got $n\n" unless $n == 2;
         spew($record, $text);
     }

     my $scripted = 'crates/agconflo-lua/src/scripted.rs';
     fix_exact($scripted,
     '    StartRefusal, Step, WorkflowDefinition,
     };',
     '    StartRefusal, Step, Tokens, WorkflowDefinition,
     };');
     fix_exact($scripted,
     '    pub place: &\'a str,
         /// How the step came out.
         pub came_out: CameOut<\'a>,
     }',
     '    pub place: &\'a str,
         /// The models spent elsewhere and the tokens charged for them.
         pub models: &\'a [(String, Option<Tokens>)],
         /// How the step came out.
         pub came_out: CameOut<\'a>,
     }');
     fix_exact($scripted,
     '            if let Err(NothingOutstanding) =
                     run.spent_elsewhere(elsewhere.activations, elsewhere.place)
                 {',
     '            if let Err(NothingOutstanding) = run.spent_elsewhere(
                     elsewhere.activations,
                     elsewhere.place,
                     elsewhere.models.to_vec(),
                 ) {');
     {
         my $text = slurp($scripted);
         my $n = ($text =~ s/Elsewhere \{\n(\s+)activations:/Elsewhere {\n$1models: &[],\n$1activations:/g);
         die "$scripted: expected 10 construction sites, got $n\n" unless $n == 10;
         spew($scripted, $text);
     }

     my $runner = 'crates/agconflo-runner/src/runner.rs';
     fix_exact($runner,
     '    SignatureFault, StartRefusal, Step, WiringDefect, WorkflowDefinition, budget_in,',
     '    SignatureFault, StartRefusal, Step, Tokens, WiringDefect, WorkflowDefinition, budget_in,');
     fix_exact($runner,
     '    Settled {
             activations: usize,
             place: String,
             came_out: Came,
             unkept: Option<Unkept>,
         },',
     '    Settled {
             activations: usize,
             place: String,
             came_out: Came,
             unkept: Option<Unkept>,
             tokens: Vec<(String, Option<Tokens>)>,
         },');
     fix_exact($runner,
     '                let (activations, place, came, inner_unkept) = match performed {
                         Performed::Settled {
                             activations,
                             place,
                             came_out,
                             unkept,
                         } => (activations, place, came_out, unkept),',
     '                let (activations, place, came, inner_unkept, tokens) = match performed {
                         Performed::Settled {
                             activations,
                             place,
                             came_out,
                             unkept,
                             tokens,
                         } => (activations, place, came_out, unkept, tokens),');
     fix_exact($runner,
     '                    Elsewhere {
                             activations,
                             place: &place,
                             came_out,
                         },',
     '                    Elsewhere {
                             activations,
                             place: &place,
                             models: &tokens,
                             came_out,
                         },');
     fix_exact($runner,
     '                        activations: 0,
                             place,
                             came_out: Came::Failed(',
     '                        activations: 0,
                             place,
                             tokens: Vec::new(),
                             came_out: Came::Failed(');
     fix_exact($runner,
     '            Ok(Performed::Settled {
                     activations: spent.unwrap_or(budget.unwrap_or(0)),
                     place,
                     came_out,
                     unkept,
                 })',
     '            Ok(Performed::Settled {
                     activations: spent.unwrap_or(budget.unwrap_or(0)),
                     place,
                     tokens: tokens_in(&kept.latest).unwrap_or_default(),
                     came_out,
                     unkept,
                 })');

     print "the patch applied\n";
     PERL_EOF

     echo "=== the change: the elsewhere event widened to carry the invoked run's model and charged tokens, tokens_in listing them ==="
     perl probe_patch.pl || exit 1

     echo "=== AFTER: the change made on the copy ==="
     cargo test -p agconflo-runner --lib probe_ -- --nocapture --test-threads=1 2>&1 | grep -Ev '^\s*(Compiling|Finished|Running)' | tail -22

     echo "=== the existing tests of what the change touches ==="
     cargo test -p agconflo-core --lib elsewhere 2>&1 | grep -E 'test result|^error' | head -3
     cargo test -p agconflo-lua --lib spent 2>&1 | grep -E 'test result|^error' | head -3
     cargo test -p agconflo-runner --lib counts_its_spend 2>&1 | grep -E 'test result|^error' | head -3
     cargo test -p agconflo-runner --lib priced_run_not_counted 2>&1 | grep -E 'test result|^error' | head -3
     cargo test -p agconflo-runner --lib invoked_record_beside 2>&1 | grep -E 'test result|^error' | head -3

     Expected before it ran: If true, probe A's last line reads "VERDICT: the claim stands - the resumed run was refused the next priced call with no request sent" (with the verdict showing the resumed run failed at the ask node with ScriptFailure::SpendLimit and the stub asked 0 times, because the mid-invocation stop left no elsewhere event carrying the invoked run's 2 charged tokens); if false, that line instead reads "VERDICT: the claim is false - the resumed run was not refused the next priced call with no request sent" (with the verdict showing the resumed run completed and the stub asked during it, since the widened event and tokens_in counted the settled tree's spend).

     What it showed of the claim: false

.. evd:: on a copy of the project, change `counted` (crates/agconflo-runner/src/runner.rs:918-935) to charge one run-level money figure for the top record and all...
   :id: EVD_ISSUE_41_9
   :evd_kind: measurement
   :observed_on: 2026-12-23
   :observation: Over the unchanged project the resumed run printed "PROBE resume: Err(UnknownModel { model: \"helping\" })", and over the changed one -- with the stimulus firing in both records ("top names [(\"helping\", ...)]", "invoked names...

   What the run on issue 41 wrote down of it::

     Over the unchanged project the resumed run printed "PROBE resume: Err(UnknownModel { model: \"helping\" })", and over the changed one -- with the stimulus firing in both records ("top names [(\"helping\", ...)]", "invoked names [(\"helping\", ...)]"), the resuming mapping not defining helping ("PROBE the resuming mapping defines helping: false") and the control runner::unknown_recorded_model_refused passing before (exit 0) and failing after (exit 101) -- it printed "PROBE resume: Ok(Stopped { outcome: Awaiting(Activation { instance: \"fourth\", ... }) })" instead, while in both cases "PROBE requests sent by the resume: 0" and "the top record byte for byte as it was: true" and "the invoked record byte for byte as it was: true".

     The claim: on a copy of the project, change `counted` (crates/agconflo-runner/src/runner.rs:918–935) to charge one run-level money figure for the top record and all records under its `.invoked/` folder without reading or checking any record's model names, then run a resume of a run whose invoked record holds a call to a priced model the resuming mapping does not define, to show whether the claim "the resumed run still refuses that record, sending nothing and leaving the record file byte for byte as it was" is false — the refusal a stored total, which carries no model names, could not make.

     The command, run on a copy of the project:

     set -u
     for v in $(env | sed -n 's/^\([A-Za-z_]*API_KEY\)=.*$/\1/p'); do eval "unset $v"; done
     export CARGO_TERM_COLOR=never
     R=crates/agconflo-runner/src/runner.rs
     PROBE=runner::probe_stored_total_figure_refusal

     sed -n '/^\/\/\/ The run.s spending counted/,/^}$/p' $R > probe_old.txt

     cat > probe_new.txt <<'NEW_EOF'
     /// The run's spending counted as one figure for what the model calls the record
     /// `record` and every record under its `.invoked` folder at any depth hold, at
     /// the prices of `models`. A record that cannot be read adds nothing; no record's
     /// model names are read or checked against the mapping.
     // @What a resumed run spent counted from its record at the mapping's prices,IMPL_RUNNER_COUNTED,impl,[CREQ_RUNNER_COUNTS_RECORDED_SPEND, CREQ_RUNNER_REFUSES_UNKNOWN_RECORDED_MODEL],[DEC_SPEND_LIMIT_PER_RUN, DEC_RECORD_HOLDS_THE_MODEL]
     fn counted(models: &ModelMap, record: &Path) -> Result<(), Refusal> {
         let roster = models.roster();
         let mut spent = 0.0;
         let mut texts = vec![std::fs::read_to_string(record).unwrap_or_default()];
         every_record_under(&invoked_folder(record), &mut texts);
         for text in texts {
             for (model, tokens) in tokens_in(&text).unwrap_or_default() {
                 if let (Some(price), Some(tokens)) = (roster.price(&model), tokens) {
                     spent += price.of(tokens);
                 }
             }
         }
         roster.spend(spent);
         Ok(())
     }

     /// The text of every file under `folder` and under its folders, at any depth.
     fn every_record_under(folder: &Path, texts: &mut Vec<String>) {
         let Ok(entries) = std::fs::read_dir(folder) else {
             return;
         };
         for entry in entries.flatten() {
             let path = entry.path();
             if path.is_dir() {
                 every_record_under(&path, texts);
             } else if let Ok(text) = std::fs::read_to_string(&path) {
                 texts.push(text);
             }
         }
     }
     NEW_EOF

     cat > probe_apply.pl <<'PL_EOF'
     use strict;
     use warnings;
     my $file = "crates/agconflo-runner/src/runner.rs";
     open(my $fh, "<", $file) or die "open $file: $!";
     my $text = do { local $/; <$fh> };
     close $fh;
     sub slurp { my ($f) = @_; open(my $h, "<", $f) or die "open $f: $!"; my $t = do { local $/; <$h> }; close $h; $t }
     sub replace_once {
         my ($what, $old, $new) = @_;
         my $count = () = $text =~ /\Q$old\E/g;
         die "expected exactly one occurrence of $what, found $count\n" unless $count == 1;
         my $at = index($text, $old);
         substr($text, $at, length($old)) = $new;
         print "replaced: $what\n";
     }
     replace_once("the counted function and its doc", slurp("probe_old.txt"), slurp("probe_new.txt"));
     replace_once("the resume call site", "    counted(&models, &text)?;", "    counted(&models, record)?;");
     replace_once("the answer call site", "    counted(&models, &held)?;", "    counted(&models, record)?;");
     replace_once("recorded_spend_counted at paid", 'counted(&paid, &text).expect("defined");', 'counted(&paid, &record).expect("defined");');
     replace_once("recorded_spend_counted at dearer", 'counted(&dearer, &text).expect("defined");', 'counted(&dearer, &record).expect("defined");');
     replace_once("recorded_spend_counted at free", 'counted(&free, &text).expect("defined");', 'counted(&free, &record).expect("defined");');
     replace_once("recorded_spend_counted at behind", 'counted(&behind, &text).expect("defined");', 'counted(&behind, &record).expect("defined");');
     replace_once("recorded_spend_counted at the unreadable text", 'counted(&paid, "not a record").expect("nothing to refuse");', 'counted(&paid, &scratch.write("junk.toml", "not a record")).expect("nothing to refuse");');
     open(my $out, ">", $file) or die "write $file: $!";
     print $out $text;
     close $out;
     print "the change applied\n";
     PL_EOF

     cat >> $R <<'PROBE_EOF'

     #[cfg(test)]
     #[test]
     fn probe_stored_total_figure_refusal() {
         let scratch = Scratch::new("probe_stored_total_figure_refusal");
         stage(&scratch, "stage", &["ask"], 20, &[], "");
         invoking(&scratch, 20, "");
         scratch.write(
             "flow.toml",
             "name = \"invoking\"\noutput = \"fourth\"\n\n[instances.first]\nnode_type = \"begin\"\n\n[instances.second]\nnode_type = \"staged\"\nbindings = { first = \"first\" }\n\n[instances.third]\nnode_type = \"ask\"\nbindings = { before = \"second\" }\n\n[instances.fourth]\nnode_type = \"review\"\nbindings = { before = \"third\" }\n",
         );
         let manifest = scratch.path("manifest.toml");
         let answering = Stub::answering("M");
         let defining = scratch.write(
             "defining.toml",
             format!(
                 "spend = 100\n\n[models]\nhelping = {{ model = \"openai::helper\", endpoint = \"{}\", price = {{ input = 1000000, output = 1000000 }} }}\n[roles]\nhelping = [\"helping\"]\n",
                 answering.base
             ),
         );
         let record = scratch.path("run.toml");
         let step =
             awaiting(runtime().block_on(start(mapped(&manifest, &defining), &record, &brief("x"))));
         assert_eq!(step.instance(), "fourth", "the run awaits the person at fourth");
         assert_eq!(
             answering.requests().len(),
             2,
             "the invoked step's call and the run's own asked"
         );
         let top = std::fs::read_to_string(&record).expect("the top record");
         let inner_path = scratch.path("run.toml.invoked/2-second.toml");
         let inner = std::fs::read_to_string(&inner_path).expect("the invoked record");
         assert!(top.contains("model = \"helping\""), "the top record names helping");
         assert!(
             inner.contains("model = \"helping\""),
             "the invoked record names helping"
         );
         println!(
             "PROBE stimulus fired: top names {:?}, invoked names {:?}",
             tokens_in(&top).expect("the top reads"),
             tokens_in(&inner).expect("the invoked reads")
         );
         // The resuming mapping does not define helping: the role reaches it as renamed.
         let renaming = scratch.write(
             "renaming.toml",
             format!(
                 "spend = 100\n\n[models]\nrenamed = {{ model = \"openai::helper\", endpoint = \"{}\", price = {{ input = 1000000, output = 1000000 }} }}\n[roles]\nhelping = [\"renamed\"]\n",
                 answering.base
             ),
         );
         let map = read_models(&renaming, |_: &str| None).expect("the mapping reads");
         println!(
             "PROBE the resuming mapping defines helping: {}",
             map.roster().defines("helping")
         );
         let read_all = |paths: &[std::path::PathBuf]| -> Vec<Vec<u8>> {
             paths
                 .iter()
                 .map(|path| std::fs::read(path).expect("a record read"))
                 .collect()
         };
         let watched = [record.clone(), inner_path.clone()];
         let before = read_all(&watched);
         let sent = answering.requests().len();
         let resumed = runtime().block_on(resume(mapped(&manifest, &renaming), &record));
         println!("PROBE resume: {resumed:?}");
         println!(
             "PROBE requests sent by the resume: {}",
             answering.requests().len() - sent
         );
         let after = read_all(&watched);
         println!(
             "PROBE the top record byte for byte as it was: {}",
             before[0] == after[0]
         );
         println!(
             "PROBE the invoked record byte for byte as it was: {}",
             before[1] == after[1]
         );
     }
     PROBE_EOF
     echo "=== probe test appended; extracted block and patch files stand ==="

     echo "=== BEFORE: the project as it stands, counted reading the top record and checking its model names ==="
     cargo test -p agconflo-runner --lib --offline -- --exact --nocapture "$PROBE" > probe_before.out 2>&1
     echo "before cargo exit: $?"
     grep -E '^PROBE|^test result|^error' probe_before.out
     echo "--- control: runner::unknown_recorded_model_refused over the project as it stands"
     cargo test -p agconflo-runner --lib --offline -- --exact runner::unknown_recorded_model_refused > probe_control_before.out 2>&1
     echo "control exit: $?"
     grep -E '^test result' probe_control_before.out

     echo "=== the change: counted charges one figure for the top record and every record under its .invoked/ folder, without reading or checking any record's model names ==="
     perl probe_apply.pl
     echo "change applied exit: $?"
     echo "--- the changed counted:"
     sed -n '/^fn counted(models/,/^}$/p' $R
     echo "--- the two call sites:"
     grep -n 'counted(&models' $R

     echo "=== AFTER: the same resume under the same resuming mapping ==="
     cargo test -p agconflo-runner --lib --offline -- --exact --nocapture "$PROBE" > probe_after.out 2>&1
     echo "after cargo exit: $?"
     grep -E '^PROBE|^test result|^error' probe_after.out
     echo "--- control again: runner::unknown_recorded_model_refused after the change"
     cargo test -p agconflo-runner --lib --offline -- --exact runner::unknown_recorded_model_refused > probe_control_after.out 2>&1
     echo "control exit: $?"
     grep -E '^test result|^error' probe_control_after.out | head -5

     echo "=== VERDICT ==="
     a=$(cat probe_after.out)
     b=$(cat probe_before.out)
     stimulus=no
     echo "$a" | grep -q 'PROBE stimulus fired: top names \[("helping"' && echo "$a" | grep -q 'invoked names \[("helping"' && stimulus=yes
     before_refused=no; echo "$b" | grep -q 'PROBE resume: Err(UnknownModel' && before_refused=yes
     refused=no; echo "$a" | grep -q 'PROBE resume: Err(UnknownModel' && refused=yes
     nothing_sent=no; echo "$a" | grep -q 'PROBE requests sent by the resume: 0$' && nothing_sent=yes
     intact=no
     echo "$a" | grep -q 'PROBE the top record byte for byte as it was: true' && echo "$a" | grep -q 'PROBE the invoked record byte for byte as it was: true' && intact=yes
     echo "stimulus fired (both records hold a priced call to helping, undefined by the resuming mapping): $stimulus"
     echo "before the change the resume refused with UnknownModel: $before_refused"
     echo "after the change the resume refuses the record: $refused"
     echo "after the change it sends nothing: $nothing_sent"
     echo "after the change it leaves every record file byte for byte as it was: $intact"
     if [ "$stimulus" = yes ] && [ "$before_refused" = yes ] && [ "$refused" = yes ] && [ "$nothing_sent" = yes ] && [ "$intact" = yes ]; then
         echo "CLAIM: TRUE - even under the one figure the resumed run still refuses the record, sends nothing and leaves the files as they were"
     else
         echo "CLAIM: FALSE - under the one figure the resumed run does not refuse the record as the claim says (before the change it refused: $before_refused)"
     fi

     Expected before it ran: If it holds, the verdict line will read "CLAIM: TRUE - even under the one figure the resumed run still refuses the record, sends nothing and leaves the files as they were" (all five flags yes: stimulus fired, refusal before the change, refusal after, zero requests sent, both record files byte-for-byte intact); if it does not hold, the same line will read "CLAIM: FALSE - under the one figure the resumed run does not refuse the record as the claim says (before the change it refused: yes)" — printed whenever any one of those flags came out no.

     What it showed of the claim: false

.. evd:: On a copy of the project, edit the `failed` event's handling in `crates/agconflo-core/src/record.rs` -- its writer, its strict reader's key allow-list and...
   :id: EVD_ISSUE_41_10
   :evd_kind: measurement
   :observed_on: 2026-12-23
   :observation: The output showed that before the change `cargo test -p agconflo-core --lib probe_failed_model_without_tokens` exited 101 with `PROBE tokens_in of the record naming its model: Err(RecordFault { line: 18, column: 1, kind: UnexpectedKey {...

   What the run on issue 41 wrote down of it::

     The output showed that before the change `cargo test -p agconflo-core --lib probe_failed_model_without_tokens` exited 101 with `PROBE tokens_in of the record naming its model: Err(RecordFault { line: 18, column: 1, kind: UnexpectedKey { key: ["event", "2", "model"] } })` and the probe failing ("the record reads: Unreadable(...)"), and that after the change the full run exited 0 with "411 passed; 0 failed", `PROBE tokens_in of the record naming its model: Ok([("helping", None)])`, `PROBE the record resumes: it resumes`, `PROBE the resumed run: rest [], parts [("done", "d"), ("lost", "it broke"), ("done", "d")]` and `PROBE written again: tokens_in Ok([("helping", None)]), the model stands: true`.

     The claim: On a copy of the project, edit the `failed` event's handling in `crates/agconflo-core/src/record.rs` — its writer, its strict reader's key allow-list and `tokens_in` — so a kept failure may carry a `model` with no tokens, then run `cargo test -p agconflo-core` once on a record whose kept ceiling-cut failure names a model but reports no tokens, and show that the record reads back with its failure still plain text and `tokens_in` lists that model with no tokens — false if the reader refuses the key, the failure no longer re-takes, or the model is dropped.

     The command, run on a copy of the project:

     set -u
     if [ -d /work/cache/target ]; then export CARGO_TARGET_DIR=/work/cache/target; fi

     echo "=== THE CLAIM ==="
     echo "On a copy of the project, edit the failed event's handling in"
     echo "crates/agconflo-core/src/record.rs - its writer, its strict reader's key allow-list"
     echo "and tokens_in - so a kept failure may carry a model with no tokens, then run"
     echo "cargo test -p agconflo-core once on a record whose kept ceiling-cut failure names a"
     echo "model but reports no tokens, and show that the record reads back with its failure"
     echo "still plain text and tokens_in lists that model with no tokens - false if the reader"
     echo "refuses the key, the failure no longer re-takes, or the model is dropped."
     echo
     echo "=== THE ALTERNATIVE ==="
     echo "Write the model on the kept failure of a ceiling-cut call that reported no tokens,"
     echo "leaving the tokens key out as not known, so tokens_in lists the model with no tokens,"
     echo "a resumed run counts nothing for that call, and the unknown-model refusal still"
     echo "covers the name."
     echo
     echo "Expected: BEFORE, on the project as it stands, the reader refuses the model key on a"
     echo "kept failure (tokens_in an Err, the record unreadable) and the probe fails; AFTER the"
     echo "change, the probe passes: tokens_in Ok([(\"helping\", None)]), the record resumes, its"
     echo "kept failure re-takes as plain text, and the writer writes the model again."
     echo

     echo "=== THE PROBE TEST, added to crates/agconflo-core/src/record.rs ==="
     cat >> crates/agconflo-core/src/record.rs <<'PROBE_EOF'

     // --- probe: a kept failure carrying a model with no tokens ---------------------------

     #[cfg(test)]
     #[test]
     fn probe_failed_model_without_tokens() {
         let workflow = failing_flow();
         let mut source = IdSource::new();
         let mut run = Run::<()>::start(&workflow, Arguments::new(), None, &mut source).expect("sound");
         drive_failing_flow(&mut run, &mut source, false, &mut |_| {});
         let kept = run.record(&source);

         // The kept failure names a model and reports no tokens.
         let mut lines: Vec<&str> = kept.lines().collect();
         let at = lines
             .iter()
             .position(|line| line.starts_with("failed = "))
             .expect("the record keeps its failure");
         lines.insert(at + 1, "model = \"helping\"");
         let named = lines.join("\n");
         assert_ne!(named, kept, "the model key landed beside the failure");

         println!(
             "PROBE tokens_in of the record as it stands: {:?}",
             tokens_in(&kept)
         );
         println!(
             "PROBE tokens_in of the record naming its model: {:?}",
             tokens_in(&named)
         );
         let read = Run::<()>::resume(&workflow, &named);
         println!(
             "PROBE the record resumes: {}",
             match &read {
                 Ok(_) => "it resumes".to_owned(),
                 Err(refusal) => format!("{refusal}"),
             }
         );
         let (mut resumed, mut again) = read.expect("the record reads");
         let (rest, result) = drive_failing_flow(&mut resumed, &mut again, false, &mut |_| {});
         let parts = result.parts();
         println!(
             "PROBE the resumed run: rest {rest:?}, parts {:?}",
             parts
                 .iter()
                 .map(|part| (part.declared_type().as_str(), part.render().into_owned()))
                 .collect::<Vec<_>>()
         );
         assert!(rest.is_empty(), "nothing is offered again");
         assert_eq!(
             (
                 parts[1].declared_type().as_str(),
                 parts[1].render().as_ref(),
                 parts[1].separator()
             ),
             ("lost", "it broke", None),
             "the failure still re-takes as its plain text"
         );
         assert_eq!(
             tokens_in(&named),
             Ok(vec![("helping".to_owned(), None)]),
             "tokens_in lists the model with no tokens"
         );
         let rewritten = resumed.record(&again);
         println!(
             "PROBE written again: tokens_in {:?}, the model stands: {}",
             tokens_in(&rewritten),
             rewritten.contains("model = \"helping\"")
         );
         assert_eq!(
             tokens_in(&rewritten),
             Ok(vec![("helping".to_owned(), None)]),
             "the writer writes the model with the failure again"
         );
     }
     PROBE_EOF
     echo "the probe test is appended"

     echo
     echo "=== BEFORE: the project as it stands ==="
     cargo test -p agconflo-core --lib probe_failed_model_without_tokens -- --nocapture > probe-before.txt 2>&1
     before=$?
     echo "BEFORE cargo exit: $before"
     grep -F 'PROBE' probe-before.txt
     grep -A1 'panicked' probe-before.txt | head -3
     grep -E 'test result:' probe-before.txt

     echo
     echo "=== THE CHANGE on the copy: a kept failure may carry a model with no tokens ==="
     cat > probe-patch.pl <<'PERL_EOF'
     use strict;
     use warnings;

     sub slurp {
         my ($f) = @_;
         open my $fh, '<', $f or die "cannot open $f: $!";
         local $/;
         my $t = <$fh>;
         close $fh;
         $t;
     }

     sub patch {
         my ($file, $old, $new, $at) = @_;
         $at = 1 unless defined $at;
         my $text = slurp($file);
         my $found = () = $text =~ /\Q$old\E/g;
         die "anchor occurs $found times in $file, expected $at:\n$old\n" unless $found == $at;
         $text =~ s/\Q$old\E/$new/g;
         open my $out, '>', $file or die "cannot write $file: $!";
         print $out $text;
         close $out;
         print "patched $file\n";
     }

     my $run = 'crates/agconflo-core/src/run.rs';
     my $rec = 'crates/agconflo-core/src/record.rs';
     my ($o, $n);

     # Event::Failed carries the model a cut call was charged for and its tokens.
     $o = <<'OLD1';
         /// The failure of `activation`, taken as the output of the part it was given or as its pass's
         /// result, and the call whose activation was outstanding beneath it when it failed, if one was.
         Failed {
             activation: Activation,
             performing: Option<String>,
             failure: Context,
         },
     OLD1
     $n = <<'NEW1';
         /// The failure of `activation`, taken as the output of the part it was given or as its pass's
         /// result, and the call whose activation was outstanding beneath it when it failed, if one was.
         /// The model a call cut at its ceiling was charged for, and those tokens where the failure
         /// was kept and they are known.
         Failed {
             activation: Activation,
             performing: Option<String>,
             failure: Context,
             model: Option<String>,
             tokens: Option<Tokens>,
         },
     NEW1
     patch($run, $o, $n);

     $o = <<'OLD2';
             self.take_failure(failure, pass);
     OLD2
     $n = <<'NEW2';
             self.take_failure(failure, pass, None, None);
     NEW2
     patch($run, $o, $n);

     $o = <<'OLD3';
         fn take_failure(&mut self, failure: Context, pass: bool) {
     OLD3
     $n = <<'NEW3';
         fn take_failure(
             &mut self,
             failure: Context,
             pass: bool,
             model: Option<String>,
             tokens: Option<Tokens>,
         ) {
     NEW3
     patch($run, $o, $n);

     $o = <<'OLD4';
             self.log.push(Event::Failed {
                 activation: item.activation,
                 performing,
                 failure,
             });
     OLD4
     $n = <<'NEW4';
             self.log.push(Event::Failed {
                 activation: item.activation,
                 performing,
                 failure,
                 model,
                 tokens,
             });
     NEW4
     patch($run, $o, $n);

     $o = <<'OLD5';
         pub(crate) fn refailed(&mut self, recorded: &Context) -> bool {
     OLD5
     $n = <<'NEW5';
         pub(crate) fn refailed(
             &mut self,
             recorded: &Context,
             model: Option<String>,
             tokens: Option<Tokens>,
         ) -> bool {
     NEW5
     patch($run, $o, $n);

     $o = <<'OLD6';
                 self.take_failure(recorded.clone(), pass);
     OLD6
     $n = <<'NEW6';
                 self.take_failure(recorded.clone(), pass, model, tokens);
     NEW6
     patch($run, $o, $n);

     # The test patterns binding the variant whole, open-ended now.
     $o = <<'OLD7';
                 Event::Failed {
                     activation,
                     performing: None,
                     failure,
                 } => Some((
     OLD7
     $n = <<'NEW7';
                 Event::Failed {
                     activation,
                     performing: None,
                     failure,
                     ..
                 } => Some((
     NEW7
     patch($run, $o, $n);

     $o = <<'OLD8';
         let Some(Event::Failed {
             activation,
             performing,
             failure,
         }) = run.log.last()
     OLD8
     $n = <<'NEW8';
         let Some(Event::Failed {
             activation,
             performing,
             failure,
             ..
         }) = run.log.last()
     NEW8
     patch($run, $o, $n, 2);

     $o = <<'OLD9';
                 Event::Failed {
                     activation,
                     performing: None,
                     failure,
                 } if activation.instance() == "verdict" => Some(failure),
     OLD9
     $n = <<'NEW9';
                 Event::Failed {
                     activation,
                     performing: None,
                     failure,
                     ..
                 } if activation.instance() == "verdict" => Some(failure),
     NEW9
     patch($run, $o, $n);

     # The kept failure carries a model with no tokens: reader, replay, tokens_in, writer.
     $o = <<'RECO1';
         /// An item's failure taken as its part's output, and its activation's inputs ordered by
         /// parameter.
         Failed {
             context: ContextId,
             inputs: Vec<(String, ContextId)>,
         },
     RECO1
     $n = <<'RECN1';
         /// An item's failure taken as its part's output, and its activation's inputs ordered by
         /// parameter, and the model a cut call was charged for with its tokens where the failure
         /// was kept and they are known.
         Failed {
             context: ContextId,
             inputs: Vec<(String, ContextId)>,
             model: Option<String>,
             tokens: Option<Tokens>,
         },
     RECN1
     patch($rec, $o, $n);

     $o = <<'RECO2';
                     Happened::Failed { context, inputs } => {
     RECO2
     $n = <<'RECN2';
                     Happened::Failed {
                         context,
                         inputs,
                         model,
                         tokens,
                     } => {
     RECN2
     patch($rec, $o, $n);

     $o = <<'RECO3';
                         if !run.refailed(&read.contexts[context]) {
     RECO3
     $n = <<'RECN3';
                         if !run.refailed(&read.contexts[context], model.clone(), *tokens) {
     RECN3
     patch($rec, $o, $n);

     $o = <<'RECO4';
             } else if let Some(failed) = event.get("failed") {
                 self.only(
                     event,
                     &["event", at],
                     &["instance", "performing", "failed", "inputs"],
                 )?;
                 let written = self.needed(event, place, &["event", at, "inputs"])?;
                 let mut inputs = inputs_of(written, &["event", at, "inputs"])?;
                 inputs.sort_by(|a, b| a.0.cmp(&b.0));
                 Happened::Failed {
                     context: known(failed, &["event", at, "failed"])?,
                     inputs,
                 }
     RECO4
     $n = <<'RECN4';
             } else if let Some(failed) = event.get("failed") {
                 self.only(
                     event,
                     &["event", at],
                     &["instance", "performing", "failed", "model", "tokens", "inputs"],
                 )?;
                 let written = self.needed(event, place, &["event", at, "inputs"])?;
                 let mut inputs = inputs_of(written, &["event", at, "inputs"])?;
                 inputs.sort_by(|a, b| a.0.cmp(&b.0));
                 let model = match event.get("model") {
                     None => None,
                     Some(item) => Some(self.string(item, &["event", at, "model"])?.to_owned()),
                 };
                 let tokens = match event.get("tokens") {
                     None => None,
                     Some(item) => Some(self.tokens(item, &["event", at, "tokens"])?),
                 };
                 Happened::Failed {
                     context: known(failed, &["event", at, "failed"])?,
                     inputs,
                     model,
                     tokens,
                 }
     RECN4
     patch($rec, $o, $n);

     $o = <<'RECO5';
                 if let Some(model) = exchange.model() {
                     named.push((model.to_owned(), exchange.tokens()));
                 }
             }
         }
         Ok(named)
     RECO5
     $n = <<'RECN5';
                 if let Some(model) = exchange.model() {
                     named.push((model.to_owned(), exchange.tokens()));
                 }
             }
             if let Happened::Failed {
                 model: Some(model),
                 tokens,
                 ..
             } = &event.what
             {
                 named.push((model.clone(), *tokens));
             }
         }
         Ok(named)
     RECN5
     patch($rec, $o, $n);

     $o = <<'RECO6';
             Event::Failed {
                 activation,
                 performing,
                 failure,
             } => {
                 entry["instance"] = value(activation.instance());
                 if let Some(call) = performing {
                     entry["performing"] = value(call);
                 }
                 entry["failed"] = value(id(failure));
                 entry["inputs"] = value(inputs(activation.inputs()));
             }
     RECO6
     $n = <<'RECN6';
             Event::Failed {
                 activation,
                 performing,
                 failure,
                 model,
                 tokens,
             } => {
                 entry["instance"] = value(activation.instance());
                 if let Some(call) = performing {
                     entry["performing"] = value(call);
                 }
                 entry["failed"] = value(id(failure));
                 if let Some(model) = model {
                     entry["model"] = value(model.as_str());
                 }
                 if let Some(tokens) = tokens {
                     let pair: toml_edit::Array = [tokens.input, tokens.output]
                         .into_iter()
                         .map(|count| count.to_string())
                         .collect();
                     entry["tokens"] = value(pair);
                 }
                 entry["inputs"] = value(inputs(activation.inputs()));
             }
     RECN6
     patch($rec, $o, $n);

     print "the change is made on the copy\n";
     PERL_EOF
     perl probe-patch.pl
     patched=$?
     echo "patch exit: $patched"
     if [ "$patched" -ne 0 ]; then
       echo "the change did not land; the facts printed above are all there is"
       exit 1
     fi
     git diff --stat

     echo
     echo "=== AFTER: cargo test -p agconflo-core once ==="
     cargo test -p agconflo-core -- --nocapture > probe-after.txt 2>&1
     after=$?
     echo "AFTER cargo exit: $after"
     grep -F 'PROBE' probe-after.txt
     grep -F 'probe_failed_model_without_tokens ... ok' probe-after.txt || true
     grep -E 'test result:' probe-after.txt

     echo
     echo "=== WHAT THE EXPERIMENT SHOWS ==="
     if [ "$after" -eq 0 ] \
       && grep -qF 'probe_failed_model_without_tokens ... ok' probe-after.txt \
       && grep -qF 'PROBE tokens_in of the record naming its model: Ok([("helping", None)])' probe-after.txt \
       && grep -qF 'PROBE written again: tokens_in Ok([("helping", None)]), the model stands: true' probe-after.txt \
       && grep -qF 'PROBE the resumed run: rest [], parts [("done", "d"), ("lost", "it broke"), ("done", "d")]' probe-after.txt; then
       echo "VERDICT: the claim holds. On the copy the failed event's writer, its strict reader's"
       echo "key allow-list and tokens_in were changed so a kept failure may carry a model with"
       echo "no tokens, and cargo test -p agconflo-core run once passes with the probe: the"
       echo "record whose kept failure names a model and reports no tokens reads back with its"
       echo "failure still plain text, tokens_in lists the model with no tokens, the reader does"
       echo "not refuse the key, the failure re-takes, and the writer writes the model again."
     else
       echo "VERDICT: the claim does not hold with the change made, or the experiment did not"
       echo "come out cleanly; the facts printed above are all there is."
     fi

     Expected before it ran: If true, output shows BEFORE failing (tokens_in an Err on the record naming its model, a panic at read.expect, non-zero BEFORE cargo exit), then "patch exit: 0" and "the change is made on the copy", then AFTER cargo exit 0 with "probe_failed_model_without_tokens ... ok", PROBE lines giving Ok([("helping", None)]), the resumed run "rest [], parts [("done", "d"), ("lost", "it broke"), ("done", "d")]" and the model standing true, ending "VERDICT: the claim holds"; if false, either a perl anchor's occurrence count mismatches so it prints "the change did not land" and exits 1 with no AFTER section, or AFTER gives a non-zero exit, a missing ok line, or PROBE lines unlike the greps — each ending "VERDICT: the claim does not hold…".

     What it showed of the claim: true

.. evd:: Add, beside `cut_call_counted_then_failed` in `crates/agconflo-lua/src/host.rs`, one test that gives a priced, capped model the stub's raw chat-completions...
   :id: EVD_ISSUE_41_11
   :evd_kind: measurement
   :observed_on: 2026-12-23
   :observation: Running `cargo test -p agconflo-lua` on the appended test exited 0 with "173 passed; 0 failed", printing `PROBE failure: ModelFailed(Ceiling { role: "drafting", model: "openai::m", ceiling: 64, tokens: None })`, `PROBE spent: 0` and...

   What the run on issue 41 wrote down of it::

     Running `cargo test -p agconflo-lua` on the appended test exited 0 with "173 passed; 0 failed", printing `PROBE failure: ModelFailed(Ceiling { role: "drafting", model: "openai::m", ceiling: 64, tokens: None })`, `PROBE spent: 0` and `PROBE requests: 1`, and showing both `test host::cut_call_counted_then_failed ... ok` and `test host::cut_call_with_no_tokens_reported ... ok`.

     The claim: Add, beside `cut_call_counted_then_failed` in `crates/agconflo-lua/src/host.rs`, one test that gives a priced, capped model the stub's raw chat-completions body `{"choices":[{"index":0,"finish_reason":"length","message":{"role":"assistant","content":"x"}}]}` with no `usage` field and runs the calling script once (`cargo test` there, the existing cut test still passing): the claim is that the call fails as `ModelFailure::Ceiling` naming the model with `tokens: None` and the roster has spent 0 — so a ceiling cut that reported no tokens is charged nothing and names only its model, which is what makes writing neither model nor tokens on its kept failure leave a resumed run counting exactly what the tree spent.

     The command, run on a copy of the project:

     set -u
     if [ -d /work/cache/target ]; then export CARGO_TARGET_DIR=/work/cache/target; fi

     echo "=== THE CLAIM ==="
     echo "Add, beside cut_call_counted_then_failed in crates/agconflo-lua/src/host.rs, one test that"
     echo "gives a priced, capped model the stub's raw chat-completions body"
     echo '{"choices":[{"index":0,"finish_reason":"length","message":{"role":"assistant","content":"x"}}]}'
     echo "with no usage field and runs the calling script once (cargo test there, the existing cut test"
     echo "still passing): the call fails as ModelFailure::Ceiling naming the model with tokens: None"
     echo "and the roster has spent 0 - a ceiling cut that reported no tokens is charged nothing and"
     echo "names only its model."
     echo
     echo "=== THE TEST, appended to crates/agconflo-lua/src/host.rs ==="
     cat >> crates/agconflo-lua/src/host.rs <<'PROBE_EOF'

     #[cfg(test)]
     #[test]
     fn cut_call_with_no_tokens_reported() {
         let body = r#"{"choices":[{"index":0,"finish_reason":"length","message":{"role":"assistant","content":"x"}}]}"#;
         let price = crate::Price {
             input: 1_000_000.0,
             output: 1_000_000.0,
         };
         let stub = crate::models::Stub::sending(body);
         let roster = drafting(&stub)
             .priced("openai::m", price)
             .capped("openai::m", 64)
             .spending_at_most(5.0);
         let failure = first_fails_calling(&asking_times(1), &roster);
         println!("PROBE failure: {failure:?}");
         println!("PROBE spent: {}", roster.spent());
         println!("PROBE requests: {}", stub.requests().len());
         match failure {
             ScriptFailure::ModelFailed(crate::ModelFailure::Ceiling { model, ceiling, tokens, .. }) => {
                 println!("PROBE model: {model}, ceiling: {ceiling}, tokens: {tokens:?}");
                 assert_eq!((model.as_str(), ceiling), ("openai::m", 64));
                 assert!(tokens.is_none(), "the body reported no usage: {tokens:?}");
             }
             other => panic!("a ceiling cut that reported no tokens fails as such, not {other:?}"),
         }
         assert_eq!(
             roster.spent(),
             0.0,
             "a cut call that reported no tokens is charged nothing"
         );
         assert_eq!(stub.requests().len(), 1, "the calling script ran once");
     }
     PROBE_EOF
     echo "the test is appended"
     echo
     echo "=== cargo test -p agconflo-lua ==="
     cargo test -p agconflo-lua -- --nocapture > probe-lua.txt 2>&1
     exit_code=$?
     echo "cargo exit: $exit_code"
     grep -F 'PROBE' probe-lua.txt
     grep -E 'test host::(cut_call_with_no_tokens_reported|cut_call_counted_then_failed) \.\.\.' probe-lua.txt
     grep -E 'test result:' probe-lua.txt
     echo
     echo "=== WHAT THE EXPERIMENT SHOWS ==="
     if grep -qF 'test host::cut_call_with_no_tokens_reported ... ok' probe-lua.txt \
       && grep -qF 'test host::cut_call_counted_then_failed ... ok' probe-lua.txt; then
       echo "VERDICT: the claim holds. The test passes on the project as it stands (cargo exit $exit_code):"
       echo "the priced, capped model given a finish_reason length body with no usage fails the call as"
       echo "ModelFailure::Ceiling naming openai::m with tokens None, the roster has spent 0 and the"
       echo "calling script ran once, while the existing cut_call_counted_then_failed still passes."
     else
       echo "VERDICT: the claim does not hold, or the experiment did not come out cleanly; the facts"
       echo "printed above (cargo exit $exit_code, the PROBE lines and the test result lines) are all"
       echo "there is."
     fi

     Expected before it ran: If the claim is true the output will show the PROBE lines (a `ModelFailed(Ceiling { model: "openai::m", ceiling: 64, tokens: None, … })`, `spent: 0`, `requests: 1`), both `test host::cut_call_with_no_tokens_reported ... ok` and `test host::cut_call_counted_then_failed ... ok`, a `test result:` line with no failures, `cargo exit: 0` and the verdict line saying the claim holds; if it is false the greps will show fewer than both "ok" lines — typically `cargo exit: 101` with the new test failing to compile (missing `drafting`/`priced`/`capped`/`spending_at_most`/`asking_times`/`first_fails_calling` helpers, `Stub::sending`/`requests()`/`spent()`, `Price` fields or a differently-named `Ceiling` variant), or a panic asserting some other failure variant, ceiling or non-zero spend — and the verdict line will instead say the claim does not hold or the experiment did not come out cleanly, leaving only the exit code, whatever PROBE lines and `test result:` lines were printed.

     What it showed of the claim: true

.. evd:: change `counted` (crates/agconflo-runner/src/runner.rs:922) so that, over the top record, it also sums `tokens_in(text).unwrap_or_default()` for every...
   :id: EVD_ISSUE_41_12
   :evd_kind: measurement
   :observed_on: 2026-12-23
   :observation: Before the change the probe test `invoked_spend_counted_on_resume` failed with "left: 0.0 right: 2.0" at runner.rs:2448 (cargo test exit status 101), and after `counted` was given `record` and made to chain...

   What the run on issue 41 wrote down of it::

     Before the change the probe test `invoked_spend_counted_on_resume` failed with "left: 0.0 right: 2.0" at runner.rs:2448 (cargo test exit status 101), and after `counted` was given `record` and made to chain `texts_under(&invoked_folder(record))` (with 88 insertions and 14 deletions in runner.rs) both that test and `recorded_spend_counted` passed, each exit status 0.

     The claim: change `counted` (crates/agconflo-runner/src/runner.rs:922) so that, over the top record, it also sums `tokens_in(text).unwrap_or_default()` for every record file under `<record>.invoked/` at any depth — the alternative's skipping — and run one resume test whose `.invoked/` folder holds a readable record with a priced million-for-a-million exchange beside a file that is no record, where the claim is that the resume proceeds without refusal and the roster's spent is exactly the readable record's 2, the unreadable file adding nothing, as `recorded_spend_counted` already pins for a top record that is no record.

     The command, run on a copy of the project:

     set -u

     cat > probe_test.txt <<'PROBE_TEST_EOF'
     #[cfg(test)]
     #[test]
     fn invoked_spend_counted_on_resume() {
         let scratch = Scratch::new("invoked_spend_counted_on_resume");
         // The top run makes no model call: its record holds no exchange.
         let manifest = project(&scratch, "add", 5);
         let record = scratch.path("run.toml");
         assert_eq!(
             completed(runtime().block_on(start(plain(&manifest), &record, &brief("x")))),
             "x+a+c+c"
         );

         // The record of a run below: one call at a million for a million, worth two.
         let below = Scratch::new("invoked_spend_counted_on_resume_below");
         let below_manifest = project(&below, "ask", 5);
         let answering = Stub::answering("M");
         let priced = format!(
             "spend = 100\n\n[models]\nhelping = {{ model = \"openai::helper\", endpoint = \"{}\", price = {{ input = 1000000, output = 1000000 }} }}\n[roles]\nhelping = [\"helping\"]\n",
             answering.base
         );
         let below_paid = below.write("paid.toml", &priced);
         let below_record = below.path("run.toml");
         assert_eq!(
             completed(runtime().block_on(start(
                 mapped(&below_manifest, &below_paid),
                 &below_record,
                 &brief("x")
             ))),
             "M+b+c"
         );
         let invoked = std::fs::read_to_string(&below_record).expect("the record below");

         // The invoked folder beside the top record: one readable record and one no record.
         let folder = scratch.path("run.toml.invoked");
         std::fs::create_dir_all(&folder).expect("the folder");
         std::fs::write(folder.join("2-second.toml"), &invoked).expect("the record");
         std::fs::write(folder.join("3-beside.toml"), "not a record").expect("the file");

         let paid = scratch.write("paid.toml", &priced);
         let (stopped, live) = runtime()
             .block_on(resume_live_in(mapped(&manifest, &paid), &record, |_, _| echoing()))
             .expect("the resume is not refused");
         assert_eq!(completed(Ok(stopped)), "x+a+c+c");
         assert_eq!(
             live.models.roster().spent(),
             2.0,
             "the record below counted, the file that is no record adding nothing"
         );
         drop(live);
     }
     PROBE_TEST_EOF

     cat > probe_counted.txt <<'PROBE_COUNTED_EOF'
     fn counted(models: &ModelMap, record: &Path, text: &str) -> Result<(), Refusal> {
         let roster = models.roster();
         let mut spent = 0.0;
         let below = texts_under(&invoked_folder(record));
         let mut texts = std::iter::once(text).chain(below.iter().map(String::as_str));
         for held in texts {
             for (model, tokens) in tokens_in(held).unwrap_or_default() {
                 if !roster.defines(&model) {
                     return Err(Refusal::UnknownModel { model });
                 }
                 if let (Some(price), Some(tokens)) = (roster.price(&model), tokens) {
                     spent += price.of(tokens);
                 }
             }
         }
         roster.spend(spent);
         Ok(())
     }

     /// The text of every file under `folder` at any depth, in the order they were
     /// found; a file that cannot be read adds nothing.
     fn texts_under(folder: &Path) -> Vec<String> {
         let mut texts = Vec::new();
         let Ok(entries) = std::fs::read_dir(folder) else {
             return texts;
         };
         let mut paths: Vec<PathBuf> = entries.flatten().map(|entry| entry.path()).collect();
         paths.sort();
         for path in paths {
             if path.is_dir() {
                 texts.extend(texts_under(&path));
             } else if let Ok(text) = std::fs::read_to_string(&path) {
                 texts.push(text);
             }
         }
         texts
     }
     PROBE_COUNTED_EOF

     F=crates/agconflo-runner/src/runner.rs

     # --- place the probe test after recorded_spend_counted -----------------------
     anchor=$(grep -n '"an unreadable record adds nothing"' $F | cut -d: -f1)
     [ -n "$anchor" ] || { echo "no anchor for the test"; exit 1; }
     end=$((anchor + 2))
     [ "$(sed -n "${end}p" $F)" = "}" ] || { echo "the anchor block does not end at line $end"; exit 1; }
     { head -n "$end" $F; echo; cat probe_test.txt; tail -n +"$((end + 1))" $F; } > probe_runner.rs
     mv probe_runner.rs $F
     grep -n "fn invoked_spend_counted_on_resume" $F || { echo "the test was not inserted"; exit 1; }

     echo
     echo "== phase A: the probe test run on the code as it stands =="
     out=$(cargo test --offline -p agconflo-runner --lib invoked_spend_counted_on_resume 2>&1)
     status_a=$?
     printf '%s\n' "$out" | sed -n '/running [0-9]* test/,$p'
     echo "cargo test exit status: $status_a"
     if ! printf '%s\n' "$out" | grep -q "running"; then
       echo "(no test ran; the end of the output follows)"
       printf '%s\n' "$out" | tail -n 30
       exit 1
     fi

     # --- the change: counted sums every readable record under the invoked folder -
     start=$(grep -n '^fn counted(models: &ModelMap, record: &str)' $F | cut -d: -f1)
     [ -n "$start" ] || { echo "no counted function"; exit 1; }
     end=$(awk -v s="$start" 'NR >= s && /^}$/ { print NR; exit }' $F)
     [ -n "$end" ] || { echo "no end for counted"; exit 1; }
     { head -n "$((start - 1))" $F; cat probe_counted.txt; tail -n +"$((end + 1))" $F; } > probe_runner.rs
     mv probe_runner.rs $F
     sed -i 's/counted(&models, &text)?;/counted(\&models, record, \&text)?;/' $F
     sed -i 's/counted(&models, &held)?;/counted(\&models, record, \&held)?;/' $F
     sed -i 's/counted(&paid, &text)/counted(\&paid, \&record, \&text)/' $F
     sed -i 's/counted(&dearer, &text)/counted(\&dearer, \&record, \&text)/' $F
     sed -i 's/counted(&free, &text)/counted(\&free, \&record, \&text)/' $F
     sed -i 's/counted(&behind, &text)/counted(\&behind, \&record, \&text)/' $F
     sed -i 's/counted(&paid, "not a record")/counted(\&paid, \&record, "not a record")/' $F

     echo
     echo "== the change as made =="
     grep -n "fn counted(models: &ModelMap" $F
     grep -n "fn texts_under" $F
     grep -n "counted(&models, record" $F
     git --no-pager diff --stat 2>/dev/null | tail -2

     echo
     echo "== phase B: the same probe test after the change =="
     out=$(cargo test --offline -p agconflo-runner --lib invoked_spend_counted_on_resume 2>&1)
     status_b=$?
     printf '%s\n' "$out" | sed -n '/running [0-9]* test/,$p'
     echo "cargo test exit status: $status_b"
     if ! printf '%s\n' "$out" | grep -q "running"; then
       echo "(no test ran; the end of the output follows)"
       printf '%s\n' "$out" | tail -n 30
       exit 1
     fi

     echo
     echo "== phase B also: recorded_spend_counted, which pins the top record =="
     out=$(cargo test --offline -p agconflo-runner --lib recorded_spend_counted 2>&1)
     status_c=$?
     printf '%s\n' "$out" | sed -n '/running [0-9]* test/,$p'
     echo "cargo test exit status: $status_c"

     echo
     echo "== summary =="
     echo "phase A, before the change: exit $status_a"
     echo "phase B, after the change: probe test exit $status_b, recorded_spend_counted exit $status_c"

     Expected before it ran: If the claim holds, the output will show phase A's `cargo test` failing against the unchanged `counted` (exit status non‑zero, the assertion `spent == 2.0` unmet because the `.invoked/` records are not summed), and then after the edit phase B printing a passing run with exit status 0 plus `recorded_spend_counted` also passing with exit status 0 in the summary; if the claim does not hold, phase B will not be green either — either the crate fails to compile once `counted` takes `record` (mismatched `&str`/`&Path` at the sed‑rewritten call sites, or a missing `invoked_folder`/unimported `PathBuf`), so no test runs and the script prints the output tail and leaves with status 1 before reaching `recorded_spend_counted`, or the test runs and fails with the same symptom as phase A, leaving phases A and B indistinguishable and the change unproven.

     What it showed of the claim: true

.. evd:: With `counted` in `crates/agconflo-runner/src/runner.rs` altered in its one place (about twenty lines) so that, over the top record and every record under...
   :id: EVD_ISSUE_41_13
   :evd_kind: measurement
   :observed_on: 2026-12-23
   :observation: Over the project as it stood the same resume came out `Stopped { outcome: Ended(Completed(Context { ... text: "x+a+c+c" })) }` and all four named tests passed, while after counted was altered to walk the `.invoked/` tree the same resume...

   What the run on issue 41 wrote down of it::

     Over the project as it stood the same resume came out `Stopped { outcome: Ended(Completed(Context { ... text: "x+a+c+c" })) }` and all four named tests passed, while after counted was altered to walk the `.invoked/` tree the same resume came out refused with ".../run.toml.invoked/3-beside.toml: cannot be read: 1:5: not TOML: key with no value, expected `=`" after "the resume sent: 0" and with "every record file byte for byte as it was: true" (the readable record under the folder shown to hold `[("helping", Some(Tokens { input: 1, output: 1 }))]`), and recorded_spend_counted, resumed_run_counts_its_spend, answered_run_counts_its_spend and unknown_recorded_model_refused each still reported "test result: ok. 1 passed".

     The claim: With `counted` in `crates/agconflo-runner/src/runner.rs` altered in its one place (about twenty lines) so that, over the top record and every record under `<record>.invoked/` at any depth, a record that cannot be read refuses the run with a refusal naming that record's file while the top record's own text still adds nothing as today, and one run resumed from a top record whose `.invoked/` folder holds a file that is no record beside a readable record holding a priced exchange, the claim is that the resume comes out refused naming that unreadable record's file, having sent no request and left every record file byte for byte as it was, and that `recorded_spend_counted`, `resumed_run_counts_its_spend`, `answered_run_counts_its_spend` and `unknown_recorded_model_refused` still pass.

     The command, run on a copy of the project:

     set -u
     export CARGO_TERM_COLOR=never
     if [ -d /work/cache/target ]; then export CARGO_TARGET_DIR=/work/cache/target; fi
     for v in $(env | sed -n 's/^\([A-Za-z_]*API_KEY[A-Za-z0-9_]*\)=.*$/\1/p'); do eval "unset $v"; done

     echo "== the claim =="
     echo "With counted altered in its one place to walk the top record and every record under"
     echo "<record>.invoked/ at any depth, refusing a record that cannot be read with a refusal"
     echo "naming that record's file while the top record's own text still adds nothing as today:"
     echo "a resume of a top record whose .invoked/ folder holds a file that is no record beside a"
     echo "readable record holding a priced exchange comes out refused naming that unreadable"
     echo "record's file, having sent no request and left every record file byte for byte as it was,"
     echo "and recorded_spend_counted, resumed_run_counts_its_spend, answered_run_counts_its_spend"
     echo "and unknown_recorded_model_refused still pass."

     RUN=crates/agconflo-runner/src/runner.rs

     cat >> "$RUN" <<'PROBE_TEST_EOF'

     #[cfg(test)]
     #[test]
     fn probe_unreadable_invoked_record_refused() {
         let scratch = Scratch::new("probe_unreadable_invoked_record_refused");
         // The top run makes no model call: its record holds no exchange.
         let manifest = project(&scratch, "add", 5);
         let record = scratch.path("run.toml");
         assert_eq!(
             completed(runtime().block_on(start(plain(&manifest), &record, &brief("x")))),
             "x+a+c+c"
         );

         // The record of a run below: one call at a million for a million, worth two.
         let below = Scratch::new("probe_unreadable_invoked_record_refused_below");
         let below_manifest = project(&below, "ask", 5);
         let answering = Stub::answering("M");
         let priced = format!(
             "spend = 100\n\n[models]\nhelping = {{ model = \"openai::helper\", endpoint = \"{}\", price = {{ input = 1000000, output = 1000000 }} }}\n[roles]\nhelping = [\"helping\"]\n",
             answering.base
         );
         let below_paid = below.write("paid.toml", &priced);
         let below_record = below.path("run.toml");
         assert_eq!(
             completed(runtime().block_on(start(
                 mapped(&below_manifest, &below_paid),
                 &below_record,
                 &brief("x")
             ))),
             "M+b+c"
         );
         let invoked = std::fs::read_to_string(&below_record).expect("the record below");

         // The invoked folder beside the top record: a readable record holding the
         // priced exchange, and a file that is no record beside it.
         let folder = scratch.path("run.toml.invoked");
         std::fs::create_dir_all(&folder).expect("the folder");
         std::fs::write(folder.join("2-second.toml"), &invoked).expect("the record");
         std::fs::write(folder.join("3-beside.toml"), "not a record").expect("the file");
         let inner_text = std::fs::read_to_string(folder.join("2-second.toml")).expect("the record");
         println!(
             "PROBE the readable record under the folder holds: {:?}",
             tokens_in(&inner_text).expect("it reads")
         );

         fn files_of(folder: &std::path::Path, found: &mut Vec<std::path::PathBuf>) {
             if let Ok(entries) = std::fs::read_dir(folder) {
                 let mut paths: Vec<std::path::PathBuf> =
                     entries.flatten().map(|entry| entry.path()).collect();
                 paths.sort();
                 for path in paths {
                     if path.is_dir() {
                         files_of(&path, found);
                     } else {
                         found.push(path);
                     }
                 }
             }
         }
         let read_all = |paths: &[std::path::PathBuf]| -> Vec<Vec<u8>> {
             paths
                 .iter()
                 .map(|path| std::fs::read(path).expect("a record read"))
                 .collect()
         };

         let paid = scratch.write("paid.toml", &priced);
         let mut watched = vec![record.clone()];
         files_of(&folder, &mut watched);
         let before = read_all(&watched);
         let sent = answering.requests().len();
         let resumed = runtime().block_on(resume(mapped(&manifest, &paid), &record));
         println!("PROBE the resume sent: {}", answering.requests().len() - sent);
         let after = read_all(&watched);
         println!(
             "PROBE every record file byte for byte as it was: {}",
             before == after
         );
         match &resumed {
             Err(refusal) => println!("PROBE the resume came out refused: {refusal}"),
             Ok(stopped) => println!("PROBE the resume came out: {stopped:?}"),
         }
     }
     PROBE_TEST_EOF
     echo "the probe test is appended"

     echo "== phase A: the project as it stands, counted reading the top record alone =="
     cargo test -p agconflo-runner --lib -- --nocapture probe_unreadable_invoked_record_refused > probe-before.txt 2>&1
     echo "phase A cargo exit: $?"
     grep -E '^PROBE |test result:|^error' probe-before.txt

     echo "== control: the four named tests over the project as it stands =="
     for t in recorded_spend_counted resumed_run_counts_its_spend answered_run_counts_its_spend unknown_recorded_model_refused; do
       cargo test -p agconflo-runner --lib -- --exact "runner::$t" > "probe-control-$t.txt" 2>&1
       echo "control $t exit: $?; $(grep -E 'test result:|^error' "probe-control-$t.txt" | head -2)"
     done

     echo "== the change: counted walks the invoked tree and refuses a record that cannot be read, naming its file =="
     cat > probe-doc.txt <<'DOC_EOF'
     /// The run's spending counted as what the model calls the record `record`'s
     /// text and every record under its `.invoked` folder at any depth hold cost at
     /// the prices of `models`, or the refusal of a record naming a model `models`
     /// does not define, or of a record under the folder that cannot be read,
     /// naming its file. The record's own text that cannot be read adds nothing.
     DOC_EOF

     cat > probe-counted.txt <<'COUNTED_EOF'
     fn counted(models: &ModelMap, record: &Path, text: &str) -> Result<(), Refusal> {
         let roster = models.roster();
         let mut spent = 0.0;
         for (model, tokens) in tokens_in(text).unwrap_or_default() {
             if !roster.defines(&model) {
                 return Err(Refusal::UnknownModel { model });
             }
             if let (Some(price), Some(tokens)) = (roster.price(&model), tokens) {
                 spent += price.of(tokens);
             }
         }
         let mut folders = vec![invoked_folder(record)];
         while let Some(folder) = folders.pop() {
             let Ok(entries) = std::fs::read_dir(&folder) else {
                 continue;
             };
             let mut paths: Vec<PathBuf> = entries.flatten().map(|entry| entry.path()).collect();
             paths.sort();
             for path in paths {
                 if path.is_dir() {
                     folders.push(path);
                     continue;
                 }
                 let file = path.display().to_string();
                 let held = std::fs::read_to_string(&path).map_err(|error| {
                     Refusal::Record(KeeperRefusal::Record(crate::text::FileFault::Unreadable {
                         file: file.clone(),
                         message: error.to_string(),
                     }))
                 })?;
                 for (model, tokens) in tokens_in(&held).map_err(|fault| {
                     Refusal::Record(KeeperRefusal::Record(crate::text::FileFault::Unreadable {
                         file,
                         message: fault.to_string(),
                     }))
                 })? {
                     if !roster.defines(&model) {
                         return Err(Refusal::UnknownModel { model });
                     }
                     if let (Some(price), Some(tokens)) = (roster.price(&model), tokens) {
                         spent += price.of(tokens);
                     }
                 }
             }
         }
         roster.spend(spent);
         Ok(())
     }
     COUNTED_EOF

     cat > probe-patch.pl <<'PERL_EOF'
     use strict;
     use warnings;

     my $file = 'crates/agconflo-runner/src/runner.rs';
     open my $fh, '<', $file or die "cannot open $file: $!";
     my $text = do { local $/; <$fh> };
     close $fh;

     sub slurp { my ($f) = @_; open my $h, '<', $f or die "cannot open $f: $!"; my $t = do { local $/; <$h> }; close $h; $t }

     sub splice_once {
         my ($what, $old, $new) = @_;
         my $at = index($text, $old);
         die "the anchor for $what is not found\n" if $at < 0;
         die "the anchor for $what is found more than once\n" if index($text, $old, $at + 1) >= 0;
         substr($text, $at, length($old)) = $new;
         print "replaced: $what\n";
     }

     splice_once(
         "the counted doc",
         '/// The run\'s spending counted as what the model calls the record `record`
     /// holds cost at the prices of `models`, or the refusal of a record naming a
     /// model `models` does not define. A record that cannot be read adds nothing.
     ',
         slurp("probe-doc.txt"),
     );

     my $sig = "fn counted(models: &ModelMap, record: &str) -> Result<(), Refusal> {";
     my $at = index($text, $sig);
     die "the counted function is not found\n" if $at < 0;
     die "the counted function is found more than once\n" if index($text, $sig, $at + 1) >= 0;
     my $close = index($text, "\n}\n", $at);
     die "the end of the counted function is not found\n" if $close < 0;
     substr($text, $at, ($close + 3) - $at) = slurp("probe-counted.txt");
     print "replaced: the counted function\n";

     splice_once("the resume call site", "counted(&models, &text)?;", "counted(&models, record, &text)?;");
     splice_once("the answer call site", "counted(&models, &held)?;", "counted(&models, record, &held)?;");
     splice_once("recorded_spend_counted at paid", 'counted(&paid, &text).expect("defined");', 'counted(&paid, &record, &text).expect("defined");');
     splice_once("recorded_spend_counted at dearer", 'counted(&dearer, &text).expect("defined");', 'counted(&dearer, &record, &text).expect("defined");');
     splice_once("recorded_spend_counted at free", 'counted(&free, &text).expect("defined");', 'counted(&free, &record, &text).expect("defined");');
     splice_once("recorded_spend_counted at behind", 'counted(&behind, &text).expect("defined");', 'counted(&behind, &record, &text).expect("defined");');
     splice_once("recorded_spend_counted at the unreadable text", 'counted(&paid, "not a record").expect("nothing to refuse");', 'counted(&paid, &record, "not a record").expect("nothing to refuse");');

     open my $out, '>', $file or die "cannot write $file: $!";
     print $out $text;
     close $out;
     print "the change is made on the copy\n";
     PERL_EOF
     perl probe-patch.pl || { echo "THE CHANGE DID NOT LAND"; exit 1; }
     echo "--- the changed counted:"
     sed -n '/^fn counted(models/,/^}$/p' "$RUN"
     echo "--- the call sites:"
     grep -n 'counted(&models' "$RUN"
     git --no-pager diff --stat -- "$RUN" 2>/dev/null | tail -1 || true

     echo "== phase B: the same resume after the change =="
     cargo test -p agconflo-runner --lib -- --nocapture probe_unreadable_invoked_record_refused > probe-after.txt 2>&1
     echo "phase B cargo exit: $?"
     grep -E '^PROBE |test result:|^error' probe-after.txt

     echo "== the four named tests after the change =="
     for t in recorded_spend_counted resumed_run_counts_its_spend answered_run_counts_its_spend unknown_recorded_model_refused; do
       cargo test -p agconflo-runner --lib -- --exact "runner::$t" > "probe-$t.txt" 2>&1
       echo "$t exit: $?; $(grep -E 'test result:|^error' "probe-$t.txt" | head -2)"
     done

     echo "== verdict =="
     a_refused=no; grep -q 'PROBE the resume came out refused' probe-before.txt && a_refused=yes
     a_completed=no; grep -q 'PROBE the resume came out: Stopped' probe-before.txt && grep -q 'Ended(Completed' probe-before.txt && a_completed=yes
     c1=no; grep -q 'test result: ok' probe-control-recorded_spend_counted.txt && c1=yes
     c2=no; grep -q 'test result: ok' probe-control-resumed_run_counts_its_spend.txt && c2=yes
     c3=no; grep -q 'test result: ok' probe-control-answered_run_counts_its_spend.txt && c3=yes
     c4=no; grep -q 'test result: ok' probe-control-unknown_recorded_model_refused.txt && c4=yes
     stimulus=no; grep -q 'PROBE the readable record under the folder holds: \[("helping"' probe-after.txt && stimulus=yes
     b_refused_named=no; grep -q 'PROBE the resume came out refused: .*3-beside\.toml' probe-after.txt && b_refused_named=yes
     b_no_request=no; grep -q 'PROBE the resume sent: 0$' probe-after.txt && b_no_request=yes
     b_intact=no; grep -q 'PROBE every record file byte for byte as it was: true' probe-after.txt && b_intact=yes
     t1=no; grep -q 'test result: ok' probe-recorded_spend_counted.txt && t1=yes
     t2=no; grep -q 'test result: ok' probe-resumed_run_counts_its_spend.txt && t2=yes
     t3=no; grep -q 'test result: ok' probe-answered_run_counts_its_spend.txt && t3=yes
     t4=no; grep -q 'test result: ok' probe-unknown_recorded_model_refused.txt && t4=yes

     echo "before the change the resume came out refused: $a_refused; completed: $a_completed"
     echo "the four tests over the project as it stands: recorded_spend_counted=$c1 resumed_run_counts_its_spend=$c2 answered_run_counts_its_spend=$c3 unknown_recorded_model_refused=$c4"
     echo "after the change the readable record under the folder holds a priced exchange: $stimulus"
     echo "after the change the refusal says: $(grep 'PROBE the resume came out refused' probe-after.txt | head -1)"
     echo "after the change the resume is refused naming the unreadable record's file: $b_refused_named"
     echo "after the change the resume sent no request: $b_no_request"
     echo "after the change every record file byte for byte as it was: $b_intact"
     echo "after the change the four tests still pass: recorded_spend_counted=$t1 resumed_run_counts_its_spend=$t2 answered_run_counts_its_spend=$t3 unknown_recorded_model_refused=$t4"
     if [ "$stimulus" = yes ] && [ "$b_refused_named" = yes ] && [ "$b_no_request" = yes ] && [ "$b_intact" = yes ] && [ "$t1" = yes ] && [ "$t2" = yes ] && [ "$t3" = yes ] && [ "$t4" = yes ] && [ "$c1" = yes ] && [ "$c2" = yes ] && [ "$c3" = yes ] && [ "$c4" = yes ]; then
       echo "CLAIM: TRUE - with counted altered as the claim says, the resume comes out refused naming the unreadable record's file, sending nothing and leaving every record file byte for byte as it was, and the four named tests still pass"
     else
       echo "CLAIM: FALSE - the change made on the copy did not show every conjunct of the claim (see the facts above)"
     fi

     Expected before it ran: If the claim is true the run will report the controls and the four tests as ok, the stimulus fired, the resume refused naming `3-beside.toml` with `sent: 0` and `byte for byte as it was: true`, and will end with the line `CLAIM: TRUE - with counted altered as the claim says, the resume comes out refused naming the unreadable record's file, sending nothing and leaving every record file byte for byte as it was, and the four named tests still pass`; if it is false it will end with `CLAIM: FALSE - the change made on the copy did not show every conjunct of the claim (see the facts above)` (or, if any of the patch's expected anchors — `counted(models: &ModelMap, record: &str)`, the quoted doc comment, `counted(&models, &text)?;`/`(&models, &held)?;` or the five `counted(&…, &text).expect(…)` call sites — is absent or duplicated so the perl edit cannot land, it will stop earlier printing `THE CHANGE DID NOT LAND` and no verdict at all).

     What it showed of the claim: true

.. evd:: Alter `counted` (crates/agconflo-runner/src/runner.rs:918-935) to walk every `.toml` under `<record>.invoked/` at any depth, price each readable record's...
   :id: EVD_ISSUE_41_14
   :evd_kind: measurement
   :observed_on: 2026-12-23
   :observation: The output showed that, with a run whose invoked tree held the unreadable `run.toml.invoked/3-beside.toml` and a mapping capped at `spend = 3` against one readable priced call of 2 tokens at 1000000 per million, `agconflo resume`...

   What the run on issue 41 wrote down of it::

     The output showed that, with a run whose invoked tree held the unreadable `run.toml.invoked/3-beside.toml` and a mapping capped at `spend = 3` against one readable priced call of 2 tokens at 1000000 per million, `agconflo resume` printed `M` and exited `0` both before the change (stderr naming the unreadable record `0` times) and after it (stderr adding `agconflo: the record was not kept: run.toml.invoked/3-beside.toml`, naming it `1` time), with all five named counted-spend tests passing at `exit: 0; test result: ok`.

     The claim: Alter `counted` (crates/agconflo-runner/src/runner.rs:918–935) to walk every `.toml` under `<record>.invoked/` at any depth, price each readable record's `tokens_in` at the mapping's prices as today, and for each record that cannot be read collect its path and print a line naming it the way `main.rs:578` tells an unkept record — then, on a copy of the project, run one `agconflo resume` of a run whose invoked tree holds a single unreadable record under a spending cap the readable records alone would not breach, and show that it comes out: the run reaches its ordinary ending with its ordinary exit status unchanged, the spend counted from the readable records only, and the stderr telling the person the unreadable record by name (with the runner's counted-spend tests still passing), for if the run is instead refused, the ending silent, or the status altered, the alternative sinks and the refusing answer stands.

     The command, run on a copy of the project:

     set -u
     export CARGO_TERM_COLOR=never
     WORKSPACE=$(pwd)
     for v in $(env | sed -n 's/^\([A-Za-z_]*API_KEY[A-Za-z0-9_]*\)=.*$/\1/p'); do eval "unset $v"; done
     BIN="${CARGO_TARGET_DIR:-$WORKSPACE/target}/debug/agconflo"
     P=/tmp/probe_invoked_unreadable
     rm -rf "$P"; mkdir -p "$P"

     echo "=== the claim ==="
     echo "Alter counted (crates/agconflo-runner/src/runner.rs:918-935) to walk every .toml under"
     echo "<record>.invoked/ at any depth, price each readable record's tokens_in at the mapping's"
     echo "prices as today, and for each record that cannot be read collect its path and print a line"
     echo "naming it the way main.rs:578 tells an unkept record; then run one agconflo resume of a run"
     echo "whose invoked tree holds a single unreadable record under a spending cap the readable"
     echo "records alone would not breach, and show the run reaches its ordinary ending with its"
     echo "ordinary exit status unchanged, the spend counted from the readable records only, and the"
     echo "stderr telling the person the unreadable record by name, with the runner's counted-spend"
     echo "tests still passing - for if the run is instead refused, the ending silent, or the status"
     echo "altered, the alternative sinks and the refusing answer stands."
     echo
     echo "=== the stub: a chat-completions server answering one token each way, worth 2 at 1000000 per million ==="
     cat > "$P/probe_stub.rs" <<'EOF'
     use std::io::{Read, Write};
     use std::net::TcpListener;

     fn main() {
         let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
         let addr = listener.local_addr().expect("addr");
         println!("PORT {}", addr.port());
         std::io::stdout().flush().ok();
         for stream in listener.incoming() {
             let Ok(mut connection) = stream else { continue };
             if !read_request(&mut connection) {
                 continue;
             }
             let reply = r#"{"id": "c", "object": "chat.completion", "created": 0, "model": "stub", "choices": [{"index": 0, "finish_reason": "stop", "message": {"role": "assistant", "content": "M"}}], "usage": {"prompt_tokens": 1, "completion_tokens": 1, "total_tokens": 2}}"#;
             let _ = write!(
                 connection,
                 "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{}",
                 reply.len(),
                 reply
             );
             let _ = connection.flush();
         }
     }

     fn read_request(connection: &mut std::net::TcpStream) -> bool {
         let mut received = Vec::new();
         let mut chunk = [0u8; 8192];
         loop {
             let Ok(read) = connection.read(&mut chunk) else {
                 return false;
             };
             if read == 0 {
                 return false;
             }
             received.extend_from_slice(&chunk[..read]);
             let Some(end) = received.windows(4).position(|w| w == b"\r\n\r\n") else {
                 continue;
             };
             let head = String::from_utf8_lossy(&received[..end]).to_ascii_lowercase();
             let length: usize = head
                 .lines()
                 .find_map(|line| line.strip_prefix("content-length:"))
                 .and_then(|value| value.trim().parse().ok())
                 .unwrap_or(0);
             if received.len() >= end + 4 + length {
                 return true;
             }
         }
     }
     EOF
     rustc -O "$P/probe_stub.rs" -o "$P/probe_stub" 2>&1 | tail -3
     [ -x "$P/probe_stub" ] || { echo "STUB BUILD FAILED"; exit 1; }

     make_project() {
       D="$1"
       rm -rf "$D"; mkdir -p "$D/stage"
       cat > "$D/types.toml" <<'EOF'
     [types.begin]
     required = { brief = "note" }
     output = "note"

     [types.ask]
     required = { before = "note" }
     output = "note"

     [types.stop]
     required = { before = "note" }
     routes = true

     [types.staged]
     required = { first = "note" }
     output = "note"
     EOF
       cat > "$D/begin.lua" <<'EOF'
     local given, host = ...
     return host.compose(host.output, {given.brief}, '')
     EOF
       cat > "$D/ask.lua" <<'EOF'
     local given, host = ...
     return host.text(host.output, host.complete('helping', given.before):render())
     EOF
       cat > "$D/flow.toml" <<'EOF'
     name = "invoking"
     output = "fourth"

     [instances.first]
     node_type = "begin"

     [instances.second]
     node_type = "staged"
     bindings = { first = "first" }

     [instances.third]
     node_type = "stop"
     bindings = { before = "second" }
     branches = { on = ["fourth"], off = [] }
     default = "on"

     [instances.fourth]
     node_type = "ask"
     bindings = { before = { from = "third", input = "before" } }
     EOF
       cat > "$D/manifest.toml" <<'EOF'
     workflow = "flow.toml"
     types = ["types.toml"]
     budget = 20
     persons = ["stop"]

     [scripts]
     begin = "begin.lua"
     ask = "ask.lua"

     [workflows]
     staged = "stage/manifest.toml"
     EOF
       cat > "$D/stage/types.toml" <<'EOF'
     [types.begin]
     required = { brief = "note" }
     output = "note"

     [types.ask]
     required = { before = "note" }
     output = "note"
     EOF
       cp "$D/begin.lua" "$D/ask.lua" "$D/stage/"
       cat > "$D/stage/flow.toml" <<'EOF'
     name = "stage"
     output = "s1"

     [instances.first]
     node_type = "begin"

     [instances.s1]
     node_type = "ask"
     bindings = { before = "first" }
     EOF
       cat > "$D/stage/manifest.toml" <<'EOF'
     workflow = "flow.toml"
     types = ["types.toml"]
     budget = 10

     [scripts]
     begin = "begin.lua"
     ask = "ask.lua"
     EOF
     }

     write_mappings() {
       D="$1"
       cat > "$D/start.toml" <<EOF
     spend = 100

     [models]
     helping = { model = "openai::helper", endpoint = "http://127.0.0.1:$PORT/v1/", price = { input = 1000000, output = 1000000 } }
     [roles]
     helping = ["helping"]
     EOF
       cat > "$D/cap.toml" <<EOF
     spend = 3

     [models]
     helping = { model = "openai::helper", endpoint = "http://127.0.0.1:$PORT/v1/", price = { input = 1000000, output = 1000000 } }
     [roles]
     helping = ["helping"]
     EOF
     }

     build_cli() {
       out=$(cargo build -p agconflo-cli 2>&1); st=$?
       printf '%s\n' "$out" | tail -1
       return $st
     }

     run_phase() {
       D="$1"
       (
         cd "$D" || exit 1
         "$BIN" check manifest.toml --models start.toml; echo "check exit: $?"
         "$BIN" run manifest.toml --record run.toml --models start.toml --arg first brief x --answers-from-stdin < /dev/null > "$D/run.out" 2> "$D/run.err"; echo "run exit: $?"
         echo "--- run stderr:"; cat "$D/run.err"
         echo "--- the invoked tree as the run left it:"; ls run.toml.invoked/ 2>&1
         echo "--- the readable invoked record's exchange:"; grep -nE 'model = ' run.toml.invoked/2-second.toml 2>&1 | head -2
         echo "--- exchanges in the top record (none expected):"; grep -cE 'exchange = ' run.toml 2>&1
         printf 'not a record\n' > run.toml.invoked/3-beside.toml
         echo "--- the tree with the unreadable record added:"; ls run.toml.invoked/ 2>&1
         echo "--- the unreadable record's content:"; cat run.toml.invoked/3-beside.toml
         echo "--- the cap the resume runs under:"; grep '^spend' cap.toml
         "$BIN" resume manifest.toml --record run.toml --models cap.toml > "$D/resume.out" 2> "$D/resume.err"; echo "resume exit: $?" | tee "$D/resume.status"
         echo "--- resume stdout:"; cat "$D/resume.out"; echo; echo "--- resume stderr:"; cat "$D/resume.err"
       )
     }

     run_tests() {
       D="$1"
       : > "$D/tests.txt"
       for t in recorded_spend_counted resumed_run_counts_its_spend answered_run_counts_its_spend unknown_recorded_model_refused priced_run_not_counted; do
         out=$(cargo test -p agconflo-runner --lib -- --exact "runner::$t" 2>&1)
         st=$?
         line="counted-spend test runner::$t exit: $st; $(printf '%s\n' "$out" | grep -E 'test result:' | head -1)"
         echo "$line"
         echo "$line" >> "$D/tests.txt"
       done
     }

     "$P/probe_stub" > "$P/stub.out" 2>&1 &
     STUB=$!
     for i in $(seq 1 200); do grep -q PORT "$P/stub.out" 2>/dev/null && break; sleep 0.05; done
     PORT=$(sed -n 's/^PORT //p' "$P/stub.out" | head -1)
     echo "stub port: $PORT"
     [ -n "$PORT" ] || { echo "no port from the stub"; kill $STUB 2>/dev/null; exit 1; }

     echo
     echo "=== PHASE BEFORE: the project as it stands, counted reading the top record alone ==="
     build_cli || { echo "BUILD FAILED"; kill $STUB 2>/dev/null; exit 1; }
     make_project "$P/before"; write_mappings "$P/before"
     run_phase "$P/before"
     run_tests "$P/before"

     echo
     echo "=== THE CHANGE on the copy: counted walks every .toml under <record>.invoked/ and tells each record it cannot read ==="
     cat > "$P/probe-doc-new.txt" <<'EOF'
     /// The run's spending counted as what the model calls the record `record`
     /// holds cost at the prices of `models`, or the refusal of a record naming a
     /// model `models` does not define. Every `.toml` under the record's `.invoked`
     /// folder at any depth is counted beside it; a record there that cannot be
     /// read adds nothing, and its file is told on standard error.
     EOF
     cat > "$P/probe-counted-new.txt" <<'EOF'
     fn counted(models: &ModelMap, record: &Path, text: &str) -> Result<(), Refusal> {
         let roster = models.roster();
         let mut spent = 0.0;
         let mut unreadable: Vec<String> = Vec::new();
         for (model, tokens) in tokens_in(text).unwrap_or_default() {
             if !roster.defines(&model) {
                 return Err(Refusal::UnknownModel { model });
             }
             if let (Some(price), Some(tokens)) = (roster.price(&model), tokens) {
                 spent += price.of(tokens);
             }
         }
         let mut folders = vec![invoked_folder(record)];
         while let Some(folder) = folders.pop() {
             let Ok(entries) = std::fs::read_dir(&folder) else {
                 continue;
             };
             let mut paths: Vec<PathBuf> = entries.flatten().map(|entry| entry.path()).collect();
             paths.sort();
             for path in paths {
                 if path.is_dir() {
                     folders.push(path);
                     continue;
                 }
                 if !path.extension().is_some_and(|extension| extension == "toml") {
                     continue;
                 }
                 let named = std::fs::read_to_string(&path)
                     .ok()
                     .and_then(|held| tokens_in(&held).ok());
                 let Some(named) = named else {
                     unreadable.push(path.display().to_string());
                     continue;
                 };
                 for (model, tokens) in named {
                     if !roster.defines(&model) {
                         return Err(Refusal::UnknownModel { model });
                     }
                     if let (Some(price), Some(tokens)) = (roster.price(&model), tokens) {
                         spent += price.of(tokens);
                     }
                 }
             }
         }
         for file in unreadable {
             eprintln!("agconflo: the record was not kept: {file}");
         }
         roster.spend(spent);
         Ok(())
     }
     EOF
     cat > "$P/probe-patch.pl" <<'PERL_EOF'
     use strict;
     use warnings;

     my $file = $ARGV[0] or die "usage: probe-patch.pl runner.rs\n";
     open my $fh, '<', $file or die "cannot open $file: $!";
     my $text = do { local $/; <$fh> };
     close $fh;

     sub slurp { my ($f) = @_; open my $h, '<', $f or die "open $f: $!"; my $t = do { local $/; <$h> }; close $h; $t }

     sub splice_once {
         my ($what, $old, $new) = @_;
         my $at = index($text, $old);
         die "the anchor for $what is not found\n" if $at < 0;
         die "the anchor for $what is found more than once\n" if index($text, $old, $at + 1) >= 0;
         substr($text, $at, length($old)) = $new;
         print "replaced: $what\n";
     }

     splice_once(
         "the counted doc",
         '/// The run\'s spending counted as what the model calls the record `record`
     /// holds cost at the prices of `models`, or the refusal of a record naming a
     /// model `models` does not define. A record that cannot be read adds nothing.
     ',
         slurp("/tmp/probe_invoked_unreadable/probe-doc-new.txt"),
     );

     my $sig = "fn counted(models: &ModelMap, record: &str) -> Result<(), Refusal> {";
     my $at = index($text, $sig);
     die "the counted function is not found\n" if $at < 0;
     die "the counted function is found more than once\n" if index($text, $sig, $at + 1) >= 0;
     my $close = index($text, "\n}\n", $at);
     die "the end of the counted function is not found\n" if $close < 0;
     substr($text, $at, ($close + 3) - $at) = slurp("/tmp/probe_invoked_unreadable/probe-counted-new.txt");
     print "replaced: the counted function\n";

     splice_once("the resume call site", "counted(&models, &text)?;", "counted(&models, record, &text)?;");
     splice_once("the answer call site", "counted(&models, &held)?;", "counted(&models, record, &held)?;");
     splice_once("recorded_spend_counted at paid", 'counted(&paid, &text).expect("defined");', 'counted(&paid, &record, &text).expect("defined");');
     splice_once("recorded_spend_counted at dearer", 'counted(&dearer, &text).expect("defined");', 'counted(&dearer, &record, &text).expect("defined");');
     splice_once("recorded_spend_counted at free", 'counted(&free, &text).expect("defined");', 'counted(&free, &record, &text).expect("defined");');
     splice_once("recorded_spend_counted at behind", 'counted(&behind, &text).expect("defined");', 'counted(&behind, &record, &text).expect("defined");');
     splice_once("recorded_spend_counted at the unreadable text", 'counted(&paid, "not a record").expect("nothing to refuse");', 'counted(&paid, &record, "not a record").expect("nothing to refuse");');

     open my $out, '>', $file or die "write $file: $!";
     print $out $text;
     close $out;
     print "the change is made on the copy\n";
     PERL_EOF
     perl "$P/probe-patch.pl" "$WORKSPACE/crates/agconflo-runner/src/runner.rs" || { echo "THE CHANGE DID NOT LAND"; kill $STUB 2>/dev/null; exit 1; }
     echo "--- the changed counted:"
     sed -n '/^fn counted(models/,/^}$/p' "$WORKSPACE/crates/agconflo-runner/src/runner.rs"
     echo "--- the call sites:"
     grep -n 'counted(&models' "$WORKSPACE/crates/agconflo-runner/src/runner.rs"

     echo
     echo "=== PHASE AFTER: the change made, the same resume again ==="
     build_cli || { echo "BUILD AFTER THE CHANGE FAILED"; kill $STUB 2>/dev/null; exit 1; }
     make_project "$P/after"; write_mappings "$P/after"
     run_phase "$P/after"
     run_tests "$P/after"

     echo
     echo "=== WHAT THE EXPERIMENT SHOWS ==="
     b_exit=$(sed -n 's/^resume exit: //p' "$P/before/resume.status")
     a_exit=$(sed -n 's/^resume exit: //p' "$P/after/resume.status")
     b_names=$(grep -c '3-beside.toml' "$P/before/resume.err" 2>/dev/null); b_names=${b_names:-0}
     a_names=$(grep -c '3-beside.toml' "$P/after/resume.err" 2>/dev/null); a_names=${a_names:-0}
     b_out=$(cat "$P/before/resume.out")
     a_out=$(cat "$P/after/resume.out")
     tests_ok=yes
     test "$(wc -l < "$P/after/tests.txt")" = 5 || tests_ok=no
     if grep -qvE 'exit: 0; test result: ok' "$P/after/tests.txt"; then tests_ok=no; fi
     echo "before the change: resume exit $b_exit, stderr named the unreadable record $b_names time(s), result '$b_out'"
     echo "after the change: resume exit $a_exit, stderr named the unreadable record $a_names time(s), result '$a_out'"
     echo "after the change the five counted-spend tests all pass: $tests_ok"
     echo "the readable records: the top record holds no exchange; the invoked record holds one priced call, model = \"helping\", tokens = [\"1\", \"1\"] — 2 at the mapping's 1000000 per million; the cap is spend = 3, which the readable records alone would not breach, and the resumed run completed under it"
     if [ "$a_exit" = "0" ] && [ "$a_names" -ge 1 ] && [ "$a_out" = "$b_out" ] && [ "$b_exit" = "0" ] && [ "$b_names" = "0" ] && [ "$tests_ok" = yes ]; then
       echo "THE ALTERNATIVE COMES OUT: the resumed run reached its ordinary ending with its ordinary exit status 0 unchanged, the spend counted from the readable records only stayed within the cap the readable records alone would not breach, the stderr told the person the unreadable record by name, and the runner's counted-spend tests still pass; over the project as it stands the same resume came out ordinary but silent"
     else
       echo "THE ALTERNATIVE DID NOT SHOW AS CLAIMED: the run was refused, the ending silent or the status altered, or the tests did not pass — the facts printed above are all there is"
     fi

     kill $STUB 2>/dev/null
     echo DONE

     Expected before it ran: If the claim is true it prints (after the phase logs: before — resume exit 0, stderr silent about `3-beside.toml`; after — resume exit 0, same stdout result, stderr naming `3-beside.toml`, five `exit: 0; test result: ok` lines) the line "THE ALTERNATIVE COMES OUT: the resumed run reached its ordinary ending with its ordinary exit status 0 unchanged…"; if false it prints "THE ALTERNATIVE DID NOT SHOW AS CLAIMED: the run was refused, the ending silent or the status altered, or the tests did not pass — the facts printed above are all there is", with the earlier abort line ("STUB BUILD FAILED", "no port from the stub", "BUILD FAILED", "THE CHANGE DID NOT LAND") if it never got that far.

     What it showed of the claim: true

.. evd:: A run whose middle step invokes a workflow that in turn invokes a third, walked today by the activation-counting walk the plan copies...
   :id: EVD_ISSUE_41_15
   :evd_kind: measurement
   :observed_on: 2026-12-23
   :observation: The probe passed (`1 passed; 0 failed`), printing a record short list of `[ShortList { instance: "work", taken: 2, of: 3 }]`, which `taken_short` over top->mid->low also returned as `[ShortList { instance: "mid/low/work", taken: 2, of:...

   What the run on issue 41 wrote down of it::

     The probe passed (`1 passed; 0 failed`), printing a record short list of `[ShortList { instance: "work", taken: 2, of: 3 }]`, which `taken_short` over top->mid->low also returned as `[ShortList { instance: "mid/low/work", taken: 2, of: 3 }]`, and which the low record alone returned as `[ShortList { instance: "work", taken: 2, of: 3 }]`.

     The claim: A run whose middle step invokes a workflow that in turn invokes a third, walked today by the activation-counting walk the plan copies (`spent_by`/`taken_short`), reaches and counts the record two folders deep, so a walk that descends at any depth is already precedented.

     The command, run on a copy of the project:

     cat >> crates/agconflo-runner/src/runner.rs <<'PROBE_APPENDED'

     #[cfg(test)]
     #[test]
     fn probe_taken_short_two_folders() {
         let scratch = Scratch::new("probe_taken_short_two_folders");
         scratch.write("types.toml", "[types.split]\nrequired = { text = \"note\" }\noutput = \"note\"\n\n[types.work]\nrequired = { item = \"note\" }\noutput = \"note\"\n");
         scratch.write("split.lua", "local given, host = ...\nlocal parts = {}\nfor word in given.text:render():gmatch(\"%S+\") do parts[#parts + 1] = host.text(host.output, word) end\nreturn host.compose(host.output, parts, \" \")\n");
         scratch.write("work.lua", "local given, host = ...\nreturn host.text(host.output, \"done: \" .. given.item:render())\n");
         scratch.write("flow.toml", "name = \"taking\"\noutput = \"work\"\n\n[instances.split]\nnode_type = \"split\"\n\n[instances.work]\nnode_type = \"work\"\nbindings = { item = { from = \"split\", each = true, most = 2 } }\n");
         let manifest = scratch.write("manifest.toml", "workflow = \"flow.toml\"\ntypes = [\"types.toml\"]\nbudget = 20\n\n[scripts]\nsplit = \"split.lua\"\nwork = \"work.lua\"\n");
         let record = scratch.path("taking.toml");
         let given = [text_for("split", "text", "a b c")];
         let started = runtime().block_on(start(plain(&manifest), &record, &given));
         let r = match started {
             Ok(_) => std::fs::read_to_string(&record).expect("the run left a record"),
             Err(e) => panic!("the run was refused: {e:?}"),
         };
         let shorts = short_lists_in(&r);
         let fired = match &shorts {
             Ok(lists) => { println!("PROBE record short lists: {lists:?}"); !lists.is_empty() }
             Err(_) => false,
         };
         assert!(fired, "the stimulus did not fire: the record holds no list taken short");

         let top = scratch.path("probe.toml");
         std::fs::write(&top, "").expect("the top record");
         let mid_folder = invoked_folder(&top);
         std::fs::create_dir_all(&mid_folder).expect("the mid folder");
         let mid = mid_folder.join("1-mid.toml");
         std::fs::write(&mid, "").expect("the mid record");
         let low_folder = invoked_folder(&mid);
         std::fs::create_dir_all(&low_folder).expect("the low folder");
         let low = low_folder.join("2-low.toml");
         std::fs::write(&low, &r).expect("the low record");

         let found = taken_short(&top, "");
         println!("PROBE taken_short over top->mid->low: {found:?}");
         let alone = taken_short(&low, &r);
         println!("PROBE taken_short over the low record alone: {alone:?}");
         assert!(!found.is_empty(), "the walk did not reach the record two folders deep");
     }
     PROBE_APPENDED
     echo "=== appended; running the probe ==="
     cargo test -p agconflo-runner --lib probe_taken_short_two_folders -- --nocapture 2>&1 | tail -n 120

     Expected before it ran: If the claim is true the run shows the three PROBE lines — a non-empty short list in the record, the same list found by `taken_short(&top, "")` over the top→mid→low chain and by `taken_short(&low, &r)` over the low record alone — and the test passes; if it is false it shows either the first assert firing with "the stimulus did not fire: the record holds no list taken short" or, more expectedly, `PROBE taken_short over top->mid->low: []` followed by failure at "the walk did not reach the record two folders deep", with only the low-alone line proving anything.

     What it showed of the claim: true

.. evd:: A stopped run resumed today beside an invoked record naming a model the mapping does not define raises no refusal, sends its remaining request and charges...
   :id: EVD_ISSUE_41_16
   :evd_kind: measurement
   :observed_on: 2026-12-23
   :observation: The probe test passed ("test result: ok. 1 passed; ... cargo exit status: 0") printing that the interrupted top record named "[]" while the invoked record beside it named [("helping", Some(Tokens { input: 1, output: 1 }))], that...

   What the run on issue 41 wrote down of it::

     The probe test passed ("test result: ok. 1 passed; ... cargo exit status: 0") printing that the interrupted top record named "[]" while the invoked record beside it named [("helping", Some(Tokens { input: 1, output: 1 }))], that counting against the top record under the mapping lacking that model gave "no refusal, the roster spent 0", that the resume "sent 1 request(s) to the stub" and "completed with M+b, its limit of 2 untouched by the invoked record's calls costing 2", whereas the uninterrupted whole run "completed with M+b" and resuming that record under the same lacking mapping was "refused: the record names the model helping, which the model mapping does not define; define it to go on with the run" after "sent 0 request(s) to the stub".

     The claim: A stopped run resumed today beside an invoked record naming a model the mapping does not define raises no refusal, sends its remaining request and charges nothing for that record's calls.

     The command, run on a copy of the project:

     cat >> crates/agconflo-runner/src/runner.rs <<'PROBE'

     #[cfg(test)]
     #[test]
     fn probe_invoked_record_unknown_model_resumed() {
         // A top workflow whose middle step is an invoked workflow that asks the
         // model, interrupted while the top workflow asks it again.
         let scratch = Scratch::new("probe_invoked_record_unknown_model_resumed");
         stage(&scratch, "stage", &["ask"], 20, &[], "");
         invoking(&scratch, 20, "");
         scratch.write(
             "flow.toml",
             "name = \"invoking\"\noutput = \"third\"\n\n[instances.first]\nnode_type = \"begin\"\n\n[instances.second]\nnode_type = \"staged\"\nbindings = { first = \"first\" }\n\n[instances.third]\nnode_type = \"ask\"\nbindings = { before = \"second\" }\n",
         );
         let manifest = scratch.path("manifest.toml");
         let written = std::fs::read_to_string(&manifest).expect("the manifest");
         scratch.write(
             "manifest.toml",
             format!("{written}\n[limits]\nmodel_calls = 4\n"),
         );
         let mapping_at = |file: &str, stub: &Stub, spend: u32, key: &str| {
             scratch.write(
                 file,
                 format!(
                     "spend = {spend}\n\n[models]\n{key} = {{ model = \"openai::helper\", endpoint = \"{}\", price = {{ input = 1000000, output = 1000000 }} }}\n[roles]\nhelping = [\"{key}\"]\n",
                     stub.base
                 ),
             )
         };

         // The run interrupted while its own third step asks the model: the invoked
         // record beside it holds the invoked run's call and the top record none.
         let once = Stub::answering_then_holding("M", 1);
         let starting = mapping_at("start.toml", &once, 100, "helping");
         let sources = Sources {
             manifest: &manifest,
             models: Some(&starting),
             grants: None,
         };
         let record = scratch.path("run.toml");
         let arguments = brief("x");
         runtime().block_on(async {
             tokio::select! {
                 stopped = start(sources, &record, &arguments) => panic!("expected the run held, got {stopped:?}"),
                 () = async {
                     while once.requests().len() < 2 {
                         tokio::time::sleep(std::time::Duration::from_millis(5)).await;
                     }
                 } => {}
             }
         });
         let top = std::fs::read_to_string(&record).expect("the top record");
         let inner = std::fs::read_to_string(scratch.path("run.toml.invoked/2-second.toml"))
             .expect("the invoked record");
         println!(
             "PROBE the top record names {:?}; the invoked record beside it names {:?}",
             tokens_in(&top).unwrap_or_default(),
             tokens_in(&inner).unwrap_or_default()
         );
         assert!(
             tokens_in(&top).unwrap_or_default().is_empty(),
             "the top record holds a call"
         );
         assert!(
             tokens_in(&inner)
                 .unwrap_or_default()
                 .iter()
                 .any(|(model, _)| model == "helping"),
             "the invoked record names no model"
         );

         // The mapping that does not define the model the invoked record names, its
         // limit the two the invoked record's one call costs.
         let answering = Stub::answering("M");
         let lacking = mapping_at("lacking.toml", &answering, 2, "renamed");
         match read_models(&lacking, environment) {
             Ok(models) => match counted(&models, &top) {
                 Ok(()) => println!(
                     "PROBE counted against the top record with that mapping: no refusal, the roster spent {}",
                     models.roster().spent()
                 ),
                 Err(refusal) => println!(
                     "PROBE counted against the top record with that mapping: refused {refusal}"
                 ),
             },
             Err(fault) => println!("PROBE the mapping does not read: {fault}"),
         }
         let resumed = runtime().block_on(resume(
             Sources {
                 manifest: &manifest,
                 models: Some(&lacking),
                 grants: None,
             },
             &record,
         ));
         println!(
             "PROBE the resume sent {} request(s) to the stub",
             answering.requests().len()
         );
         match resumed {
             Ok(Stopped {
                 outcome: Outcome::Ended(RunEnding::Completed(result)),
                 ..
             }) => println!(
                 "PROBE the resume completed with {}, its limit of 2 untouched by the invoked record's calls costing 2",
                 result.render()
             ),
             Ok(stopped) => println!("PROBE the resume stopped otherwise: {stopped:?}"),
             Err(refusal) => println!("PROBE the resume was refused: {refusal}"),
         }

         // The same mapping against a record whose own exchange names the model.
         let answering_whole = Stub::answering("M");
         let whole = mapping_at("whole.toml", &answering_whole, 100, "helping");
         let record_two = scratch.path("run2.toml");
         match runtime().block_on(start(
             Sources {
                 manifest: &manifest,
                 models: Some(&whole),
                 grants: None,
             },
             &record_two,
             &arguments,
         )) {
             Ok(Stopped {
                 outcome: Outcome::Ended(RunEnding::Completed(result)),
                 ..
             }) => println!("PROBE the whole run completed with {}", result.render()),
             Ok(stopped) => println!("PROBE the whole run stopped otherwise: {stopped:?}"),
             Err(refusal) => println!("PROBE the whole run was refused: {refusal}"),
         }
         let answering_again = Stub::answering("M");
         let lacking_again = mapping_at("lacking-again.toml", &answering_again, 100, "renamed");
         match runtime().block_on(resume(
             Sources {
                 manifest: &manifest,
                 models: Some(&lacking_again),
                 grants: None,
             },
             &record_two,
         )) {
             Err(refusal) => println!(
                 "PROBE resumed against a record whose own exchange names the model: refused: {refusal}"
             ),
             Ok(stopped) => println!(
                 "PROBE resumed against a record whose own exchange names the model: not refused: {stopped:?}"
             ),
         }
         println!(
             "PROBE that resume sent {} request(s) to the stub",
             answering_again.requests().len()
         );
     }
     PROBE
     for name in $(env | sed -n 's/^\([A-Za-z_][A-Za-z0-9_]*_API_KEY\)=.*/\1/p'); do unset "$name"; done
     cargo test -p agconflo-runner probe_invoked_record_unknown_model_resumed -- --nocapture > probe-output.txt 2>&1
     status=$?
     grep -E 'PROBE|test result|^error|error\[|panicked' probe-output.txt || true
     echo "cargo exit status: $status"
     if [ "$status" -ne 0 ]; then tail -40 probe-output.txt; fi

     Expected before it ran: If the claim holds, the PROBE lines will show `counted` refusing nothing against the top record with the roster spent 0 and the resume completing with its limit of 2 untouched after sending 1 request to the stub; if it does not hold, they will show a refusal — from `counted` and/or the resume — naming the undefined model (or failing to complete), with the resume sending 0 requests and the invoked record's 2-cost calls charged against the limit.

     What it showed of the claim: true

.. evd:: A keeper write to an invoked record that fails leaves that record still holding its older text, so a later count of the tree would sum that older text and...
   :id: EVD_ISSUE_41_17
   :evd_kind: measurement
   :observed_on: 2026-12-23
   :observation: With the invoked record named not kept ("holds none of the 1 records this run handed over: Is a directory (os error 21)"), left "byte-identical after the failed writes: true" still holding [("helping", Some(Tokens { input: 1, output: 1...

   What the run on issue 41 wrote down of it::

     With the invoked record named not kept ("holds none of the 1 records this run handed over: Is a directory (os error 21)"), left "byte-identical after the failed writes: true" still holding [("helping", Some(Tokens { input: 1, output: 1 }))], the later answer under cap 2 came out "Completed" with "requests during the later answer: 1" on the project as it stands, and "NodeFailed fourth SpendLimit" with "requests during the later answer: 0" after counted was changed to walk the texts under <record>.invoked/.

     The claim: A keeper write to an invoked record that fails leaves that record still holding its older text, so a later count of the tree would sum that older text and the command names the file as not kept.

     The command, run on a copy of the project:

     set -u
     export CARGO_TERM_COLOR=never
     export CARGO_TARGET_DIR=/work/cache/target
     for v in $(env | sed -n 's/^\([A-Za-z_]*API_KEY[A-Za-z0-9_]*\)=.*$/\1/p'); do eval "unset $v"; done

     echo "=== THE CLAIM ==="
     echo "A failed keeper write to an invoked record leaves that record still holding its older"
     echo "text, so a later count of the tree would sum that older text and the command names the"
     echo "file as not kept."
     echo "What it is about: the plan's counted walks every record under <record>.invoked/ at any"
     echo "depth; this experiment makes that change on the copy and shows what comes out before it"
     echo "and after, over a run whose invoked record's keeper write failed."
     echo

     F=crates/agconflo-runner/src/runner.rs
     cat >> "$F" <<'PROBE_EOF'

     #[cfg(test)]
     fn how_it(outcome: &Outcome) -> String {
         match outcome {
             Outcome::Awaiting(a) => format!("Awaiting {}", a.instance()),
             Outcome::Ended(RunEnding::Completed(_)) => "Completed".to_owned(),
             Outcome::Ended(RunEnding::NodeFailed { instance, failure }) => format!("NodeFailed {instance} {failure:?}"),
             Outcome::Ended(RunEnding::BudgetExceeded { budget }) => format!("BudgetExceeded {budget}"),
             Outcome::Ended(RunEnding::Quiescent { .. }) => "Quiescent".to_owned(),
             Outcome::Ended(RunEnding::CompletedAt { .. }) => "CompletedAt".to_owned(),
         }
     }

     #[cfg(test)]
     #[test]
     fn probe_keeper_write_to_invoked() {
         let scratch = Scratch::new("probe_keeper_write_to_invoked");
         stage(&scratch, "stage", &["ask", "review"], 20, &["review"], "");
         invoking(&scratch, 20, "");
         scratch.write(
             "flow.toml",
             "name = \"invoking\"\noutput = \"fourth\"\n\n[instances.first]\nnode_type = \"begin\"\n\n[instances.second]\nnode_type = \"staged\"\nbindings = { first = \"first\" }\n\n[instances.third]\nnode_type = \"review\"\nbindings = { before = \"second\" }\n\n[instances.fourth]\nnode_type = \"ask\"\nbindings = { before = \"third\" }\n",
         );
         let manifest = scratch.path("manifest.toml");
         let record = scratch.path("run.toml");
         let inner = scratch.path("run.toml.invoked/2-second.toml");
         let mapping = |file: &str, stub: &Stub, spend: u32| {
             scratch.write(
                 file,
                 format!(
                     "spend = {spend}\n\n[models]\nhelping = {{ model = \"openai::helper\", endpoint = \"{}\", price = {{ input = 1000000, output = 1000000 }} }}\n[roles]\nhelping = [\"helping\"]\n",
                     stub.base
                 ),
             )
         };

         // The run starts: its middle step invokes a workflow whose first step asks a
         // model priced at a million for a million (one token each way, worth two),
         // and whose second step a person performs, so the run stops inside it.
         let starting = Stub::answering("M");
         let stopped = runtime().block_on(start(
             mapped(&manifest, &mapping("start.toml", &starting, 100)),
             &record,
             &brief("x"),
         ));
         let (path, step) = awaiting_inside(stopped);
         println!("PROBE after start: awaits at {:?}/{}; requests {}", path.join("/"), step.instance(), starting.requests().len());
         let inner_before = std::fs::read_to_string(&inner).expect("the invoked record");
         println!("PROBE invoked record before: {:?}", tokens_in(&inner_before).expect("it reads"));

         // A directory where the invoked record's new record would go blocks every
         // write to it, on every system, and leaves the record file alone.
         let blocked = format!("{}.new", inner.display());
         std::fs::create_dir_all(format!("{blocked}/inside")).expect("the block");
         println!("PROBE the block stands at: {} (a directory: {})", blocked, std::path::Path::new(&blocked).is_dir());

         // Answering the invoked run's person step drives it to its end: it hands
         // over records that cannot be written, and its run goes on to a person step
         // of its own.
         let finishing = Stub::answering("M");
         let answered = runtime().block_on(answer(
             mapped(&manifest, &mapping("step3.toml", &finishing, 100)),
             &record,
             "second/s2",
             Some("ok"),
             None,
         ));
         match &answered {
             Ok(Stopped { outcome, unkept, .. }) => {
                 println!("PROBE the failed-write answer: {}", how_it(outcome));
                 match unkept {
                     Some(unkept) => println!("PROBE the file named not kept: {}", unkept),
                     None => println!("PROBE the failed-write answer reported nothing not kept"),
                 }
             }
             Err(refusal) => println!("PROBE the failed-write answer was refused: {refusal}"),
         }
         let inner_after = std::fs::read_to_string(&inner).expect("the invoked record");
         println!("PROBE invoked record byte-identical after the failed writes: {}", inner_before == inner_after);
         println!("PROBE invoked record still holds: {:?}", tokens_in(&inner_after).expect("it reads"));

         // The later count: the run's own person step is answered under a spending
         // limit of two, which the older text's two breach if the count sums them.
         let later = Stub::answering("M");
         let counted_again = runtime().block_on(answer(
             mapped(&manifest, &mapping("step4.toml", &later, 2)),
             &record,
             "third",
             Some("done"),
             None,
         ));
         match &counted_again {
             Ok(Stopped { outcome, .. }) => println!("PROBE the later answer under cap 2: {}", how_it(outcome)),
             Err(refusal) => println!("PROBE the later answer was refused: {refusal}"),
         }
         println!("PROBE requests during the later answer: {}", later.requests().len());
     }
     PROBE_EOF

     echo "=== PHASE BEFORE: the project as it stands, counted reading the top record alone ==="
     cargo test -p agconflo-runner --lib -- --exact --nocapture runner::probe_keeper_write_to_invoked > /tmp/probe_before.txt 2>&1
     echo "cargo exit: $?"
     grep -E '^PROBE |test result:|^error' /tmp/probe_before.txt

     echo
     echo "=== THE CHANGE on the copy: counted walks every .toml under <record>.invoked/ at any depth ==="
     start=$(grep -n '^fn counted(models: &ModelMap, record: &str)' "$F" | cut -d: -f1)
     end=$(awk -v s="$start" 'NR >= s && /^}$/ { print NR; exit }' "$F")
     if [ -z "$start" ] || [ -z "$end" ]; then echo "THE COUNTED FUNCTION WAS NOT FOUND"; exit 1; fi
     cat > /tmp/probe_counted_new.txt <<'NEW'
     fn counted(models: &ModelMap, record: &Path, text: &str) -> Result<(), Refusal> {
         let roster = models.roster();
         let mut spent = 0.0;
         let below = texts_under(&invoked_folder(record));
         let mut texts = std::iter::once(text).chain(below.iter().map(String::as_str));
         for held in texts {
             for (model, tokens) in tokens_in(held).unwrap_or_default() {
                 if !roster.defines(&model) {
                     return Err(Refusal::UnknownModel { model });
                 }
                 if let (Some(price), Some(tokens)) = (roster.price(&model), tokens) {
                     spent += price.of(tokens);
                 }
             }
         }
         roster.spend(spent);
         Ok(())
     }

     /// The text of every `.toml` file under `folder` at any depth, in the order
     /// they were found; a file that cannot be read adds nothing.
     fn texts_under(folder: &Path) -> Vec<String> {
         let mut texts = Vec::new();
         let Ok(entries) = std::fs::read_dir(folder) else {
             return texts;
         };
         let mut paths: Vec<PathBuf> = entries.flatten().map(|entry| entry.path()).collect();
         paths.sort();
         for path in paths {
             if path.is_dir() {
                 texts.extend(texts_under(&path));
             } else if path.extension().is_some_and(|extension| extension == "toml") {
                 if let Ok(text) = std::fs::read_to_string(&path) {
                     texts.push(text);
                 }
             }
         }
         texts
     }
     NEW
     { head -n "$((start - 1))" "$F"; cat /tmp/probe_counted_new.txt; tail -n "+$((end + 1))" "$F"; } > /tmp/probe_runner.rs
     mv /tmp/probe_runner.rs "$F"
     sed -i 's/counted(&models, &text)?;/counted(\&models, record, \&text)?;/' "$F"
     sed -i 's/counted(&models, &held)?;/counted(\&models, record, \&held)?;/' "$F"
     sed -i 's/counted(&paid, &text)/counted(\&paid, \&record, \&text)/g' "$F"
     sed -i 's/counted(&dearer, &text)/counted(\&dearer, \&record, \&text)/g' "$F"
     sed -i 's/counted(&free, &text)/counted(\&free, \&record, \&text)/g' "$F"
     sed -i 's/counted(&behind, &text)/counted(\&behind, \&record, \&text)/g' "$F"
     sed -i 's/counted(&paid, "not a record")/counted(\&paid, \&record, "not a record")/' "$F"
     echo "the changed call sites:"
     grep -n 'counted(&models, record' "$F"

     echo
     echo "=== PHASE AFTER: the change made, the same input again ==="
     cargo test -p agconflo-runner --lib -- --exact --nocapture runner::probe_keeper_write_to_invoked > /tmp/probe_after.txt 2>&1
     echo "cargo exit: $?"
     grep -E '^PROBE |test result:|^error' /tmp/probe_after.txt

     echo
     echo "=== the counted-spend tests after the change ==="
     for t in recorded_spend_counted resumed_run_counts_its_spend answered_run_counts_its_spend unknown_recorded_model_refused priced_run_not_counted; do
       out=$(cargo test -p agconflo-runner --lib -- --exact "runner::$t" 2>&1); st=$?
       echo "runner::$t exit $st; $(printf '%s\n' "$out" | grep -E 'test result:|^error' | head -1)"
     done

     echo
     echo "=== WHAT THE EXPERIMENT SHOWS ==="
     b=$(cat /tmp/probe_before.txt); a=$(cat /tmp/probe_after.txt)
     named=no;   echo "$a" | grep -qF 'the file named not kept' && named=yes
     older=no;   echo "$a" | grep -qF 'byte-identical after the failed writes: true' && echo "$a" | grep -qF 'invoked record still holds: [("helping"' && older=yes
     before_completed=no; echo "$b" | grep -qF 'the later answer under cap 2: Completed' && echo "$b" | grep -qF 'requests during the later answer: 1' && before_completed=yes
     after_refused=no; echo "$a" | grep -qF 'the later answer under cap 2: NodeFailed fourth SpendLimit' && echo "$a" | grep -qF 'requests during the later answer: 0' && after_refused=yes
     echo "the command named the not-kept invoked record: $named"
     echo "the failed write left the invoked record its older text (byte-identical, still the priced exchange): $older"
     echo "before the change the later count did not sum the older text (cap 2, completed, 1 request): $before_completed"
     echo "after the change the later count summed the older text (cap 2, refused SpendLimit, 0 requests): $after_refused"
     if [ "$named" = yes ] && [ "$older" = yes ] && [ "$before_completed" = yes ] && [ "$after_refused" = yes ]; then
       echo "THE CLAIM HOLDS: a failed keeper write to the invoked record left it holding its older text and the command named it not kept; the plan's tree-walking counted sums that older text, which the counted as it stands does not."
     else
       echo "THE CLAIM DID NOT SHOW AS STATED: one of the facts above did not come out; the printed output is all there is."
     fi

     Expected before it ran: If true: the printed PROBE lines show the failed-write answer naming the invoked record as not kept, that record byte-identical and still holding its priced exchange, the later cap-2 answer Completed with 1 request before the change and NodeFailed SpendLimit with 0 requests after it, so named/older/before_completed/after_refused are all yes and it ends "THE CLAIM HOLDS"; if false, one or more print no (nothing named not kept, the record altered or overwritten, the older text gone, the later count unchanged, or the probe failing to build/run in a phase so no PROBE lines appear), and it ends "THE CLAIM DID NOT SHOW AS STATED: one of the facts above did not come out; the printed output is all there is."

     What it showed of the claim: true

.. evd:: An invoked record can be read with an ordinary file read while another process holds that record's keeper lock, so a read-only walk over the invoked folder...
   :id: EVD_ISSUE_41_18
   :evd_kind: measurement
   :observed_on: 2026-12-23
   :observation: The run printed "PROBE: holder signalled it holds the lock = true", then the control "PROBE: positive control, a new keeper for the held record = Err(Held { lock: \"/tmp/agconflo-probe-lock-read-37/run.toml.invoked/1-invoked.toml.lock\"...

   What the run on issue 41 wrote down of it::

     The run printed "PROBE: holder signalled it holds the lock = true", then the control "PROBE: positive control, a new keeper for the held record = Err(Held { lock: \"/tmp/agconflo-probe-lock-read-37/run.toml.invoked/1-invoked.toml.lock\" })" with "positive control fired (lock held by another process) = true", then "PROBE: ordinary read of 1-invoked.toml gave \"invoked record text\"" and "PROBE: ordinary reads over the invoked folder: 1 read, 0 failed", ending with "PROBE RESULT: TRUE - an ordinary file read of an invoked record is not blocked while its keeper lock is held" and "=== cargo exit: 0 ===".

     The claim: An invoked record can be read with an ordinary file read while another process holds that record's keeper lock, so a read-only walk over the invoked folder is not blocked by a held invoked record.

     The command, run on a copy of the project:

     cd "$(pwd)"
     mkdir -p crates/agconflo-runner/examples
     cat > crates/agconflo-runner/examples/probe_lock_read.rs <<'EOF'
     //! Probe: an ordinary file read of an invoked record while another process
     //! holds that record's keeper lock.
     use agconflo_runner::{KeeperRefusal, RecordKeeper};
     use std::io::{BufRead, BufReader, Write};
     use std::path::{Path, PathBuf};
     use std::process::{Command, Stdio};

     fn invoked_folder(record: &Path) -> PathBuf {
         let mut name = record.as_os_str().to_owned();
         name.push(".invoked");
         PathBuf::from(name)
     }

     fn main() {
         // Holder mode: another process holds the invoked record's keeper lock.
         if let Some(record) = std::env::var_os("PROBE_HOLD_RECORD") {
             let record = PathBuf::from(&record);
             let mut keeper = RecordKeeper::new_run(&record).expect("the holder takes the record");
             keeper.keep("invoked record text");
             println!("PROBE-CHILD: holds the lock, signalling");
             std::io::stdout().flush().expect("stdout flushed");
             std::thread::sleep(std::time::Duration::from_secs(120));
             return;
         }

         let root = std::env::temp_dir()
             .join(format!("agconflo-probe-lock-read-{}", std::process::id()));
         let _ = std::fs::remove_dir_all(&root);
         std::fs::create_dir_all(&root).expect("scratch made");
         let top = root.join("run.toml");
         std::fs::write(&top, "top record").expect("top written");
         let folder = invoked_folder(&top);
         std::fs::create_dir_all(&folder).expect("invoked folder made");
         let invoked = folder.join("1-invoked.toml");

         let mut child = Command::new(std::env::current_exe().expect("this binary"))
             .env("PROBE_HOLD_RECORD", &invoked)
             .stdout(Stdio::piped())
             .spawn()
             .expect("the holder child spawned");
         let mut lines = BufRead::lines(BufReader::new(child.stdout.take().expect("stdout")));
         let signaled =
             lines.any(|line| line.expect("a line") == "PROBE-CHILD: holds the lock, signalling");
         println!("PROBE: holder signalled it holds the lock = {signaled}");

         // Positive control: another process holds the lock, so a new keeper for
         // the same record is refused as Held.
         let control = RecordKeeper::resume(&invoked);
         let control_holds = matches!(control, Err(KeeperRefusal::Held { .. }));
         println!("PROBE: positive control, a new keeper for the held record = {control:?}");
         println!("PROBE: positive control fired (lock held by another process) = {control_holds}");

         // The claim: a read-only walk over the invoked folder reads the record
         // with ordinary file reads while the lock is held.
         let mut walked = 0usize;
         let mut failed: Vec<String> = Vec::new();
         match std::fs::read_dir(&folder) {
             Ok(entries) => {
                 for entry in entries.flatten() {
                     let path = entry.path();
                     if path.extension().is_some_and(|extension| extension == "toml") {
                         match std::fs::read_to_string(&path) {
                             Ok(text) => {
                                 walked += 1;
                                 println!(
                                     "PROBE: ordinary read of {} gave {:?}",
                                     path.file_name().unwrap_or_default().to_string_lossy(),
                                     text
                                 );
                             }
                             Err(error) => failed.push(format!("{}: {error}", path.display())),
                         }
                     }
                 }
             }
             Err(error) => failed.push(format!("read_dir {}: {error}", folder.display())),
         }
         println!(
             "PROBE: ordinary reads over the invoked folder: {walked} read, {} failed",
             failed.len()
         );
         for each in &failed {
             println!("PROBE: read failure {each}");
         }

         let _ = child.kill();
         let _ = child.wait();
         let _ = std::fs::remove_dir_all(&root);

         if !signaled {
             println!("PROBE RESULT: INCONCLUSIVE - the holder never signalled");
         } else if !control_holds {
             println!("PROBE RESULT: INCONCLUSIVE - another process did not hold the lock");
         } else if failed.is_empty() && walked >= 1 {
             println!("PROBE RESULT: TRUE - an ordinary file read of an invoked record is not blocked while its keeper lock is held");
         } else {
             println!("PROBE RESULT: FALSE - the held lock blocked the read");
         }
     }
     EOF
     echo "=== building and running the probe ==="
     cargo run -p agconflo-runner --example probe_lock_read 2>&1
     echo "=== cargo exit: $? ==="

     Expected before it ran: If the claim is true the run ends with `PROBE: positive control fired (lock held by another process) = true`, `PROBE: ordinary reads over the invoked folder: 1 read, 0 failed` and `PROBE RESULT: TRUE - an ordinary file read of an invoked record is not blocked while its keeper lock is held`, whereas if it is false the lock makes the ordinary read fail, so a `PROBE: read failure …` line appears with the failed count above zero and the run ends with `PROBE RESULT: FALSE - the held lock blocked the read` (with `PROBE RESULT: INCONCLUSIVE - the holder never signalled` or `- another process did not hold the lock` instead, if the stimulus never fired).

     What it showed of the claim: true

.. evd:: The CLI can be driven end to end with a mapping that prices a model and sets a spending limit and with `--models` left out, and such a run proceeds with its...
   :id: EVD_ISSUE_41_19
   :evd_kind: measurement
   :observed_on: 2026-12-23
   :observation: The build finished and the control with `--models priced.toml` ran clean -- "run exit: 0", 2 record exchanges naming the model, 2 requests served -- while `tight.toml` stopped at "exit: 5" with "the run has spent its spending limit"...

   What the run on issue 41 wrote down of it::

     The build finished and the control with `--models priced.toml` ran clean -- "run exit: 0", 2 record exchanges naming the model, 2 requests served -- while `tight.toml` stopped at "exit: 5" with "the run has spent its spending limit" after 1 exchange and 3 total served requests, the run with `--models` left out stopped at "run exit: 5" with "the role helping is mapped to no model", serving "0 more than before" and leaving "exchanges the record holds naming the model: 0", and the resume of the priced record stopped at "resume exit: 4" with "refused: the record names the model helping, which the model mapping does not define".

     The claim: The CLI can be driven end to end with a mapping that prices a model and sets a spending limit and with `--models` left out, and such a run proceeds with its calls charged at that model's price.

     The command, run on a copy of the project:

     set -u
     export CARGO_TERM_COLOR=never
     for v in $(env | sed -n 's/^\([A-Za-z_]*API_KEY[A-Za-z0-9_]*\)=.*$/\1/p'); do unset "$v"; done
     WORKSPACE=$(pwd)
     echo "=== the claim ==="
     echo "The CLI can be driven end to end with a mapping that prices a model and sets a spending limit, even with --models left out, and such a run proceeds with its calls charged at that model's price."
     echo
     echo "=== the project as it stands: the CLI built ==="
     cargo build -p agconflo-cli 2>&1 | tail -1
     BIN="${CARGO_TARGET_DIR:-$WORKSPACE/target}/debug/agconflo"
     [ -x "$BIN" ] || { echo "no binary at $BIN"; exit 1; }
     P=/tmp/probe_cli_models
     rm -rf "$P"; mkdir -p "$P"
     cat > "$P/probe_stub.rs" <<'EOF'
     use std::io::{Read, Write};
     use std::net::TcpListener;

     fn main() {
         let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
         let addr = listener.local_addr().expect("addr");
         println!("PORT {}", addr.port());
         std::io::stdout().flush().ok();
         for stream in listener.incoming() {
             let Ok(mut connection) = stream else { continue };
             if !read_request(&mut connection) {
                 continue;
             }
             let reply = r#"{"id": "c", "object": "chat.completion", "created": 0, "model": "stub", "choices": [{"index": 0, "finish_reason": "stop", "message": {"role": "assistant", "content": "M"}}], "usage": {"prompt_tokens": 1, "completion_tokens": 1, "total_tokens": 2}}"#;
             let _ = write!(
                 connection,
                 "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{}",
                 reply.len(),
                 reply
             );
             let _ = connection.flush();
             println!("SERVED");
             std::io::stdout().flush().ok();
         }
     }

     fn read_request(connection: &mut std::net::TcpStream) -> bool {
         let mut received = Vec::new();
         let mut chunk = [0u8; 8192];
         loop {
             let Ok(read) = connection.read(&mut chunk) else {
                 return false;
             };
             if read == 0 {
                 return false;
             }
             received.extend_from_slice(&chunk[..read]);
             let Some(end) = received.windows(4).position(|w| w == b"\r\n\r\n") else {
                 continue;
             };
             let head = String::from_utf8_lossy(&received[..end]).to_ascii_lowercase();
             let length: usize = head
                 .lines()
                 .find_map(|line| line.strip_prefix("content-length:"))
                 .and_then(|value| value.trim().parse().ok())
                 .unwrap_or(0);
             if received.len() >= end + 4 + length {
                 return true;
             }
         }
     }
     EOF
     rustc -O "$P/probe_stub.rs" -o "$P/probe_stub" 2>&1 | tail -3
     [ -x "$P/probe_stub" ] || { echo "STUB BUILD FAILED"; exit 1; }
     "$P/probe_stub" > "$P/stub.out" 2>&1 &
     STUB=$!
     for i in $(seq 1 200); do grep -q PORT "$P/stub.out" 2>/dev/null && break; sleep 0.05; done
     PORT=$(sed -n 's/^PORT //p' "$P/stub.out" | head -1)
     [ -n "$PORT" ] || { echo "no port from the stub"; kill $STUB 2>/dev/null; exit 1; }
     echo "stub port: $PORT"
     D="$P/w"
     rm -rf "$D"; mkdir -p "$D"
     cat > "$D/types.toml" <<'EOF'
     [types.begin]
     required = { brief = "note" }
     output = "note"

     [types.ask]
     required = { before = "note" }
     output = "note"
     EOF
     cat > "$D/begin.lua" <<'EOF'
     local given, host = ...
     return host.compose(host.output, {given.brief}, '')
     EOF
     cat > "$D/ask.lua" <<'EOF'
     local given, host = ...
     return host.text(host.output, host.complete('helping', given.before):render())
     EOF
     cat > "$D/flow.toml" <<'EOF'
     name = "twice"
     output = "third"

     [instances.first]
     node_type = "begin"

     [instances.second]
     node_type = "ask"
     bindings = { before = "first" }

     [instances.third]
     node_type = "ask"
     bindings = { before = "second" }
     EOF
     cat > "$D/manifest.toml" <<'EOF'
     workflow = "flow.toml"
     types = ["types.toml"]
     budget = 10

     [scripts]
     begin = "begin.lua"
     ask = "ask.lua"
     EOF
     cat > "$D/priced.toml" <<EOF
     spend = 100

     [models]
     helping = { model = "openai::helper", endpoint = "http://127.0.0.1:$PORT/v1/", price = { input = 1000000, output = 1000000 } }

     [roles]
     helping = ["helping"]
     EOF
     cat > "$D/tight.toml" <<EOF
     spend = 2

     [models]
     helping = { model = "openai::helper", endpoint = "http://127.0.0.1:$PORT/v1/", price = { input = 1000000, output = 1000000 } }

     [roles]
     helping = ["helping"]
     EOF
     cd "$D"
     served() { grep -c SERVED "$P/stub.out" 2>/dev/null; }
     echo
     echo "=== the workflow: first passes its brief on, second and third each call the role helping; the mapping prices it at 1000000 a million (one token each way: two a call) ==="
     echo "--- priced.toml: $(grep '^spend' priced.toml); tight.toml: $(grep '^spend' tight.toml)"
     echo
     echo "=== phase 1, the control: run with --models priced.toml (spend = 100) ==="
     "$BIN" run manifest.toml --record a.toml --models priced.toml --arg first brief x > a.out 2> a.err; a_exit=$?
     echo "run exit: $a_exit; stdout: $(cat a.out); stderr: $(cat a.err)"
     echo "exchanges the record holds naming the model: $(grep -c 'model = "helping"' a.toml); the stub served $(served) request(s)"
     echo
     echo "=== phase 2: run with --models tight.toml (spend = 2): what the first call was charged ==="
     "$BIN" run manifest.toml --record b.toml --models tight.toml --arg first brief x > b.out 2> b.err; b_exit=$?
     echo "run exit: $b_exit; stdout: $(cat b.out); stderr: $(cat b.err)"
     echo "the stub served $(served) request(s) in all; exchanges the record holds naming the model: $(grep -c 'model = "helping"' b.toml 2>/dev/null)"
     echo
     echo "=== phase 3, the claim: run with --models LEFT OUT ==="
     before_c=$(served)
     "$BIN" run manifest.toml --record c.toml --arg first brief x > c.out 2> c.err; c_exit=$?
     echo "run exit: $c_exit; stdout: $(cat c.out); stderr: $(cat c.err)"
     echo "the stub served $(served) request(s) in all, $(($(( $(served) )) - $before_c)) more than before; exchanges the record holds naming the model: $(grep -c 'model = "helping"' c.toml 2>/dev/null)"
     echo "--- the record the left-out run left:"; cat c.toml
     echo
     echo "=== phase 4, the claim: resume phase 1's record with --models LEFT OUT ==="
     "$BIN" resume manifest.toml --record a.toml > d.out 2> d.err; d_exit=$?
     echo "resume exit: $d_exit; stdout: $(cat d.out); stderr: $(cat d.err)"
     echo
     echo "=== what the experiment shows ==="
     c_proceeded=no; { [ "$c_exit" = 0 ] || [ "$c_exit" = 3 ]; } && c_proceeded=yes
     c_charged=no; { [ "$(grep -c 'model = "helping"' c.toml 2>/dev/null)" != 0 ] || [ "$(served)" -gt "$before_c" ]; } && c_charged=yes
     d_proceeded=no; { [ "$d_exit" = 0 ] || [ "$d_exit" = 3 ]; } && d_proceeded=yes
     control=no; { [ "$a_exit" = 0 ] && [ "$(grep -c 'model = "helping"' a.toml)" = 2 ]; } && control=yes
     echo "the control with --models given: exit $a_exit, 2 exchanges named the model, $(( $(served) )) requests served - fired: $control"
     echo "with --models left out, the run: exit $c_exit, proceeded: $c_proceeded, calls charged: $c_charged; the resume: exit $d_exit, proceeded: $d_proceeded"
     if [ "$c_proceeded" = yes ] && [ "$c_charged" = yes ] && [ "$d_proceeded" = yes ]; then
       echo "THE CLAIM COMES OUT TRUE: the CLI was driven end to end with a mapping that prices a model and sets a spending limit even with --models left out, and the run proceeded with its calls charged at that model's price"
     else
       echo "THE CLAIM COMES OUT FALSE: with --models left out the run did not proceed with its calls charged at the model's price - it stopped as printed above; the CLI is driven end to end with such a mapping only with --models given, as the control shows"
     fi
     kill $STUB 2>/dev/null
     echo DONE

     Expected before it ran: If true, the script ends with the line THE CLAIM COMES OUT TRUE (driven end to end with such a mapping even with --models left out), after the control fired (a.toml holds two exchanges naming model = "helping", stub served requests), phase 3's left-out run exits 0 or 3 and proceeds with its calls charged (c.toml names the model or the stub served more than before), and the left-out resume also exits 0 or 3; if false, it ends with THE CLAIM COMES OUT FALSE — the left-out run stopped as printed or made no charged call and/or the resume did not proceed, while the control with --models given still fired, so such a mapping drives the CLI only with --models given.

     What it showed of the claim: false

.. evd:: Neither the issue nor a decision asks for this change of outcome: A run record written before the change, lying on disk at version 16 -- a stopped run's...
   :id: EVD_ISSUE_41_20
   :evd_kind: measurement
   :observed_on: 2026-12-23
   :observation: The probe showed that a run record this engine wrote and stopped with, saying `version = "16"`, was taken up before the change by `resume` (`Ok, the run goes on: Awaiting(...)`) and by `answer` (`Ended(Completed(Context { ... text:...

   What the run on issue 41 wrote down of it::

     The probe showed that a run record this engine wrote and stopped with, saying `version = "16"`, was taken up before the change by `resume` (`Ok, the run goes on: Awaiting(...)`) and by `answer` (`Ended(Completed(Context { ... text: "fine+c" }))`), and that after `const VERSION` in `crates/agconflo-core/src/record.rs` was changed from `"16"` to `"17"`, the same saved record, still reading `version = "16"`, was refused by both calls with `not a run record: 1:11: version '16', where this reads version 17`, leaving the file afterwards still saying `version = "16"`.

     The claim: Neither the issue nor a decision asks for this change of outcome: A run record written before the change, lying on disk at version 16 — a stopped run's `spent.toml`, say — taken up by `resume` or `answer`: today the engine reads it and the run goes on; after the change the version gate refuses it, "version '16', where this reads version 17", so nothing runs and the record stays unreadable until the run is performed again.

     The command, run on a copy of the project:

     set -e
     cat >> crates/agconflo-runner/src/runner.rs <<'EOF'

     #[cfg(test)]
     #[test]
     fn probe_v16_record_taken_up_before() {
         let scratch = Scratch::new("probe_v16_record_taken_up_before");
         let manifest = project(&scratch, "review", 5);
         let sources = Sources {
             manifest: &manifest,
             models: None,
             grants: None,
         };
         let record = scratch.path("spent.toml");
         let started = runtime().block_on(start(sources, &record, &brief("x")));
         match &started {
             Ok(stopped) => println!("start: Ok, the run stops awaiting: {:?}", stopped.outcome),
             Err(refused) => println!("start: Err: {refused}"),
         }
         let text = std::fs::read_to_string(&record).expect("the record file the run stopped with");
         let version = text
             .lines()
             .find(|line| line.starts_with("version"))
             .expect("the record says its version")
             .to_owned();
         println!("the record the run stopped with says: {version}");
         match runtime().block_on(resume(sources, &record)) {
             Ok(stopped) => println!("resume on this engine: Ok, the run goes on: {:?}", stopped.outcome),
             Err(refused) => println!("resume on this engine: Err: {refused}"),
         }
         match runtime().block_on(answer(sources, &record, "second", Some("fine"), None)) {
             Ok(stopped) => println!("answer on this engine: Ok, the run goes on: {:?}", stopped.outcome),
             Err(refused) => println!("answer on this engine: Err: {refused}"),
         }
         let saved = std::env::temp_dir().join("agconflo-probe-v16-record.toml");
         std::fs::write(&saved, &text).expect("the record saved for the after run");
         println!("the record saved to {}", saved.display());
     }

     #[cfg(test)]
     #[test]
     fn probe_v16_record_taken_up_after() {
         let scratch = Scratch::new("probe_v16_record_taken_up_after");
         let manifest = project(&scratch, "review", 5);
         let sources = Sources {
             manifest: &manifest,
             models: None,
             grants: None,
         };
         let saved = std::env::temp_dir().join("agconflo-probe-v16-record.toml");
         let text = std::fs::read_to_string(&saved)
             .unwrap_or_else(|error| panic!("the record the before run wrote to {}: {error}", saved.display()));
         let version = text
             .lines()
             .find(|line| line.starts_with("version"))
             .expect("the record says its version")
             .to_owned();
         println!("the record on disk still says: {version}");
         let record = scratch.path("spent.toml");
         std::fs::write(&record, &text).expect("the record put back as it lay on disk");
         match runtime().block_on(resume(sources, &record)) {
             Ok(stopped) => println!("resume after the change: Ok, the run goes on: {:?}", stopped.outcome),
             Err(refused) => println!("resume after the change: Err: {refused}"),
         }
         match runtime().block_on(answer(sources, &record, "second", Some("fine"), None)) {
             Ok(stopped) => println!("answer after the change: Ok, the run goes on: {:?}", stopped.outcome),
             Err(refused) => println!("answer after the change: Err: {refused}"),
         }
         let again = std::fs::read_to_string(&record).expect("the record file");
         println!(
             "the record file afterwards says: {}",
             again.lines().find(|line| line.starts_with("version")).expect("a version line")
         );
     }
     EOF
     echo "=== before the change: a v16 record written by this engine and taken up by it ==="
     cargo test -p agconflo-runner probe_v16_record_taken_up_before -- --nocapture 2>&1 | sed -n '/running 1 test/,/test result/p'
     echo "=== the change: VERSION 16 to 17 in crates/agconflo-core/src/record.rs ==="
     grep -n 'const VERSION' crates/agconflo-core/src/record.rs
     sed -i '30s/.*/const VERSION: \&str = "17";/' crates/agconflo-core/src/record.rs
     grep -n 'const VERSION' crates/agconflo-core/src/record.rs
     echo "=== after the change: the same v16 record on disk taken up by this engine ==="
     cargo test -p agconflo-runner probe_v16_record_taken_up_after -- --nocapture 2>&1 | sed -n '/running 1 test/,/test result/p'

     Expected before it ran: If the claim holds, the before run prints a record saying version "16" with resume and answer both Ok (the run goes on), the greps bracket line 30 turning "16" into "17", and the after run prints the record still saying "16" while resume and answer both Err on the version gate ("version '16', where this reads version 17"), the file afterwards still "16"; if not, the after run shows the same Ok-continues as before (the gate takes the older record, it was never 16, or the sed hit another line so both greps match and nothing changed), an Err from another cause (missing record, manifest or question mismatch), or no version line at all, rather than that version refusal leaving the old record unreadable.

     What it showed of the claim: true
