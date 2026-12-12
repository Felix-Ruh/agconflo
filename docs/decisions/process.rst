===============================
Decisions about how work is run
===============================

Choices about how Agconflo's development is run, with the alternatives they
were taken over.

.. dec:: Issues are kept in a private repository
   :id: DEC_ISSUES_IN_A_PRIVATE_REPOSITORY
   :dec_status: accepted
   :decided_on: 2026-12-12
   :concerns: TOOL_GH
   :statement: Agconflo's development shall keep its issues in a private repository of their own, Felix-Ruh/agconflo-issues.

   The maintainer's words of 2026-12-12: "issues on GitHub are public and the
   repo is open source (needs to be for the licensing). can the issues still
   be made private?", and then "for issues pls a separate repo that's
   private, so "private companion repository"".

   An issue takes its repository's visibility, and the code's repository is
   public from its first commit. A private repository holding only the issues
   keeps their text private, and a pull request in the public one still
   closes one by naming it. Issue files kept outside any repository were the
   alternative, and lose the tracker: no state, no link from the pull request
   that settles one.
