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
