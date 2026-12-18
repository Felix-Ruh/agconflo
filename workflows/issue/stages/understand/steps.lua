-- The questions of this stage, one for each step. A step is told apart by the type of context
-- it makes, which is its own.
local given, host = ...
local ask = require('ask')
local offered = require('offered')

local LOOK = " Look before you answer, and name nothing you have not opened and seen."

-- Whether the steps may ask the project's requirements graph, whose needs a docs item names by id.
local graphed = false
for _, name in ipairs(offered) do
  graphed = graphed or name == "graph"
end

local steps = {}

function steps.asked()
  return {
    form = "line",
    facts = { { "The task", given.task } },
    question = "What does the task ask for? One sentence, in your own words, that names the "
      .. "behaviour wanted. Leave out how it might be done.",
  }
end

function steps.kind()
  return {
    form = "choice",
    options = {
      { "defect", "something works wrongly today and is to be put right" },
      { "change", "something works as intended today and is to work differently" },
      { "addition", "something that does not exist yet is to be added" },
      { "text", "only documents, comments or messages change, and no behaviour" },
    },
    facts = { { "The task", given.task }, { "What it asks for", given.asked } },
    question = "Which kind of task is this?",
  }
end

function steps.files()
  return {
    form = "list",
    most = 6,
    item = "the path of one file, from the project folder, and nothing more",
    facts = {
      { "The task", given.task },
      { "What it asks for", given.asked },
      { "How this project is worked on", given.notes },
    },
    question = "Which files hold the code that produces the behaviour the task is about? Only "
      .. "the files where that behaviour is decided, not every file that mentions it, and no "
      .. "tests.",
    tools = offered,
    look = LOOK,
  }
end

function steps.how()
  return {
    form = "line",
    limit = 700,
    facts = { { "The task", given.task }, { "The files that hold the code", given.files } },
    question = "How does the code produce, today, the behaviour the task describes? Name the "
      .. "file, the function and the line that decide it, and say what they do.",
    tools = offered,
    look = LOOK,
  }
end

function steps.claim()
  return {
    form = "line",
    limit = 500,
    facts = {
      { "The task", given.task },
      { "The kind of task", given.kind },
      { "How the code behaves today", given.how },
    },
    question = "State, as one sentence that an experiment could show to be true or false of the "
      .. "project as it stands today, what the task says is the case now and wants changed: what "
      .. "is done, with what input, and what happens. For a defect, that is the defect. Describe "
      .. "today's behaviour only, not the behaviour wanted.",
  }
end

function steps.users()
  return {
    form = "list",
    most = 8,
    none = "nothing else uses it",
    item = "a path and line as `path:line`, then what that place does with the code",
    facts = {
      { "What the task asks for", given.asked },
      { "How the code behaves today", given.how },
      { "The files that hold the code", given.files },
    },
    question = "Which other places in the project call, read or depend on the code that will "
      .. "have to change, so that a change could alter what they do? Search for its names.",
    tools = offered,
    look = LOOK,
  }
end

function steps.tests()
  return {
    form = "list",
    most = 8,
    none = "no test touches it",
    item = "a path, then the name of the test, then what it checks",
    facts = {
      { "What the task asks for", given.asked },
      { "How the code behaves today", given.how },
      { "The files that hold the code", given.files },
      { "How this project is worked on", given.notes },
    },
    question = "Which existing tests exercise the behaviour the task is about, or the code "
      .. "right around it? These are the tests a change could break, and the place new tests "
      .. "will go beside.",
    tools = offered,
    look = LOOK,
  }
end

function steps.docs()
  return {
    form = "list",
    most = 8,
    none = "nothing describes it",
    item = graphed and "a path and line as `path:line`, or the id of a need of the requirements "
        .. "graph, then what the text there says"
      or "a path and line as `path:line`, then what the text there says",
    facts = {
      { "What the task asks for", given.asked },
      { "How the code behaves today", given.how },
      { "The files that hold the code", given.files },
    },
    question = "Which documents, comments, usage messages or examples in the project describe "
      .. "the behaviour the task is about, so that they have to be kept true when it changes?",
    tools = offered,
    look = LOOK,
  }
end

return ask.step(host, steps[host.output]())
