FROM ubuntu:22.04

ARG DEBIAN_FRONTEND=noninteractive

ENV RUSTUP_HOME=/usr/local/rustup \
    CARGO_HOME=/usr/local/cargo \
    PATH="/usr/local/cargo/bin:${PATH}"

# Herramientas de compilación y dependencias de Iced.
RUN apt-get update && apt-get install -y --no-install-recommends \
    ca-certificates \
    curl \
    git \
    build-essential \
    pkg-config \
    libwayland-dev \
    libxkbcommon-dev \
    libxkbcommon-x11-dev \
    libx11-dev \
    libxcursor-dev \
    libxrandr-dev \
    libxi-dev \
    libxinerama-dev \
    libgl1-mesa-dev \
    libegl1-mesa-dev \
    libfontconfig1-dev \
    libvulkan1 \
    mesa-vulkan-drivers \
    libgl1-mesa-dri \
    fonts-dejavu-core \
    && rm -rf /var/lib/apt/lists/*

# Rust estable y herramientas de desarrollo.
RUN curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs \
    | sh -s -- -y \
        --default-toolchain stable \
        --profile minimal \
        --component clippy \
        --component rustfmt \
        --no-modify-path

WORKDIR /workspace
