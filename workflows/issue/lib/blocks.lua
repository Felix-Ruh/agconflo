-- Records kept as text, so they can go round a loop as one context: a block for each record,
-- a line for each field. A value's line ends are written as a marker and read back.
local M = {}

local function flat(s)
  return (s:gsub("\\", "\\\\"):gsub("\n", "\\n"))
end

local function unflat(s)
  return (s:gsub("\\(.)", function(c)
    if c == "n" then
      return "\n"
    end
    return c
  end))
end

-- `fields` is a list of { key, value }, the keys lower-case words.
function M.add(text, fields)
  local lines = { "RECORD" }
  for _, field in ipairs(fields) do
    lines[#lines + 1] = field[1] .. ": " .. flat(field[2])
  end
  return text .. table.concat(lines, "\n") .. "\n"
end

function M.read(text)
  local records = {}
  for block in (text .. "RECORD\n"):gmatch("(.-)RECORD\n") do
    if block ~= "" then
      local record = {}
      for key, value in block:gmatch("([%l_]+): ([^\n]*)\n") do
        record[key] = unflat(value)
      end
      records[#records + 1] = record
    end
  end
  return records
end

-- What a tool step that ran a command gave back, read from its parts (USE_SCRIPT_EXIT_STATUS):
-- its exit status and its output, or no status and its text where no command ran.
function M.ran(given)
  local line, output = table.unpack(given:parts())
  if not output then
    return nil, given:render()
  end
  return tonumber(line:parts()[2]:render()), output:render()
end

-- A text cut to its start and its end.
function M.clip(s, most)
  if #s <= most then
    return s
  end
  local half = most // 2
  return s:sub(1, half) .. "\n[... " .. (#s - most) .. " characters left out ...]\n" .. s:sub(-half)
end

function M.one_line(s)
  return (s:gsub("%s*\n%s*", " "))
end

return M
