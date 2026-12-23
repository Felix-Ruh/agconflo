#!/bin/sh
# Refuse to publish a commit that is unsigned or under an address not chosen here: --push REMOTE, the refs on standard input
# as git hands them to pre-push; or --selftest. Exit status: 0 none refused; 1 refused, each named; 2 nothing could be tried.
# @Commits held to a signature and a chosen address before they are published,TRACE_PUBLISHED_COMMITS,trace,[],[DEC_PUBLISHED_COMMITS_CHECKED]

set -u

LC_ALL=C
export LC_ALL

# The commits a push would publish: those of the pushed refs that no branch known of a remote holds.
to_publish() {
    set --
    while read -r _ pushed _ _; do
        case $pushed in *[!0]*) set -- "$@" "$pushed" ;; esac
    done
    [ $# -eq 0 ] || git rev-list "$@" --not --remotes
}

# The addresses a commit may carry: the one this repository's own configuration sets, and those main has already.
chosen_addresses() {
    {
        git config --local --get user.email
        git log --format='%ae%n%ce' "refs/remotes/$1/main" 2> /dev/null
    } | sort -u | grep .
}

# Name each refused commit and why on standard error, never the address; fail when there is one.
check() {
    commits=$(to_publish) || { echo "published-commits: git cannot tell which commits would be published" >&2; return 1; }
    [ -n "$commits" ] || return 0
    chosen=$(chosen_addresses "$1")
    found=0
    for commit in $commits; do
        short=$(git rev-parse --short "$commit")
        if ! git cat-file commit "$commit" | sed '/^$/q' | grep -qE '^gpgsig(-sha256)? '; then
            echo "published-commits: $short is not signed" >&2
            found=1
        fi
        for role in 'author %ae' 'committer %ce'; do
            address=$(git show -s --format="${role#* }" "$commit")
            printf '%s\n' "$chosen" | grep -qxF -- "$address" && [ -n "$address" ] && continue
            echo "published-commits: $short has an address as its ${role% *} that neither this repository's own configuration sets nor main has" >&2
            found=1
        done
    done
    [ "$found" -eq 0 ] && return 0
    echo "published-commits: nothing was pushed. RULE_CLONE_GIVEN_THE_IDENTITY says what a clone is given; commits made before that" >&2
    echo "published-commits: are to be written anew. Where they are meant to be published as they are: git push --no-verify" >&2
    return 1
}

# --- self-test ---------------------------------------------------------------

# git with the settings of a clone made well: NAME=VALUE pairs before it decide what is otherwise.
as() { git -c core.hooksPath=/dev/null -c commit.gpgsign="${sign:-true}" "$@"; }

# made BRANCH: a new branch off main with one commit, by `as`, whatever its environment says.
made() {
    git checkout -q -b "$1" main && echo "$1" > "$1.txt" && git add "$1.txt" && as commit -q -m "$1"
}

# pushed NAME VERDICT WORDS ARG...: git push ARG... lands or is refused with WORDS, the remote's branches telling which.
pushed() {
    name=$1 verdict=$2 words=$3
    shift 3
    before=$(git -C "$scratch/remote" for-each-ref)
    git push -q origin "$@" > "$scratch/said" 2>&1
    code=$?
    after=$(git -C "$scratch/remote" for-each-ref)
    if [ "$verdict" = lands ] && { [ "$code" -ne 0 ] || [ "$before" = "$after" ]; }; then
        why="it did not land: $(cat "$scratch/said")"
    elif [ "$verdict" = refused ] && { [ "$code" -eq 0 ] || [ "$before" != "$after" ]; }; then
        why="something was published"
    elif ! grep -qF -- "$words" "$scratch/said" && [ -n "$words" ]; then
        why="it does not say '$words': $(cat "$scratch/said")"
    elif grep -q 'example.invalid' "$scratch/said"; then
        why="it names an address"
    else
        echo "published-commits selftest ok   : $name"
        return 0
    fi
    echo "published-commits selftest FAILS: $name - $why"
    failures=1
}

selftest() {
    # Run by the commit hook, so possibly handed the repository being committed to and the commit's author.
    # shellcheck disable=SC2046
    unset $(git rev-parse --local-env-vars) $(env | sed -n 's/^\(GIT_AUTHOR_[A-Z]*\)=.*/\1/p; s/^\(GIT_COMMITTER_[A-Z]*\)=.*/\1/p')
    root=$(CDPATH='' cd -- "$(dirname -- "$0")/.." && pwd)
    scratch=$(mktemp -d) || exit 2
    trap 'rm -rf "$scratch"' EXIT
    failures=0
    printf '[user]\n\tname = elsewhere\n\temail = elsewhere@example.invalid\n' > "$scratch/machine"
    GIT_CONFIG_GLOBAL=$scratch/machine GIT_CONFIG_NOSYSTEM=1
    export GIT_CONFIG_GLOBAL GIT_CONFIG_NOSYSTEM
    # A stand-in for gpg, whose signature nothing verifies: the check asks whether there is one.
    cat > "$scratch/gpg" <<'GPG'
#!/bin/sh
cat > /dev/null
printf '[GNUPG:] BEGIN_SIGNING\n[GNUPG:] SIG_CREATED \n' >&2
printf '%s\n' '-----BEGIN PGP SIGNATURE-----' '' 'c3RhbmQtaW4=' '-----END PGP SIGNATURE-----'
GPG
    chmod +x "$scratch/gpg" &&
        git init -q --bare -b main "$scratch/remote" && git init -q -b main "$scratch/repo" && cd "$scratch/repo" &&
        git remote add origin "$scratch/remote" && git config core.hooksPath "$root/.githooks" &&
        git config gpg.program "$scratch/gpg" && git config user.signingkey stand-in &&
        git config user.name own && git config user.email own@example.invalid || exit 2
    unsigned='is not signed'
    author='as its author that neither'
    committer='as its committer that neither'

    echo base > base.txt && git add base.txt && as commit -q -m base || exit 2
    pushed "a first push to an empty remote" lands '' main

    made well && pushed "signed and under the address set here" lands '' well
    sign=false made bare
    pushed "unsigned" refused "$unsigned" bare
    pushed "unsigned, a good branch beside it" refused "$unsigned" bare well:other
    pushed "unsigned, meant so" lands '' --no-verify bare
    git checkout -q -b taken main && echo t > t.txt && git add t.txt && as commit -q -m t && as merge -q -m taken bare
    pushed "a branch taking in what the remote has already" lands '' taken
    sign=false made early
    echo later > later.txt && git add later.txt && as commit -q -m later
    pushed "an unsigned commit under a signed one" refused "$unsigned" early

    git checkout -q -b merged main && echo m > m.txt && git add m.txt && as commit -q -m m
    sign=false as merge -q -m merged well
    pushed "an unsigned merge, which no commit hook sees" refused "$unsigned" merged

    git checkout -q -b by-another main
    echo a > a.txt && git add a.txt && as commit -q -m a --author='other <other@example.invalid>'
    pushed "another author's address" refused "$author" by-another

    git config --unset user.email
    made machine
    pushed "the machine's address, none being set here" refused "$committer" machine
    git config --file "$scratch/machine" user.email own@example.invalid
    made known
    pushed "the machine's address, main having it" lands '' known
    pushed "a branch taken away" lands '' --delete known
    exit "$failures"
}

case "${1:-}" in
    --push) check "${2:-origin}" ;;
    --selftest) selftest ;;
    *)
        echo "published-commits: --push REMOTE or --selftest, not '${1:-}'" >&2
        exit 2
        ;;
esac
