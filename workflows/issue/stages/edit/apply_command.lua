-- Code, no model: the command that applies the edit.
local given, host = ...
local edit = require('edit')
return host.text(host.output, edit.command(given.edit:render()))
