#!/bin/sh
# Print a web page as readable text, its address and title first, from a public address alone
# (DEC_PAGE_FROM_A_CHECKED_ADDRESS, DEC_PAGE_AS_W3M_PRINTS_IT). Usage: sh workflow/read-page.sh ADDRESS
# Exit status: 0 the page; 3 no page to give, saying why; 2 called without an address; 1 no room to work in.

none() { echo "$1"; exit 3; }

given=$(printf '%s' "${1:-}" | tr -d '\r\n' | sed 's/^[[:space:]<]*//; s/[[:space:]>]*$//')
[ -n "$given" ] || { echo "read-page: usage: sh workflow/read-page.sh ADDRESS" >&2; exit 2; }
dir=$(mktemp -d) || { echo "read-page: there is no room for its files in /tmp" >&2; exit 1; }
trap 'rm -rf "$dir"' EXIT

# public IPV4: whether it is an address of the internet, none of a machine, a network or a purpose of its own.
public() {
  case $1 in
    0.* | 10.* | 127.* | 169.254.* | 192.168.* | 192.0.0.* | 192.0.2.* | 192.88.99.* | 198.1[89].* | 198.51.100.* | 203.0.113.*) return 1 ;;
    172.1[6-9].* | 172.2[0-9].* | 172.3[01].*) return 1 ;;
    100.6[4-9].* | 100.[7-9][0-9].* | 100.1[01][0-9].* | 100.12[0-7].*) return 1 ;;
    22[4-9].* | 2[3-5][0-9].*) return 1 ;;
    *[!0-9.]* | *.*.*.*.* | *..* | .* | *.) return 1 ;;
    *.*.*.*) return 0 ;;
  esac
  return 1
}

# --- the page fetched, each address it is sent on to looked up and checked before anything connects to it

at=$given hops=0
while :; do
  trurl --no-guess-scheme --accept-space --url "$at" --get '{scheme}\n{puny:host}\n{url}' > "$dir/parts" 2> "$dir/trouble" ||
    none "$at is no address of a web page: $(sed 's/^trurl [a-z]*: //; q' "$dir/trouble")"
  { read -r scheme; read -r host; read -r url; } < "$dir/parts"
  case $scheme in http | https) ;; *) none "$at is no web page: only http and https addresses are read" ;; esac
  found=$(getent ahostsv4 "$host" | awk '{ print $1 }' | sort -u)
  [ -n "$found" ] || none "$at is not read: $host has no IPv4 address"
  for ip in $found; do
    public "$ip" || none "$at is not read: $host is at $ip, which is no public address"
  done
  : > "$dir/came"
  curl -q -sS --globoff --noproxy '*' --proto '=http,https' --connect-to "::${found%%[!0-9.]*}:" --connect-timeout 10 \
    --speed-limit 1 --speed-time 15 --max-time 60 --compressed -A 'Mozilla/5.0 (compatible; page-reader/1.0)' \
    -H 'Accept: text/html,text/plain;q=0.9,*/*;q=0.5' -w "%output{$dir/came}%{http_code}\n%{exitcode}\n%{content_type}\n%{redirect_url}\n" \
    --url "$url" 2> "$dir/trouble" | head -c 10000000 > "$dir/page"
  { read -r status; read -r code; read -r type; read -r next; } < "$dir/came"
  size=$(wc -c < "$dir/page")
  [ "${code:-1}" = 0 ] || [ "$size" -eq 10000000 ] || none "$at could not be read: $(sed 's/^curl: ([0-9]*) //; q' "$dir/trouble")"
  case $status in
    30[12378])
      [ -n "$next" ] || none "$at sends on to no address (status $status)"
      hops=$((hops + 1))
      [ "$hops" -le 5 ] || none "$given was sent on more than 5 times, last to $next"
      at=$next
      ;;
    2??) break ;;
    404 | 410) none "there is no page at $at (status $status)" ;;
    *) none "$at gives no page (status $status)" ;;
  esac
done
[ "$size" -gt 0 ] || none "the page at $at is empty"

# --- its text: a page through w3m, any other text as it is, and nothing else

# shown COLUMNS: standard input, a page, as w3m prints it; it is told of no way to the network.
shown() {
  http_proxy=http://127.0.0.1:9 https_proxy=http://127.0.0.1:9 timeout 20 \
    w3m -dump -T text/html ${charset:+-I "$charset"} -O UTF-8 -cols "$1"
}
charset=$(printf '%s' "$type" | grep -oiE 'charset="?[a-z0-9_:.-]+' | sed 's/.*[="]//' | head -n 1)
kind=$(printf '%s' "${type%%;*}" | tr -d '[:space:]' | tr '[:upper:]' '[:lower:]')
if [ -z "$kind" ] && head -c 1000 "$dir/page" | grep -aqiE '<html|<!doctype html'; then kind=text/html; fi
title=""
case $kind in
  text/html | application/xhtml+xml)
    [ -n "$charset" ] || charset=$(head -c 4000 "$dir/page" | grep -aoiE '<meta[^>]*charset=["'\'']?[a-z0-9_:.-]+' | sed "s/.*[=\"']//" | head -n 1)
    title=$(perl -0777 -ne '$low = lc; $from = index $low, "<title"; $to = index $low, "</title", $from;
      if ($from >= 0 && $to > $from) { $text = substr $_, $from, $to - $from; print "<p>", substr $text, 1 + index $text, ">" }' "$dir/page" | shown 400 | tr -s '[:space:]' ' ' | sed 's/^ //; s/ $//')
    perl -0777 -ne '$low = lc; $to = rindex $low, "</main"; $from = $low =~ /<main[\s>]/ ? $-[0] : $to;
      print $to > $from ? substr $_, $from, $to - $from : $_' "$dir/page" > "$dir/main"
    shown 200 < "$dir/main" > "$dir/text"
    ;;
  text/* | *json* | *xml* | *javascript* | *yaml* | *toml* | '')
    [ "$(tr -d '\000' < "$dir/page" | wc -c)" -eq "$size" ] || none "the page at $at holds no text, but bytes"
    iconv -c -f "${charset:-UTF-8}" -t UTF-8 "$dir/page" > "$dir/text" 2> /dev/null || cp "$dir/page" "$dir/text"
    ;;
  *) none "the page at $at holds no text: its type is $kind" ;;
esac
tr -d '\000-\010\013-\037\177' < "$dir/text" | sed 's/[[:space:]]*$//' | cat -s > "$dir/clean"
grep -q '[^[:space:]]' "$dir/clean" || none "the page at $at shows no text without its scripts"

printf '%s\n%s\n\n' "$at" "$title"
whole=$(wc -c < "$dir/clean")
if [ "$whole" -le 100000 ]; then
  cat "$dir/clean"
else
  head -c 100000 "$dir/clean" | sed '$d' > "$dir/cut"
  [ -s "$dir/cut" ] || head -c 100000 "$dir/clean" | iconv -c -f UTF-8 -t UTF-8 > "$dir/cut"
  cat "$dir/cut"
  printf '\n(Cut here: %s more bytes of text.)\n' "$((whole - $(wc -c < "$dir/cut")))"
fi
[ "$size" -lt 10000000 ] || echo "(The page is longer than the 10000000 bytes read of it.)"
