# The Vexmine+ backend as a Linux container. The build stage compiles the release
# binary; the image the server runs holds only that binary, CA certificates for its
# outgoing HTTPS (Mojang, S3 storage) and curl for the health check.

FROM rust:1.97-trixie AS build
WORKDIR /src
COPY . .
# The image already has Rust 1.97. Left in place, rust-toolchain.toml would have
# rustup download it again under another name, plus rust-analyzer
RUN rm rust-toolchain.toml
# The cache mounts only speed up builds on the same machine; CI caches layers instead
RUN --mount=type=cache,target=/usr/local/cargo/registry \
	--mount=type=cache,target=/usr/local/cargo/git \
	--mount=type=cache,target=/src/target \
	cargo build --release --locked --bin plus-backend \
	&& cp target/release/plus-backend /plus-backend

FROM debian:trixie-slim
RUN apt-get update \
	&& apt-get install -y --no-install-recommends ca-certificates curl \
	&& rm -rf /var/lib/apt/lists/* \
	&& useradd --system --uid 10001 --home-dir /data backend \
	&& mkdir -p /data \
	&& chown backend /data
COPY --from=build /plus-backend /usr/local/bin/plus-backend
USER backend
WORKDIR /data
ENV SETTINGS_PATH=/data/settings.json \
	RUST_LOG=info,sqlx=warn
EXPOSE 8080
ENTRYPOINT ["plus-backend"]
CMD ["serve"]
