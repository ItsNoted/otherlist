FROM rust:bookworm AS build
WORKDIR /app
COPY . .
RUN cargo build --locked --release

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates && rm -rf /var/lib/apt/lists/* \
    && groupadd --gid 10001 otherlist && useradd --uid 10001 --gid 10001 --no-create-home otherlist \
    && mkdir /data && chown otherlist:otherlist /data
COPY --from=build /app/target/release/otherlist /usr/local/bin/otherlist
USER 10001:10001
ENV OTHERLIST_BIND=0.0.0.0:8080 OTHERLIST_DATA_DIR=/data
EXPOSE 8080
VOLUME ["/data"]
ENTRYPOINT ["otherlist"]
