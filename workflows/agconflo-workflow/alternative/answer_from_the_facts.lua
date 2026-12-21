local given, host = ...
local ask = require('ask')
local sheet = require('sheet')

local find = sheet.read(given.find)
local verdict = ask.ask(host, {
  form = "verdict",
  why = "what goes with it, on that same line",
  limit = 2000,
  options = {
    { "ANSWERED", "then the answer, with the page each part of it rests on" },
    { "SEARCH", "then the one search, a few words, that would settle what is open" },
    { "OPEN", "then what the facts say and what no search is likely to settle" },
  },
  rules = given.rules_gather,
  facts = {
    { "The question", find.QUESTION },
    { "What it is about", find.ABOUT },
    { "What each page read so far says", given.said },
  },
  question = [[Do these facts answer the question? Go by what the pages were seen to say, prefer the source
    itself where pages disagree, and add nothing from memory. If one more search would settle what they leave
    open, name it.]],
})
local search = verdict.word == "SEARCH"
return sheet.make(host, {
  { "QUESTION", find.QUESTION },
  { "ANSWER", search and "Not answered by the pages read." or verdict.why },
  { "SEARCH", search and verdict.why or nil },
  { "SAID", given.said },
  { "ABOUT", find.ABOUT },
})
