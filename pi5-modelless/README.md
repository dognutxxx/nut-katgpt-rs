# Raspberry Pi 5 Modelless AI v0.2

Standalone Rust research prototype inspired by listening, strategy scoring and trajectory learning. No external dependencies, LLM, GPU or hardware control. This is not the original KatGPT implementation.

## Run on Raspberry Pi OS (64-bit)

Install Rust stable using https://rustup.rs/ and build-essential if needed.

```bash
cargo test
cargo run --release -- --fast --steps 1000
cargo run --release -- --steps 20
```

The second run simulates a nominal 10 Hz stream and makes a decision about every five seconds. Fast mode skips sleep. Both modes use synthetic sensor readings and a synthetic action-response function, not actual sensor measurements.

## Design

State → normalized signals → eight coarse contexts → UCB1 strategy selection → simulated outcome → bounded reward → CSV trajectory and persistent arm statistics.

V0.1 heuristic scores break ties. V0.2 learns reward estimates independently for each context. The context bins and reward function are hand-designed, not a learned latent representation. VOC and heart rate are logged but do not drive selection. The UCB exploration policy is only for simulation.

## Files

- memory.csv: persistent counts and cumulative rewards (one process at a time).
- trajectory.csv: before/after values, action, reward and decision latency.
- Remove both generated CSV files to reset the experiment.

## Benchmark on Pi

```bash
cargo build --release
/usr/bin/time -v target/release/pi5-modelless --fast --steps 1000
```

Decision latency excludes ingestion, disk I/O and simulated environment updates. No Pi benchmark or compilation has been verified at publication. Unit tests are supplied. CSV storage is a dependency-free initial implementation, not the planned SQLite database.

## Safety

Simulation only. Scores, thresholds and reward values are illustrative and not safety or medical standards. Do not connect this program to actuators or use it to control an occupied enclosure. Real deployment requires independently engineered safety controls, sensor calibration, validated action models and offline evaluation.
