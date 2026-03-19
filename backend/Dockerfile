FROM rust:1.91


WORKDIR /app
COPY . .

RUN apt-get install curl
RUN apt-get update
RUN rustup component add rustfmt
RUN cargo install cargo-tarpaulin

WORKDIR /app

RUN cargo build --release

ENV APP_ENVIRONMENT local_prod

EXPOSE 8000

ENTRYPOINT ["./target/release/noone"]
