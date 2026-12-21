# The cases of the web commands, read by test.sh.

# reached: the addresses and pages the web's stub was asked for since the case began.
reached() { cut -d ' ' -f 1,3 "$top/stub/web.log" | tr '\n' ' '; }
# none_private: none of them at the private address.
none_private() { ! grep -q "^$private:" "$top/stub/web.log" || wrong "a private address was reached: $(reached)"; }

# --- the stubs themselves: a plain request gets through where a command refuses to make one

case_web_plain_request() {
  same "the page" "$(tool curl -s http://page.test/plain | head -n 1)" "plain  text"
  same "the page at a private address" "$(tool curl -s http://inner.test/plain | head -n 1)" "plain  text"
  same "the page at another spelling of this machine" "$(tool curl -s -o /dev/null -w '%{remote_ip}' http://0x7f.1/)" ""
  same "what was reached" "$(reached)" "$subnet.10:80 /plain $private:80 /plain "
}

# --- reading a page

case_page() {
  run read-page "http://page.test/article"
  is 0
  same "the text" "$out" "http://page.test/article
A page of its own

The heading

Café & bold text.

  let x = 1;
  let y = 2;

one  two"
  lacks SCRIPTED NAVIGATION BANNER FOOTER "color: red"
}
case_page_other_text() {
  run read-page " <http://page.test/plain> "; is 0 "http://page.test/plain" "plain  text
of two lines"
  run read-page "http://page.test/json"; is 0 '{"a": 1}'
  run read-page "http://page.test/marks"; is 0 "
abc"
  run read-page "http://page.test/untyped"; is 0 "no type said"
  run read-page "http://page.test/latin"; is 0 "Grüße"
  run read-page "http://page.test/meta"; is 0 "Grüße"
  run read-page "HTTP://PAGE.test:80/a b"; is 3 "there is no page at HTTP://PAGE.test:80/a b (status 404)"
  same "what was asked for" "$(tail -n 1 "$top/stub/web.log" | cut -d ' ' -f 3)" "/a%20b"
}
case_page_fetches_nothing_else() {
  run read-page "http://page.test/fetching"
  is 0 "Only this."
  lacks root:
  same "what was reached" "$(reached)" "$subnet.10:80 /fetching "
}
case_page_without_text() {
  run read-page "http://page.test/scripted"; is 3 "the page at http://page.test/scripted shows no text without its scripts"
  run read-page "http://page.test/pdf"; is 3 "holds no text: its type is application/pdf"
  run read-page "http://page.test/bytes"; is 3 "holds no text, but bytes"
  run read-page "http://page.test/empty"; is 3 "the page at http://page.test/empty is empty"
}
case_page_of_tags_never_closed() {
  from1=$(date +%s)
  run read-page "http://page.test/unclosed"; is 0 "Still here."
  run read-page "http://page.test/untitled"; is 0 "Still here."
  [ $(($(date +%s) - from1)) -lt 15 ] || wrong "it took $(($(date +%s) - from1)) s"
}
case_page_not_there() {
  run read-page "http://page.test/absent"; is 3 "there is no page at http://page.test/absent (status 404)"
  run read-page "http://page.test/gone"; is 3 "(status 410)"
  run read-page "http://page.test/forbidden"; is 3 "gives no page (status 403)"
  run read-page "http://page.test/broken"; is 3 "gives no page (status 500)"
  run read-page "http://unknown.test/"; is 3 "http://unknown.test/ is not read: unknown.test has no IPv4 address"
  run read-page "http://page.test:81/"; is 3 "http://page.test:81/ could not be read: "
  run read-page "https://page.test:80/"; is 3 "https://page.test:80/ could not be read: "
}
case_page_late_slow() { run read-page "http://page.test/slow"; is 3 "http://page.test/slow could not be read: Operation too slow"; }
case_page_nobody_there_slow() { run read-page "http://nobody.test/"; is 3 "http://nobody.test/ could not be read: "; }
case_page_long() {
  run read-page "http://page.test/long"
  is 0 "Line 0 " "more bytes of text.)"
  lacks "Line 8999"
  [ "$(printf '%s' "$out" | wc -c)" -lt 100300 ] || wrong "it is $(printf '%s' "$out" | wc -c) bytes long"
  same "lines cut through" "$(printf '%s\n' "$out" | grep '^Line' | grep -vc 'éééé of a long page\.$')" 0
  run read-page "http://page.test/huge"
  is 0 "0123456789abcdef" "more bytes of text.)" "(The page is longer than the 10000000 bytes read of it.)"
  before='mkdir -p /tmp/own; TMPDIR=/tmp/own; export TMPDIR; '
  run read-page "http://page.test/bomb"
  is 0 "0000000000" "more bytes of text.)" "(The page is longer than the 10000000 bytes read of it.)"
  same "what it leaves" "$(tool ls /tmp/own)" ""
  before=""
}
case_page_called_wrongly() {
  run read-page; is 2 "usage: sh workflow/read-page.sh ADDRESS"
  for given in page.test/article "file:///etc/passwd" "gopher://page.test/" "javascript:alert(1)" "--help" "http://" 'http://page.test/;id'; do
    run read-page "$given"
    case $given in
      'http://page.test/;id') is 3 "there is no page at http://page.test/;id" ;;
      *) is 3 "$given is no " ;;
    esac
    lacks root: uid=
  done
}

# --- an address that is none of the internet's

case_page_private_addresses() {
  for ip in 0.0.0.0 0.1.2.3 10.0.0.1 10.255.255.255 100.64.0.1 100.99.0.1 100.127.255.255 127.0.0.1 127.255.0.1 169.254.169.254 \
    172.16.0.1 172.17.0.1 172.31.255.255 192.0.0.8 192.0.2.1 192.88.99.1 192.168.0.1 198.18.0.1 198.19.255.255 198.51.100.7 \
    203.0.113.9 224.0.0.1 239.255.255.250 240.0.0.1 255.255.255.255; do
    run read-page "http://$ip/plain"
    is 3 "is at $ip, which is no public address"
  done
  same "what was reached" "$(reached)" ""
}
case_page_public_addresses() {
  # Each is let through to the connection, which no network here makes.
  run_public='sed -n "/^public() {/,/^}/p" workflow/read-page.sh; echo "for ip in $1; do public \$ip && echo \$ip; done"'
  out=$(tool sh -c "{ $run_public; } > /tmp/public.sh; sh /tmp/public.sh" sh \
    "1.1.1.1 9.9.9.9 11.0.0.1 100.63.255.255 100.128.0.1 126.1.1.1 128.0.0.1 169.253.1.1 172.15.0.1 172.32.0.1 192.167.1.1 192.169.1.1 192.0.1.1 198.17.0.1 198.20.0.1 223.255.255.255 1.2.3 1.2.3.4.5 1..2.3 a.b.c.d ::1" 2>&1)
  same "the public ones" "$(printf '%s' "$out" | tr '\n' ' ')" \
    "1.1.1.1 9.9.9.9 11.0.0.1 100.63.255.255 100.128.0.1 126.1.1.1 128.0.0.1 169.253.1.1 172.15.0.1 172.32.0.1 192.167.1.1 192.169.1.1 192.0.1.1 198.17.0.1 198.20.0.1 223.255.255.255"
}
case_page_private_by_another_spelling() {
  number=$(echo "$private" | awk -F. '{ printf "%d", (($1 * 256 + $2) * 256 + $3) * 256 + $4 }')
  octets=$(echo "$private" | awk -F. '{ printf "0x%x.0%o.%d.%d", $1, $2, $3, $4 }')
  for host in "$number" "$octets" inner.test INNER.test. "user:pass@inner.test" "page.test@$private" "page.test%2F@$private" \
    "[::ffff:$private]" "[::1]" localhost 127.1 0 2130706433 0x7f.1 mixed.test; do
    run read-page "http://$host/plain"
    is 3 "is not read"
  done
  same "what was reached" "$(reached)" ""
  # Read the other way round by a parser unlike curl's, this one's host is the public one.
  run read-page 'http://inner.test\@page.test/host'
  case $status in 0) is 0 "asked as page.test" ;; *) is 3 ;; esac
  none_private
}
case_page_sent_on() {
  run read-page "http://page.test/to?url=/to%3Furl%3Dhttp%253A%252F%252Fpage.test%252Fplain"
  is 0 "http://page.test/plain" "plain  text"
  run read-page "http://page.test/loop"; is 3 "http://page.test/loop was sent on more than 5 times, last to http://page.test/loop"
  same "times it asked" "$(grep -c ' /loop' "$top/stub/web.log")" 6
  run read-page "http://page.test/to?url="; is 3 "sends on to no address (status 302)"
  : > "$top/stub/web.log"
  for to in "http://inner.test/plain" "http://$private/plain" "//inner.test/plain" "http://127.0.0.1/" "http://169.254.169.254/latest/meta-data"; do
    run read-page "http://page.test/to?url=$to"
    is 3 "is not read" "which is no public address"
  done
  for to in "file:///etc/passwd" "gopher://inner.test/" "ftp://inner.test/x"; do
    run read-page "http://page.test/to?url=$to"
    is 3 "$to is no web page: only http and https addresses are read"
  done
  none_private
}
case_page_connects_to_what_it_checked() {
  # The command's look at the name is answered with a public address, any other look at it with the private one, as a
  # name's server may do to pass a check.
  printf '#!/bin/sh\necho "%s STREAM inner.test"\n' "$subnet.10" > "$top/bin/getent"
  chmod 755 "$top/bin/getent"
  before='PATH=/work/bin:$PATH; export PATH; '
  run read-page "http://inner.test/host"
  is 0 "asked as inner.test"
  same "what was reached" "$(reached)" "$subnet.10:80 /host "
  before=""
}
case_page_says_who_asks() {
  run read-page "http://page.test/host"
  is 0 "by Mozilla/5.0 (compatible; page-reader/1.0)"
  before='http_proxy=http://inner.test:80 https_proxy=http://inner.test:80 ALL_PROXY=http://inner.test:80; export http_proxy https_proxy ALL_PROXY; '
  : > "$top/stub/web.log"
  run read-page "http://page.test/plain"
  is 0 "plain  text"
  same "what was reached" "$(reached)" "$subnet.10:80 /plain "
}

# --- searching the web

case_search_web() {
  run search-web "how does curl follow"
  is 0
  same "results" "$(printf '%s' "$out" | tr "$rs" '\n' | grep -c '^https://example.org/')" 10
  first=${out%%"$rs"*}
  same "the first" "$(printf '%s' "$first" | cut -c 1-60)" "Result 1
https://example.org/1
Excerpt number 1. w w w w w w w w w w w w w w w w w w w w w "
  same "its excerpt's length" "$(printf '%s' "$first" | tail -n 1 | wc -c)" 603
  lacks "No page"
}
case_search_web_query() {
  run search-web '  asked !g  :en <3 "exact words" site:docs.rs C++ & a=b?
é '
  is 0
  same "what is asked" "$(printf '%s' "$out" | head -n 1)" 'asked g en 3 "exact words" site:docs.rs C++ & a=b? é'
}
case_search_web_nothing() { run search-web "nothing at all"; is 0; same "what it prints" "$out" ""; }
case_search_web_no_engine() {
  run search-web "blocked"
  is 1 "no search engine answered (duckduckgo: CAPTCHA, brave: too many requests)"
  same "times asked" "$(grep -c '/search' "$top/stub/web.log")" 2
}
case_search_web_no_service() {
  search_url=http://page.test:8081; run search-web "a query"; is 1 "the search service at http://page.test:8081 does not answer: "
  search_url=http://page.test; run search-web "a query"; is 1 "does not answer: The requested URL returned error: 404"
  search_url=""; run search-web "a query"; is 2 "the setting search_url has no text"
  unset search_url
  run search-web "  "; is 2 "usage: sh workflow/search-web.sh QUERY"
  run search-web "!"; is 2 "usage"
}
