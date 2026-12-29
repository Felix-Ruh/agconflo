local given, host = ...
local ask = require('ask')
local sheet = require('sheet')

-- Not asked where there is no case to prove, nor again for the cases of a later round, written back or not.
if given.cases:render() == "" or sheet.ran(host.call("old_behaviour_settled", {})) == 0 then
  return host.text(host.output, "nothing to write back")
end
local edits, why = ask.ask(host, {
  form = "edits",
  may_fail = true,
  issue = given.issue,
  rules = given.rules_implement,
  facts = { { "The changes of the code this work made, each with its diff", host.call("changes_made", {}) } },
  holds = function(edits)
    local status, said = sheet.ran(host.call("keep_old_behaviour", { edits = edits }))
    if status ~= 0 then
      return sheet.clip(said, 6000), true
    end
  end,
  question = [[Write back, on a copy of the project, what this work changed in what the program does, so that it
    does again what it did before. Go through the changes shown one after another, and in each through every
    place it touched: whatever works something out, hands it on, keeps it, reads it back, lists it or uses it
    goes back to what it was there. Everything the work added or altered keeps its name, what it takes and what
    it gives, so that all of the project and every test in it still builds as it stands now; a value may be
    taken and left unused. Change only lines that these changes wrote. Leave the tests, the comments and the
    documents as they are; only a test from before this work that the changes made say what the program does now
    goes back to what it said. Every test is run on that copy: one of this work that passes there shows nothing
    of it, and those from before it have to pass. The copy is thrown away after that.]],
  look = "Copy the lines you FIND from the file as read shows it now, without its line numbers.",
})
return host.text(host.output, edits or "It could not be written back, so the change is taken out for each test: " .. why)
