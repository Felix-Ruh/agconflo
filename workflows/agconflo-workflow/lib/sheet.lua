-- A sheet: named fields handed on as one context, which a person or a model reads as headed text and
-- a script reads field by field, each still the context its step was given.
local M = {}

local KIND = "text"

local function context(host, value)
  return type(value) == "string" and host.text(KIND, value) or value
end

-- The sheet of `fields`, { name, context or text } in order, the names in capitals without a colon.
function M.make(host, fields)
  local parts = {}
  for _, field in ipairs(fields) do
    parts[#parts + 1] = host.compose(KIND, { host.text(KIND, field[1]), context(host, field[2]) }, ":\n")
  end
  return host.compose(host.output, parts, "\n\n")
end

-- The contexts of a sheet by their names.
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

-- A list as one context, an item a part, for a loop to take part by part.
function M.list(host, items, kind)
  local parts = {}
  for _, item in ipairs(items) do
    parts[#parts + 1] = context(host, item)
  end
  return host.compose(kind or host.output, parts, "\n")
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

-- `text` cut to its start and its end, saying how much is left out.
function M.clip(text, most)
  if #text <= most then
    return text
  end
  local half = most // 2
  return text:sub(1, half) .. "\n[... " .. (#text - most) .. " characters left out ...]\n" .. text:sub(-half)
end

return M
