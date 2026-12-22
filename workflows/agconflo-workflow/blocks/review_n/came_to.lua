-- Code, no model: what the hypothesis came to, by its experiment or without one.
local given, host = ...

return host.compose(host.output, given.seen:parts(), "\n\n")
