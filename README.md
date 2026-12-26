# Serica — Silkworm Sericulture Monitor

![Serica](docs/cover.png)

**Serica** (from *Bombyx mori*, the silkworm of the Silk Road) is an offline
sericulture monitor with a **GUI on Android and desktop** (plus a Linux CLI),
written in Rust with a Kotlin Android shell. No account, no cloud, no internet permission — your rearing
data never leaves your phone.

## Why not just a thermometer?

A silkworm's ideal climate changes every instar. Young larvae want
27–28 °C and 85–90 % RH; fifth-instar larvae want 23.5–25 °C and 68–75 % RH.
A fixed "25 °C / 77 %" target is wrong for most of the crop. Serica knows
what stage your batch is in and judges every reading against that stage.

## What it does

- **Instar-aware targets** — Instar I–V plus spinning/mounting, with a
  day-by-day plan from brushing to harvest (`serica plan --day 1`).
- **Health score 0–100** per reading, weighted by temperature, humidity,
  CO₂, ammonia, leaf moisture and light.
- **Full psychrometrics** — dew point, wet bulb, absolute humidity,
  vapour-pressure deficit, enthalpy (Magnus/Stull, std-only Rust).
- **Disease-risk indices** — environmental conditions favouring muscardine,
  flacherie and bacterial flacherie, plus stale-air/gas risk. Guidance
  only: Serica does not diagnose disease; pebrine needs a microscope.
- **PID climate control** — anti-windup PID producing heater / fan /
  humidifier / dehumidifier duty percentages for your rearing room.
- **Feeding & bed plan** — mulberry kg/day, feeds/day and bed area scaled
  to your larva count, per instar.
- **Cocoon-yield forecast** — survival, cocoon count, fresh weight, shell
  ratio, raw-silk estimate and revenue at your price per kg.
- **Series analytics** — CSV import, means/SD, trend slopes, in-band %,
  accumulated stress degree-hours, anomaly (sensor-glitch) detection.
- **Prioritised actions** — what to fix first, in plain language.

## Android

Install the APK from the GitHub release. Pick the batch and stage, enter
temperature and humidity (CO₂/ammonia/leaf/light optional), tap
**Analyze & save reading**. History chart, per-batch records, all offline.

Free: 1 batch, 7 days of history. **Serica Pro US$9/month**: unlimited
batches, full history, CSV export. Subscribe via the in-app button or
email amexsimoes@gmail.com — your monthly unlock code arrives by email.
No refunds. Support: amexsimoes@gmail.com.

## Desktop GUI

![Serica desktop GUI](docs/gui-screenshot.png)

Download `serica-gui-linux-x86_64` from the GitHub release and run it — a native
window (egui, gold-on-dark) with stage picker, sliders for temperature/humidity/
CO₂/ammonia/leaf/light, health score, actuator duty bars, history chart and the
full report. Readings save to `~/.serica/history_<batch>.csv`. Build from source:
`cargo build --release --manifest-path gui/Cargo.toml`.

## Linux CLI

```sh
cargo build --release
./target/release/serica analyze --stage 5 --temp 24.5 --rh 72 --larvae 20000 --price 8
./target/release/serica series  --stage 4 --csv readings.csv --interval-hours 1
./target/release/serica plan    --day 18 --larvae 20000
./target/release/serica unlock  SERICA-YYYYMM-XXXXXX
```

CSV format: `temp_c,rh,co2_ppm,ammonia_ppm,leaf_moisture_pct,light_lux`
(optional columns may be empty).

## Engineering

Rust core (`core/`), std only, zero dependencies, 16 unit tests including
PID anti-windup, psychrometric known values, SHA-256 test vectors and
yield monotonicity. The same core runs in the CLI and, via JNI/NDK, in the
Android app — one engine, identical answers.

## Licence

Source-Available Licence 1.0 — individuals may use and study it; Linux
distributions and redistributors need prior written permission. See LICENSE.

© 2026 Americo Simoes (OLYSSIPO).
