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
