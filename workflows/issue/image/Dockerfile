# The image the workflow's tool steps run in: the Rust toolchain this repository pins, with the
# two components its gate uses, git, ripgrep and cargo-nextest.
#
# A tool step runs as the caller's user, with a read-only root, no network and /tmp as its home.
# So cargo keeps its registry and its build output in a granted folder, /work/cache, which the
# driver fills once (cargo fetch) and every run reuses.
FROM rust@sha256:391b75c3f92c9be38199a8c5b93a4e05394f1b33e288aac99f327706f918a578

RUN apt-get update \
 && apt-get install -y --no-install-recommends git ripgrep ca-certificates \
 && rm -rf /var/lib/apt/lists/* \
 && rustup component add rustfmt clippy \
 && git config --system --add safe.directory '*'

COPY cargo-nextest /usr/local/bin/cargo-nextest

ENV CARGO_HOME=/work/cache/cargo \
    CARGO_TARGET_DIR=/work/cache/target \
    CARGO_NET_OFFLINE=true \
    PATH=/usr/local/cargo/bin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin
