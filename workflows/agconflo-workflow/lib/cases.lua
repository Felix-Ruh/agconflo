-- What the four kinds of test share: the cases of a later round, and writing one test.
local ask = require('ask')
local sheet = require('sheet')
local M = {}

-- The text a kind's list step is given in place of tests written, on its first round.
local FIRST = "(no test written yet)"

-- The case of each test this work holds so far, of every kind, an item a line; nothing where there is none.
function M.tested(host)
  local cases = {}
  for case in host.call("commits_of_the_work", {}):render():gmatch("wip [%a ]+ test: ([^\n]+)") do
    cases[#cases + 1] = "- " .. case
  end
  return #cases > 0 and table.concat(cases, "\n") or nil
end

-- The cases noticed while the tests of the rounds so far were written and not yet listed; nothing on the
-- first round, whose cases a model names.
function M.noticed(host, written)
  if written:render() == FIRST then
    return nil
  end
  local listed, items = {}, {}
  for _, test in ipairs(written:parts()) do
    listed[sheet.field(test, "CASE")] = true
  end
  for _, test in ipairs(written:parts()) do
    for case in sheet.field(test, "NOTICED"):gmatch("[^\n]+") do
      if not listed[case] then
        listed[case] = true
        items[#items + 1] = case
      end
    end
  end
  return sheet.list(host, items)
end

-- The edit answering spec, applied and built by the tool apply_test, which takes back one that is refused or
-- does not build, then committed; as a sheet of FILE, COMMIT, KIND, CASE and what spec.before, the try before it,
-- was run by and noticed, or of WHY where no try held. With spec.none a test that stands already may be left.
function M.write(host, spec, kind, case)
  local committed
  spec.form = "edit"
  spec.may_fail = true
  spec.holds = function(edit)
    if edit == "NONE" then
      return
    end
    local status, said = sheet.ran(host.call("apply_test", { edit = edit }))
    if status ~= 0 then
      return "with it the project was not as it has to be, so everything it changed was taken back, needs of the "
        .. "graph included. What was said:\n" .. sheet.clip(said, 4000), true
    end
    committed = host.call("commit_the_edit", { kind = kind, what = case }):render():match("%x+")
  end
  spec.look = "Read the tests it goes beside first, and copy the lines you FIND from the file as read shows it now, "
    .. "without its line numbers. Where the project's requirements graph has a need for each test, insert the "
    .. "test's with need_insert, need_set and need_link before you answer."
  local edit, why = ask.ask(host, spec)
  local before = spec.before or {}
  if not edit then
    return sheet.make(host, { { "KIND", kind }, { "CASE", case }, { "WHY NONE WAS WRITTEN", why } })
  end
  if edit == "NONE" then
    return sheet.make(host, {
      { "COMMIT", "(its test stood already)" },
      { "KIND", kind },
      { "CASE", case },
      { "NOTICED BEFORE", before.NOTICED },
    })
  end
  return sheet.make(host, {
    { "COMMIT", committed or "(nothing had to change)" },
    { "KIND", kind },
    { "FILE", edit:match("^FILE: ([^\n]+)") },
    { "CASE", case },
    { "EDIT", edit },
    { "RAN BEFORE BY", before["ITS COMMAND"] },
    { "NOTICED BEFORE", before.NOTICED },
  })
end

return M
