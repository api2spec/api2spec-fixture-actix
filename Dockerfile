FROM rust:1.85-slim

WORKDIR /app

# Install build dependencies
RUN apt-get update && apt-get install -y pkg-config libssl-dev && rm -rf /var/lib/apt/lists/*

# Create a dummy project to cache dependencies
RUN cargo new --bin temp
WORKDIR /app/temp
COPY Cargo.toml Cargo.lock ./
RUN cargo build --release && rm -rf src

# Copy actual source
WORKDIR /app
COPY . .

# Build
RUN cargo build --release

EXPOSE 3000
CMD ["./target/release/api2spec-fixture-actix"]
