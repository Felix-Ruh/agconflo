-- Code, no model: the work as one commit on the plan's, by its message and what the run measured.
local given, host = ...

return host.text(host.output, host.call("commit_on_the_plan", { message = given.message }):render():match("%x+"))
