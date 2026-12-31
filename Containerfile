FROM cgr.dev/chainguard/wolfi-base AS gh
RUN apk add --no-cache gh

FROM docker.io/library/rust:latest

ARG CRAFT_ANYTHING_VERSION=0.7.0
ARG CRAFT_ANYTHING_SHA256=841e9967166df83413f03642c367716fd3f0f0175d5b3dc8617d5e79502b9df5

RUN apt-get update \
    && apt-get install -y --no-install-recommends \
        ca-certificates \
        curl \
        git \
        libegl1 \
        libegl-mesa0 \
        libgl1 \
        libgl1-mesa-dev \
        libgl1-mesa-dri \
        libglx-mesa0 \
        libwayland-dev \
        libx11-dev \
        libx11-xcb-dev \
        libxcursor-dev \
        libxi-dev \
        libxkbcommon-dev \
        libxkbcommon-x11-dev \
        libxrandr-dev \
        libxcb1-dev \
        pkg-config \
        python3 \
        xauth \
        xdotool \
        xvfb \
    && rm -rf /var/lib/apt/lists/*

COPY --from=gh /usr/bin/gh /usr/local/bin/gh

RUN rustup component add clippy rustfmt

RUN url="https://github.com/storytold/craft-anything/releases/download/v${CRAFT_ANYTHING_VERSION}/craft-anything-${CRAFT_ANYTHING_VERSION}-linux-x86_64.tar.gz" \
    && curl -fsSL -o /tmp/craft-anything.tar.gz "$url" \
    && echo "${CRAFT_ANYTHING_SHA256}  /tmp/craft-anything.tar.gz" | sha256sum -c - \
    && tar -xzf /tmp/craft-anything.tar.gz --strip-components=1 -C /usr/local \
    && rm /tmp/craft-anything.tar.gz
