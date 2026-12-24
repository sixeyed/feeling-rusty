# Feeling Rusty? in a container: the app plus everything a learner's checks need
# (cargo, clippy, rustfmt, git, Miri, cargo-deny) and the Claude Code CLI for the tutor.
#
#   docker build -t feeling-rusty .
#   docker run -p 7878:7878 -v rusty-data:/data -e CLAUDE_CODE_OAUTH_TOKEN=... feeling-rusty
#
# The tutor needs CLAUDE_CODE_OAUTH_TOKEN (from `claude setup-token`); without it
# everything else works and the tutor panel says the tutor is switched off.

ARG RUST_VERSION=1.100
ARG DEBIAN=trixie

FROM rust:${RUST_VERSION}-slim-${DEBIAN} AS build
WORKDIR /src
COPY Cargo.toml Cargo.lock miri-toolchain cargo-deny-release ./
COPY crates crates
COPY web/dist web/dist
COPY content content
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/src/target \
    cargo build --release --locked && cp target/release/rusty /usr/local/bin/rusty

FROM rust:${RUST_VERSION}-slim-${DEBIAN}

RUN apt-get update \
 && apt-get install -y --no-install-recommends git ca-certificates curl \
 && rm -rf /var/lib/apt/lists/* \
 && rustup component add clippy rustfmt \
 && useradd --create-home --uid 10001 --shell /bin/bash rusty \
 && mkdir -p /data && chown rusty:rusty /data

# The nightly the miri check runs Miri with, pinned in miri-toolchain (its first line that isn't
# a comment), beside the stable toolchain, and Miri's own copy of the standard library, built
# now into a fixed place any user can read. With MIRI_SYSROOT set, cargo-miri uses that copy as
# it is and never tries to build one, so a check needs no network, no home directory and no
# cache. (Left to find its own, it looks in ~/.cache/miri and rebuilds whenever the hash of the
# library source's file times changes, and an image layer keeps those times only to the second,
# so a copy built in a layer would always look stale at run time, and the runtime user can't
# rebuild it.) The library source is only needed for that build, so it goes again, and so do
# the crates the build downloaded.
ENV MIRI_SYSROOT=/usr/local/lib/miri-sysroot
COPY miri-toolchain /tmp/miri-toolchain
RUN toolchain=$(grep -m1 -v -E '^[[:space:]]*(#|$)' /tmp/miri-toolchain | tr -d '[:space:]') \
 && rustup toolchain install "$toolchain" --profile minimal --component miri,rust-src \
 && CARGO_HOME=/tmp/miri-cargo cargo "+$toolchain" miri setup \
 && rustup component remove --toolchain "$toolchain" rust-src \
 && chmod -R a+rX "$MIRI_SYSROOT" \
 && rm -rf /tmp/miri-cargo /tmp/miri-toolchain

# cargo-deny for the deny check: the release pinned in cargo-deny-release, its prebuilt static
# binary for this machine's architecture, checked against the SHA-256 pinned there.
COPY cargo-deny-release scripts/install-cargo-deny.sh /tmp/cargo-deny/
RUN /tmp/cargo-deny/install-cargo-deny.sh /usr/local/bin /tmp/cargo-deny/cargo-deny-release \
 && rm -rf /tmp/cargo-deny

# A git identity for the learner's own commits, rebases and merges in a workspace, which git
# refuses without one. It's system-wide, so a learner's own `git config --global` wins. The
# engine's git ignores it: it runs git with GIT_CONFIG_NOSYSTEM=1 and its own fixed names, so
# the starter commit and a replayed history are the same here as anywhere.
RUN git config --system user.name "Rusty learner" \
 && git config --system user.email "learner@localhost"

USER rusty
WORKDIR /home/rusty
# The toolchain stays where the base image put it (read-only to this user);
# downloaded crates go in a cargo home the user owns.
ENV CARGO_HOME=/home/rusty/.cargo \
    PATH=/home/rusty/.local/bin:/home/rusty/.cargo/bin:/usr/local/cargo/bin:$PATH \
    DISABLE_AUTOUPDATER=1

# Declared here, not at the top of the stage: every RUN after an ARG is rebuilt when it changes,
# so a new Claude Code version doesn't rebuild the layers above.
ARG CLAUDE_CODE_VERSION=2.1.333
RUN curl -fsSL https://claude.ai/install.sh | bash -s ${CLAUDE_CODE_VERSION} \
 && claude --version

# Download the crates the challenges use, so the first check of a Level 7 or
# later challenge doesn't wait on serde, proptest and tokio. A solution can
# change Cargo.toml (the learner adds a crate the starter doesn't have, or
# splits the crate into a workspace with members of its own), so fetch for the
# starter, then again with the solution overlaid on it. cargo fetch takes the
# dependencies of every workspace member, optional ones included, whichever
# features are on. It runs in the starter's folder, as a check does, because cargo
# reads .cargo/config.toml from the folder it runs in, not the manifest's: PR #190's
# starter takes one crate from a registry its config replaces with a vendored copy.
COPY --chown=rusty:rusty content/ /tmp/content/
RUN for d in /tmp/content/*/*/; do \
      [ -f "$d/starter/Cargo.toml" ] || continue; \
      (cd "$d/starter" && cargo fetch --quiet) || exit 1; \
      if [ -f "$d/solution/Cargo.toml" ]; then \
        cp -R "$d/solution/." "$d/starter/" \
         && (cd "$d/starter" && cargo fetch --quiet) || exit 1; \
      fi; \
    done \
 && rm -rf /tmp/content

# Also fetch two crates no solution uses but a learner is likely to add: chrono
# with its default features, from rustc's `cargo add chrono` help in Rota, and
# lazy_static, from its help in Rota's stretch 3. With them here, a container
# started with CARGO_NET_OFFLINE=true still builds after either slip. Cargo
# still asks the crates.io index once per challenge by default, because the
# challenges carry no Cargo.lock.
RUN mkdir -p /tmp/extra/src \
 && touch /tmp/extra/src/lib.rs \
 && printf '[package]\nname = "extra"\nversion = "0.1.0"\nedition = "2021"\n\n[dependencies]\nchrono = "0.4"\nlazy_static = "1"\n' > /tmp/extra/Cargo.toml \
 && cargo fetch --quiet --manifest-path /tmp/extra/Cargo.toml \
 && rm -rf /tmp/extra

COPY --from=build /usr/local/bin/rusty /usr/local/bin/rusty

ENV RUSTY_HOME=/data/workspaces \
    RUSTY_DATA=/data/app \
    RUSTY_HOST=0.0.0.0
VOLUME /data
EXPOSE 7878
ENTRYPOINT ["rusty"]
CMD ["serve", "--no-open"]
