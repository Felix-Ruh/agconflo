-- The names of the code a text speaks of, and the files holding them.
local M = {}

-- Whether `word` is a name of its own rather than a word of the language: it has an underscore, a
-- path mark or a capital inside.
local function telling(word)
  return #word >= 4 and (word:find("_", 1, true) or word:find("%l%u") or word:find("%u%l+%u")) ~= nil
end

-- The names in `text`, each once, in order: those between backquotes and those telling by themselves,
-- of a path the last part.
function M.of(text)
  local seen, names = {}, {}
  local function add(word)
    word = word:match("([%w_]+)[^%w_]*$") or ""
    if telling(word) and not seen[word] then
      seen[word] = true
      names[#names + 1] = word
    end
  end
  for quoted in text:gmatch("`([^`\n]+)`") do
    add((quoted:gsub("%(.*$", "")))
  end
  for word in text:gmatch("[%w_]+") do
    add(word)
  end
  return names
end

-- The files holding the names `text` speaks of, "path: names it", by the tool names_in; a name too
-- common to tell anything is left out there (DEC_COMMON_NAME_LEFT_OUT).
function M.found(host, text)
  local names, found = M.of(text), {}
  if #names == 0 then
    return found
  end
  for _, line in ipairs(host.call("names_in", { names = table.concat(names, "\n") }):parts()) do
    found[#found + 1] = line:render()
  end
  return found
end

-- What is wrong with a text naming needs that the project's graph does not hold, told by the tool needs_lacking, and true beside it
-- as another answer is wanted (DEC_PLANNED_NEEDS_HELD_TO_THE_GRAPH); nothing where the step has no such tool.
function M.lacking(host, text)
  if text == "" or not table.concat(host.uses, " "):find("needs_lacking", 1, true) then
    return nil
  end
  local ids = {}
  for _, id in ipairs(host.call("needs_lacking", { text = text }):parts()) do
    ids[#ids + 1] = id:render()
  end
  if #ids > 0 then
    return "the project's graph holds no need of the id " .. table.concat(ids, ", "), true
  end
end

return M
