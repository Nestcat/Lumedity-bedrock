# Lumedity Bedrock Architecture

## Project
Independent Rust-based Bedrock client.

## Initial Platform
Android ARM64.

## Graphics
wgpu.

## Architecture Modules

- app-core: application lifecycle
- diagnostics: structured logging
- renderer: graphics rendering
- world: world management
- chunk: chunk processing
- blocks: block registry
- entities: entity management
- physics: movement and collision
- protocol: Bedrock protocol compatibility
- networking: network transport
- resources: resource management
- audio: audio system
- ui: user interface
- platform: Android integration

## Development Principles

1. Modular architecture.
2. Performance measured through benchmarks.
3. Compatibility tested incrementally.
4. No proprietary game assets bundled.
5. Platform-specific code isolated from core logic.
