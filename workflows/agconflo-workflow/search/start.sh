#!/bin/sh
# Start Agconflo's own SearXNG where it does not run, wait until it answers and print its address for a tool
# step's container (DEC_OWN_SEARCH_INSTANCE, DEC_SEARCH_AT_THE_BRIDGES_GATEWAY). It runs until it is removed.
# Usage: sh start.sh; AGCONFLO_SEARCH_NAME and AGCONFLO_SEARCH_PORT name another container and port.

set -u

here=$(cd "$(dirname "$0")" && pwd)
image=searxng/searxng@sha256:2b47da01dfc34514f5ccd2f1e20e0577393ab357647e1aeeef3154b8b34275e7
name=${AGCONFLO_SEARCH_NAME:-agconflo-searxng}
port=${AGCONFLO_SEARCH_PORT:-18888}

stop() { echo "start.sh: $1" >&2; exit 1; }

docker info > /dev/null 2>&1 || stop "Docker cannot be reached"
gateway=$(docker network inspect bridge --format '{{range .IPAM.Config}}{{println .Gateway}}{{end}}' | grep -m 1 '\.') ||
  stop "Docker's bridge names no gateway to publish the search at"
state() { status=$(docker inspect "$name" --format '{{.State.Status}}' 2> /dev/null) || status=absent; echo "$status"; }

# One that ended is made anew: the checkout its settings were mounted from may be gone.
case $(state) in
  exited | dead) docker rm "$(docker inspect "$name" --format '{{.Id}}' 2> /dev/null)" > /dev/null 2>&1 ;;
  created) docker start "$name" > /dev/null 2>&1 ;;
esac
# Where another start makes it at the same time, the name is taken and that one is waited for.
if [ "$(state)" = absent ]; then
  docker image inspect "$image" > /dev/null 2>&1 || docker pull -q "$image" > /dev/null || stop "$image cannot be pulled"
  secret=$(od -An -N 24 -tx1 /dev/urandom | tr -d ' \n')
  if made=$(SEARXNG_SECRET=$secret docker create --pull never --name "$name" --label agconflo.service=search \
    --user 977:977 --read-only --cap-drop ALL --security-opt no-new-privileges \
    --tmpfs /tmp --tmpfs /etc/searxng:uid=977,gid=977 --tmpfs /var/cache/searxng:uid=977,gid=977 \
    --mount "type=bind,src=$here/settings.yml,dst=/etc/searxng/settings.yml,readonly" -e SEARXNG_SECRET \
    -p "$gateway:$port:8080" "$image" 2>&1); then
    why=$(docker start "$made" 2>&1) || { docker rm -f "$made" > /dev/null 2>&1; stop "the search could not be started: $why"; }
  else
    case $made in *'is already in use'*) ;; *) stop "the search could not be made: $made" ;; esac
  fi
fi

seconds=0
until docker exec "$name" wget -q -O - http://127.0.0.1:8080/healthz 2> /dev/null | grep -q OK; do
  now=$(state)
  case $now in
    created | running) [ "$seconds" -lt 60 ] || stop "$name has not answered for 60 s: $(docker logs --tail 5 "$name" 2>&1)" ;;
    absent) [ "$seconds" -lt 5 ] || stop "$name was made by another start and is gone" ;;
    *) stop "$name does not run ($now): $(docker logs --tail 5 "$name" 2>&1)" ;;
  esac
  seconds=$((seconds + 1))
  sleep 1
done
address=$(docker port "$name" 8080 | head -n 1)
[ -n "$address" ] || stop "$name publishes no port; remove it with docker rm -f $name and start again"
echo "http://$address"
