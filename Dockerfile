FROM debian:trixie-slim AS blood
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates clang-19 curl git libc6-dev lld-19 && rm -rf /var/lib/apt/lists/*
ENV BLOOD_VERSION=0.0.21 BLOOD_SHA256=d04da5052614a835d88a8b8f8e6a49d1a0351bdb8d20b0428f71d397247ab53c
RUN curl -fsSL "https://github.com/anomalyco/blood/releases/download/v$BLOOD_VERSION/blood-$BLOOD_VERSION-linux-x86_64.tar.gz" -o /tmp/blood.tar.gz \
    && echo "$BLOOD_SHA256  /tmp/blood.tar.gz" | sha256sum -c - \
    && mkdir -p /opt/blood && tar -xzf /tmp/blood.tar.gz -C /opt/blood && rm /tmp/blood.tar.gz
ENV PATH="/opt/blood:$PATH" BLOOD_CC=clang-19 BLOOD_CPU=x86-64-v2
WORKDIR /app

FROM blood AS build
COPY . .
RUN blood pkg fetch && mkdir -p /out && blood build body.cli.main --opt 3 -o /out/body

FROM scratch
COPY --from=build /out/body /body
