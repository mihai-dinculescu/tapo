# ---- Stage 1: Chef ----
FROM rust:1.100-trixie@sha256:df62ac7989cb1de3fe91497ed50fdb5148534baafcb75bdabef0a5f7b965f7a2 AS chef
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
FROM gcr.io/distroless/cc-debian13:latest@sha256:d3060f1f46d2e4b2e11b5dfc1244df4402ec9f3e3cc2ecca5eae6bd1ee76890a AS runtime
LABEL io.modelcontextprotocol.server.name="io.github.mihai-dinculescu/tapo-mcp"
COPY --from=builder /app/target/release/tapo-mcp /usr/local/bin/tapo-mcp

# Bind to 0.0.0.0 inside container so the port is reachable from outside
ENV TAPO_MCP_HTTP_ADDR=0.0.0.0:3000
EXPOSE 3000

# The distroless `nonroot` user, by number so that Kubernetes `runAsNonRoot` can verify it
USER 65532:65532
ENTRYPOINT ["tapo-mcp"]
