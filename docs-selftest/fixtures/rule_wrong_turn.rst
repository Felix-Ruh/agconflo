========================
Fixture: rule_wrong_turn
========================

.. The checks of a wrong turn, each broken once. Every need is otherwise
   conformant, so the only defect of each is the one its title names. That a
   decision and a rule may rest on one is the control in ok_knowledge.

.. wrong_turn:: A wrong turn whose id has the wrong prefix
   :id: TURN_WT_PREFIX
   :issues: Felix-Ruh/agconflo-issues#1
   :observed_on: 2026-12-22
   :observation: The change named the option in the usage text and never read it.

.. wrong_turn:: A wrong turn saying nothing of what was wrong
   :id: WRONG_WT_NO_OBSERVATION
   :issues: Felix-Ruh/agconflo-issues#1
   :observed_on: 2026-12-22

.. wrong_turn:: A wrong turn of no day
   :id: WRONG_WT_NO_DATE
   :issues: Felix-Ruh/agconflo-issues#1
   :observation: The change named the option in the usage text and never read it.

.. wrong_turn:: A wrong turn of no issue
   :id: WRONG_WT_NO_ISSUE
   :observed_on: 2026-12-22
   :observation: The change named the option in the usage text and never read it.
