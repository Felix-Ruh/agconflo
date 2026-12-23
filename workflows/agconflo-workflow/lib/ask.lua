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

-- What a model writes where it calls a tool in words instead of calling it.
local MARKUP = { "<tool_call", "<function=", "<invoke", "DSML" }

-- The paragraph naming the tools a step offers, `named` their lines, no other existing.
local function offer(named, look)
  return "You may look at the project with these tools, and no other tool exists:\n- "
    .. table.concat(named, "\n- ") .. (look and "\n\n" .. look or "")
end

-- `text` with each run of blanks, line ends among them, as one.
local function flowed(text)
  return (text:gsub("%s+", " "):gsub("^ ", ""):gsub(" $", ""))
end

local function holds_markup(text)
  for _, mark in ipairs(MARKUP) do
    if text:find(mark, 1, true) then
      return true
    end
  end
  return false
end

-- The answer to spec.question, given spec.rules, issue and facts ({ heading, context or text }, each there), in spec.form, or
-- "SAME" where spec.same is so. One that cannot be read, or that spec.holds names a fault of, and true beside it where
-- another is wanted, is asked again (DEC_ASKED_AGAIN_INSIDE_OR_SENT_BACK), then fails, or with spec.may_fail says why.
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
      -- One that is not there is a fault of the workflow and not of the model (DEC_FACT_NOT_THERE_FAILS_THE_STEP).
      local value = fact[2] or error("this step was to be shown '" .. fact[1] .. "', and there is none")
      put(parts, "## " .. fact[1])
      put(parts, (type(value) == "string" and value or value:render()) == "" and "(none)" or value)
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
  local offered = #host.calls > 0 and host.calls or nil
  local whole = prompt(offered)
  local again = offered and prompt(nil) or whole
  local asking, why = whole, nil
  -- The last answer is read at any length, which is worth no failed run (DEC_LENGTH_ASKED_FOR_WITH_ROOM).
  local at_last = { any_length = true }
  for name, value in pairs(spec) do
    at_last[name] = value
  end
  for try = 1, TRIES do
    local answer = host.complete(spec.role or "worker", asking, kind)
    local said = answer:render()
    local value, wrong, other
    if spec.form ~= "edit" and spec.form ~= "edits" and holds_markup(said) then
      wrong = "it was a tool call written out as text, not the answer asked for"
    elseif forms.same(said, spec) then
      return "SAME"
    else
      value, wrong, other = form.read(said, try < TRIES and spec or at_last)
      if value ~= nil and spec.holds then
        wrong, other = spec.holds(value)
      end
    end
    if value ~= nil and not wrong then
      return value
    end
    why = wrong
    local then_what = ". Say the same again in the form asked for. " .. KEEP
      .. (offered and ", so do not look at the project again." or ".")
    asking = host.compose(kind, {
      other and whole or again,
      host.text(kind, "## Your last answer could not be used\n\nIt was:"),
      answer,
      host.text(kind, "The fault: " .. wrong .. (other and "\nGive an answer without that fault." or then_what)),
    }, "\n\n")
  end
  if spec.may_fail then
    return nil, why
  end
  error("no usable answer after " .. TRIES .. " tries: " .. why)
end

-- A step whose whole work is one question: its answer is its output.
function M.step(host, spec)
  return host.text(host.output, M.ask(host, spec))
end

return M
