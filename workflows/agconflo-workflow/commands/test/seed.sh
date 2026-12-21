#!/bin/sh
# Make what test.sh runs against, in the folder /t: the clone in project, the app's key in keys, and in stub what
# workflow-stub answers from: the repository as git, the app's public key, api.github.com's certificate, seed.json, pages.

set -eu
cd /t

openssl genrsa -out keys/github 2048 2> /dev/null
openssl genrsa -out keys/other 2048 2> /dev/null
echo "no key" > keys/broken
openssl rsa -in keys/github -pubout -out stub/app.pub 2> /dev/null
openssl req -x509 -newkey rsa:2048 -nodes -days 2 -subj /CN=stub-authority -keyout stub/ca.key -out stub/ca.pem 2> /dev/null
openssl req -newkey rsa:2048 -nodes -subj /CN=api.github.com -keyout stub/site.key -out stub/site.csr 2> /dev/null
echo "subjectAltName=DNS:api.github.com" > stub/site.ext
openssl x509 -req -in stub/site.csr -CA stub/ca.pem -CAkey stub/ca.key -CAcreateserial -days 2 -extfile stub/site.ext \
  -out stub/site.pem 2> /dev/null
cat stub/site.pem stub/site.key > stub/cert.pem

# --- the clone, the repository it is of, and there a commit whose files the clone does not hold

git config --global user.name t
git config --global user.email t@t.invalid
git init -q -b main project
cd project
mkdir -p docs src/deep
printf 'Pull requests\n=============\n\n.. pull_request:: An older one\n   :id: PR_7\n\n   Its plan.\n' > docs/pull-requests.rst
printf 'one\ntwo\n' > src/kept.txt
printf 'to go\n' > src/deep/gone.txt
printf 'to be run\n' > src/script.sh
printf '\000\001\377binary' > src/data.bin
ln -s kept.txt src/link
git add -A
git commit -q -m "The base"
cd ..
git clone -q --bare --no-hardlinks project stub/git
theirs=$(printf 'theirs\n' | git --git-dir stub/git hash-object -w --stdin)
theirs=$(printf '100644 blob %s\ttheirs.txt\n' "$theirs" | git --git-dir stub/git mktree)
git --git-dir stub/git commit-tree "$theirs" -m "Theirs" | tr -d '\n' > stub/foreign

# --- the issues, and the faults that are there from the start for the cases waiting beside the others

long=$(printf '%5000s' '' | tr ' ' y)
jq -n --arg long "$long" '{
  repository: "owner/project", tracker: "owner/tracker", client: "Iv1.stub",
  issues: ({
    "101": {title: "A wall \"falls\" down", body: "It falls.\r\n\r\n- `once`\r\n", comments: ["The first.\r\nTwo lines.", "The second."]},
    "102": {title: "Many words", body: "Long.", comments: [range(230) | "comment number \(. + 1)."]},
    "103": {title: "No text", body: null},
    "104": {title: "Blank", body: " \r\n ", comments: ["One."], counted: 3},
    "105": {title: "Deleted", gone: true},
    "106": {title: "A pull", body: "x", pull: true},
    "107": {title: "Slow to come", body: "It came."},
    "201": {title: "Zebra crossing \u001e lost", body: "A \u001e in the text.\r\nzebra", state: "closed"},
    "202": {title: "Another zebra", body: $long},
    "203": {title: "Giraffe", body: null},
    "204": {title: "Zebra pull", body: "zebra", pull: true}
  } + ([range(301; 312) | {key: tostring, value: {title: "Ostrich \(.)", body: "one of many"}}] | from_entries)),
  always: [
    {on: "GET /repos/owner/tracker/issues/107$", sleep: 40, times: 1},
    {on: "POST /repos/owner/tracker/issues$ Slow to file", sleep: 40, after: true, times: 9}
  ]}' > stub/seed.json
echo '[]' > stub/faults.json

# --- the pages, each file the whole answer: page NAME STATUS TYPE [HEADER], its body on standard input

mkdir stub/pages
page() {
  {
    printf 'HTTP/1.1 %s Stub\r\nConnection: close\r\n' "$2"
    [ -z "$3" ] || printf 'Content-Type: %s\r\n' "$3"
    [ -z "${4:-}" ] || printf '%s\r\n' "$4"
    printf '\r\n'
    cat
  } > "stub/pages/$1"
}
html="text/html; charset=utf-8"
page article 200 "$html" << 'ARTICLE'
<!DOCTYPE html><html><head><title>A page  of
its own</title><script>document.write("SCRIPTED")</script><style>p { color: red }</style></head><body>
<nav><a href="/">NAVIGATION</a></nav><header>BANNER</header>
<main><h1>The heading</h1><p>Café &amp; <b>bold</b> text.</p><pre>  let x = 1;
  let y = 2;</pre><table><tr><td>one</td><td>two</td></tr></table></main>
<footer>FOOTER</footer></body></html>
ARTICLE
page fetching 200 "$html" << 'FETCHING'
<html><head><meta http-equiv="refresh" content="0; url=http://page.test/fetched"><title>t</title></head>
<body><iframe src="http://page.test/fetched"></iframe><img src="http://page.test/fetched"><iframe src="file:///etc/passwd">
</iframe><object data="http://page.test/fetched"></object><p>Only this.</p></body></html>
FETCHING
printf 'plain  text\nof two lines\n' | page plain 200 text/plain
printf 'a\036b\007c\n' | page marks 200 text/plain
printf '{"a": 1}\n' | page json 200 application/json
printf '<p>Gr\374\337e</p>' | page latin 200 "text/html; charset=iso-8859-1"
printf '<meta charset="iso-8859-1"><p>Gr\374\337e</p>' | page meta 200 text/html
printf '<html><body><div id=root></div><script>render()</script></body></html>' | page scripted 200 "$html"
printf '%%PDF-1.7 \000\001' | page pdf 200 application/pdf
printf 'a\000b' | page bytes 200 text/plain
printf 'no type said\n' | page untyped 200 ""
page empty 200 "$html" < /dev/null
printf '<p>Gone.</p>' | page gone 410 "$html"
printf '<p>No.</p>' | page forbidden 403 "$html"
printf '<p>Broken.</p>' | page broken 500 "$html"
perl -e 'print "<main>"; print "<p>Line $_ éééé of a long page.</p>" for 0..8999; print "</main>"' | page long 200 "$html"
perl -e 'print "0123456789abcdef\n" x 1200000' | page huge 200 text/plain
perl -e 'print "0" x 1000000 for 1..300' | gzip -1 | page bomb 200 text/plain "Content-Encoding: gzip"
perl -e 'print "<p>Still here.</p>", "<main " x 1000000' | page unclosed 200 "$html"
perl -e 'print "<p>Still here.</p>", "<title>" x 1000000' | page untitled 200 "$html"
