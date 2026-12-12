-- Code, no model: the edit's result, a line for each field, for the caller to read.
local given, host = ...
local attempts = require('attempts')
local blocks = require('blocks')

local all = attempts.read(given.tried:render())
local last = all[#all]
local status = "failed"
if last.applied == "yes" and last.passed == "yes" then
  status = "done"
end

local files, seen = {}, {}
for _, attempt in ipairs(all) do
  if attempt.applied == "yes" and not seen[attempt.file] then
    seen[attempt.file] = true
    files[#files + 1] = attempt.file
  end
end

local lines = {
  "STATUS: " .. status,
  "CHANGE: " .. blocks.one_line(given.change:render()),
  "FILES: " .. table.concat(files, " "),
  "ATTEMPTS: " .. #all,
}
if status ~= "done" then
  lines[#lines + 1] = "WHY: " .. blocks.one_line(last.applied == "yes" and blocks.clip(last.check, 600) or last.said)
end
return host.text(host.output, table.concat(lines, "\n"))
