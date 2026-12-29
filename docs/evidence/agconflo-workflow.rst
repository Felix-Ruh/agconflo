====================================
Evidence about the Agconflo workflow
====================================

Measurements behind the decisions of ``workflows/agconflo-workflow``, taken
while its commands, its image and its search service were built.

.. evd:: A tool step's container reached a search service at the bridge's gateway and at its own address
   :id: EVD_SEARCH_REACHED_FROM_A_TOOL
   :evd_kind: measurement
   :observed_on: 2026-12-21
   :observation: Of six ways to run the search service, a container on Docker's default bridge reached it by its own address on that bridge and at a port published at the bridge's gateway, and not at one published at 127.0.0.1 or on another network.
   :concerns: WORKFLOW_AGCONFLO, TOOL_DOCKER

   The service was the pinned SearXNG image; the asking container was made
   as ``Sandbox`` makes one whose tool asks for the network: on ``bridge``,
   a read-only root, no capabilities, no new privileges, run as the
   caller's user. Asked for ``/healthz``:

   - on the bridge, at its own address (172.17.0.2, port 8080): answered;
   - on the bridge, published at the gateway (172.17.0.1): answered;
   - on the bridge, published at 127.0.0.1: connection refused;
   - on a network of its own, at its own address: timed out;
   - on a network of its own, published at the gateway: answered;
   - on both networks, at its address on the bridge: answered, and that
     address was 172.17.0.3 where the first try's was 172.17.0.2.

   The machine's firewall, ufw, was active. The service was up one second
   after its container was made and held 89 MB.

.. evd:: The search service gave a page answering eight of ten questions among its first five results
   :id: EVD_OWN_SEARCH_ANSWERS
   :evd_kind: measurement
   :observed_on: 2026-12-21
   :observation: Of ten questions a plan of this project might ask, search-web.sh gave a page that answers among its first five results for eight, at the first for seven, each in 0.7 to 6.3 s; read-page.sh read 37 of the 50 pages.
   :concerns: WORKFLOW_AGCONFLO

   A crate's behaviour (tokio, proptest, mlua, nextest), a tool's flag
   (curl, git, Docker), the GitHub API twice and a Rust version; the
   sentence that answers was fixed before asking, and each page found to
   hold it was then read, since for one question the words stood there
   without the answer. Both commands ran in containers made as a tool's.

   Missed were what ``curl --connect-to`` does with a proxy, whose page
   stood tenth and came first once the question named the option, and what
   ``-z`` does in ``git diff-tree``, missed again when put otherwise. Not
   read were the pages of Stack Overflow (6), Medium and one blog, which
   answered 403, of DeepWiki (2, 429) and of Reddit (3), which shows
   nothing without its scripts.

.. evd:: The search service had results from two engines, and one of them stopped after sixteen questions
   :id: EVD_OWN_SEARCH_LEFT_WITH_ONE_ENGINE
   :evd_kind: measurement
   :observed_on: 2026-12-22
   :observation: With the settings dsh's instance has, every result came from Google CSE and DuckDuckGo; DuckDuckGo answered with a CAPTCHA from the seventeenth question of an hour on, and Google CSE alone then answered eight of the same ten questions.
   :concerns: WORKFLOW_AGCONFLO

   Those are the only two engines for the whole web that the instance has
   turned on, as its ``/config`` lists them; Google CSE gave 20 results a
   question and DuckDuckGo up to 10. Asked a second time with the one
   engine left, all eight answers stood at the first result, and the same
   two questions of ``EVD_OWN_SEARCH_ANSWERS`` were missed. Whether Google
   CSE stops too, after hundreds of questions of a run, was not measured;
   ``search-web.sh`` then fails, naming the engines and what they said.

.. evd:: The page command refused this machine's own service each way a plain request reached it
   :id: EVD_PAGE_COMMAND_REFUSED_THIS_MACHINE
   :evd_kind: measurement
   :observed_on: 2026-12-21
   :observation: From a tool's container curl was answered by the search service at 172.17.0.1 by its number, by the same number in one piece and by a public name that resolves to it; read-page.sh refused all three.
   :concerns: WORKFLOW_AGCONFLO

   Two public sites that send on to any address refused to send to an
   internal one, so being sent on is proved against the stub alone:
   ``commands/test.sh`` gives a container a public-looking and a private
   network, shows a plain request reaching the private one, and then that
   ``read-page.sh`` reaches it by no spelling, name, second answer of a
   name's server or redirect, nor any of 25 addresses of the ranges it
   refuses.

.. evd:: w3m and lynx give the same words of a page, w3m without marks for its buttons
   :id: EVD_PAGE_TEXT_COMPARED
   :evd_kind: measurement
   :observed_on: 2026-12-21
   :observation: On seven pages w3m and lynx printed the same words but for at most 14 of a page, in 7 to 86 KB, lynx with a mark for each button; html2text printed up to 2.2 times as much. The main element alone left out a third of GitHub's pages.
   :concerns: WORKFLOW_AGCONFLO

   Pages of docs.rs, docs.github.com, man7.org, the Cargo book, Docker's
   documentation, a GitHub issue and Wikipedia, each program given the page
   on its standard input; the words are those of three letters and more,
   and the ones only one of the two printed were labels of frames, links
   and pictures. With the ``main`` element alone GitHub's
   reference page fell from 21165 to 13730 bytes and its issue from 7662 to
   4732, what went being menus. The longest was a page of man7.org, 86161
   bytes, which has no such element. ``w3m`` fetched nothing of what a page
   of the test names in frames, images and a refresh.

.. evd:: The tracker found ten known issues when searched for any of six words, seven for all of them
   :id: EVD_TRACKER_SEARCH_ANY_WORD
   :evd_kind: measurement
   :observed_on: 2026-12-21
   :observation: Asked for a finding's words, GitHub's issue search gave the known issue among its first eight answers for 7 of 10 findings with every word asked for, 8 of 10 in hybrid mode and 10 of 10 with the first six words joined by OR.
   :concerns: WORKFLOW_AGCONFLO, TOOL_GH

   Ten issues of Felix-Ruh/agconflo-issues, each with four to seven words
   chosen knowing its title and not its text, as "test container timeout
   10 s load" for #67; asked through ``GET /search/issues`` with ``is:issue`` and
   the repository, eight answers a page. All words together is what ``gh
   issue list --search`` and the issue workflow's ``TRACKER_SEARCH`` ask:
   two of its three misses answered nothing at all, the third one other
   issue. With OR the known issue stood first for eight, second for one and
   sixth for one. GitHub takes at most five AND, OR or NOT in a query.

.. evd:: What the commands need cost the project's image 19 MB, and an image of their own 384 MB
   :id: EVD_COMMANDS_IMAGE_COST
   :evd_kind: measurement
   :observed_on: 2026-12-21
   :observation: Built without a cache, the issue workflow's image took 18 s and 1461 MB, the same with curl, openssl, trurl and w3m 15 s and 1480 MB, and an image of Debian with git, jq and those four alone 27 s and 384 MB beside it.
   :concerns: WORKFLOW_AGCONFLO, TOOL_DOCKER

   Each is one ``apt-get`` layer on its pinned base, the first two on the
   Rust image with rustfmt and clippy added; the times are mostly the
   packages' download and vary by that much. An image built on a machine
   gets a new id at each build (``EVD_ISSUE_IMAGE_NEEDS_THE_PROXY``).

.. evd:: Building an image again under its tag removed the one another checkout named
   :id: EVD_IMAGE_GONE_WITH_ITS_TAG
   :evd_kind: measurement
   :observed_on: 2026-12-22
   :observation: With the tool image built under one tag, preparing a second checkout gave the tag to a new image, and the id the first checkout had written down answered "No such image"; tagged by its sources, both checkouts named one image.
   :concerns: WORKFLOW_AGCONFLO, TOOL_DOCKER

   Docker 29 with the containerd image store, which keeps no image without
   a name. The two builds had the same sources and still other ids, as
   ``EVD_ISSUE_IMAGE_NEEDS_THE_PROXY`` found. With the new tag a second
   checkout of the same sources built nothing, and one whose Dockerfile
   differed built its own beside the first. ``workflows/issue/prepare.sh``
   builds under one tag still.

.. evd:: An issue was read on GitHub from a container, by a token good for the tracker's issues alone
   :id: EVD_ISSUE_READ_FROM_A_CONTAINER
   :evd_kind: measurement
   :observed_on: 2026-12-21
   :observation: read-issue.sh in a locked-down container, the app's key mounted as its secret, printed issue 2 of Felix-Ruh/agconflo-issues in 56784 bytes, the same text gh gives a person, by a token asked for with that repository and issues to read.
   :concerns: WORKFLOW_AGCONFLO, TOOL_GH

   The container was made as ``Sandbox`` makes one: on ``bridge``, a
   read-only root, no capabilities, no new privileges, the caller's user.
   The ids came from the account's ``app.env``, read inside the container
   alone. It is the only call the commands have made to the real GitHub;
   the others were proved against the stub ``commands/test.sh`` starts.
   The issue is longer than the 12000 bytes the issue workflow's grants
   let a step give back.

.. evd:: A setting in the clone's git folder had a program read the key while the work was pushed
   :id: EVD_CLONE_SETTING_READ_THE_KEY
   :evd_kind: measurement
   :observed_on: 2026-12-21
   :observation: With core.fsmonitor naming a program in the clone's .git/config, written there by workflow-edit file, the first push-work.sh ran that program in its container, where it read the app's key; a submodule's own core.fsmonitor was run too.
   :concerns: WORKFLOW_AGCONFLO, TOOL_GIT

   Against the stub of GitHub, with a key made for the test: the program
   counted the 1708 bytes of ``/run/secrets/github``. ``git status`` ran
   it, which the command calls to say what it leaves unpushed.
   ``workflow-edit file``, which applies the edits a model writes, takes
   ``.git/config`` as a path like any other. For the submodule, a folder
   under a gitlink holding a repository of its own, ``git status`` went
   into it and ran what its settings name.

.. evd:: The GitHub commands ran as tools of a manifest, from the issue to the pull request ready
   :id: EVD_GITHUB_COMMANDS_RUN_BY_THE_ENGINE
   :evd_kind: measurement
   :observed_on: 2026-12-21
   :observation: One run of agconflo read an issue, opened a pull request, pushed a plan and pushed a commit through five tools against the stub of GitHub, its clone read-only for opening and for the work, and its record held no token.
   :concerns: WORKFLOW_AGCONFLO, TOOL_GH

   A throwaway manifest named each command as ``sh workflow/<name>.sh``
   with the app's key as a secret, the settings and the network; the grants
   gave the stub's address for ``api.github.com`` and its certificate as
   ``trust``. The plan was the text of the steps before it. Run again with
   no address granted but a proxy, every one of the 29 connections went
   through it, and what the proxy was sent held no token.

.. evd:: Asked for a path, a colon and why, the local model puts a line number and a dash
   :id: EVD_NAMED_ITEMS_ON_THE_LOCAL_MODEL
   :evd_kind: measurement
   :observed_on: 2026-12-22
   :concerns: WORKFLOW_AGCONFLO
   :observation: Of four lists of items asked for as a path or an id, a colon and why, two came as path, colon, line number and a dash; asked for in the layout NAME: TEXT without a line number, all ten items of the four lists came as asked.

   ``blocks/understand`` run by itself, twice, on the rotate fixture and its
   issue, with Qwen4-35B-A3B Q4 at ``127.0.0.1:9932``, the workflow's own
   mapping. In the first run the files deciding the behaviour and their
   callers came as ``rotate.sh:8`` and ``tests/run.sh:24``, each followed by
   a dash and the reason; the tests and the texts came as asked.
   ``tests/run.sh`` stood in two items with different line numbers, which
   code sorting by the path would have taken for one and dropped the
   second. The second run asked in the new words.

   The eight steps took 2 to 32 s each in the first run and up to 82 s in
   the second, while whole test suites ran beside it, with up to eight calls
   of their tools. What they said of the script was true, line numbers
   included.

.. evd:: With every step's own retry wired as a route, 15 of the one workflow's 37 documents are refused
   :id: EVD_RETRIES_WIRED_INTO_THE_WORKFLOW
   :evd_kind: measurement
   :observed_on: 2026-12-22
   :concerns: WORKFLOW_AGCONFLO
   :observation: A router behind each of 63 model steps, sending it back for its own answer's faults, made 244 instances of 181, and agconflo check, which passed all 37 manifests before, refused 15 of them.

   The documents of ``workflows/agconflo-workflow`` at 324e48c with their
   manifests, changed in a copy by a program: each step asking a model and
   naming no endings got a parameter ``back`` with a first text, and a
   router given its answer, its one branch leading back to the step, its
   other to whatever read the step. The engine was that of 9ac06ab.

   Refused were a step in a loop whose first step is another, as its own
   retry is then a loop inside a loop (``DEC_NEVER_TOGETHER_IS_WIRING``),
   and a list taken part by part, which has to be a step's output and not a
   router's input (``DEC_EACH_OF_AN_OUTPUT_OR_AN_ARGUMENT``); the other
   documents invoke one of those.

   Three workflows of three steps, a step, its reader and a judge, told the
   shapes apart: the step given what the reader and what the judge sent back
   by two bindings is refused; by one binding naming both, it passes; and
   with a step before it in the loop it is refused again.

.. evd:: A test passed without the change and then failed with it, the older build being taken for the newer copy
   :id: EVD_STALE_BUILD_OF_A_COPY
   :evd_kind: measurement
   :observed_on: 2026-12-22
   :concerns: WORKFLOW_AGCONFLO
   :observation: A copy of the wrap fixture with the change, made after one without it had been built at the same path, failed the test the change is for; with every file given a new time it passed. That costs Agconflo's whole build 4 s.

   The scenario ``without-a-graph``, a stand-in for the model: ``run-twice.sh``
   built and ran the new test with the change and without it, as it should,
   and ``run-tests.sh`` then failed it on a copy holding the change, made by
   ``cp -a`` at the same path, with the same ``CARGO_TARGET_DIR``.

   Agconflo's cost was measured in the tool image on a clone of it: ``cargo
   build --workspace --all-targets`` took 35 s from the dependencies
   fetched, under 1 s run again, and 4 s after every file git tracks was
   touched, since the compiler goes by what a file holds.

.. evd:: Containers that use no Docker engine each waited about nine seconds for one
   :id: EVD_ENGINES_NOBODY_USED
   :evd_kind: measurement
   :observed_on: 2026-12-22
   :concerns: WORKFLOW_AGCONFLO, COMP_SANDBOX
   :observation: A run on Agconflo with a stand-in for its model reached its tests in 3.8 min with an engine only beside the containers that ask for one, and in 5.5 with one beside each; the eight questions on the issue took 4 s and 32.

   The same run twice, before and after ``DEC_ENGINE_ASKED_BY_THE_TOOL``,
   its grants giving an engine under ``sysbox-runc`` holding three images,
   on a machine other work was running on. Each container of a run made its
   engine first, and stood about 8.5 s after it by Docker's own times. The
   steps that read files, ask the graph, call GitHub or read the web never
   used one; the gate, the experiments and what a model tries out do.

   A container is made for each run an item of a loop invokes, two to four
   of them without a use for an engine, so with the loops of a real issue the
   wait would come to about an hour; that is reckoned, not measured.

.. evd:: A whole run on Agconflo with a stand-in for the model failed its gate on a line's layout
   :id: EVD_RUN_ON_AGCONFLO_WITH_A_STAND_IN
   :evd_kind: measurement
   :observed_on: 2026-12-22
   :concerns: WORKFLOW_AGCONFLO
   :observation: The first run on Agconflo itself, its model a stand-in, went through plan, change, tests and revert proof in 9 minutes, and then took a string longer than rustfmt allows for a failed test.

   A change of one error text in ``id.rs``, with a decision of two
   alternatives, one tried and one researched on the real web, both recorded
   as evidence in the clone's graph, a test case written for each of two
   tests, and stand-ins for GitHub. The tool image, the grants, the graph's
   tools, the commit hook as the gate and the engine beside it were a run's
   own, at 18c3a51.

   The gate failed at ``cargo fmt --all --check``, every check before it
   passing, and the workflow asked whether the test or the code was wrong.
   With ``DEC_EDIT_HELD_TO_THE_CHEAP_CHECKS`` the same run ended committed
   after 12 min: one commit with the change, laid out, its two tests with
   their test cases, and the decision linked to its evidence and its pull
   request; the change taken out again failed the checks, and a finding was
   searched for and filed with the stand-in.

.. evd:: Each revert proof of the first live run was of a case that had a test already
   :id: EVD_REVERT_PROOFS_REPEATED_TESTS
   :evd_kind: measurement
   :observed_on: 2026-12-22
   :concerns: WORKFLOW_AGCONFLO
   :observation: On the rotate fixture the first seven revert proofs were of cases the run had tested before; the local model took 202 s to write each, where it had taken 37 s for each of the run's first ten tests.

   The first run of the one workflow on the local model, whose change was
   two characters. The step writing the test read the test file, found the
   case there and reasoned, for up to 18,000 tokens, about whether and how to
   write it again; twice it answered with an edit that changed nothing. Each
   passed with the change and failed without it, so each had been proof
   enough as it stood.

   Of the sixteen edge cases before them, six were noticed while another was
   written. Two of those said the same as a test that stood, a folder named
   with a ``*`` or a ``?``, and the last ones took 171 to 692 s each to
   write: a folder and a link named like a log, which the change cannot
   alter.

.. evd:: The first whole run on the local model threw a right change away over an older defect
   :id: EVD_FIRST_LIVE_RUN
   :evd_kind: measurement
   :observed_on: 2026-12-22
   :concerns: WORKFLOW_AGCONFLO
   :observation: On the rotate fixture the one workflow ran 2 h 36 min on the local model: the right fix of two characters, 39 tests written, and then the end as a wrong change, over a test of what the script had always done to a folder named like a log.

   The workflow as of 2110555, Qwen4-35B-A3B Q4 at ``127.0.0.1:9932``, with
   the fixture's stand-ins for GitHub and the web: 711 requests, 152 min in
   the model, 1.5 million tokens written at 164 a second. Other work ran on
   the machine beside it for the first hour.

   - **Understanding and reproducing**, 12 min: the line and the cause right,
     nine items looked at, the defect shown at the first attempt.
   - **The plan**, 21 min: 15 claims it rests on each tried, one of them
     false, the script's length, and the plan corrected for it.
   - **The change**, 1 min: the directory quoted in the one loop, nothing
     else touched.
   - **The tests**, 119 min: 4 positive cases, 16 edge cases, no wrong input,
     19 revert proofs, each of these proven
     (``EVD_REVERT_PROOFS_REPEATED_TESTS``).
   - **The end**, 3 min. Four tests failed together: three of a folder named
     ``x.log``, which the script renames with the change and without it, and
     one that a later edit had replaced. Of the first the model said that the
     code is wrong, by the requirement that what is no log stays as it is.
     That is so, was so before the change, and the issue does not ask for it.
     Causes were looked for in the plan, held to the run's records, and
     recorded in a pull request of their own, as drawn.

   The review, the filing and the last proof were not reached.

.. evd:: The local model put other words before its NONE in 21 of 73 answers saying it
   :id: EVD_NONE_AFTER_OTHER_WORDS
   :evd_kind: measurement
   :observed_on: 2026-12-22
   :concerns: WORKFLOW_AGCONFLO
   :observation: In the first two live runs of the one workflow 73 of the local model's answers ended in a line of NONE: 52 were that word alone, 21 gave reasons before it, and in place of a list these were read as nine cases to test.

   Counted on 2026-12-22 over the 465 final answers in the 225 records of the
   ``rotate`` run and of the ``wrap`` run up to its revert proofs. Twenty of
   the 21 stood in place of an edit and were refused as out of its layout, so
   the step asked again. The one in place of a list was taken: eight lines of
   reasoning and the word NONE itself, each sent through the steps that write a
   test, 15 minutes in all, one of them refused five times.

.. evd:: The first review on the local model called what was intended a wrong experiment
   :id: EVD_INTENDED_CALLED_A_WRONG_EXPERIMENT
   :evd_kind: measurement
   :observed_on: 2026-12-22
   :concerns: WORKFLOW_AGCONFLO
   :observation: On the wrap fixture the review's first hypothesis was true of the change and judged to be what the intent asks for; the only word for that was a wrong experiment, so another was made, and it showed the same again.

   The hypothesis: with the space between two words counted, ``wrap("a é",
   3)`` gives two lines, since the crate counts bytes. The judge: "what it
   saw is what the intent asks for, so the hypothesis misreads it as a
   defect", as no line is longer than the width. The experiment was made anew
   to test the same, which could only come out the same; after the third the
   board's rule takes the code as wrong, and the run ends
   (``DEC_BOARD_EXPERIMENT_FIXES``).

   Of the ten hypotheses listed, four more were no defect even if true: two
   say what the change is or that it is right, and two that a line of a
   character too many is broken now, which is what the issue asks for.

.. evd:: The second whole live run found its own change wrong and named the cause
   :id: EVD_SECOND_LIVE_RUN
   :evd_kind: measurement
   :observed_on: 2026-12-22
   :concerns: WORKFLOW_AGCONFLO
   :observation: On the wrap fixture the one workflow ran 65 min on the local model: a right-looking fix of one term, whose review then showed a line that fit before and is broken now, the run ending as a wrong change with the cause recorded.

   The workflow as of f206101, stopped after an hour and gone on with as of
   d3632e8 for its last four minutes, Qwen4-35B-A3B Q4 at
   ``127.0.0.1:9932``, with the fixture's stand-ins for GitHub and the web:
   415 requests, 56 min in the model, 0.56 million tokens written at 166 a
   second. The issue: words that fill the width exactly make a line one
   character too long.

   - **Understanding and reproducing**, 2 min; **the plan**, 9 min: 12 claims,
     11 true and one unsettled. It charged the space between two words, and
     said nothing of what ``str::len`` counts.
   - **The change and its text**, 7 min: the one term, and the test the plan
     names.
   - **The tests**, 27 min: 7 edge cases; 9 negative cases that were none,
     15 min (``EVD_NONE_AFTER_OTHER_WORDS``); 2 revert proofs, each by a test
     that stood. All 17 passed.
   - **The review**, 18 min to its first hypothesis judged: ``wrap("a é", 3)``
     gives two lines, where the code before the change gives one, since the
     crate counts bytes and its document says characters. One judge called
     that intended (``EVD_INTENDED_CALLED_A_WRONG_EXPERIMENT``), the next, asked
     with a word for it, the change's fault, going by the document.
   - **What went wrong**, 2 min: that the plan took a byte's count for a
     character's, with six more causes held to the records, and the finding
     with the command showing it, in a pull request of its own.

   Two whole runs of a changed workflow, no comparison of one with another.
   The findings were not filed and the last proof not reached.

.. evd:: Eleven of thirteen claims tested were what a file says, and one of these came out false
   :id: EVD_CLAIMS_ON_THE_TEXT_TESTED_BY_RUNNING
   :evd_kind: measurement
   :observed_on: 2026-12-22
   :concerns: WORKFLOW_AGCONFLO
   :observation: In the second live run on rotate 11 of the 13 claims its plan rests on said what stands in a file. Testing all took 18 min, a true one was judged false, and the model's reasons for changing nothing then replaced the approach.

   The claim judged false: line 9 of ``rotate.sh`` is ``[ -e "$f" ] ||
   continue``. It is. The step finding the experiment is told that reading
   the code is none, so it ran the script on a folder with a space and on one
   without; that the first renamed nothing was taken as the claim refuted.

   Each part of the plan was then asked for as it reads once it agrees with
   the results. For the approach the model found that the result refutes
   nothing and answered with the 2,200 characters of how it came to that,
   ending "I therefore change nothing: the APPROACH remains word for word as
   written". No word was offered for that, so the text became the approach
   each later step was shown.

.. evd:: The third whole live run committed the right change in 70 min and filed an older defect
   :id: EVD_THIRD_LIVE_RUN
   :evd_kind: measurement
   :observed_on: 2026-12-22
   :concerns: WORKFLOW_AGCONFLO
   :observation: On the rotate fixture the one workflow committed on the local model in 70 min: the two characters the issue needs and nothing else in the script, eight new tests, twelve hypotheses each tried, one older defect filed.

   The workflow as of 4d42988, Qwen4-35B-A3B Q4 at ``127.0.0.1:9932``, with
   the fixture's stand-ins for GitHub and the web: 624 requests, 66 min in
   the model, 0.63 million tokens written at 158 a second. The issue
   workflow took 3 h 56 min on this fixture, and three of the four fixes of
   its review changed what nobody had asked for (``EVD_FIRST_FULL_RUN``); the
   first run of this one took 2 h 36 min and threw the same change away
   (``EVD_FIRST_LIVE_RUN``).

   - **Understanding and reproducing**, 8 min; **the plan**, 21 min, 18 of
     them on 13 claims (``EVD_CLAIMS_ON_THE_TEXT_TESTED_BY_RUNNING``); **the
     change**, 2 min, five texts looked at and left as they were.
   - **The tests**, 13 min: 1 positive case, 7 edge cases, no wrong input, 6
     revert proofs, three by a test that stood. All passed at once.
   - **The review**, 25 min. Of the twelve hypotheses four were shown false.
     Seven held or were read so and were judged no defect, among them that
     the suite takes longer with more tests and that a folder named with a
     ``*`` no longer has its neighbours rotated too; read one by one, each of
     the seven is right not to hold the change up, and one, that a failed
     rename is masked by a later one that works, could have been filed. One
     was a defect of before: a log is moved into a folder that has the name
     it is to get, and the script exits 0.
   - **The filing, the proof and the commit**, 1 min: the change taken out was
     caught.

   What read badly were the texts: the commit's two paragraphs, 1,064 and
   1,016 characters, told the same twice and spoke of the plan and its rules,
   and the issue filed said thrice what should happen, in 4,300 characters.

.. evd:: Nine of ten paragraphs of the project's commit messages have at most 611 characters
   :id: EVD_LENGTH_OF_THE_PROJECTS_TEXTS
   :evd_kind: measurement
   :observed_on: 2026-12-22
   :concerns: WORKFLOW_AGCONFLO
   :observation: Of 1869 paragraphs in the messages of main's last 150 commits half have at most 282 characters and nine of ten at most 611; of 165 parts of the project's issues half have at most 328 and nine of ten at most 904.

   Counted on 2026-12-22 with line ends read as blanks, lists and trailers
   left out; the parts are those of the issues' three headings, over the
   latest 80 issues of Felix-Ruh/agconflo-issues.

.. evd:: A run ended over an answer of exactly the length asked for, its bytes counted as characters
   :id: EVD_RUN_ENDED_OVER_A_LENGTH
   :evd_kind: measurement
   :observed_on: 2026-12-22
   :concerns: WORKFLOW_AGCONFLO
   :observation: Asked for at most 2,500 characters, the local model gave 3,374, 2,605, 2,519 and then twice 2,500; the workflow counted 2,523 bytes, refused all five and ended. In four runs 57 answers were refused for length, half by a quarter or less.

   The step is the one writing a plan's approach, in the third run on
   ``wrap``; the 23 bytes are dashes and accented letters. Of the 57
   refusals, over 812 questions, 29 were of an answer at most a quarter over
   its length, as the workflow counted. Every other question asked four times
   or more was refused for its length too, or was an edit, whose step goes on
   without one.

   The launcher resumed the run, and it failed at once the same way: a script
   run again is answered from the record (``DEC_SCRIPT_REPLAYED_FROM_ITS_RECORD``),
   so the five answers came back and none was asked for. What
   ``DEC_RUN_RESUMED_AFTER_A_FAILURE`` says of a step that found no usable
   answer in five tries is not so; it holds for a server that was not there.

.. evd:: A run given the last one's wrong turn planned past it and committed
   :id: EVD_FOURTH_LIVE_RUN
   :evd_kind: measurement
   :observed_on: 2026-12-22
   :concerns: WORKFLOW_AGCONFLO
   :observation: On the wrap fixture with the wrong turn of EVD_SECOND_LIVE_RUN in the project, the one workflow named the cause in its first step, counted characters and the space where the run before had only added the space, and committed in 66 min.

   The workflow as of b186367, from its plan on as of 3627ad1, since it had
   ended there over a length (``EVD_RUN_ENDED_OVER_A_LENGTH``); two of the 66
   min it stood still. 495 requests, 60 min in the model, 0.56 million tokens
   written at 155 a second. The fixture's rules say that such a record is
   read before a plan, as ``RULE_PLAN_PAST_THE_WRONG_TURNS`` does here.

   - **Understanding and reproducing**, 7 min; **two decisions**, 9 min; **the
     plan**, 3 min, with no claim left to test
     (``DEC_UNCHANGED_PART_SAID_IN_ONE_WORD``); **the change**, 2 min.
   - **The tests**, 15 min: 12 edge cases, 5 revert proofs, each by a test that
     stood; 14 tests new in all, among them the case the last run had failed
     on.
   - **The review**, 28 min: eight hypotheses, one shown false and seven true
     and judged intended. Six of these judgements hold when read. One does
     not quite: that the line is counted anew for each word, which makes a
     text wrapped at no width take quadratic time, was called intended since
     "the plan mandates exactly the expression". A plan is what the run chose
     and not what the project asks for. On the other hand the board has no way
     back from the review, so another judgement would have ended the run.
   - **The texts**: two paragraphs of 557 and 534 characters that say what was
     wrong and what is done about it, each once.

.. evd:: Asked what an item leads to beside what is listed, the model was not shown the list
   :id: EVD_ITEMS_NAMED_AGAIN
   :evd_kind: measurement
   :observed_on: 2026-12-22
   :concerns: WORKFLOW_AGCONFLO
   :observation: In the first run on Agconflo itself the first five of 30 items took 5.5 min each, 4 of them on what else each leads to: 51 names, 26 of them listed already and 15 new, 7 of these a test or a marker of a file listed.

   Felix-Ruh/agconflo-issues#41, 30 items after its understanding. The step
   is asked for what is not among those already listed, and was not shown
   which these are, so each name came with its reason again. At that pace the
   30 items would have taken 2.7 h, and their new names a second round as
   long or longer. The run was stopped there and gone on with from its
   finished understanding.

.. evd:: Asked where an item leads, the model went through the repository again for each
   :id: EVD_LED_ON_BY_LOOKING_AGAIN
   :evd_kind: measurement
   :observed_on: 2026-12-22
   :concerns: WORKFLOW_AGCONFLO
   :observation: In the run on Agconflo's issue the step asking what else an item leads to took 172 s on average over five items, once 47 calls to name one file; without tools, answering from what the step before had seen, 26 s over three.

   Felix-Ruh/agconflo-issues#41, the list shown to the step in both
   (``DEC_ITEM_HANDED_WITH_THE_NAMES_LISTED``). With tools it listed the
   project, read the item's file again, asked the graph for its kinds of
   need and read the workflow's own scripts, and named 18 things, 12 of them
   new, in five items; without, 4 in three, 2 of them new, both requirements
   that bear on the issue. The step before, which looks at the item, took 89
   and 66 s. Eight items, no comparison on the same ones.

.. evd:: A loop around loops runs around an invoked workflow going round by its own ending
   :id: EVD_ROUND_AROUND_LOOPS_PROBED
   :evd_kind: measurement
   :observed_on: 2026-12-22
   :concerns: WORKFLOW_AGCONFLO
   :observation: A flow whose correction goes back over a list and rounds of cases was refused in one document; with those inside a workflow invoked by an instance reading its own ending back, it ran one attempt or two and ended rightly either way.

   Five small flows of scripts without a model, under the engine as of
   8d6204b. In one document the check refused the step listing the cases,
   whose two inputs "come on passes no one of which encloses the others". An
   instance taking its own ending ``again`` back with a first text declared
   ran twice and committed where the second attempt was right, twice and
   ended as wrong where it was not, and once where nothing could be edited.
   Two ways back into that instance, one to itself and one to a step before
   it, were refused, so both enter at the step writing the plan.

.. evd:: A run measured what spoke against its plan and went on with the plan
   :id: EVD_PLANNED_PAST_ITS_OWN_RESULT
   :evd_kind: measurement
   :observed_on: 2026-12-22
   :concerns: WORKFLOW_AGCONFLO
   :observation: On wrap the local model tested whether the width is counted in bytes and not in characters, as the function's comment says. It is. The claim came out true, so no step was asked to correct the plan, which breaks a line that fits today.

   The run of 15:02 on ``5d9ae17``'s workflow, read from its record.

   **Decisions.** The step listing them thought of "character count or byte
   count" and left it out as "scope expansion". It took the way to make the
   change, "+1", for the issue's word; the issue names none, and the text it
   read that in was an earlier step's of the same run. It listed no decision,
   so nothing was researched and nothing tried.

   **Plan.** Counting characters stood among what could go wrong, as "scope
   creep", with the reason that the comment's promises "are already true once
   the space is counted".

   **Experiments.** Ten claims, ten true. The eighth asked "whether ``wrap``
   measures width in bytes rather than characters, which would make the doc
   comment's 'no line longer than the width' promise false", and
   ``wrap("éé x", 4)`` gave two lines. The step correcting the plan read only
   results that came out false: it asked the model nothing.

   **What the plan breaks**, tried by hand on the function before and after its
   change: ``wrap("a é", 3)`` is one line of three characters today and two
   lines with it.

   Reading every step for the same fault found six more places: what these
   experiments showed reached neither the tests nor the review; the judge of a
   failed test went by "what the plan says should happen"; an experiment that
   settled nothing was recorded as evidence of its alternative; a reader's
   doubt about an edit that went in was dropped; a hypothesis that is so and
   no defect was written down as false, 14 of the 20 of the two runs that
   committed; and an experiment settling nothing on the code before was
   written down as the change having brought the defect.

.. evd:: Asked to find and to judge at once, a model found the defect twice and argued it away twice
   :id: EVD_FOUND_AND_ARGUED_AWAY
   :evd_kind: measurement
   :observed_on: 2026-12-22
   :concerns: WORKFLOW_AGCONFLO
   :observation: In one run on wrap the local model named a comment saying characters where the code counts bytes, then a text that is one line today and two with its change, and answered NONE to what is to be decided and to what could break.

   The run begun at 15:45, on the workflow of ``c752135``, from what the model
   wrote for itself before it answered.

   **Which decisions the change needs**, with the instruction that wherever text
   and code differ a decision is needed "whether the issue speaks of it or
   not": "Does the project's text say 'characters'? Yes (the doc comment). Does
   the code do otherwise? Yes (bytes). So by the literal rule, it's a decision
   item. But ...", then that speaking of it "is scope creep", then NONE. The run
   before, without the instruction, had left the same point out for the same
   reason (``EVD_PLANNED_PAST_ITS_OWN_RESULT``).

   **What comes out right today and could come out wrong**: "héllo wörld" at
   width 12 worked out as one line today and two after the change, then "Is
   that 'coming out wrong'?", then that splitting is still valid, that the plan
   puts such text "out of scope", then NONE.

   In the same run the question which requirements a change alters, asked in a
   project without a requirements graph, took 56 s and 28 guesses at the name of
   a file that might hold one; and the question what the tests have to show,
   which named a first attempt though there was none, had one made up.

.. evd:: Markers of files already listed were looked at as items of their own
   :id: EVD_MARKERS_LOOKED_AT_AS_ITEMS
   :evd_kind: measurement
   :observed_on: 2026-12-22
   :concerns: WORKFLOW_AGCONFLO
   :observation: Of the 65 names the first 40 items of the run on Felix-Ruh/agconflo-issues#41 led to, 18 were IMPL_, TEST_, RUN_ or TRACE_ needs, each a place in a file on the list, and each to be looked at by itself for some 2 min.

   Every one of the 40 answers bore on the issue. The question asking what else
   an item leads to says that a marker in a file listed is not to be named; they
   were named all the same.

.. evd:: Two runs on one project tested each other's builds
   :id: EVD_RUNS_SHARED_A_BUILD
   :evd_kind: measurement
   :observed_on: 2026-12-22
   :concerns: WORKFLOW_AGCONFLO
   :observation: With four runs at work on the wrap fixture at once, one ended as failing its last checks: the function in its clone was right, and what was tested was a build without the change.

   The scenario had ended rightly a few minutes before, alone, and its clone's
   ``src/lib.rs`` counted the space the failing test asks for. All runs on this
   machine built in one folder, ``~/.cache/agconflo-workflow/target``, and each
   from a copy at the same path. Files given a new time before a build
   (``DEC_COPY_BUILT_ANEW``) are older again than what another run builds a
   moment later, and are then taken as built.

   A copy of that folder, 4.9 GB, made on the same btrfs file system without
   writing its blocks again, took 1.9 s.

.. evd:: Thirty web pages were read for what one line of code shows
   :id: EVD_THIRTY_PAGES_FOR_ONE_LINE
   :evd_kind: measurement
   :observed_on: 2026-12-22
   :concerns: WORKFLOW_AGCONFLO
   :observation: To decide whether a comment is to say spaces or whitespace, a run on wrap researched what a function of the standard library does: 8 searches named at once, 30 pages read in 9 min, among them forums and a wiki.

   The step choosing had weighed an experiment and left it, since "an
   experiment can't prove a universal claim". Its question names "the
   documentation of a tool, a library or a standard" as what research is for,
   and prefers an experiment "wherever running something here can settle it".

   The three alternatives of the decision before were each tried by an
   experiment, two of them by the same one: what the code does today.

.. evd:: Asked where a difference stands, a model tells what a change alters anyway
   :id: EVD_WHERE_A_DIFFERENCE_STANDS
   :evd_kind: measurement
   :observed_on: 2026-12-22
   :concerns: WORKFLOW_AGCONFLO
   :observation: Asked to name the line an issue has altered and the line a difference lies in, the local model told both of wrap's differences rightly each of 3 times: the one in the condition the fix changes, the one in the line above it.

   The two are the comment's characters against the bytes counted, in the
   condition on line 11 the issue has altered, and its spaces against any blank,
   on line 10. It took 2 to 36 s an answer.

   Made a decision like the first, the second had taken a run 10 min for the
   first of its four alternatives, most of them reading web pages
   (``EVD_THIRTY_PAGES_FOR_ONE_LINE``).

.. evd:: Most trials of the ways to decide a question measured what the project does today
   :id: EVD_WAYS_TRIED_AS_THE_CODE_STANDS
   :evd_kind: measurement
   :observed_on: 2026-12-22
   :concerns: WORKFLOW_AGCONFLO
   :observation: In two runs on wrap, 4 of 6 experiments on the ways to decide between characters and bytes only showed that bytes are counted today, which the decision had said, and 2 of 5 lists of ways held a remark on them as a way of its own.

   The remarks were "What is ruled out: the width/off-by-one fix itself ..."
   and "The simplest that works is the first ...", the second an answer to the
   question's own words, which asked for "the simplest that could work" among
   the ways. Each was then tried as an alternative, which takes a minute or two
   on ``wrap``, and handed to the step that decides.

   One of the six carried its way out: the condition changed on a copy, both
   inputs and the tests run again. It is the one that decided its run.

   Asked with other words on the recorded inputs of these runs, the local model
   gave six lists without a remark in them, and named seven trials, four of
   them for ways to do Felix-Ruh/agconflo-issues#41, which all carry the way
   out and none of which shows what the project does today.

.. evd:: Told to take the simpler way where the evidence is even, a model called it even and took the faulty one
   :id: EVD_EVEN_EVIDENCE_TOOK_THE_FAULTY_WAY
   :evd_kind: measurement
   :observed_on: 2026-12-22
   :concerns: WORKFLOW_AGCONFLO
   :observation: On three decisions whose experiments came out alike and whose small way was the wrong one, the local model took the small way in 6 of 7 answers while the simpler was to win on even evidence, and in none of 9 with other words.

   "On the measured behaviour they are indistinguishable, and the tie-break is
   simplicity: A is the four-line loop ...". The issue in the same prompt asks
   for "everything the run has spent, its invoked runs included".

   The decisions were made up for the trial: one level of invoked runs counted
   or all of them, from Felix-Ruh/agconflo-issues#41; the space counted alone or
   characters with it; a check copied, or shared with a third caller that lacks
   it too. Told that alike experiments are no reason, each answer named what
   the small way leaves wrong, such as a run invoked by an invoked run.

   A fourth decision, whose most thorough way is 200 lines nobody asked for,
   was answered rightly in 3 of 3. It is there for what the first wording
   brought. Asked for the way that
   settles a question "whole and cleanly", "however much work it is", 3 of 6
   lists of alternatives offered text split into grapheme clusters by hand; asked for it
   with "nothing beyond" what is asked and promised, 1 of 6 did.

.. evd:: What a run had just decided was marked as asked for by nobody
   :id: EVD_DECIDED_OUTCOME_MARKED_UNASKED
   :evd_kind: measurement
   :observed_on: 2026-12-22
   :concerns: WORKFLOW_AGCONFLO
   :observation: A run on wrap decided from three experiments to count characters; two steps later the judge held to the issue's words alone said NO of a text with accents staying on one line, and the plan's correction is told to undo what is unasked.

   The run begun at 16:21, on the workflow of ``4e3549d``. The judge did what it
   was asked: the issue speaks of no letter with an accent. What was missing was
   the run's own decision, which stands in the plan and was not handed to it.

   Found by listing for each question of the workflow what its step is handed.
   The same list showed the step that decides handed no text of the project
   (``DEC_CLEAN_WAY_NOT_THE_SMALL_ONE``).

   In the same run the first of the outcomes was a line leading up to them, "...
   so the kinds are:", judged and tried as an outcome. Of 192 lists in nine live
   runs two began so; code now drops such a line.

.. evd:: A claim about what is right kept an experiment busy and settled nothing
   :id: EVD_CLAIM_NO_EXPERIMENT_SETTLES
   :evd_kind: measurement
   :observed_on: 2026-12-22
   :concerns: WORKFLOW_AGCONFLO
   :observation: Of four claims a plan on wrap was said to rest on, one asked whether counting characters is the right reading of a comment; the step looking for a command to show it had found none after 732 s, when the run was stopped.

   It had made 14 requests of the model, trying commands on a copy between them.

   The same step listed as a claim that a cost is "immaterial at the scale of
   inputs this crate sees". The two others name what is run and what it prints,
   and each came out.

   Asked on the same plan with the sentence that a claim names what is done and
   what comes out, and that what is right or enough is for no experiment to say,
   the local model named two claims, both of that kind. It was asked once.

.. evd:: Three questions of the workflow told a step to go by what it was not handed
   :id: EVD_QUESTIONS_NAME_WHAT_IS_NOT_HANDED
   :evd_kind: measurement
   :observed_on: 2026-12-22
   :concerns: WORKFLOW_AGCONFLO
   :observation: Of the 66 scripts that ask a model, each read against what its step is handed, three told the step to go by something it was not handed, and a fourth had it read again what the run had read before.

   - The step that decides was to hold each alternative to the project's
     requirements and decisions, and was handed the evidence alone.
   - The judge of what comes out otherwise was to say whether it is asked for,
     and was not handed what the run had decided
     (``EVD_DECIDED_OUTCOME_MARKED_UNASKED``).
   - The judge of a requirement's change was to say whether a need above it
     changes too, and was not handed the other requirements the plan changes.
   - The step choosing how to try an alternative read the files again for each,
     which on Agconflo takes minutes, and was not handed what the first phase
     had seen in them.

   A step told so finds the thing with its tools, where it has any, or answers
   without it and does not say so.

.. evd:: Asked about an item it was not shown, a model chose one and answered
   :id: EVD_FACT_MISSING_AND_GUESSED
   :evd_kind: measurement
   :observed_on: 2026-12-22
   :concerns: WORKFLOW_AGCONFLO
   :observation: Told three times to look at "this one item" with no item shown, the local model named one of its own choice, answered in 2000 characters, and said in none of the answers that it was missing.

   A trial of the step by itself had handed the item over in another form than
   the step reads, and the step left out the field it did not find without a
   word. The model took the issue for the item, then a function the issue names,
   then the issue with its comments. Each answer read well; it was seen by
   listing what the step had been handed.

.. evd:: One thing named in two ways was looked at twice
   :id: EVD_ITEMS_NAMED_OTHERWISE
   :evd_kind: measurement
   :observed_on: 2026-12-22
   :concerns: WORKFLOW_AGCONFLO
   :observation: Of 75 items in two rounds of a run on Felix-Ruh/agconflo-issues#41, one was a file listed with its folder as well, two were tests of a file looked at before, and one a superseded decision, which took 259 s to be told from the one after it.

   The tests stand in a crate's folder of tests, whose runs are titled with that
   file's name beside the crate's, which the profile's script did not read.

   With the script as it is now, the 104 names of this run's second round and of
   the run before it come out as they should, files named in a folder they are
   not in as the one file of that name among them, and two names the project
   does not have as none.

.. evd:: A document of the graph was looked at as an item
   :id: EVD_DOCUMENT_OF_THE_GRAPH_AS_AN_ITEM
   :evd_kind: measurement
   :observed_on: 2026-12-22
   :concerns: WORKFLOW_AGCONFLO
   :observation: One of 75 items of a run on Felix-Ruh/agconflo-issues#41 was a document of the requirements graph, which no step may read. Looking at it took 267 s and led to a second document and to the graph's configuration.

   The answer says so itself: "read refused, so what I saw is what the graph and
   code show". That document holds the markers of a crate's code and ten notes
   on it, each a need an item can name.

.. evd:: A proven command was broken to fit a length
   :id: EVD_PROVEN_COMMAND_BROKEN_TO_FIT
   :evd_kind: measurement
   :observed_on: 2026-12-22
   :concerns: WORKFLOW_AGCONFLO
   :observation: Reproducing Felix-Ruh/agconflo-issues#41, the model tried commands of 4255 and 4410 characters that showed the defect. Each was refused as over 1500 characters, and each shorter one it wrote instead broke down, unable to show anything.

   Both write a throwaway test into the runner's code and run it. The first of
   the shorter ones named a model's role otherwise in two places; the second
   did not compile. Two of the three attempts at the claim went that way. In six
   runs on small projects 91 commands had 10 to 1508 characters, and 8 times a
   command was asked for again over its length.

.. evd:: A command written a second time went wrong in one character
   :id: EVD_COMMAND_TYPED_AGAIN_WENT_WRONG
   :evd_kind: measurement
   :observed_on: 2026-12-22
   :concerns: WORKFLOW_AGCONFLO
   :observation: Given room for 8000 characters, the model answered with one of 11585 for the next experiment, was refused, and took 103 s to write it again in 6359. A closure in it began with one bar too many, and nothing compiled.

   The test was carried in the command as base64, since an answer was to be one
   line. Run with ``try`` before, as a command of 11743 characters, it had shown
   all it was to show: under a limit of 2 a resumed run sent nothing, under one
   of 3 it ended. With the two of ``EVD_PROVEN_COMMAND_BROKEN_TO_FIT`` that is
   three commands of one run that showed something when they were tried and
   nothing as they were written again.

.. evd:: A whole change was to be shown by one experiment
   :id: EVD_WHOLE_CHANGE_IN_ONE_EXPERIMENT
   :evd_kind: measurement
   :observed_on: 2026-12-22
   :concerns: WORKFLOW_AGCONFLO
   :observation: Asked how to try the first way of a decision on Felix-Ruh/agconflo-issues#41, the local model wanted all of it built by one command: both gaps closed, the record's version raised, six properties shown.

   8 min on it was still reading for that. The question had said that where the
   way takes more than a few lines, the one thing it rests on is to be tried. Told that an experiment is one command
   altering one place by some twenty lines at most, the model answered the same
   recorded request twice with the change of one function, one input and what
   comes out then. On a way of ``wrap`` to alter a text it asked for research
   three times of four, until this case stood first in the question, and for an
   experiment on the text three times of three then.

.. evd:: A run whose launcher had two failed steps begun anew committed
   :id: EVD_LAUNCHER_ASKED_TWO_STEPS_ANEW
   :evd_kind: measurement
   :observed_on: 2026-12-22
   :concerns: WORKFLOW_AGCONFLO
   :observation: Its first question and its gut check answered with nothing five times each, a run on the fixture rotate went past both failures and committed; without the flag it ended at the first. Never answered, it stopped after ten requests.

   The scenarios ``asked-anew`` and ``no-answer``, a stand-in for the model
   answering. The first question is one invoked workflow down, the gut check
   two, behind an edit already applied to the project. The run that had stopped
   was then gone on with by ``--resume`` and a stand-in that answers: it failed
   once from its record, was begun anew by the launcher, and committed.

.. evd:: A run decided one question twice
   :id: EVD_ONE_QUESTION_DECIDED_TWICE
   :evd_kind: measurement
   :observed_on: 2026-12-23
   :concerns: WORKFLOW_AGCONFLO
   :observation: Of the six questions a run on Felix-Ruh/agconflo-issues#41 decided, the fourth asked again what the first had settled, with one more way to go. It took 32 min and came to the same answer.

   The first three came from differences between text and code, the others from
   the step that lists what is left to decide. That step had been shown the
   three with "leave that out, with what is listed already", and put the first
   down again in other words. Its third way, a total kept in the record, was
   one the first question had not named.

.. evd:: The local model told repeated questions from new ones each time
   :id: EVD_REPEATED_QUESTIONS_TOLD
   :evd_kind: measurement
   :observed_on: 2026-12-23
   :concerns: WORKFLOW_AGCONFLO
   :observation: Shown each question of two lists with those before it, twice each, the local model said in all 24 answers rightly whether it was asked already and by which: 8 times a repeat, 16 times new.

   Two lists: the six of ``EVD_ONE_QUESTION_DECIDED_TWICE`` and two made up,
   and the two of a run on the ``wrap`` fixture and four made up. The made up
   ones say an earlier question in other words, or ask something else about the
   same code. Three of the six open with the same sentence. An answer took
   3 to 71 s, half of them within 6 s, beside the run that was going on.

.. evd:: Asked what a change did quickly, the local model named each quick way, and none in a right change
   :id: EVD_QUICK_WAYS_NAMED
   :evd_kind: measurement
   :observed_on: 2026-12-23
   :concerns: WORKFLOW_AGCONFLO
   :observation: Shown two right changes twice each, it named nothing in all 4 answers; shown a wrong one done quickly in three ways, each once, it named the way built in all 3 times.

   The right changes are those two runs on the fixtures ``wrap`` and ``rotate``
   committed. The wrong one is a run's on ``wrap`` with a quick way built in by
   hand: the issue's own example named in the condition, the function doubled with
   the space counted in the copy alone, a test that stood before loosened. It was
   asked in the words of the runs' recorded requests, without the tools the step
   has. An answer took 14 to 118 s, beside the run that was going on.

   Asked first what the change "did the quick way, so that it has to be put right
   later", it named the three ways in all 6 answers, and in 3 of 4 on the right
   changes also the names of tests, tests said to be doubled and cases nobody
   asked for.

.. evd:: Two fifths of the graph's answers to a run's steps were padding
   :id: EVD_GRAPH_ANSWERS_PADDED
   :evd_kind: measurement
   :observed_on: 2026-12-23
   :concerns: WORKFLOW_AGCONFLO
   :observation: Of 4135087 characters the graph tool gave a run on Felix-Ruh/agconflo-issues#41, 1661638 were its tables' padding, and 6 of 648 answers were cut at 100000 characters, one of them with 648 characters of text left in it.

   Up to the run's sixth decision. ``ubc`` pads each column of its table to the
   longest cell, so that one long content fills every other line with spaces.
   Counted as padding were runs of three spaces or more and the line under the
   head. The answer with 648 characters had been asked for four needs by their
   ids, and the step went on without them.

   Of the 645 distinct queries 28 were asked again of the project as the run had
   it, the six among them, as before and as rows without padding: the same status
   and number of rows each time, every value whole in the new answer, and 754213
   characters in place of 1827862.

.. evd:: A plan lacked nothing that a third round of items would have read
   :id: EVD_TWO_ROUNDS_OF_ITEMS_SUFFICED
   :evd_kind: measurement
   :observed_on: 2026-12-23
   :concerns: WORKFLOW_AGCONFLO
   :observation: A run on Felix-Ruh/agconflo-issues#41 stopped at two rounds of items, 28 in 60 min and 47 in 107. Its plan names 20 needs, 17 read as items; a third round would have brought two of the others, and its steps found all three.

   Two rounds were the limit for that run alone, by the maintainer's word. A
   third would have held up to 78 names, the markers and tests among them not yet
   put to their files, at the second's pace some 3 hours. The plan was held
   against a list of changes, decisions, tests and traps written down before the
   run began, and lacked none of it. Of the 47 items of the second round some 15
   were needed.

   The six runs on the fixtures ended by themselves: four after one round and two
   after two, with 1 to 7 items.

   One thing speaks against taking this for every issue: this one's comments held
   the plan of an earlier run, which named most of the places.

.. evd:: A claim was tried for half an hour that nothing of the plan rested on
   :id: EVD_CLAIM_TRIED_FOR_NOTHING
   :evd_kind: measurement
   :observed_on: 2026-12-23
   :concerns: WORKFLOW_AGCONFLO
   :observation: The first of the 16 claims a run on Felix-Ruh/agconflo-issues#41 had to try took 29 min and came out true, and no word of its plan would have read otherwise had it come out false.

   It said that two walks of the project reach as deep as the one the plan was to
   write. The step that lists the claims is told to leave out what is "used
   elsewhere", and listed it. Three of the 35 answers of its experiment ended at
   the server's limit of 98304 tokens of thinking, the only three of the 2087 the
   run had been given until then.

   Of the 16 claims the plan takes 7 for granted, and 9 are what comes out
   otherwise with its change. The experiments of the run's decisions had taken 10
   to 23 min each.

.. evd:: Asked whether a plan depends on a claim, the local model left out what the plan shows itself
   :id: EVD_PLANS_DEPENDENCE_TOLD
   :evd_kind: measurement
   :observed_on: 2026-12-23
   :concerns: WORKFLOW_AGCONFLO
   :observation: Asked once of each of 16 claims whether the plan depends on how it comes out, the local model said yes of 2 of the 7 the plan takes for granted and of 1 of the 9 outcomes, the one nobody asks for.

   The claims of ``EVD_CLAIM_TRIED_FOR_NOTHING``. An answer took 6 to 196 s beside
   the run that was going on, and 481 to 6885 tokens. Each no names the decision,
   the test or the experiment of the plan that shows the same.

   Held against what the review had written down before: the same of the seven but
   for one it had left open and one it held to matter a little, which a need of the
   project promises. Of the outcomes it had written down three, and expected a yes
   of each: so it came for the one nobody asks for, and as a no for two the issue
   asks for, for both of which the plan names a test.

   Asked first what would read otherwise "were the claim false", of the seven
   alone, it said no of three and yes of four, the same as the review in five.

.. evd:: Asked to write an approach again, the local model wrote what had to change in it
   :id: EVD_APPROACH_REPLACED_BY_A_REMARK
   :evd_kind: measurement
   :observed_on: 2026-12-23
   :concerns: WORKFLOW_AGCONFLO
   :observation: Asked how the approach of its plan on Felix-Ruh/agconflo-issues#41 reads once it agrees with six results, the local model gave an empty answer after 22982 tokens, then a remark on the clause to change, which took the approach's place.

   One of the six results spoke against the plan, for one clause of its test
   through the command line. The first answer's thinking ends in counting the
   approach sentence by sentence against the 2500 characters it was allowed,
   which it nearly had already. The second names the clause and why it goes, says
   of each other result that it changes nothing, and ends its first half with
   "Everything else stands word for word": a paragraph within its length, and so
   taken. The next part was then held to that remark as "the approach, as the
   experiments left it", and 27 items to test would have been written out again.

.. evd:: Asked for the passages of the approach, the local model changed one of the tests five times over
   :id: EVD_PASSAGE_OF_ANOTHER_PART
   :evd_kind: measurement
   :observed_on: 2026-12-23
   :concerns: WORKFLOW_AGCONFLO
   :observation: Shown the whole plan and asked for the passages of its approach that have to read otherwise, the local model gave the right change to a clause that stands in the plan's tests alone, five times over, and the step failed.

   The step of ``EVD_APPROACH_REPLACED_BY_A_REMARK`` taken back and asked for
   passages. Nothing in the approach had to change. The first answer took 478 s
   and 28 looks at the project, the four after it 11 to 81 s: told that the words
   do not stand there as they were copied, and to say the same again, it cut the
   passage shorter and longer. Nothing had told it that they stand in another
   part, which a step of its own sets right.

.. evd:: Not shown what the project had decided, two tries at one plan went two ways
   :id: EVD_PROJECTS_DECISION_LEFT_TO_CHANCE
   :evd_kind: measurement
   :observed_on: 2026-12-23
   :concerns: WORKFLOW_AGCONFLO
   :observation: Told that nobody asks for a record of an older version to be refused, one try at correcting the plan on Felix-Ruh/agconflo-issues#41 found the project's decisions for it and kept them, and the next set the record's version back.

   ``DEC_RECORD_HOLDS_TOKENS`` decides just that case: such a record "is refused
   as another version, as every earlier change of the record was; reading it as
   holding no tokens would forget what it spent". The judge of the outcome is
   shown the issue and what was decided for this change, and has no way to look.
   The step that corrects the plan can look, and was asked by words that name the
   issue and the decisions of the plan alone. In the second try it named
   ``DEC_PASS_FAILURE_RECORDED`` as speaking for the refusal and held those words
   against it.

   Told that what the project has decided counts and is to be looked up first, a
   third try quoted three such decisions and left the plan as it was.

.. evd:: With a look at the project's decisions, the judge said yes and no of four outcomes as expected
   :id: EVD_OUTCOMES_JUDGED_WITH_A_LOOK
   :evd_kind: measurement
   :observed_on: 2026-12-23
   :concerns: WORKFLOW_AGCONFLO
   :observation: Able to look decisions up, the local model said yes of a refused record of an older version by three decisions of the project, yes of an outcome decided for the change, and no of two made up, as written down before.

   Once each, on the decisions of the plan of
   ``EVD_PROJECTS_DECISION_LEFT_TO_CHANCE``, beside the run going on:

   - The older record: 140 s, 11 queries of the graph. It quotes
     ``DEC_RECORD_HOLDS_TOKENS``, ``DEC_RECORD_HOLDS_THE_MODEL`` and
     ``DEC_NO_BUDGET_RECORDED``. Without the look the same outcome had been a no,
     in 9 s.
   - A record beside it that cannot be read: 17 s, by the plan's own decision.
   - A line on standard error that nobody asks for: no, 81 s, naming the two
     requirements nearest to it and why they do not ask for it.
   - Tokens counted as zero where the plan's decision says "never guessed": no, by
     that decision. It took 494 s and read the code, though the words it was shown
     settle it.

.. evd:: The first change of a plan on Agconflo broke 22 places in two files
   :id: EVD_ONE_CHANGE_BREAKS_MANY_PLACES
   :evd_kind: measurement
   :observed_on: 2026-12-23
   :concerns: WORKFLOW_AGCONFLO
   :observation: The first change of code the plan on Felix-Ruh/agconflo-issues#41 names, made where it is declared, left agconflo-core with errors at 22 places of two files, told in 20245 characters, before any crate that uses it was compiled.

   Two fields more on ``Event::Failed`` and one parameter more of ``fail_item``,
   made in a throwaway copy, held to the profile's ``cargo clippy --workspace
   --all-targets``. 20 of the places are tests that stand. ``scripted.rs`` of
   ``agconflo-lua``, which calls ``fail_item`` as well, was not reached.

   An answer could change one place of one file, the project has to build after
   it, and three tries are made. The next try was shown 4000 characters of what
   the build said, which name 4 of the 22. In the fixtures the workflow was built
   with, a change is one place.

.. evd:: A passage begun by a mark of five signs was lost without a word
   :id: EVD_PASSAGE_LOST_BY_ITS_MARK
   :evd_kind: measurement
   :observed_on: 2026-12-23
   :concerns: WORKFLOW_AGCONFLO
   :observation: Correcting the tests of the plan on Felix-Ruh/agconflo-issues#41, the local model wrote the first of two passages after a line of five angle signs and FIND where seven were asked for; only the second was put in, and nothing said so.

   It was the lesser of two corrections of one kind. Every other mark of that
   answer had seven signs, as had those of the ten answers before it.

.. evd:: The decisions a run recorded were three times as long as the project's
   :id: EVD_RUNS_DECISIONS_LONG
   :evd_kind: measurement
   :observed_on: 2026-12-23
   :concerns: WORKFLOW_AGCONFLO
   :observation: The bodies of the first five decisions the run on Felix-Ruh/agconflo-issues#41 recorded have 2825 characters in the median and four of them name lines of code; the project's 678 have 926, nine of ten under 1781, and none does.

   Each was let by its gut check, which is shown the text asking for it. That
   text said what a body holds and nothing of its length. One of the five says
   again what another says: the plan had asked one question twice, which
   ``STEP_IS_IT_ON_THE_LIST_ALREADY`` ends since.

.. evd:: Of five edits of code that a run's checks should see, one went by without a word
   :id: EVD_CODE_WITHOUT_A_MARKER_PASSES
   :evd_kind: measurement
   :observed_on: 2026-12-23
   :concerns: WORKFLOW_AGCONFLO
   :observation: The checks after an edit refused a comment of five lines, a need's id in a comment and a marker to a requirement that is not there, each with its file and line, and let a right marker by; a function that carries none passed as well.

   The profile's ``build.sh``, without the compiling, and its ``graph-check.sh``,
   called as a run calls them on a copy of the project at ``2962fa0``, for five
   functions put at the end of one file. That code carries no marker is right for
   most functions, so nothing there can refuse it. The review is shown the
   decisions that markers name, so one that none names was seen by nobody.

.. evd:: A plan cut by files had its first change refused, and the same plan can be cut in two
   :id: EVD_PLAN_CUT_BY_FILES_REFUSED
   :evd_kind: measurement
   :observed_on: 2026-12-23
   :concerns: WORKFLOW_AGCONFLO
   :observation: Of a plan's four changes, one a file, the first was refused by the project's lints, as nothing read the two fields it added; asked for what has to go in together, the model cut the same plan into two changes.

   The run on Felix-Ruh/agconflo-issues#41. Its first change went through three
   files in 29 edits, all applied, and was left with one fault: "fields ``model``
   and ``tokens`` are never read". The second try took 452 seconds and brought
   forward the code of the next change that reads them.

   The question was then asked twice more on the same model with its tools, from
   what the run had handed it. Other words alone gave four items again, the first
   of them "First of one change spanning this file" and two more: the form asked
   for one item a file. With the form asking for the whole change, in every file it
   goes through, there were two: the kept failure and the record, then the count.
   Neither was made, so that each passes the checks is read and not run.

   The search for the requirements beside the changes found 19 for the run's list,
   five of them beside the next function in the file, and all five were judged to
   stay as they are. The list of two named two further files without their folders,
   and the search passed them over. As it reads now it finds the same 14 for each
   of the three lists.

.. evd:: A gut check refused a change twice for a part that stood in the project already
   :id: EVD_GUT_CHECK_MISSED_WHAT_STOOD
   :evd_kind: measurement
   :observed_on: 2026-12-23
   :concerns: WORKFLOW_AGCONFLO
   :observation: The gut check refused a right change twice, missing a part that the change before it had made; shown that change it let the right one by in 2 of 2 answers and refused one with a part taken out in 2 of 2, naming the part.

   The run on Felix-Ruh/agconflo-issues#41. Its first change of the code had to
   take along the part of the second that writes two fields, or the project's lints
   would have refused it. The second change's gut check then found that "nothing
   ever writes those keys". The step that edits took 558 seconds and 44 answers to
   hold every clause against the files, and answered that nothing was left to do.
   The gut check, which is not shown that reasoning, refused the change again, and
   it was committed with a reader's doubt.

   The same question was then asked on the same model from what the run had handed
   it: as it was, once, and it refused the change for the same reason; with the
   first change's subject and diff, 14180 characters, twice; and with those and the
   part of the second change taken out that lists the two fields, twice.

.. evd:: Correcting a plan's parts by looking at the project took 54 minutes for what the results showed
   :id: EVD_PLAN_CORRECTED_BY_LOOKING
   :evd_kind: measurement
   :observed_on: 2026-12-23
   :concerns: WORKFLOW_AGCONFLO
   :observation: The run on Felix-Ruh/agconflo-issues#41 corrected four parts of its plan in 84 answers, 9 to 18 minutes a part, and all it changed but one name followed from the results it was shown.

   A share of the time went by beside other questions to the same model. The
   pitfalls stayed as they were after 18 minutes, each held against the code and the
   graph once more. The one name is that of ``EVD_PLAN_NAMED_A_NEED_THAT_IS_NOT``.

.. evd:: A plan's parts are corrected from what is shown, once the step is told what a look had told it
   :id: EVD_PLAN_PARTS_CORRECTED_WITHOUT_LOOKING
   :evd_kind: measurement
   :observed_on: 2026-12-28
   :concerns: WORKFLOW_AGCONFLO
   :observation: Without tools, and told three things, the local model made each correction that the results ask for in the parts of four plans in 18 answers, most of them within two minutes, and none against the plan's approach.

   Asked from the inputs of ``EVD_PLAN_CORRECTED_BY_LOOKING`` and of three smaller
   plans, at first with the tools taken away and nothing told, it went wrong in
   three ways, the last once the other two were told:

   - A change was added for the tests, which another step writes.
   - A pitfall had it that the experiments' files stand in the project, though
     each experiment ran in a copy that is gone.
   - One of three answers took back the move of the record's version, which the
     approach makes, as a claim said that nobody asks for what it brings.

   Told of each of them, it answered so:

   - **The plan of that run**: the changes four times, each as the approach has
     them, once with a clause more on the records of today; the tests twice, each
     with the mapping given on the command line; the pitfalls twice and the
     requirements as they were.
   - **A small plan with two false claims**: the one pitfall that rested on one of
     them put right, the changes and the tests left as they are.
   - **A small plan with no claim against it**: the changes and the tests as they
     were, and one pitfall that names a file of an experiment told to make it
     anew.
   - **The same plan, its approach made to count characters and not bytes**: the
     condition changed wherever a part names it, and the pitfall that warned of
     counting characters turned round. No test with a letter of two bytes was
     added, which the review had written down.

.. evd:: A passage copied with one word otherwise was refused five times over
   :id: EVD_PASSAGE_MISCOPIED_FIVE_TIMES
   :evd_kind: measurement
   :observed_on: 2026-12-28
   :concerns: WORKFLOW_AGCONFLO
   :observation: The local model gave the right correction to a part of a plan five times, each time copying "misreading" as "misreads", which is how the plan's approach has it, and the step failed.

   One of three answers on the changes of ``EVD_PLAN_CORRECTED_BY_LOOKING``, 342 s.
   It was told each time that the words do not stand there as they were copied, and
   which they were, and not what stands there. A step that fails so twice ends a run.

.. evd:: A plan leaned on a requirement that does not exist, and the next step would not have said so
   :id: EVD_PLAN_NAMED_A_NEED_THAT_IS_NOT
   :evd_kind: measurement
   :observed_on: 2026-12-28
   :concerns: WORKFLOW_AGCONFLO
   :observation: The plan on Felix-Ruh/agconflo-issues#41 gave as a ground a requirement the graph does not hold, within a sentence on another need, the only one of the 62 needs it names that is neither in the graph nor the run's own evidence.

   It stood beside two needs that are there, where the part on the requirements says
   how a decision is to read. The step correcting the plan put the need that was
   meant in its place after looking each of them up; no result of an experiment had
   spoken of it. The step after it reads the first id of each item alone, and leaves
   out one that is no requirement without a word.

   The command that finds such names was then run on the same text: it gave that
   id, and neither a constant of the code in capitals, a marker nor the evidence.

.. evd:: Three texts were held against the whole change for half an hour and more, and stayed
   :id: EVD_TEXTS_EDITED_THAT_STAY
   :evd_kind: measurement
   :observed_on: 2026-12-28
   :concerns: WORKFLOW_AGCONFLO
   :observation: The step that edits took 608, 274 and 4554 s, in 73, 58 and 88 answers, over the first three of the 29 texts listed in the run on Felix-Ruh/agconflo-issues#41, and changed nothing of them.

   The third beside other questions to the same model. Each time the step read the
   files of the change anew and held every promise of the text to them, which is
   what it is for where something has to be edited. The list is made of what was
   named while the issue was understood and of the needs that name what the change
   alters; the review had written down beforehand that 25 of the 29 stay.

.. evd:: The local model told which texts a change touches, with the rules of building beside the question
   :id: EVD_TEXTS_TOUCHED_TOLD
   :evd_kind: measurement
   :observed_on: 2026-12-28
   :concerns: WORKFLOW_AGCONFLO
   :observation: Asked of each of 27 needs whether a change makes it untrue, leaves it short of what was added or lets it hold, the local model named the 4 that had to change by it, and called 6 of the 22 others touched, in 352 s.

   The texts of ``EVD_TEXTS_EDITED_THAT_STAY`` that are needs, as they stood when the
   plan was made, each asked with the changes of the code beside it, 32282
   characters, and no tools. What was expected had been written down before.

   - **Asked for what is untrue alone**, on 2026-12-23, it let two texts by that say
     what a record and the runner hold and count, and leave out what the change
     adds: every sentence of them still holds.
   - **Asked with the rules of reviewing beside it**, it said of one of these two
     that it holds, 2 of 4 times. With those of building it named both 4 of 4 times.
   - **A fifth that had to change**, a decision whose ground is gone, it said to hold: the
     ground had gone before this change. The plan names it with how it is to read.

.. evd:: Tests were said to be short of a change, and two were then said to show what they do not
   :id: EVD_TESTS_CALLED_TOO_SHORT
   :evd_kind: measurement
   :observed_on: 2026-12-28
   :concerns: WORKFLOW_AGCONFLO
   :observation: In the run on Felix-Ruh/agconflo-issues#41 three of the eight test cases listed were called short of what the change adds, and the step that edits wrote into two of them what their tests do not do.

   ``TEST_RUNNER_RECORDED_SPEND_COUNTED`` came to say that the price of an invoked
   record is added and that one that cannot be read refuses the run, and
   ``TEST_RUNNER_UNKNOWN_RECORDED_MODEL_REFUSED`` that a model named below the
   invoked folder is refused. Neither test has such a case. The gut check let both
   by, and both were taken back by hand.

   Over this and the two askings of ``EVD_TEXTS_TOUCHED_TOLD`` of all 27 texts, the
   same eight were called short 7 times of 24 and untrue never.

.. evd:: Asked for what is untrue alone, the local model left what is said of tests as it is
   :id: EVD_TESTS_ASKED_FOR_UNTRUE_ALONE
   :evd_kind: measurement
   :observed_on: 2026-12-29
   :concerns: WORKFLOW_AGCONFLO
   :observation: Asked three times of each of eight test cases whether a change makes a sentence untrue, the local model let 24 of 24 hold, and named 9 of 9 that held a sentence put in which the change makes untrue.

   ``QUESTION_DOES_THE_CHANGE_TOUCH_IT`` without its answer SHORT, the rules of
   building beside it, the changes of the code in sight, 32282 characters, and no
   tools; 9 s an answer. The test cases are those of
   ``EVD_TESTS_CALLED_TOO_SHORT`` as they stood before the run. The sentences put in
   say of an invoked record that it is not counted, of a call cut short that its
   model is not recorded, and of a resumed run that such a call costs nothing.

   A question that speaks of tests alone, asked the same way before, was answered as
   well: 24 of 24 and 9 of 9.

.. evd:: A run superseded a decision unasked and accepted the one it put in its place
   :id: EVD_RUN_ACCEPTED_ITS_OWN_DECISION
   :evd_kind: measurement
   :observed_on: 2026-12-28
   :concerns: WORKFLOW_AGCONFLO
   :observation: A step of the run on Felix-Ruh/agconflo-issues#41, sent to put a decision right, set it to superseded and inserted another that it marked accepted, dated to an older ruling of the maintainer on something else.

   The text was ``DEC_FAILED_ITEM_RECORDED``, on the list as the issue's
   understanding had named it, and called short of what the change adds. The step
   took 2602 s. The graph's check passed, as a decision may be accepted and a
   superseded one had its successor, and the gut check found it complete. It was
   taken back by hand.

.. evd:: A run's plan had two accepted decisions read otherwise, and no step could do it
   :id: EVD_STANDING_DECISION_NOT_REWORDED
   :evd_kind: measurement
   :observed_on: 2026-12-28
   :concerns: WORKFLOW_AGCONFLO
   :observation: The plan of the run on Felix-Ruh/agconflo-issues#41 had two accepted decisions read otherwise, and its work list asked for their wording to be changed, which the graph's tools refuse for a need that stood before the run.

   ``DEC_CEILING_REACHED_FAILS`` and ``DEC_RUN_ENDING_FAILURE_UNRECORDED``. The tools
   take new links of such a need and its status alone. Both were taken off the list
   by hand, for whoever merges the work.

.. evd:: Superseding a decision with the graph's tools ended in a body of two words after two hours
   :id: EVD_SUCCESSOR_BY_THE_GRAPHS_TOOLS
   :evd_kind: measurement
   :observed_on: 2026-12-28
   :concerns: WORKFLOW_AGCONFLO
   :observation: Told what a successor of DEC_CEILING_REACHED_FAILS has to be and given the graph's tools, the local model was stopped after 137 minutes and 239 answers, the new decision there with its links and its body reading "Hello world.".

   On a copy of the project of the run on Felix-Ruh/agconflo-issues#41, by the step
   that edits. Each call is answered by the graph's check, which fails for a need just
   inserted until its last part is there.

.. evd:: The local model wrote a decision's successor in one answer, or named the one its work had recorded
   :id: EVD_SUCCESSOR_IN_ONE_ANSWER
   :evd_kind: measurement
   :observed_on: 2026-12-29
   :concerns: WORKFLOW_AGCONFLO
   :observation: Asked three times each for what takes the place of two decisions, in one answer that code puts into the graph, the local model wrote a right one each time or named the one its work had recorded, in 59 to 152 s with the gut check.

   The two of ``EVD_STANDING_DECISION_NOT_REWORDED``, on copies of the same project, the
   step without tools. Beside what was right each time, that is the clause that goes
   and what stands in its place, the links and the markers:

   - **The old one's ground.** Told to leave to the old decision what it tells of its
     day, two of three new ones left out why a cut answer fails at all, and what had
     been set aside. Told that the new one is read alone, three of three gave both.
   - **What the work had recorded.** Not shown it, the model wrote a second decision
     that said what one of the work's own says already, in 348 s. Shown it, it named
     that one six of six times.
   - **The gut check.** Shown of one named alone only the lines that changed, and told
     the form of a new decision with what was to be made, it twice refused one that was
     right, as its reasons are no statement of one sentence, in one of three tries:
     430 s. Shown its words, and the form left out, it refused none of three.
   - **The form of the answer.** Of the last six, one was refused by the graph's check
     and right when asked again.

.. evd:: Four markers of the code went on following a superseded decision, and every check passed
   :id: EVD_FOLLOWED_WHAT_WAS_SUPERSEDED
   :evd_kind: measurement
   :observed_on: 2026-12-29
   :concerns: TOOL_UBC
   :observation: With a successor of DEC_CEILING_REACHED_FAILS in the graph and the code left as it was, every check of the graph passed and four markers followed the old one; of the 1095 links to decisions only successors' lead to the 69 superseded.

   The four on a copy of the project of the run on Felix-Ruh/agconflo-issues#41, the
   1095 on ``main``, both by the query of the gate.

.. evd:: The gut check refused a right successor for being proposed, until it was told that a run may do no more
   :id: EVD_PROPOSED_SUCCESSOR_REFUSED
   :evd_kind: measurement
   :observed_on: 2026-12-29
   :concerns: WORKFLOW_AGCONFLO
   :observation: Asked four times about one right successor of DEC_CEILING_REACHED_FAILS, the gut check on the local model refused it three times, as it was left proposed; told that a run proposes and the maintainer accepts, it let it by four of four times.

   The first of the four in a trial of ``DEC_SUCCESSOR_WRITTEN_IN_ONE_ANSWER`` on a copy
   of the project of the run on Felix-Ruh/agconflo-issues#41, the others with the same
   question word for word. None of the six successors of ``EVD_SUCCESSOR_IN_ONE_ANSWER``
   had been refused for it.

.. evd:: Of nine edge case tests three held the issue's own defect, until the step was told what rules on the outcome
   :id: EVD_TEST_HELD_THE_DEFECT
   :evd_kind: measurement
   :observed_on: 2026-12-29
   :concerns: WORKFLOW_AGCONFLO
   :observation: Three of nine edge case tests of the run on Felix-Ruh/agconflo-issues#41 expect the very defect the issue is about; one of these cases, given twice more to the same step with the new words, came out as a refusal both times.

   Two of the three are a folder of invoked records that cannot be listed, the third a
   kept failure with tokens and no model: each counted at nothing without a word. The
   model had written down the first as the code has it. The second it noticed itself as
   "the issue's defect under a new name", and the step that wrote its test set that
   aside for the test of the first, as "the project's settled position".

   The trials began from the project as it was before the second of the three. One of
   the two tests lacked a file of its set-up, so it failed before it came to the folder;
   with the file it fails at the refusal as well.

   A case the code has right, a folder that holds no record, given to the step with the
   new words: its test expects that nothing is added, and passes. The case noticed on
   the way was the folder that cannot be listed, refused. One of the three trials noticed
   a case that nobody can tell apart: such a folder with no record in it, going on.

   Asked alone, without their tools, the questions that list the cases and that notice
   one more gave few answers that could be used, and those told the folder as a defect
   with the old words and with the new.

.. evd:: Five revert proofs held, and in none of them had an assertion failed
   :id: EVD_PROOF_BY_A_FAILED_BUILD
   :evd_kind: measurement
   :observed_on: 2026-12-29
   :concerns: WORKFLOW_AGCONFLO
   :observation: In the run on Felix-Ruh/agconflo-issues#41 the first five revert proofs held, and in each of their seven tries the test failed without the change as its crate no longer built, and in none by an assertion.

   The change had given a function another argument, and tests this work wrote call it
   so, in the crate of the tests that were proven. With those taken out as well, the four
   tests of the five cases fail by what they assert, "expected the spending limit to stop
   the run", in 19 to 36 s each with both builds.

   Of 16 tests of that crate tried, 14 of them the work's, 6 fail so, 8 do not build
   without the change as they call what it altered, and the 2 older ones pass.

.. evd:: Against the old behaviour written back once, 19 of a run's 20 tests failed, and none from before it
   :id: EVD_PROOFS_AGAINST_THE_OLD_BEHAVIOUR
   :evd_kind: measurement
   :observed_on: 2026-12-29
   :concerns: WORKFLOW_AGCONFLO
   :observation: Three times the step as it is built had the local model write back what the change of the run on Felix-Ruh/agconflo-issues#41 did, in 324 to 444 s; against each, 19 of the run's 20 tests failed and none of the older ones.

   The 20th holds what was so before the change. The tests were those of the crates
   ``agconflo-core``, ``agconflo-lua`` and ``agconflo-runner``, as the run had written
   them, before two were written again for their proof; one build and run of all took 22
   to 24 s. Two of the three answers were asked for a second time, for their form alone,
   and none was refused for what it did.

   Earlier words asked for the few places that make the new behaviour happen. In one of
   three answers all four changes of the code went back, in two the reading of a kept
   failure stayed, and three tests passed that should have failed. Told to go through the
   changes one after another and through every place each touched, it was all of them in
   six of six, the last three told as well which lines may go back. All of the lines that
   eight of the nine answers changed or took out were the change's own; the ninth was not
   looked at whole.

   With the change taken out for each test, the run had worked 9, 13 and more than 15
   minutes on its last three cases. Two of their tests lost what they asserted through a
   function the change had altered, that nothing is charged before a refusal among it, and
   one got 70 lines a second time that another test had brought.
