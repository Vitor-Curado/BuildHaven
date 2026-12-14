# ---------- Planner stage ----------
FROM rust:latest AS planner
WORKDIR /app

RUN cargo install cargo-chef

COPY . .
RUN cargo chef prepare --recipe-path recipe.json

# ---------- Builder stage ----------
FROM rust:latest AS builder
WORKDIR /app

ENV SQLX_OFFLINE=true
ENV CARGO_BUILD_JOBS=1

RUN cargo install cargo-chef

COPY --from=planner /app/recipe.json recipe.json
RUN cargo chef cook --release --recipe-path recipe.json

COPY . .
RUN cargo run --release --bin assets
RUN cargo build --release
# RUN ./scripts/build-release.sh

# ---------- Runtime stage ----------
FROM debian:bookworm-slim AS runtime

WORKDIR /app

# Spoon fed by GH Actions
ARG VERSION
ARG VCS_REF
ARG DESCRIPTION
ARG REPOSITORY

LABEL org.opencontainers.image.title="BuildHaven" \
    org.opencontainers.image.description="${DESCRIPTION}}" \
    org.opencontainers.image.version="${VERSION}" \
    org.opencontainers.image.revision="${VCS_REF}" \
    org.opencontainers.image.source="${REPOSITORY}}"

COPY --from=builder /app/target/release/buildhaven .
COPY --from=builder /app/static ./static

COPY templates ./templates
COPY media ./media
COPY dist ./dist
COPY docs ./docs

RUN useradd -m nonroot
USER nonroot:nonroot

EXPOSE 3000

CMD ["./buildhaven"]
