FROM rust:alpine AS builder

WORKDIR /usr/src/app
RUN apk add --no-cache musl-dev

# Copy Cargo.toml and Cargo.lock first for caching
COPY Cargo.toml ./

# Dummy run to cache dependencies
RUN mkdir src
RUN echo "fn main() {}" > src/main.rs
# Build dependencies
RUN cargo build --release
RUN rm -rf src

# Now copy the actual source code
COPY src/ src/
COPY .sqlx/ .sqlx/

# Update timestamp to force rebuild
RUN touch src/main.rs

ENV SQLX_OFFLINE=true
RUN cargo build --release

# Final minimal image
FROM alpine:3.18
WORKDIR /app
COPY --from=builder /usr/src/app/target/release/backend /app/backend
EXPOSE 8080
CMD ["./backend"]
