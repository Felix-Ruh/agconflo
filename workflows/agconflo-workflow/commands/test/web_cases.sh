# The cases of the web commands, read by test.sh.

# --- the stubs themselves: a plain request gets through where a command refuses to make one

case_web_plain_request() {
  same "the page" "$(tool curl -s http://page.test/plain | head -n 1)" "plain  text"
  same "the page at a private address" "$(tool curl -s http://inner.test/plain | head -n 1)" "plain  text"
  same "what was reached" "$(cut -d ' ' -f 1 "$top/stub/web.log" | tr '\n' ' ')" "$subnet.10:80 $private:80 "
}
