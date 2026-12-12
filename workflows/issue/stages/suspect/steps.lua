-- The lenses of this stage, one for each step. A step is told apart by the type of context it
-- makes, which is its own.
local given, host = ...
local ask = require('ask')

local ITEM = "one defect that could be there, stated as a fact about the changed project that an "
  .. "experiment could show true or false (\"a folder name ending in a space is still split\"), "
  .. "not as a topic (\"spaces\") and not as a question"
local STRANGER = " Read the change as a stranger's, looking for what is wrong with it, not for "
  .. "why it is right. Name what is worth an experiment; leave out what the change plainly "
  .. "cannot affect."

local function lens(most, facts, question)
  return { form = "list", most = most, least = 1, item = ITEM, facts = facts, question = question .. STRANGER }
end

local steps = {}

function steps.regress()
  return lens(4, {
    { "The task", given.task },
    { "What is known of the code, its users and its tests", given.facts },
    { "The change, as a diff", given.diff },
  }, "What that worked before could this change have broken? Think of the other callers and "
    .. "users of the changed code, of inputs the old code handled, and of anything the new code "
    .. "could now delete, overwrite or leave behind.")
end

function steps.wrong()
  return lens(4, {
    { "The task", given.task },
    { "The change, as a diff", given.diff },
  }, "Where could the new code itself be wrong? Think of a case it does not handle, a "
    .. "condition the wrong way round, a count off by one, an error swallowed, a value used "
    .. "before it is checked.")
end

function steps.edges()
  return lens(4, {
    { "The task", given.task },
    { "The change, as a diff", given.diff },
  }, "Which unusual inputs could the changed code mishandle? Think of the empty one, the very "
    .. "large one, odd characters, the thing that is missing, the same thing given twice.")
end

function steps.seen()
  return lens(3, {
    { "The task", given.task },
    { "What is known of the code, its users and its tests", given.facts },
    { "The change, as a diff", given.diff },
  }, "What that a person using the project sees could be wrong after this change? Think of a "
    .. "message, an exit status, a file left behind, and of a document, comment or example that "
    .. "the change has made untrue.")
end

function steps.hollow()
  return lens(3, {
    { "The task", given.task },
    { "The change, as a diff", given.diff },
  }, "Which of the tests this change adds could pass even with the fix taken out again, or "
    .. "fail for a reason other than the one it names? Think of a test that never reaches the "
    .. "changed code, one that checks too little, and one that depends on what another test "
    .. "left behind.")
end

return ask.step(host, steps[host.output]())
