# Raspberry Pi 5 Modelless AI v1.0 — research prototype

Standalone Rust, no GPU, no LLM dependency. Inspired by KatGPT concepts, not the original implementation.

## Run
Install stable Rust and build-essential on 64-bit Raspberry Pi OS.
```sh
cargo test
cargo build --release
cargo run --release -- --fast --steps 1000
python3 examples/feed.py | target/release/pi5-modelless --shadow
/usr/bin/time -v target/release/pi5-modelless --fast --steps 1000
```

## Architecture
Simulation: nominal 10 Hz sensor stream, normalized signals, eight context bins, UCB1, synthetic action outcomes, bounded reward, persistent arm statistics and trajectory CSV.
Shadow: accept CSV lines on stdin (temperature Celsius, relative humidity percent, CO2 ppm, VOC device-specific nonnegative value, heart rate BPM). Each 50 valid samples produce a read-only recommendation or abstention. Invalid input resets the window. The source controls pacing; no timestamps or freshness guarantees. Do not run multiple writers in the same directory.
Prediction: bounded rolling window and one-sample linear extrapolation.
Memory: nearest-neighbor retrieval in three hand-crafted normalized features; not a learned latent encoder.
Teacher: uncertain observations go to teacher_queue.csv for offline review; no network calls. A human may add independently validated rows to verified_cases.csv using the five sensor columns followed by action index (0 cooling, 1 ventilation, 2 dehumidify, 3 maintain) and observed reward in [0.75,1]. No header. At most 4096 rows are loaded. The program checks format, not the provenance of the claimed verification.
Shadow mode does not update reward estimates or execute actions. Existing memory.csv can contain simulated learning, not validated real-world experience.
CSV data files are ignored by git. Treat physiological data as sensitive and restrict local file permissions.

## Limits
No physical sensor driver, Jev API, SQLite, calibrated uncertainty, automatic corpus evolution or hardware controller. The utility margin is not probability. The illustrative abstention envelope is not a safety certification. No clinical inference. See docs/VALIDATION.md. Compilation and Pi measurements are not yet independently confirmed.
