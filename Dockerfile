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
COPY Cargo.toml Cargo.lock ./
COPY crates crates
COPY web/dist web/dist
COPY content content
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/src/target \
    cargo build --release --locked && cp target/release/rusty /usr/local/bin/rusty

FROM rust:${RUST_VERSION}-slim-${DEBIAN}
ARG CLAUDE_CODE_VERSION=2.1.333

RUN apt-get update \
 && apt-get install -y --no-install-recommends git ca-certificates curl \
 && rm -rf /var/lib/apt/lists/* \
 && rustup component add clippy rustfmt \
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

# Download the crates the challenges use, so the first check of a Level 7 or
# later challenge doesn't wait on serde and tokio. A solution can change
# Cargo.toml (the learner adds a crate the starter doesn't have), so fetch for
# the starter, then again with the solution overlaid on it.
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

# Challenges carry no Cargo.lock, so without this cargo asks the crates.io
# index before every first build, even with the crates already here. With it,
# cargo resolves from the crates the image holds. Set after the fetch above,
# which needs the network. Start the container with -e CARGO_NET_OFFLINE=false
# to reach crates.io.
ENV CARGO_NET_OFFLINE=true

COPY --from=build /usr/local/bin/rusty /usr/local/bin/rusty

ENV RUSTY_HOME=/data/workspaces \
    RUSTY_DATA=/data/app \
    RUSTY_HOST=0.0.0.0
VOLUME /data
EXPOSE 7878
ENTRYPOINT ["rusty"]
CMD ["serve", "--no-open"]
