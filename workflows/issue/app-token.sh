#!/bin/sh
# Print an installation token of the GitHub App whose app.env and app.pem are in FOLDER (DEC_WORKFLOW_APP_TOKEN_FOR_EACH_CALL).
# Usage: sh app-token.sh FOLDER; app.env sets CLIENT_ID and INSTALLATION_ID. Without a token it says why on stderr, exit 1.
set -eu
dir=$1
[ -r "$dir/app.env" ] && [ -r "$dir/app.pem" ] || { echo "app-token.sh: $dir holds no readable app.env and app.pem" >&2; exit 1; }
CLIENT_ID="" INSTALLATION_ID=""
# shellcheck disable=SC1091
. "$dir/app.env"
[ -n "$CLIENT_ID" ] && [ -n "$INSTALLATION_ID" ] || { echo "app-token.sh: $dir/app.env sets no CLIENT_ID or no INSTALLATION_ID" >&2; exit 1; }
b64() { openssl base64 -A | tr '+/' '-_' | tr -d '='; }
now=$(date +%s)
header=$(printf '{"alg":"RS256","typ":"JWT"}' | b64)
payload=$(printf '{"iat":%s,"exp":%s,"iss":"%s"}' "$((now - 60))" "$((now + 540))" "$CLIENT_ID" | b64)
signature=$(printf '%s.%s' "$header" "$payload" | openssl dgst -sha256 -sign "$dir/app.pem" | b64)
answer=$(printf 'Authorization: Bearer %s.%s.%s\n' "$header" "$payload" "$signature" |
  curl -sS -X POST -H @- -H 'Accept: application/vnd.github+json' \
    "https://api.github.com/app/installations/$INSTALLATION_ID/access_tokens") || exit 1
token=$(printf '%s' "$answer" | jq -r '.token // empty' 2>/dev/null) || token=""
[ -n "$token" ] || { echo "app-token.sh: GitHub gave no token: $(printf '%s' "$answer" | jq -r '.message // .' 2>/dev/null || printf '%s' "$answer")" >&2; exit 1; }
printf '%s\n' "$token"
