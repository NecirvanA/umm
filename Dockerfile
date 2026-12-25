# Stage 1: Build the React/TypeScript frontend
FROM oven/bun:1-slim AS frontend
WORKDIR /app
COPY package.json bun.lock tsconfig.json vite.config.ts index.html ./
RUN bun install --frozen-lockfile
COPY src ./src
RUN bun run build

# Stage 2: Build the headless Rust multiplayer server (no GTK/WebKit needed!)
FROM rust:1-slim-bookworm AS backend
WORKDIR /app
COPY src-tauri/Cargo.toml src-tauri/Cargo.lock src-tauri/build.rs ./
COPY src-tauri/src ./src
# Remove desktop default feature deps build overhead by building only umm-server
RUN cargo build --release --no-default-features --bin umm-server

# Stage 3: Tiny runtime image
FROM debian:bookworm-slim AS runtime
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates && rm -rf /var/lib/apt/lists/*
WORKDIR /app
COPY --from=backend /app/target/release/umm-server /usr/local/bin/umm-server
COPY --from=frontend /app/dist ./dist
ENV PORT=7777
ENV STATIC_DIR=/app/dist
EXPOSE 7777
CMD ["umm-server"]
