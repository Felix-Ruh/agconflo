-- Code, no model: the output is read where the command carried out its experiment.
local given, host = ...
if given.usable:render() == "yes" then
  host.route({ "shows", "observed" })
else
  host.route({ "broke" })
end
