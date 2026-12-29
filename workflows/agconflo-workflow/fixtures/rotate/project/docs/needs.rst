=====
Needs
=====

.. req:: Every log file is renamed
   :id: REQ_RENAMES
   :derived_from: GOAL_LOGS_ROTATE
   :statement: rotate.sh shall rename every NAME.log of the folder it is given to NAME.log.1.

   What ``rotate_folder`` does.

.. req:: Other files stay as they are
   :id: REQ_KEEPS_THE_REST
   :derived_from: GOAL_LOGS_ROTATE
   :statement: rotate.sh shall leave every file of the folder that is no log as it is.

.. req:: Its status says that it went well
   :id: REQ_ENDS_WELL
   :derived_from: GOAL_LOGS_ROTATE
   :statement: rotate.sh shall end with the status 0 where every log was renamed.

.. goal:: Logs are rotated by one command
   :id: GOAL_LOGS_ROTATE
   :statement: One command shall rotate the logs of a folder.

.. dec:: The script is POSIX shell alone
   :id: DEC_SHELL_ALONE
   :statement: rotate.sh shall use no feature a POSIX shell lacks.

.. test:: A log is renamed
   :id: TEST_LOG_RENAMED

   server.log of a folder named app is server.log.1 afterwards.

.. evd:: The script was read by dash
   :id: EVD_DASH_READS_IT
   :observation: dash 0.5.12 ran rotate.sh without a complaint.
