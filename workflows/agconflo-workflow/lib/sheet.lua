-- A sheet: named fields handed on as one context, which a person or a model reads as headed text and
-- a script reads field by field, each still the context its step was given. A list: items, a part each.
local M = {}

local KIND = "text"

local function context(host, value)
  return type(value) == "string" and host.text(KIND, value) or value
end

-- The sheet of `fields`, { name, context or text } in order, the names in capitals without a colon.
-- A field without a value is left out.
function M.make(host, fields)
  local parts = {}
  for _, field in ipairs(fields) do
    if field[2] ~= nil then
      parts[#parts + 1] = host.compose(KIND, { host.text(KIND, field[1]), context(host, field[2]) }, ":\n")
    end
  end
  return host.compose(host.output, parts, "\n\n")
end

-- The contexts of a sheet by their names; none for a text.
function M.read(sheet)
  local fields = {}
  for _, part in ipairs(sheet:parts()) do
    local name, value = table.unpack(part:parts())
    if value then
      fields[name:render()] = value
    end
  end
  return fields
end

-- One field of a sheet as text, "" where the sheet has none of the name.
function M.field(sheet, name)
  local value = M.read(sheet)[name]
  return value and value:render() or ""
end

-- A list as one context, an item a part, for a loop to take part by part: texts a line each, sheets
-- with a blank line between them.
function M.list(host, items, kind)
  local parts, apart = {}, "\n"
  for _, item in ipairs(items) do
    parts[#parts + 1] = context(host, item)
    apart = type(item) == "string" and apart or "\n\n"
  end
  return host.compose(kind or host.output, parts, apart)
end

-- The items of several lists as one list of contexts, in order.
function M.items(...)
  local items = {}
  for _, list in ipairs({ ... }) do
    for _, item in ipairs(list:parts()) do
      items[#items + 1] = item
    end
  end
  return items
end

-- What an item written "what: why" is about, the text before its first colon and blank or all of it, and
-- the rest, "" where it has none.
function M.about(item)
  local what, why = item:match("^(.-):%s+(.*)$")
  what = (what or item):gsub("^`", ""):gsub("`$", ""):gsub("^%./", "")
  return what, why or ""
end

-- An item for each thing the items added are about: a list to add to and to take the items from, in the order
-- first added. What a further item says of a thing listed is joined to it.
function M.apart()
  local at, apart = {}, { items = {} }
  function apart.holds(item)
    return at[M.about(item)] ~= nil
  end
  function apart.add(item)
    local what, why = M.about(item)
    if what == "" then
      return
    end
    if not at[what] then
      apart.items[#apart.items + 1] = item
      at[what] = #apart.items
    elseif why ~= "" and not apart.items[at[what]]:find(why, 1, true) then
      apart.items[at[what]] = apart.items[at[what]] .. "; " .. why
    end
  end
  return apart
end

-- What a command gave back: its exit status and what it printed, or no status and its text where
-- none ran (USE_SCRIPT_EXIT_STATUS).
function M.ran(given)
  local line, printed = table.unpack(given:parts())
  if not printed then
    return nil, given:render()
  end
  return tonumber(line:parts()[2]:render()), printed:render()
end

-- `text` cut to its start and its end, no letter cut in two, saying how much is left out.
function M.clip(text, most)
  if #text <= most then
    return text
  end
  local half = most // 2
  local head = text:sub(1, half):gsub("[\xC0-\xFF][\x80-\xBF]*$", "")
  local tail = text:sub(-half):gsub("^[\x80-\xBF]+", "")
  return head .. "\n[... " .. (#text - #head - #tail) .. " bytes left out ...]\n" .. tail
end

return M
