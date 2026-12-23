-- Code, no model: what is known of the work before anything is decided.
local given, host = ...

return require('found').so_far(host, given.understood, given.pull_request, given.why, given.shown, given.facts)
