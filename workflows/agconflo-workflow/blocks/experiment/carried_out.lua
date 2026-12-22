local given, host = ...
local ask = require('ask')
local sheet = require('sheet')

local what = sheet.read(given.what)
local verdict = ask.ask(host, {
  form = "verdict",
  options = {
    { "YES", "the experiment ran, whatever it showed" },
    { "NO", "it broke down before it could show anything" },
  },
  rules = given.rules_test,
  facts = {
    { "The claim", what.CLAIM },
    { "The command that was run", given.command },
    { "Its exit status and output", given.ran },
  },
  question = [[Did the command carry out its experiment? NO if it broke down for a reason that has nothing
    to do with the claim, so that its output says nothing about the claim either way: a typing mistake, a
    file or a tool that is not there, an error in the probe itself, nothing run at all. YES if the
    experiment ran, whatever it showed.]],
})
return host.text(host.output, verdict.why), verdict.word == "YES" and "yes" or "no"
