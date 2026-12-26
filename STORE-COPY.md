# Serica — store copy & wiring spec

## Product
Serica Silkworm Monitor 1.0.0 — Android APK + Linux CLI, offline.
Free: 1 batch, 7-day history. Pro US$9/month: unlimited batches, full
history, CSV export. Monthly unlock codes (SHA-256 hashes in app only;
private list in ~/workspace/your_files/Serica-Pro-codes-PRIVATE.txt —
NEVER publish/commit). Fulfilment: email buyer current + next month code
on first payment, then that month's code each renewal.
Support amexsimoes@gmail.com. No refunds — never add a refund policy.

## Parent/browser steps (generic subagent cannot do these)
1. Stripe (Singapore acct_1Un11n65hFU3rFNe): create recurring payment link
   "Serica Pro" US$9.00/month. Verify checkout shows US$9/month, no payment.
2. Payhip (SimoesCTT): create Membership "Serica Pro Membership"
   US$9/month, Published/Visible, cover docs/payhip-cover.png,
   heading/plan text: "No refunds. Unlock code emailed. Support amexsimoes@gmail.com".
   Remove default template example sections.
3. Replace STRIPE_PRO_URL_PLACEHOLDER and PAYHIP_URL_PLACEHOLDER in:
   core/src/pro.rs, app/.../MainActivity.kt (SericaRules), docs/index.html,
   README.md. Rebuild, retag v1.0.1, verify Pages + release live.
4. Own-store index card + Corn Store card (US$9/month Pro, free download
   via GitHub release).

## Short description
Serica knows what instar your silkworms are in — and judges temperature,
humidity, CO2, ammonia and leaf moisture against that stage, not one fixed
number. Health score, muscardine/flacherie risk indices, PID heater/fan/
humidifier duties, feeding plan and cocoon-yield forecast. Offline Rust
engine, Android + Linux. Free for one batch; Pro US$9/month.

## Tags
silkworm, sericulture, Bombyx mori, mulberry, cocoon, silk farming,
rearing, humidity, PID, offline, rust, android
