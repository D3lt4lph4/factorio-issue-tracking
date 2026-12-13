FROM rust:1 AS build
WORKDIR /build
COPY . .
RUN cargo build --release -p factory-api

FROM debian:stable-slim
COPY --from=build /build/target/release/factory-api /usr/local/bin/factory-api
EXPOSE 8700
CMD ["factory-api"]
