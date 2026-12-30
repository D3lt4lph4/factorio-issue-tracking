# The back end and the GitLab simulator, one image with both programs. Built from the root of the repository.
FROM rust:1 AS build
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates pkg-config libssl-dev && rm -rf /var/lib/apt/lists/*
# Root certificates this computer adds to HTTPS (an antivirus, a proxy): see docker/ca/README.md.
COPY docker/ca/ /usr/local/share/ca-certificates/extra/
RUN update-ca-certificates
WORKDIR /build
COPY backend/ .
RUN cargo build --release -p factory-back-end -p factory-simulator

FROM debian:stable-slim
# curl: the health check of the simulator.
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates curl libssl3 && rm -rf /var/lib/apt/lists/*
# The same certificates, for a GitLab reached through what re-signs HTTPS.
COPY docker/ca/ /usr/local/share/ca-certificates/extra/
RUN update-ca-certificates
COPY --from=build /build/target/release/factory-back-end /usr/local/bin/factory-back-end
COPY --from=build /build/target/release/factory-simulator /usr/local/bin/factory-simulator
EXPOSE 8700
CMD ["factory-back-end"]
