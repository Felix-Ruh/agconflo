==================
Rules of reporting
==================

How an agent tells the maintainer what it did.

.. rule:: A report leads with what went wrong
   :id: RULE_REPORT_LEADS_WITH_WHAT_WENT_WRONG
   :during: ACT_REPORT
   :derived_from: STKH_SELF_HOSTING
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: review
   :statement: An agent shall open a report with anything that went wrong, anything destructive and anything that needs a decision.

   Not buried under the good news.

.. rule:: A report shows real output
   :id: RULE_REPORT_WITH_REAL_OUTPUT
   :during: ACT_REPORT
   :derived_from: STKH_SELF_HOSTING
   :after: RULE_REPORT_LEADS_WITH_WHAT_WENT_WRONG
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: review
   :statement: An agent shall report results in tables and blocks of real command output, and a failure with its output rather than a summary of it.

.. rule:: A report says plainly what was got wrong
   :id: RULE_REPORT_WHAT_WAS_GOT_WRONG
   :during: ACT_REPORT
   :derived_from: STKH_SELF_HOSTING
   :after: RULE_REPORT_WITH_REAL_OUTPUT
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: review
   :statement: An agent shall say in a part of its report of its own what it got wrong, in plain language.

   Hedging reads worse than the mistake does.

.. rule:: A report ends with the state and what comes next
   :id: RULE_REPORT_ENDS_WITH_THE_STATE
   :during: ACT_REPORT
   :derived_from: STKH_SELF_HOSTING
   :after: RULE_REPORT_WHAT_WAS_GOT_WRONG
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: review
   :statement: An agent shall end a report with the branch, the commit, the gates that were run and what comes next.
