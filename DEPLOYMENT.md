# Weather Dashboard - Deployment Guide

## Overview

The Weather Dashboard is a Rust web application built with:
- **Frontend:** Dioxus 0.7, compiled to WebAssembly and run in the browser
- **Data Source:** OpenWeather API
- **Styling:** Custom CSS embedded in the binary

It runs entirely client-side — there is no backend server. It's served
locally via the Dioxus CLI (`dx`) dev server.

## Features Implemented

✅ User-configurable location search (cities defined in `settings.json`, bundled into the build)
✅ Auto-refresh on a configurable interval (default 5 minutes, respects free tier rate limits)
✅ Enhanced error states with retry button and error-specific messages
✅ Persists the last-searched city across sessions via the browser's `localStorage`
✅ Real-time weather metrics (Temperature, Humidity, Rainfall)
✅ Loading spinner with smooth transitions

## Prerequisites

- Rust (1.70+)
- The `wasm32-unknown-unknown` target: `rustup target add wasm32-unknown-unknown`
- The Dioxus CLI: `cargo install dioxus-cli --version ^0.7 --locked`
- OpenWeather API key (free tier)

## Quick Start

```bash
# API key: fetched at runtime, not compiled in — see "API Key" below
cp config.json.example assets/config.json
# Edit assets/config.json with your OpenWeather API key

# Other settings: compiled in from .env
cp .env.example .env

# Serve locally with hot reload
dx serve --port 8080
```

Open **http://localhost:8080** in a browser.

**API key: `assets/config.json`, fetched at runtime.** A browser has no
process environment to read, so this can't be `std::env::var` the way a
desktop app would do it. It also shouldn't be compiled into the WASM/JS
bundle as a constant — that would mean editing the key requires a full
rebuild, and, being a compile-time constant, it'd be baked permanently into
every build's output. Instead, `assets/config.json` (gitignored — copy from
`config.json.example`) is bundled as a plain asset file, and the app fetches
it over HTTP on startup. Consequences:

1. It must exist *before* building — `dx build`/`dx serve` bundles whatever
   is at `assets/config.json` at build time. Editing it while `dx serve` is
   running is picked up by its file watcher without touching any Rust source.
2. **The key is still visible to anyone who inspects the served JS/WASM
   bundle, the fetched `config.json`, or network requests in browser dev
   tools** — fetching it at runtime instead of compiling it in changes
   *how* the key is delivered, not whether it's exposed. That's fine for
   local development on `localhost`, but **do not deploy this build publicly
   with a real key in it** — a public deployment needs a backend proxy that
   holds the key server-side instead. This app does not include one.

**City list:** Loaded from `settings.json`, bundled into the binary at
compile time via `include_str!` (a browser can't read an external file at
runtime). Edit `settings.json` and rebuild/restart `dx serve` to change it.

**Persisted state:** The last-searched city is saved to the browser's
`localStorage`, scoped to whatever origin serves the app (e.g.
`http://localhost:8080`).

## Configuration

**`assets/config.json`** (gitignored; copy from `config.json.example`) — the
OpenWeather API key:

```json
{
  "openweather_api_key": "your_api_key_here"
}
```

**`.env`** (gitignored; copy from `.env.example`) — everything else, compiled
in at build time via `build.rs`:

```env
POLLING_INTERVAL_SECS=300
RUST_LOG=info
```

- `POLLING_INTERVAL_SECS` — how often to refresh weather, in seconds. Defaults
  to 300 (5 minutes) if unset or invalid.
- `RUST_LOG` — one of `trace`, `debug`, `info`, `warn`, `error`. Defaults to `info`.

## Configuring Cities (settings.json)

The bundled `settings.json` ships with: New York (nyc), London, Tokyo, Paris,
Sydney, Los Angeles (la), and Hyderabad. Edit it (see `settings.json.example`
for a larger sample list — Berlin, Mumbai, Dubai, Singapore, etc.) and restart
`dx serve` / rebuild to change the list:

```json
{
  "cities": [
    {
      "name": "City Name",
      "aliases": ["shortname", "abbreviation"],
      "latitude": 40.7128,
      "longitude": -74.0060
    }
  ]
}
```

**Fields:**
- `name`: Display name (e.g., "New York")
- `aliases`: Array of alternative search names (case-insensitive, whitespace-trimmed)
- `latitude`: Geographic latitude (-90 to 90)
- `longitude`: Geographic longitude (-180 to 180)

## API Limits

OpenWeather free tier: **60 calls/minute**.

Default polling (5-minute interval) uses **12 calls/hour** per open browser
tab — well within the free tier. Lowering `POLLING_INTERVAL_SECS` increases
API usage proportionally.

## Production Build

```bash
dx build --release
```

Output goes to `target/dx/weather_dashboard/release/web/public/` (serve this
directory's contents with any static file server — e.g. `nginx`, or
`python3 -m http.server`). Remember: `assets/config.json`'s contents are part
of this output; see the warning above before deploying it anywhere other than
`localhost`.

## Testing

### Unit Tests (native, library only — the UI binary only targets wasm32)
```bash
cargo test --lib
```

### Manual API Smoke Test (native)
```bash
cargo run --example test_fetch
```

## Troubleshooting

### `dx serve` fails to build
- Confirm the `wasm32-unknown-unknown` target is installed:
  `rustup target add wasm32-unknown-unknown`
- Confirm `dx --version` reports a `0.7.x` CLI matching the `dioxus = "0.7"`
  dependency.

### Build logs "Failed to hash asset ... config.json" / app shows "config.json not found"
- `assets/config.json` is missing. Copy `config.json.example` to
  `assets/config.json` and set your OpenWeather API key, then restart
  `dx serve` (or rebuild).

### "Invalid OpenWeather API key" (in the running app)
- The key in `assets/config.json` was rejected by the API (HTTP 401). Fix it
  and restart `dx serve` (or wait for its file watcher to pick up the edit).

### "OpenWeather API rate limit exceeded"
- Too many requests in a short window (HTTP 429). Increase
  `POLLING_INTERVAL_SECS` and rebuild, or wait before retrying.

### "City not found"
- Only cities listed in `settings.json` (and their `aliases`) are searchable.
  Search is case-insensitive and trims surrounding whitespace.

### `cargo build`/`cargo check` (bare, no flags) fails
- Expected. The UI binary (`src/main.rs`/`src/app.rs`) depends on browser-only
  crates (`gloo-timers`, `gloo-storage`, `web-time`) that are scoped to the
  `wasm32-unknown-unknown` target and won't resolve on a native host target.
  Use `dx serve`/`dx build` for the app, and `cargo test --lib` for native
  library tests.

## Next Steps for Production

1. **Backend proxy for the API key**, if deploying somewhere other than
   `localhost` — required to stop the key from being publicly visible.
2. **Implement geolocation:** Auto-detect user's location
3. **Add historical data:** Store weather history in `localStorage` or IndexedDB
4. **Implement alerts:** Notify on weather changes

## License

MIT License - See LICENSE file for details

## Support

For issues or feature requests, please open an issue on the repository.
