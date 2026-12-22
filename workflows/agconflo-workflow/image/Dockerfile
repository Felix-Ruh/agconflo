# The one image of the workflow's tools (WORKFLOW_AGCONFLO, DEC_ONE_IMAGE_FOR_THE_TOOLS): the pinned Rust toolchain
# and what the project's checks run, workflow-edit, and what commands/ reaches GitHub and the web with. Cargo keeps
# its registry and build output in the granted folder /work/cache, which prepare.sh fills and every run reuses.
FROM rust@sha256:391b75c3f92c9be38199a8c5b93a4e05394f1b33e288aac99f327706f918a578

RUN apt-get update \
 && apt-get install -y --no-install-recommends git ripgrep jq ca-certificates curl openssl procps trurl w3m \
 && rm -rf /var/lib/apt/lists/* \
 && rustup component add rustfmt clippy \
 && git config --system --add safe.directory '*'

COPY cargo-nextest /usr/local/bin/cargo-nextest
COPY --from=docker@sha256:4dda1d83098d4c558ba4699e172b396c85b8c1f93e2f7bd8ad58ab266d902b34 /usr/local/bin/docker /usr/local/bin/docker

# The tool editing files and needs, built from crates/workflow-edit (DEC_NEED_NODES_EDIT_BY_A_RUST_TOOL).
COPY workflow-edit /tmp/workflow-edit
RUN rustc --edition 2024 -C opt-level=2 -o /usr/local/bin/workflow-edit /tmp/workflow-edit/main.rs \
 && rm -rf /tmp/workflow-edit

ENV CARGO_HOME=/work/cache/cargo \
    CARGO_TARGET_DIR=/work/cache/target \
    CARGO_NET_OFFLINE=true \
    PATH=/usr/local/cargo/bin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin
