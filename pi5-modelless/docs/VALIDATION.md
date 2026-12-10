# Validation gates
V1.0 is a research milestone, not production approval.
- Run cargo test and cargo build --release.
- Run simulation with clean memory; compare fixed heuristic and UCB on identical held-out scenarios before claiming improvement.
- Record wall time, RSS, CPU and external power meter readings on Pi 5.
- Replay calibrated timestamped data and check gaps, invalid readings and abstentions.
- Teacher suggestions must be reviewed against independent outcomes before adding cases. Never import unverified model confidence as reward.
- Live actuator integration is intentionally absent. Independent hardware interlocks, watchdog, fail-safe, calibrated limits, device protocols and occupied-enclosure safety assessment are required first.
- Current prediction is linear extrapolation, not calibrated conformal prediction. World model is synthetic. Embeddings are hand-defined signals, not a trained encoder. No automatic Jev API integration or clinical claims.
