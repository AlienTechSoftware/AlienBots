# Reproducible public build for the Rust bot runtime.
FROM rust:1.85-bookworm AS build
WORKDIR /src
COPY Cargo.toml Cargo.lock ./
COPY src ./src
COPY tests ./tests
COPY spec ./spec
COPY data ./data
RUN cargo build --release

FROM debian:bookworm-slim
COPY --from=build /src/target/release/litebot-rs /litebot-rs
ENV BOT_DIR=/opt/data
ENTRYPOINT ["/litebot-rs", "--run"]
