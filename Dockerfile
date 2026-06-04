FROM rust:latest

WORKDIR /app

COPY . .

RUN cargo build --release --bin dodo-invoice-service

CMD ["./target/release/dodo-invoice-service"]