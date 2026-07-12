# Rosebound

A planned 2D pixel-art action-survival game built with Rust and Bevy. Its world combines rose pink and rose quartz magic with dark graveyards, witches, gothic fantasy, and a feminine, cute, cozy atmosphere.

## Status

The previous prototype has been removed. A minimal Cargo workspace now establishes the crate boundaries while the art remains under `assets/`. Networking is deliberately deferred until the single-player game loop is established.

## Intended Architecture

The Cargo workspace contains:

- `rose-core`: platform-independent gameplay rules and simulation.
- `client`: the Bevy application, rendering, audio, UI, and platform input adapters.
- `protocol`: transport-independent wire messages and network-facing identifiers, added when needed.
- `server`: a future headless authoritative multiplayer server.

Single-player must run locally through `client` and `rose-core` without starting a server. Multiplayer should later reuse the same gameplay rules and command model rather than replacing the single-player implementation.

## Platforms

PC and Steam are the first shipping targets. The architecture and presentation should remain suitable for future native Android and iOS builds, including replaceable desktop and touch input, responsive UI, mobile lifecycle handling, and scalable performance.

See `AGENTS.md` for the complete product direction and engineering constraints.
