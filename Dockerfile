FROM rust:bookworm AS chef
RUN cargo install cargo-chef --version 0.1.78 --locked
WORKDIR /app

FROM chef AS planner
COPY . .
RUN cargo chef prepare --recipe-path recipe.json

FROM chef AS build
COPY --from=planner /app/recipe.json recipe.json
RUN cargo chef cook --release --locked --recipe-path recipe.json
COPY Cargo.toml Cargo.lock ./
COPY src src
COPY migrations migrations
RUN cargo build --locked --release

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates && rm -rf /var/lib/apt/lists/* \
    && groupadd --gid 10001 otherlist && useradd --uid 10001 --gid 10001 --no-create-home otherlist \
    && mkdir /data && chown otherlist:otherlist /data
COPY --from=build /app/target/release/otherlist /usr/local/bin/otherlist
COPY assets /app/assets
COPY templates /app/templates
USER 10001:10001
ENV OTHERLIST_BIND=0.0.0.0:8080 OTHERLIST_ASSET_DIR=/app/assets OTHERLIST_TEMPLATE_DIR=/app/templates
EXPOSE 8080
ENTRYPOINT ["otherlist"]
