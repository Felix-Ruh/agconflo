rotate.sh renames nothing in a folder whose name contains a space

Running `sh rotate.sh "/var/log/my app"` leaves `/var/log/my app/server.log` as it is: no
`server.log.1` appears, and the script still exits with status 0, so the caller cannot tell that
nothing was rotated. Folders without a space in their name work.

Expected: the log files of such a folder are renamed like those of any other folder.
