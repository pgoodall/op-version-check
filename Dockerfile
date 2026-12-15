# syntax=docker/dockerfile:1

# ---- Build stage ----
FROM rust:slim-trixie AS build

WORKDIR /src

# Copy the manifests first so the dependency build is cached separately
# from source changes.
COPY Cargo.toml Cargo.lock ./
RUN mkdir src \
    && echo 'fn main() {}' > src/main.rs \
    && cargo build --release --locked \
    && rm -rf src

# Copy the real sources and build the binary.
COPY src ./src
RUN touch src/main.rs \
    && cargo build --release --locked

# ---- Runtime stage ----
# Wolfi-based distroless image with glibc and the CA certificate bundle
# (reqwest's rustls platform verifier reads the system CA store).
# Runs as the non-root "nonroot" user (UID 65532) by default.
FROM cgr.dev/chainguard/glibc-dynamic:latest

COPY --from=build /src/target/release/op-version-check /usr/local/bin/op-version-check

USER nonroot

ENTRYPOINT ["/usr/local/bin/op-version-check"]
