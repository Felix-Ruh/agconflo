-- One question to a model, with the form its answer must have, read by code before it is used
-- (DEC_ONE_QUESTION_PER_MODEL_STEP). The question itself stands in the step's script.
local forms = require('forms')
local M = {}

-- How often one question is asked until its answer can be used.
local TRIES = 5 -- DEC_ISSUE_WORKFLOW_FIVE_TRIES

local OPENING = [[This is one small step of a larger piece of work on a software project. Other
steps do the rest, so do only what is asked here, from what is shown here. Think it through
carefully and at length before you answer, and take your time over it: say in your own words what
is asked, go through each fact you are given, argue for an answer and then against it, and only
then decide. Your thinking is not passed on; only your answer is.]]

local NO_TOOLS = "This step offers no tools: answer from what is shown here."

local KEEP = "It holds what is needed"

-- The paragraph naming the tools a step offers, `named` their lines, no other existing.
local function offer(named, look)
  return "You may look at the project with these tools, and no other tool exists:\n- "
    .. table.concat(named, "\n- ") .. (look and "\n\n" .. look or "")
end

-- `text` with each run of blanks, line ends among them, as one.
local function flowed(text)
  return (text:gsub("%s+", " "):gsub("^ ", ""):gsub(" $", ""))
end

-- The answer to spec.question, read in spec.form, asked again with the fault named where it cannot
-- be read or spec.holds finds one; the step fails after the last try. spec.rules is given in every
-- prompt, spec.issue and spec.facts ({ heading, context or text } in order) where there are any.
function M.ask(host, spec)
  local form = forms[spec.form] or error("no such form: " .. tostring(spec.form))
  local kind = "text"
  local function put(parts, value)
    parts[#parts + 1] = type(value) == "string" and host.text(kind, value) or value
  end
  local function prompt(tools)
    local parts = {}
    put(parts, flowed(OPENING) .. (tools and "" or " " .. NO_TOOLS))
    if spec.issue then
      put(parts, "## The issue being worked on")
      put(parts, spec.issue)
    end
    put(parts, "## The rules this step keeps")
    put(parts, spec.rules)
    for _, fact in ipairs(spec.facts or {}) do
      put(parts, "## " .. fact[1])
      put(parts, fact[2])
    end
    put(parts, "## What is asked")
    put(parts, flowed(spec.question))
    if tools then
      put(parts, offer(forms.described(tools), spec.look))
    end
    put(parts, form.say(spec))
    return host.compose(kind, parts, "\n\n")
  end
  -- The tools and how to use them, said on the first try alone (DEC_RETRY_RESTATES_THE_ANSWER).
  local offered = spec.tools and #spec.tools > 0 and spec.tools or nil
  local asking = prompt(offered)
  local again = offered and prompt(nil) or asking
  local why
  for _ = 1, TRIES do
    local answer = host.complete(spec.role or "worker", asking, kind)
    local value, wrong = form.read(answer:render(), spec)
    if value ~= nil and spec.holds then
      wrong = spec.holds(value)
    end
    if value ~= nil and not wrong then
      return value
    end
    why = wrong
    asking = host.compose(kind, {
      again,
      host.text(kind, "## Your last answer could not be used\nIt was:\n" .. answer:render()),
      host.text(kind, "The fault: " .. wrong .. ". Say the same again in the form asked for. " .. KEEP
        .. (offered and ", so do not look at the project again." or ".")),
    }, "\n\n")
  end
  error("no usable answer after " .. TRIES .. " tries: " .. why)
end

-- A step whose whole work is one question: its answer is its output.
function M.step(host, spec)
  return host.text(host.output, M.ask(host, spec))
end

return M
