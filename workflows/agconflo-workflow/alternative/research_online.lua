local given, host = ...
local ask = require('ask')
local sheet = require('sheet')

-- How many pages a search finds are read, and how many searches are made before their pages are.
local PAGES = 3 -- DEC_PAGES_READ_PER_SEARCH
local SEARCHES = 2 -- DEC_TWO_SEARCHES_BEFORE_THEIR_PAGES_ARE_READ

local find = sheet.read(given.find)
local queries
if #given.more:parts() > 0 then
  -- Asked before: the one search the facts still leave open, or none.
  queries = { sheet.field(given.more, "SEARCH") }
  if queries[1] == "" then
    return sheet.list(host, {})
  end
else
  queries = ask.ask(host, {
    form = "list",
    item = "one search, a few words",
    least = 1,
    most = SEARCHES,
    limit = 200,
    rules = given.rules_gather,
    facts = { { "The question", find.QUESTION }, { "What it is about", find.ABOUT } },
    question = [[First look in the requirements graph: has the project measured or decided this already? Then
      name the one or two searches most likely to find what is still missing on the web, each a few words as they
      would be typed into a search engine, and none holding anything private to this project: where their pages do
      not settle it, one more is made. Prefer words that lead to the source itself: the tool's or the library's own
      documentation, its code, its standard.]],
  })
end

local pages, seen = {}, {}
for _, query in ipairs(queries) do
  local taken = 0
  for _, result in ipairs(host.call("web_search", { query = query }):parts()) do
    local address = result:render():match("\n(https?://[^\n]+)")
    if address and not seen[address] and taken < PAGES then
      seen[address] = true
      taken = taken + 1
      pages[#pages + 1] = sheet.make(host, {
        { "ADDRESS", address },
        { "QUESTION", find.QUESTION },
        { "SEARCHED FOR", query },
        { "FOUND", result },
      })
    end
  end
end
return sheet.list(host, pages)
