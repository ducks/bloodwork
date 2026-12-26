FROM rust:1.100-slim-bookworm@sha256:47145dcd375f5f2a29b245a79009b5a341c6001cf42e9bff5f5e5ab9f4abf16a AS build
WORKDIR /src
COPY Cargo.* ./
COPY src src
RUN cargo build --locked --release
FROM debian:bookworm-slim@sha256:e67eeead736ff7bbe258ef088bff683635c561b1fcfefad0806c1df4ab49ce0e
WORKDIR /lab
COPY . .
COPY --from=build /src/target/release/bloodwork /usr/local/bin/
RUN mkdir results && chown 65534:65534 results
USER 65534:65534
ENTRYPOINT ["bloodwork"]
CMD ["--help"]
