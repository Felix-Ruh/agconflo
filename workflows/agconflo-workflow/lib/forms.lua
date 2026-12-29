-- The forms an answer can be asked in. Each says itself in a prompt and reads an answer: the value
-- its step goes on with, or nothing and what is wrong with it.
local M = {}

local function trim(s)
  return (s:gsub("^%s+", ""):gsub("%s+$", ""))
end
M.trim = trim

-- A short answer without emphasis, quotes or closing stops around it.
local function bare(s)
  s = trim(s):gsub("^[%*_`\"']+", ""):gsub("[%*_`\"']+$", ""):gsub("[%.!]+$", "")
  return trim(s)
end

-- An answer without the code fence a model puts around it at times.
local function unfenced(s)
  s = trim(s)
  return s:match("^```[%w_%-]*\n(.-)\n?```$") or s
end

-- The lines of `text` that hold anything, trimmed.
function M.lines(text)
  local found = {}
  for line in (text or ""):gmatch("[^\n]+") do
    if trim(line) ~= "" then
      found[#found + 1] = trim(line)
    end
  end
  return found
end

local function none_said(spec)
  return (spec.none and " If " .. spec.none .. ", answer with the single word NONE." or "")
    .. (spec.same and " If " .. spec.same .. ", answer with the single word SAME." or "")
end

-- Whether an answer ends in SAME, where that is offered: what was asked about stays as it is.
function M.same(text, spec)
  local lines = M.lines(text)
  return spec.same ~= nil and #lines > 0 and bare(lines[#lines]):upper() == "SAME"
end

local function is_none(text, spec)
  return spec.none and bare(text):upper() == "NONE"
end

-- What is wrong with an answer that says other things first and NONE on its last line, or nothing.
local function none_after_more(text, spec)
  local lines = M.lines(text)
  if #lines > 1 and is_none(lines[#lines], spec) then
    return "it said other things before a last line of NONE: where that is the answer, NONE stands alone, and where it "
      .. "is not, it is left out"
  end
end

-- How far over the length asked for an answer may be, as a model cannot count: DEC_LENGTH_ASKED_FOR_WITH_ROOM.
local ROOM = 1.25

-- Whether `text` is longer than `most` characters with that room, or without it where spec.exact; spec.any_length
-- lets every length pass.
local function too_long(text, most, what, spec)
  local length = utf8.len(text) or #text
  if length > most * (spec.exact and 1 or ROOM) and not spec.any_length then
    return what .. " was " .. length .. " characters long, longer than " .. most
  end
end

-- The words offered, each with what it means: spec.options, { word, meaning } in order.
local function options_said(spec)
  local parts = {}
  for _, option in ipairs(spec.options) do
    parts[#parts + 1] = option[1] .. " (" .. option[2] .. ")"
  end
  return table.concat(parts, "; ")
end

local function option_of(word, spec)
  for _, option in ipairs(spec.options) do
    if bare(word):lower() == option[1]:lower() then
      return option[1]
    end
  end
end

-- One word of those offered. Read as that word.
M.word = {
  say = function(spec)
    return "Your answer is exactly one of these words, and nothing else: " .. options_said(spec) .. "."
  end,
  read = function(text, spec)
    local word = option_of(text, spec)
    if word then
      return word
    end
    return nil, "it was not one of the words offered"
  end,
}

-- One word of those offered and what goes with it, on one line. Read as { word =, why = }.
M.verdict = {
  say = function(spec)
    return "Your answer is one line and nothing else: one of these words, a colon, and "
      .. (spec.why or "one sentence saying why") .. ". The words: " .. options_said(spec) .. "."
  end,
  read = function(text, spec)
    local line = trim(unfenced(text))
    local word, why = line:match("^([^:\n]+):%s*([^\n]+)$")
    if not word then
      return nil, "it was not one line of a word, a colon and what goes with it"
    end
    local chosen = option_of(word, spec)
    if not chosen then
      return nil, "the word before the colon was none of those offered"
    end
    local fault = too_long(why, spec.limit or 600, "what follows the word", spec)
    if fault then
      return nil, fault
    end
    return { word = chosen, why = trim(why) }
  end,
}

-- One sentence, or nothing where spec.none is the case. Read as the sentence, or "".
M.line = {
  say = function(spec)
    return "Your answer is one sentence on one line, and nothing else: no heading, no list, nothing before or after it."
      .. none_said(spec)
  end,
  read = function(text, spec)
    local line = trim(text)
    if is_none(line, spec) then
      return ""
    end
    if line == "" then
      return nil, "it was empty"
    end
    if line:find("\n") then
      return nil, "it had more than one line"
    end
    local fault = too_long(line, spec.limit or 400, "it", spec)
    if fault then
      return nil, fault
    end
    return line
  end,
}

-- A few sentences in one paragraph. Read as the paragraph.
M.paragraph = {
  say = function(spec)
    return "Your answer is one paragraph of at most " .. (spec.limit or 1200)
      .. " characters, and nothing else: no heading, no list, nothing before or after it." .. none_said(spec)
  end,
  read = function(text, spec)
    local paragraph = trim(unfenced(text))
    if is_none(paragraph, spec) then
      return ""
    end
    if paragraph == "" then
      return nil, "it was empty"
    end
    if paragraph:find("\n%s*\n") then
      return nil, "it had more than one paragraph"
    end
    local fault = none_after_more(paragraph, spec) or too_long(paragraph, spec.limit or 1200, "it", spec)
    if fault then
      return nil, fault
    end
    return (paragraph:gsub("%s*\n%s*", " "))
  end,
}

-- An item that begins with a file's path or a need's id as "NAME: the rest", whatever quotes, dash or line
-- number a model put beside the name, the line kept in the rest; or nothing where no name begins it.
local function named(item)
  local name, rest = item:gsub("^[%*_`\"'%[]+", ""):match("^([^%s`%*\"'%]]+)(.*)$")
  if not name then
    return nil
  end
  local bare_name = name:gsub("[,:]+$", ""):gsub("^%./", "")
  local apart = #bare_name < #name and name:find("[,:]$") ~= nil
  local path, line = bare_name:match("^(.-)[:#]L?(%d[%d%-,\xE2\x80\x93]*)$")
  local inside, after = rest:match("^[`%*\"'%]]*%s*%(lines? (%d[^)]*)%)(.*)$")
  if inside then
    line, rest = inside, after
  end
  local text = rest:gsub("^[`%*\"'%]]+", ""):gsub("^%s+", "")
  for _, mark in ipairs({ ":", "\xE2\x80\x94", "\xE2\x80\x93", "-" }) do
    if text:sub(1, #mark) == mark then
      text, apart = trim(text:sub(#mark + 1)), true
      break
    end
  end
  path = path or bare_name
  if text == "" or not (apart or path:find("[%./_]")) then
    return nil
  end
  return path .. ": " .. (line and (line:find("^%d+$") and "line " or "lines ") .. line .. ", " or "") .. text
end

-- A list, an item to a line: spec.item what an item is, spec.most and spec.least how many, and spec.named
-- what name begins each, which spec.item then follows. Read as a table of items, empty where spec.none is
-- the case.
M.list = {
  say = function(spec)
    local most = spec.most and "a list of at most " .. spec.most .. " items" or "a list, as long as it has to be"
    if spec.named then
      return "Your answer is " .. most .. ", one item on each line, each item in the layout NAME: TEXT, where NAME is "
        .. spec.named .. " and nothing else, without a line number, and TEXT is " .. spec.item
        .. ". Write nothing else: no heading, no numbering, nothing before or after the list." .. none_said(spec)
    end
    return "Your answer is " .. most .. ", one item on each line, each item " .. (spec.item or "one sentence")
      .. ", and nothing else: no heading, no numbering, nothing before or after the list." .. none_said(spec)
  end,
  read = function(text, spec)
    text = unfenced(text)
    if is_none(text, spec) then
      return {}
    end
    local mixed = none_after_more(text, spec)
    if mixed then
      return nil, mixed
    end
    local items, lines = {}, M.lines(text)
    -- A first line that only leads up to the others is none of them.
    if #lines > 1 and lines[1]:find(":[%*_]*$") then
      table.remove(lines, 1)
    end
    for _, raw in ipairs(lines) do
      local item = trim((raw:gsub("^[%-%*•]%s+", ""):gsub("^%d+[%.%)]%s+", "")))
      if item ~= "" then
        local fault = too_long(item, spec.limit or 400, "an item", spec)
        if fault then
          return nil, fault
        end
        if spec.named then
          item = named(item)
          if not item then
            return nil, "an item was not in the layout NAME: TEXT, beginning with " .. spec.named
          end
        end
        items[#items + 1] = item
      end
    end
    if #items == 0 then
      return nil, "it held no item"
    end
    if spec.most and #items > spec.most then
      return nil, "it held " .. #items .. " items, more than " .. spec.most
    end
    if spec.least and #items < spec.least then
      return nil, "it held " .. #items .. " items, fewer than " .. spec.least
    end
    return items
  end,
}

-- Named parts, spec.parts each { NAME, what it holds, how long at most }, one after another; the last may take several lines.
-- Read as a table by the names, "" for one left empty where its fourth says it may be. Where spec.alone is so, the first part
-- alone will do, and the others are "".
M.parts = {
  say = function(spec)
    local layout = {}
    for at, part in ipairs(spec.parts) do
      layout[at] = part[1] .. ":" .. (at == #spec.parts and "\n" or " ") .. "<" .. part[2] .. ">"
    end
    return "Your answer is these " .. #spec.parts .. " parts in this order and nothing else, each beginning on a line of its own with "
      .. "its name and a colon as they stand here, every part but the last on that one line:\n\n" .. table.concat(layout, "\n")
      .. (spec.alone and "\n\nOr, where " .. spec.alone .. ", the line " .. spec.parts[1][1] .. ": alone and nothing else." or "")
  end,
  read = function(text, spec)
    text = unfenced(text)
    local found, rest = {}, "\n" .. text
    local lone = spec.alone and trim(text):match("^" .. spec.parts[1][1] .. ":%s*(%S+)$")
    if lone then
      for at, part in ipairs(spec.parts) do
        found[part[1]] = at == 1 and lone or ""
      end
      return found
    end
    for at, part in ipairs(spec.parts) do
      local name = "\n" .. part[1] .. ":"
      local first, last = rest:find(name, 1, true)
      if first ~= 1 then
        return nil, "the part " .. part[1] .. " did not stand where it belongs, on a line of its own as " .. part[1] .. ":"
      end
      local following = spec.parts[at + 1]
      local ends = #rest + 1
      if following then
        ends = rest:find("\n" .. following[1] .. ":", last, true)
      end
      if not ends then
        return nil, "the part " .. following[1] .. " was missing" .. (at == 1 and spec.alone
          and "; where " .. spec.alone .. ", nothing follows the line " .. part[1] .. ":" or "")
      end
      local value = trim(rest:sub(last + 1, ends - 1))
      if value == "" and not part[4] then
        return nil, "the part " .. part[1] .. " was empty"
      end
      if following and value:find("\n") then
        return nil, "the part " .. part[1] .. " had more than one line"
      end
      local fault = too_long(value, part[3], "the part " .. part[1], spec)
      if fault then
        return nil, fault
      end
      found[part[1]], rest = value, rest:sub(ends)
    end
    return found
  end,
}

-- One shell command. Read as the command, or "" where spec.none is the case.
M.command = {
  say = function(spec)
    return "Your answer is one shell command on one line, as it would be typed, and nothing else: no explanation, no "
      .. "code fence. It is run by `sh -c` in the folder " .. (spec.folder or "of the project") .. "." .. none_said(spec)
  end,
  read = function(text, spec)
    local line = trim(unfenced(text):gsub("^`+", ""):gsub("`+$", ""))
    if is_none(line, spec) then
      return ""
    end
    if line == "" then
      return nil, "it was empty"
    end
    if line:find("\n") then
      return nil, "it had more than one line"
    end
    local fault = too_long(line, spec.limit or 1500, "it", spec)
    if fault then
      return nil, fault
    end
    return line
  end,
}

-- One edit to one file, as the command applying it reads it. Read as that text, or "NONE" where
-- spec.none is the case.
M.edit = {
  say = function(spec)
    return "Your answer is one edit to one file, in exactly this layout and nothing else:\n\n"
      .. "FILE: <path of the file, from the project folder>\n<<<<<<< FIND\n"
      .. "<lines as they stand in the file now, copied exactly, enough of them to occur only once>\n=======\n"
      .. "<the lines that replace them>\n>>>>>>> END\n\n"
      .. "Copy the FIND lines character for character, indentation included. Keep the edit as small as the change "
      .. "allows. To create a new file, leave the FIND part empty. To add lines, FIND the line they follow and repeat "
      .. "it at the top of the replacement." .. none_said(spec)
  end,
  read = function(text, spec)
    -- Words before a NONE leave no doubt here, as an edit is told by its marks.
    if is_none(text, spec) or (none_after_more(text, spec) and not text:find("<<<<<<<", 1, true)) then
      return "NONE"
    end
    -- The one block of the answer, whatever stands around it, each mark a line of its own.
    local path, rest = ("\n" .. text):match("\nFILE:[ \t]*([^\n]+)\n<<<<<<< FIND(\n.*)$")
    local close = rest and (rest .. "\n"):find("\n>>>>>>> END[^\n]*\n")
    if not close then
      return nil, "it was not in the layout FILE / <<<<<<< FIND / ======= / >>>>>>> END"
    end
    if rest:find("\n<<<<<<< FIND\n", close, true) then
      return nil, "it held more than one edit"
    end
    local body = rest:sub(1, close)
    local middle = body:find("\n=======\n", 1, true)
    if not middle then
      return nil, "no line of just ======= stood between the lines to find and those replacing them"
    end
    if body:find("\n=======\n", middle + 1, true) then
      return nil, "it held more than one line of just =======, so where the lines to find end cannot be told; "
        .. "leave such a line of the file out of the edit"
    end
    local find, put = body:sub(2, middle - 1), body:sub(middle + 9, close - 1)
    path = trim(path):gsub("^`+", ""):gsub("`+$", "")
    if path == "" or path:find("^/") or path:find("%.%.") or path:find("%s") then
      return nil, "the path was empty, absolute, held `..` or held a space"
    end
    return "FILE: " .. path .. "\n<<<<<<< FIND\n" .. find .. "\n=======\n" .. put .. "\n>>>>>>> END"
  end,
}

-- `text` with each line that is a mark of FIND or END but for how many signs it has, or for blanks, written as that mark.
local function marked(text)
  local lines = {}
  for line in (text .. "\n"):gmatch("([^\n]*)\n") do
    lines[#lines + 1] = line:find("^%s*<<<+%s*FIND%s*$") and "<<<<<<< FIND"
      or line:find("^%s*>>>+%s*END%s*$") and ">>>>>>> END" or line
  end
  return table.concat(lines, "\n")
end

-- Every edit one change takes, each in the layout of an edit, as the command applying them reads them: all or none
-- (DEC_CHANGE_MADE_BY_THE_EDITS_IT_TAKES). Read as that text, or "NONE" where spec.none is the case.
M.edits = {
  say = function(spec)
    return "Your answer is every edit this takes, one after another and nothing else, each in exactly this layout:\n\n"
      .. "FILE: <path of the file, from the project folder>\n<<<<<<< FIND\n"
      .. "<lines as they stand in the file now, copied exactly, enough of them to occur only once>\n=======\n"
      .. "<the lines that replace them>\n>>>>>>> END\n\n"
      .. "Several places of one file are an edit each, every one beginning with its FILE line. They are applied together, in "
      .. "their order, or none of them where one cannot be. Copy the FIND lines character for character, indentation included, "
      .. "and keep each edit as small as the change allows. To create a new file, leave the FIND part empty. To add lines, "
      .. "FIND the line they follow and repeat it at the top of the replacement." .. none_said(spec)
  end,
  read = function(text, spec)
    if is_none(text, spec) or (none_after_more(text, spec) and not text:find("<<<<<<<", 1, true)) then
      return "NONE"
    end
    text = marked(text)
    local found, rest = {}, "\n" .. text .. "\n"
    while true do
      local from = rest:find("\nFILE:[^\n]+\n<<<<<<< FIND\n")
      local _, last = rest:find("\n>>>>>>> END[^\n]*\n", from or #rest)
      if not from or not last then
        break
      end
      local one, wrong = M.edit.read(rest:sub(from + 1, last - 1), {})
      if not one then
        return nil, "of edit " .. #found + 1 .. ", " .. wrong
      end
      found[#found + 1] = one
      rest = rest:sub(last)
    end
    local _, begun = ("\n" .. text .. "\n"):gsub("\n<<<<<<< FIND%f[\n]", "")
    local _, ended = ("\n" .. text .. "\n"):gsub("\n>>>>>>> END%f[^%w]", "")
    if #found == 0 or begun ~= #found or ended ~= #found then
      return nil, "it was not in the layout FILE / <<<<<<< FIND / ======= / >>>>>>> END, each edit with a FILE line of its own"
    end
    return table.concat(found, "\n\n")
  end,
}

-- What `text` has where `words` were meant to stand, about as long as they are, by the longest beginning of theirs in it; nothing
-- where not even a dozen letters of them are.
local function nearest(text, words)
  for length = #words - 1, 12, -1 do
    local at = text:find(words:sub(1, length), 1, true)
    if at then
      return (text:sub(at, at + #words + 20):gsub("[\xC0-\xFF][\x80-\xBF]*$", ""))
    end
  end
end

-- The passages of spec.text that have to read otherwise, each as the words that stand there and those that replace them, what
-- they have to keep to in spec.keeps and what is shown beside it in spec.beside. Read as the whole text with them replaced, or what
-- is wrong and true beside it where another answer is wanted (DEC_PLAN_CORRECTED_BY_ITS_PASSAGES).
M.passages = {
  say = function(spec)
    return "Your answer is each passage that has to read otherwise, and nothing else, in exactly this layout, once for each of "
      .. "them:\n\n<<<<<<< FIND\n<words as they stand there now, copied exactly, enough of them to occur only once>\n=======\n"
      .. "<the words that replace them, or nothing where they go>\n>>>>>>> END\n\n"
      .. "Copy the FIND words character for character and keep each passage as small as the change allows: what none of them "
      .. "names stays as it is, so do not write it again. To add something, FIND the words it follows and repeat them at the "
      .. "top of the replacement; where nothing stands there yet, leave the FIND part empty."
      .. (spec.keeps and " " .. spec.keeps or "") .. none_said(spec)
  end,
  read = function(text, spec)
    local found, find, put, into = {}, nil, nil, nil
    for line in (marked(text) .. "\n"):gmatch("([^\n]*)\n") do
      local mark = trim(line)
      if mark == "<<<<<<< FIND" then
        if into then
          return nil, "a passage began before the one before it had ended"
        end
        find, put, into = {}, {}, "find"
      elseif into == "find" and mark == "=======" then
        into = "put"
      elseif into == "put" and mark:sub(1, 11) == ">>>>>>> END" then
        found[#found + 1] = { find = table.concat(find, "\n"), put = table.concat(put, "\n") }
        into = nil
      elseif not into and (mark == "=======" or mark == ">>>>>>> END") then
        return nil, "a line of " .. mark .. " stood outside a passage, which begins with a line of <<<<<<< FIND"
      elseif into == "find" then
        find[#find + 1] = line
      elseif into == "put" then
        put[#put + 1] = line
      end
    end
    if into or #found == 0 then
      return nil, "it was not in the layout <<<<<<< FIND / ======= / >>>>>>> END"
    end
    local reads = spec.text
    for _, one in ipairs(found) do
      if trim(reads) == "" then
        reads = one.put
      elseif trim(one.find) == "" then
        return nil, "a FIND part was empty, though something stands there"
      else
        local first, last = reads:find(one.find, 1, true)
        if not first and (spec.beside or ""):find(one.find, 1, true) then
          return nil, "these words stand elsewhere in what is shown and not in the text asked about, which alone is changed here; "
            .. "where nothing in that has to change, the answer is SAME: " .. one.find, true
        end
        if not first then
          local there = nearest(reads, one.find)
          return nil, "these words do not stand there as they were copied: " .. one.find
            .. (there and "\nWhat stands there is: " .. there or "")
        end
        if reads:find(one.find, first + 1, true) then
          return nil, "these words stand there more than once: " .. one.find
        end
        reads = reads:sub(1, first - 1) .. one.put .. reads:sub(last + 1)
      end
    end
    return trim(reads)
  end,
}

-- Each tool a step may offer, as a prompt names it.
local TOOLS = {
  read = "read (path, lines): a file of the project with its lines numbered, where lines is FIRST-LAST, such as "
    .. "40-80, or empty for the whole file",
  search = "search (pattern, folder): each line of the project's files that a regular expression matches, as "
    .. "path:line:text, where folder is . for the whole project",
  list = "list (folder): the files in a folder of the project and in every folder within it, where folder is . for "
    .. "the whole project",
  history = "history (path, lines): the commits that last changed those lines of a file, each with its message and "
    .. "what it changed there",
  graph = "graph (query): the rows a Cypher query returns from the project's requirements graph, which holds what the "
    .. "project requires, decides and has measured",
  impact = "impact (id): the project's impact analysis of one requirement: what it answers to, what depends on it, "
    .. "what shares its place and every text naming it",
  try = "try (command): runs a shell command in a throwaway copy of the project and gives back its exit status and "
    .. "what it printed",
  need_set = "need_set (id, property, value): sets one property of the need with that id: its title, its content (the "
    .. "body, as plain text), or an option such as statement or a link list, which an empty value removes",
  need_insert = "need_insert (after, type, id, title): inserts a new need of that type right after the need after, "
    .. "holding its id alone, to be filled in with need_set and need_link",
  need_link = "need_link (id, link, target): adds target to the need's link of that name, such as supported_by, once",
  need_delete = "need_delete (id): deletes a need this run inserted, and no other",
}

-- The line of each tool of `names`, in order.
function M.described(names)
  local lines = {}
  for _, name in ipairs(names) do
    lines[#lines + 1] = TOOLS[name] or error("no such tool: " .. tostring(name))
  end
  return lines
end

return M
