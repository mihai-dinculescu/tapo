# ---- Stage 1: Chef ----
FROM rust:1.100-trixie@sha256:e84068000361bf3d4a5ba2b7647f62893528b1eb9f847d7a23b493f5ce8ea254 AS chef
RUN cargo install cargo-chef --locked
RUN cargo install cargo-auditable --locked
WORKDIR /app

# ---- Stage 2: Planner ----
FROM chef AS planner
COPY . .
RUN cargo chef prepare --recipe-path recipe.json

# ---- Stage 3: Builder ----
FROM chef AS builder
COPY --from=planner /app/recipe.json recipe.json
# Cook dependencies (cached unless Cargo.toml/Cargo.lock change)
RUN cargo chef cook --release --locked --package tapo-mcp --recipe-path recipe.json
# Copy full source and build, embedding the dependency list in the binary for vulnerability scanners
COPY . .
RUN cargo auditable build --release --locked --package tapo-mcp

# ---- Stage 4: Runtime ----
FROM gcr.io/distroless/cc-debian13:latest@sha256:e8343d4a7da8bb210df0c3ea29de38bbadbba6c773bed0cd8bde506fca3a5c44 AS runtime
LABEL io.modelcontextprotocol.server.name="io.github.mihai-dinculescu/tapo-mcp"
COPY --from=builder /app/target/release/tapo-mcp /usr/local/bin/tapo-mcp

# Bind to 0.0.0.0 inside container so the port is reachable from outside
ENV TAPO_MCP_HTTP_ADDR=0.0.0.0:3000
EXPOSE 3000

# The distroless `nonroot` user, by number so that Kubernetes `runAsNonRoot` can verify it
USER 65532:65532
ENTRYPOINT ["tapo-mcp"]
