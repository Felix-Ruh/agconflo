-- Code, no model: the message, its subject a line of its own.
local given, host = ...

return host.compose(host.output, { given.subject, given.problem, given.change }, "\n\n")
