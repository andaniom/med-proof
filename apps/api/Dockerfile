FROM rust:1.96-bookworm AS build
WORKDIR /build
COPY Cargo.toml Cargo.lock ./
COPY apps/api/Cargo.toml apps/api/Cargo.toml
COPY apps/api/build.rs apps/api/build.rs
COPY apps/api/src apps/api/src
COPY migrations migrations
RUN cargo build --release --locked --jobs 4 --bin medproof-api

FROM debian:bookworm-slim
COPY --from=build /build/target/release/medproof-api /usr/local/bin/medproof-api
USER 10001:10001
ENTRYPOINT ["medproof-api"]
