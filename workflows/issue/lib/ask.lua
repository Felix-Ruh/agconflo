-- One small question to a model, with the form its answer must have.
--
-- A step asks one thing and is shown only what that thing needs. The model thinks as long as it
-- likes; what goes on to the next step is the answer alone, read here by code in the form the
-- step named. An answer in another form is not used: the model is told what was wrong and asked
-- again, a few times, and then the step fails.
local M = {}

local function trim(s)
  return (s:gsub("^%s+", ""):gsub("%s+$", ""))
end
M.trim = trim

-- Emphasis, quotes and a closing full stop around a short answer mean nothing.
local function bare(s)
  s = trim(s)
  s = s:gsub("^[%*_`\"']+", ""):gsub("[%*_`\"']+$", "")
  s = s:gsub("[%.!]+$", "")
  return trim(s)
end

-- A model sometimes wraps a whole answer in a code fence.
local function unfenced(s)
  s = trim(s)
  local inner = s:match("^```[%w_%-]*\n(.-)\n?```$")
  return inner or s
end

function M.lines(text)
  local found = {}
  for line in (text or ""):gmatch("[^\n]+") do
    local item = trim(line)
    if item ~= "" then
      found[#found + 1] = item
    end
  end
  return found
end

local OPENING = "This is one small step of a larger piece of work on a software project. Other steps "
  .. "do the rest, so do only what is asked here, from what is shown here. Think it through "
  .. "carefully and at length before you answer, and take your time over it: say in your own "
  .. "words what is asked, go through each fact you are given, argue for an answer and then "
  .. "against it, and only then decide. Your thinking is not passed on; only your answer is. "

M.forms = {}

M.forms.yesno = {
  say = function()
    return "Your answer is one word, YES or NO, and nothing else."
  end,
  read = function(text)
    local word = bare(text):lower()
    if word == "yes" or word == "no" then
      return word
    end
    return nil, "it was not the single word YES or NO"
  end,
}

M.forms.choice = {
  say = function(spec)
    local parts = {}
    for _, option in ipairs(spec.options) do
      parts[#parts + 1] = option[1] .. " (" .. option[2] .. ")"
    end
    return "Your answer is exactly one of these words, and nothing else: " .. table.concat(parts, "; ") .. "."
  end,
  read = function(text, spec)
    local word = bare(text):lower()
    for _, option in ipairs(spec.options) do
      if word == option[1]:lower() then
        return option[1]
      end
    end
    return nil, "it was not one of the words offered"
  end,
}

M.forms.line = {
  say = function(spec)
    local none = spec.none and (" If " .. spec.none .. ", answer with the single word NONE.") or ""
    return "Your answer is one sentence on one line, and nothing else: no heading, no list, "
      .. "nothing before or after it." .. none
  end,
  read = function(text, spec)
    local line = trim(text)
    if spec.none and bare(line):upper() == "NONE" then
      return ""
    end
    if line == "" then
      return nil, "it was empty"
    end
    if line:find("\n") then
      return nil, "it had more than one line"
    end
    if #line > (spec.limit or 400) then
      return nil, "it was " .. #line .. " characters long, longer than " .. (spec.limit or 400)
    end
    return line
  end,
}

-- `item` with its last word one of `ends` as written, a closing stop or emphasis dropped; nil if none
-- (DEC_ISSUE_WORKFLOW_REASON_AS_LAST_WORD).
local function ending(item, ends)
  local head, last = item:match("^(.-)(%S+)$")
  local word = (last or ""):gsub("[%*_`\"'%.!,;:]+$", ""):gsub("^[%*_`\"']+", "")
  for _, allowed in ipairs(ends) do
    if word == allowed then
      return head .. word
    end
  end
  return nil
end

M.forms.list = {
  say = function(spec)
    local most = spec.most or 8
    local none = spec.none and (" If " .. spec.none .. ", answer with the single word NONE.") or ""
    local ends = spec.ends and (" Each item's last word is one of " .. table.concat(spec.ends, ", ")
      .. ", in capitals as written here.") or ""
    return "Your answer is a list of at most " .. most .. " items, one item on each line, each "
      .. "item " .. (spec.item or "one sentence") .. ", and nothing else: no heading, no numbering, "
      .. "nothing before or after the list." .. ends .. none
  end,
  read = function(text, spec)
    text = unfenced(text)
    if spec.none and bare(text):upper() == "NONE" then
      return ""
    end
    local items = {}
    for _, raw in ipairs(M.lines(text)) do
      local item = raw:gsub("^[%-%*•]%s+", ""):gsub("^%d+[%.%)]%s+", "")
      item = trim(item)
      if item ~= "" then
        if #item > (spec.limit or 400) then
          return nil, "an item was " .. #item .. " characters long, longer than " .. (spec.limit or 400)
        end
        if spec.ends then
          local kept = ending(item, spec.ends)
          if not kept then
            return nil, "the item \"" .. item .. "\" did not end with one of the words "
              .. table.concat(spec.ends, ", ") .. ", in capitals"
          end
          item = kept
        end
        items[#items + 1] = item
      end
    end
    if #items == 0 then
      return nil, "it held no item"
    end
    if #items > (spec.most or 8) then
      return nil, "it held " .. #items .. " items, more than " .. (spec.most or 8)
    end
    if spec.least and #items < spec.least then
      return nil, "it held " .. #items .. " items, fewer than " .. spec.least
    end
    return table.concat(items, "\n")
  end,
}

M.forms.command = {
  say = function(spec)
    local none = spec.none and (" If " .. spec.none .. ", answer with the single word NONE.") or ""
    return "Your answer is one shell command on one line, as it would be typed, and nothing "
      .. "else: no explanation, no code fence. It is run by `sh -c` in the folder /work, where the "
      .. "project is the folder `project`, so it usually starts with `cd project &&`." .. none
  end,
  read = function(text, spec)
    local line = unfenced(text)
    line = trim(line:gsub("^`+", ""):gsub("`+$", ""))
    if spec.none and line:upper() == "NONE" then
      return ""
    end
    if line == "" then
      return nil, "it was empty"
    end
    if line:find("\n") then
      return nil, "it had more than one line"
    end
    if #line > (spec.limit or 1500) then
      return nil, "it was " .. #line .. " characters long, longer than " .. (spec.limit or 1500)
    end
    return line
  end,
}

-- An edit to one file: the text to find, which must stand in the file exactly once, and the
-- text to put in its place. A new file has an empty FIND part.
M.forms.edit = {
  say = function(spec)
    local none = spec.none and (" If " .. spec.none .. ", answer with the single word NONE.") or ""
    return "Your answer is one edit to one file, in exactly this layout and nothing else:\n\n"
      .. "FILE: <path of the file, from the project folder>\n"
      .. "<<<<<<< FIND\n"
      .. "<lines as they stand in the file now, copied exactly, enough of them to occur only once>\n"
      .. "=======\n"
      .. "<the lines that replace them>\n"
      .. ">>>>>>> END\n\n"
      .. "Copy the FIND lines character for character, indentation included. Keep the edit as "
      .. "small as the change allows. To create a new file, leave the FIND part empty. To add "
      .. "lines, FIND the line they follow and repeat it at the top of the replacement." .. none
  end,
  read = function(text, spec)
    if spec.none and bare(text):upper() == "NONE" then
      return "NONE"
    end
    text = unfenced(text)
    local path, find, put = text:match("^%s*FILE:%s*([^\n]+)\n<<<<<<< FIND\n(.-)\n?=======\n(.-)\n?>>>>>>> END%s*$")
    if not path then
      return nil, "it was not in the layout FILE / <<<<<<< FIND / ======= / >>>>>>> END"
    end
    path = trim(path):gsub("^`+", ""):gsub("`+$", "")
    if path == "" or path:find("^/") or path:find("%.%.") or path:find("%s") then
      return nil, "the path was empty, absolute, held `..` or held a space"
    end
    return "FILE: " .. path .. "\n<<<<<<< FIND\n" .. find .. "\n=======\n" .. put .. "\n>>>>>>> END"
  end,
}

-- The three parts of an edit as `forms.edit` wrote it.
function M.edit_parts(text)
  local path, find, put = text:match("^FILE: ([^\n]+)\n<<<<<<< FIND\n(.-)\n=======\n(.-)\n>>>>>>> END$")
  return path, find, put
end

-- How often `needle` stands in `hay`, as plain text.
function M.count(hay, needle)
  if needle == "" then
    return 0
  end
  local n, from = 0, 1
  while true do
    local a, b = hay:find(needle, from, true)
    if not a then
      return n
    end
    n = n + 1
    from = b + 1
  end
end

-- Each tool a step may offer, as its prompt names it (DEC_ISSUE_WORKFLOW_LOOKING_NODES).
M.tools = {
  read = "read (path, lines): a file of the project with its lines numbered, where lines is "
    .. "FIRST-LAST, such as 40-80, or empty for the whole file",
  search = "search (pattern, folder): each line of the project's files that a regular expression "
    .. "matches, as path:line:text, where folder is . for the whole project",
  list = "list (folder): the files in a folder of the project and in every folder within it, "
    .. "where folder is . for the whole project",
  graph = "graph (query): the rows a Cypher query returns from the project's requirements graph, "
    .. "which holds what the project requires, decides and has measured",
  try = "try (command): runs a shell command on this check's throwaway copy of the project, in the "
    .. "folder /work where the project is the folder project, and gives back its exit status and "
    .. "what it printed",
  need_set = "need_set (id, property, value): sets one property of the need with that id: its "
    .. "title, its content (the body, as plain text), or an option such as statement or a link "
    .. "list, which an empty value removes",
  need_insert = "need_insert (after, type, id, title): inserts a new need of that type right "
    .. "after the need after, holding its id alone, to be filled in with need_set and need_link",
  need_link = "need_link (id, link, target): adds target to the need's link of that name, such "
    .. "as supported_by, once",
  need_delete = "need_delete (id): deletes a need this run inserted, and no other",
  impact = "impact (id): the project's impact analysis of one requirement: what it answers to, "
    .. "what depends on it, what shares its place and every text naming it",
}

-- The paragraph naming `tools`, a list of names, one a line, and saying that no other exists.
function M.offer(tools)
  local named = {}
  local changes = false
  for _, name in ipairs(tools) do
    named[#named + 1] = M.tools[name] or error("no such tool: " .. tostring(name))
    changes = changes or name:find("^need_") ~= nil
  end
  local may = changes and "look at the project and change its requirements graph" or "look at the project"
  return "\n\nYou may " .. may .. " with these tools, and no other tool exists:\n- "
    .. table.concat(named, "\n- ")
end

local NO_TOOLS = "This step offers no tools: answer from what is shown here. "

-- Ask one question: `spec` names the form, the question, the facts ({ heading, context } in order),
-- `tools` and `look`, both added to the question the first time only (DEC_RETRY_RESTATES_THE_ANSWER).
-- Returns the answer as code read it, or fails after `tries` unusable ones (DEC_ISSUE_WORKFLOW_FIVE_TRIES).
function M.ask(host, spec)
  local form = M.forms[spec.form]
  if not form then
    error("no such form: " .. tostring(spec.form))
  end
  local kind = spec.kind or "note"
  local look = spec.look
  if spec.tools then
    look = M.offer(spec.tools) .. (spec.look and ("\n" .. trim(spec.look)) or "")
  end
  local opening = OPENING .. (spec.tools and "" or NO_TOOLS)
  local function prompt(question)
    local parts = { host.text(kind, opening .. form.say(spec)) }
    for _, fact in ipairs(spec.facts or {}) do
      parts[#parts + 1] = host.text(kind, "## " .. fact[1])
      parts[#parts + 1] = fact[2]
    end
    parts[#parts + 1] = host.text(kind, "## What is asked")
    parts[#parts + 1] = host.text(kind, question)
    return host.compose(kind, parts, "\n\n")
  end
  local asking = prompt(spec.question .. (look or ""))
  local again = look and prompt(spec.question) or asking
  local keep = look and "It holds what is needed, so do not look at the project again."
    or "It holds what is needed."
  local tries = spec.tries or 5
  local why = "no answer"
  for _ = 1, tries do
    local answer = host.complete(spec.role or "worker", asking, kind)
    local value, wrong = form.read(answer:render(), spec)
    if value ~= nil then
      return value
    end
    why = wrong
    asking = host.compose(kind, {
      again,
      host.text(kind, "## Your last answer could not be used\nIt was:\n" .. answer:render()
        .. "\n\nThe fault: " .. wrong .. ". Say the same again in the form asked for. " .. keep),
    }, "\n\n")
  end
  error("no usable answer after " .. tries .. " tries: " .. why)
end

-- A step's whole script, for the common case: ask, and return the answer as the output.
function M.step(host, spec)
  return host.text(host.output, M.ask(host, spec))
end

return M
