FROM rust:1 AS build
WORKDIR /build
RUN apt-get update && apt-get install -y --no-install-recommends pkg-config libssl-dev && rm -rf /var/lib/apt/lists/*
COPY . .
RUN cargo build --release -p factory-back-end

FROM debian:stable-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates libssl3 && rm -rf /var/lib/apt/lists/*
COPY --from=build /build/target/release/factory-back-end /usr/local/bin/factory-back-end
EXPOSE 8700
CMD ["factory-back-end"]
