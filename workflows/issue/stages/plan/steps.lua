-- The questions of this stage, one for each step. A step is told apart by the type of context
-- it makes, which is its own.
local given, host = ...
local ask = require('ask')
local offered = require('offered')
local impacting = require('impacting')

-- The looking steps' tools: those the stage looks with, and the impact analysis where offered.
local looking = {}
for _, name in ipairs(offered) do
  looking[#looking + 1] = name
end
for _, name in ipairs(impacting) do
  looking[#looking + 1] = name
end

local TEST = "a name for the test, a colon, then what it sets up, what it runs and what it checks"

local steps = {}

function steps.approach()
  return {
    form = "line",
    limit = 500,
    facts = {
      { "The task", given.task },
      { "What is known of the code", given.facts },
      { "What an experiment showed of today's behaviour", given.shown },
    },
    question = "What is the smallest change to the code that does what the task asks, and "
      .. "nothing else? One sentence naming what is changed and where.",
    tools = looking,
    look = " You may read the code first.",
  }
end

function steps.rejected()
  return {
    form = "list",
    most = 3,
    none = "there is no other sensible way",
    item = "another way of doing it, then why it is worse than the approach chosen",
    facts = {
      { "The task", given.task },
      { "What is known of the code", given.facts },
      { "The approach chosen", given.approach },
    },
    question = "Which other ways of meeting the task were there, and why is each worse?",
  }
end

function steps.changes()
  return {
    form = "list",
    most = 6,
    item = "the path of the file, a colon, then what is changed there and to what",
    facts = {
      { "The task", given.task },
      { "What is known of the code", given.facts },
      { "The approach chosen", given.approach },
    },
    question = "Which edits make this approach real? Name each place to edit, in the order the "
      .. "edits are to be made: the code first, then every document, comment, usage message or "
      .. "example that the change would otherwise leave false. One item for one place; two "
      .. "places in one file are two items. No tests here: they are planned on their own. Name "
      .. "only what has to change.",
    tools = looking,
    look = " Read the code first.",
  }
end

-- Asked only where an impact analysis is offered (DEC_ISSUE_WORKFLOW_CHANGE_PROCEDURE).
function steps.requirements()
  if #impacting == 0 then
    return nil
  end
  return {
    form = "list",
    most = 4,
    none = "the edits planned change no requirement that stands",
    item = "a requirement's id, a colon, what raised its change, then PARENT if a requirement "
      .. "it derives from changed, WRONG if it is wrong against its own parents, or NEITHER",
    ends = { "PARENT", "WRONG", "NEITHER" },
    facts = {
      { "The task", given.task },
      { "What is known of the code", given.facts },
      { "The approach chosen", given.approach },
      { "The edits planned", given.changes },
    },
    question = "Which requirements that stand in the project's requirements graph do the "
      .. "edits planned change: a statement, a pattern, a verification method or a link that "
      .. "places it? A requirement changes only because a requirement it derives from changed "
      .. "or because it is wrong against its own parents; say which, or NEITHER.",
    tools = looking,
    look = " Ask the graph for the requirements the edits touch, and run impact on each.",
  }
end

function steps.positive()
  return {
    form = "list",
    most = 3,
    item = TEST,
    facts = {
      { "The task", given.task },
      { "The approach chosen", given.approach },
      { "The edits planned", given.changes },
      { "How this project is worked on", given.notes },
    },
    question = "Which tests show that what the task wants now works? Name the cases worth a "
      .. "test of their own: the plain case, and any second case the change is meant to cover "
      .. "as well.",
  }
end

function steps.catching()
  return {
    form = "list",
    most = 3,
    item = TEST,
    facts = {
      { "The task", given.task },
      { "What an experiment showed of today's behaviour", given.shown },
      { "The approach chosen", given.approach },
      { "How this project is worked on", given.notes },
    },
    question = "Which tests fail on the code as it is today and pass once the change is made? "
      .. "The task's own case comes first, set up the way the experiment set it up. A test "
      .. "that would pass today as well does not belong here.",
  }
end

function steps.negative()
  return {
    form = "list",
    most = 3,
    item = TEST,
    facts = {
      { "The task", given.task },
      { "What is known of the code", given.facts },
      { "The approach chosen", given.approach },
      { "The edits planned", given.changes },
      { "How this project is worked on", given.notes },
    },
    question = "Which tests show what must stay as it is after the change: what is still "
      .. "refused, still left alone, still reported as an error? Name the cases that lie right "
      .. "beside the changed one and that a careless version of this change would break, and "
      .. "that no existing test covers yet.",
  }
end

function steps.pitfalls()
  return {
    form = "list",
    most = 5,
    none = "nothing stands out",
    item = "one thing that could go wrong, stated as what would happen",
    facts = {
      { "The task", given.task },
      { "What is known of the code", given.facts },
      { "The approach chosen", given.approach },
      { "The edits planned", given.changes },
    },
    question = "What could go wrong with this change: what else could it break, and what is "
      .. "easy to get wrong while making it?",
  }
end

function steps.assumed()
  return {
    form = "list",
    most = 4,
    none = "everything the plan relies on was read in the code or shown by the experiment",
    item = "one statement the plan relies on that nothing above has shown, put as a sentence an experiment could show true or false",
    facts = {
      { "What is known of the code", given.facts },
      { "What an experiment showed of today's behaviour", given.shown },
      { "The approach chosen", given.approach },
      { "The edits planned", given.changes },
    },
    question = "What does this plan take for granted that was neither read in the code nor "
      .. "shown by the experiment? Each such statement will be checked by running something "
      .. "after the change is made.",
  }
end

local spec = steps[host.output]()
if spec == nil then
  return host.text(host.output, "")
end
return ask.step(host, spec)
