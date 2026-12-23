# Feeling Rusty? in a container: the app plus everything a learner's checks need
# (cargo, clippy, rustfmt, git) and the Claude Code CLI for the tutor.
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
COPY Cargo.toml Cargo.lock miri-toolchain ./
COPY crates crates
COPY web/dist web/dist
COPY content content
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/src/target \
    cargo build --release --locked && cp target/release/rusty /usr/local/bin/rusty

FROM rust:${RUST_VERSION}-slim-${DEBIAN}
ARG CLAUDE_CODE_VERSION=2.1.333

# The nightly the miri check runs Miri with, pinned in miri-toolchain (its first line that isn't
# a comment). It goes beside the stable toolchain, with the standard library's source that Miri
# builds its own copy of the standard library from.
COPY --chown=10001:10001 miri-toolchain /tmp/miri-toolchain
RUN apt-get update \
 && apt-get install -y --no-install-recommends git ca-certificates curl \
 && rm -rf /var/lib/apt/lists/* \
 && rustup component add clippy rustfmt \
 && rustup toolchain install "$(grep -m1 -v -E '^[[:space:]]*(#|$)' /tmp/miri-toolchain | tr -d '[:space:]')" \
      --profile minimal --component miri,rust-src \
 && useradd --create-home --uid 10001 --shell /bin/bash rusty \
 && mkdir -p /data && chown rusty:rusty /data

USER rusty
WORKDIR /home/rusty
# The toolchain stays where the base image put it (read-only to this user);
# downloaded crates go in a cargo home the user owns.
ENV CARGO_HOME=/home/rusty/.cargo \
    PATH=/home/rusty/.local/bin:/home/rusty/.cargo/bin:/usr/local/cargo/bin:$PATH \
    DISABLE_AUTOUPDATER=1

RUN curl -fsSL https://claude.ai/install.sh | bash -s ${CLAUDE_CODE_VERSION} \
 && claude --version

# Build Miri's standard library now, as this user, into ~/.cache/miri where Miri looks for it, so
# a miri check needs no network and doesn't spend its first run building it.
RUN cargo "+$(grep -m1 -v -E '^[[:space:]]*(#|$)' /tmp/miri-toolchain | tr -d '[:space:]')" miri setup \
 && rm /tmp/miri-toolchain

# Download the crates the challenges use, so the first check of a Level 7 or
# later challenge doesn't wait on serde, proptest and tokio. A solution can
# change Cargo.toml (the learner adds a crate the starter doesn't have, or
# splits the crate into a workspace with members of its own), so fetch for the
# starter, then again with the solution overlaid on it. cargo fetch takes the
# dependencies of every workspace member, optional ones included, whichever
# features are on.
COPY --chown=rusty:rusty content/ /tmp/content/
RUN for d in /tmp/content/*/*/; do \
      [ -f "$d/starter/Cargo.toml" ] || continue; \
      cargo fetch --quiet --manifest-path "$d/starter/Cargo.toml" || exit 1; \
      if [ -f "$d/solution/Cargo.toml" ]; then \
        cp -R "$d/solution/." "$d/starter/" \
         && cargo fetch --quiet --manifest-path "$d/starter/Cargo.toml" || exit 1; \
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
