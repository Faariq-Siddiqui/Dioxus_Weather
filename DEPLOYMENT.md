# Weather Dashboard - Deployment Guide

## Overview

The Weather Dashboard is a Rust-based web application built with:
- **Frontend:** Dioxus 0.7 (WASM for web, Desktop for local testing)
- **Data Source:** OpenWeather API
- **Styling:** Tailwind CSS + Custom CSS

## Features Implemented

✅ User-configurable location search (6 preset cities)
✅ Auto-refresh every 10 minutes (respects free tier rate limits)
✅ Enhanced error states with retry button
✅ Responsive mobile/desktop layout
✅ Professional UI with animations and gradients
✅ Real-time weather metrics (Temperature, Humidity, Rainfall)
✅ Loading spinner with smooth transitions

## Prerequisites

- Rust (1.70+) with `wasm32-unknown-unknown` target
- OpenWeather API key (free tier)
- (Optional) Dioxus CLI for development: `cargo install dioxus-cli`

## Quick Start - Desktop Version

For local testing with desktop renderer:

```bash
# Set environment
cp .env.example .env
# Edit .env with your OpenWeather API key

# Ensure settings.json is present
# (it's included by default, or copy settings.json.example)

# Run desktop app
cargo run
```

The app will open in a native window with full functionality.

**Settings file:** Looks for `settings.json` in the working directory. If not found, the app will error. Always ensure `settings.json` exists!

## Deployment - Web Version (WASM)

### Option 1: Using Dioxus CLI (Recommended)

```bash
# Install Dioxus CLI
cargo install dioxus-cli

# Set API key in .env
export OPENWEATHER_API_KEY="your_api_key_here"

# Run dev server (auto-compiles to WASM)
dx serve

# Build for production
dx build --release
# Output: dist/ folder
```

**Important:** Ensure `settings.json` is in the same directory when running or deploying. The app will look for it at runtime.

### Option 2: Manual WASM Build

```bash
# Add WASM target if needed
rustup target add wasm32-unknown-unknown

# Build WASM (release optimized)
cargo build --release --target wasm32-unknown-unknown

# Serve dist/ with any static web server
# (Python, Node, etc.)
python3 -m http.server --directory dist 8080
```

### Option 3: Docker Deployment

```dockerfile
FROM rust:latest as builder
WORKDIR /app
RUN rustup target add wasm32-unknown-unknown
RUN cargo install dioxus-cli

COPY . .
ENV OPENWEATHER_API_KEY=${OPENWEATHER_API_KEY}
RUN dx build --release

FROM nginx:alpine
COPY --from=builder /app/dist /usr/share/nginx/html
EXPOSE 80
CMD ["nginx", "-g", "daemon off;"]
```

## Environment Configuration

Create `.env` file with:

```env
OPENWEATHER_API_KEY=your_api_key_here
SERVER_PORT=8080
SERVER_HOST=127.0.0.1
POLLING_INTERVAL_SECS=600
RUST_LOG=weather_dashboard=debug
```

## Configuring Cities (settings.json)

### Current Cities

The app loads cities from `settings.json`. By default:
- New York (aliases: nyc)
- London
- Tokyo
- Paris
- Sydney
- Los Angeles (aliases: la)

### Adding or Modifying Cities

Edit `settings.json` to add, remove, or modify cities:

```json
{
  "cities": [
    {
      "name": "City Name",
      "aliases": ["shortname", "abbreviation"],
      "latitude": 40.7128,
      "longitude": -74.0060
    },
    {
      "name": "Another City",
      "aliases": [],
      "latitude": 51.5074,
      "longitude": -0.1278
    }
  ]
}
```

**Fields:**
- `name`: Display name (e.g., "New York")
- `aliases`: Array of alternative search names (case-insensitive)
- `latitude`: Geographic latitude (-90 to 90)
- `longitude`: Geographic longitude (-180 to 180)

### Example: Add Berlin

```json
{
  "name": "Berlin",
  "aliases": ["bln"],
  "latitude": 52.5200,
  "longitude": 13.4050
}
```

Now users can search: "Berlin", "bln", "BERLIN", etc.

### Reloading Settings

Changes to `settings.json` take effect:
1. **Desktop app:** Restart the application
2. **Web app:** Refresh the browser (F5)
3. **CLI:** Re-run `cargo run`

No code changes needed!

## Browser Support

- Chrome/Chromium 90+
- Firefox 88+
- Safari 14+
- Edge 90+

Requires WebAssembly (WASM) support.

## API Limits

OpenWeather free tier: **60 calls/minute**

Our polling: **6 calls/hour** (10-minute interval)
✅ Well within free tier limits

## Performance

- **Bundle Size:** ~2-3 MB (WASM + assets, gzipped)
- **Initial Load:** ~1-2 seconds on typical connection
- **Data Refresh:** Automatic every 10 minutes
- **Memory:** ~50-100 MB runtime (browser)

## Production Deployment Checklist

Before deploying to production:

- [ ] `settings.json` is included in deployment package
- [ ] `.env` (or production secrets) is configured
- [ ] `index.html` is served for web version
- [ ] WASM files are in correct directory
- [ ] Static assets are gzip-compressed (optional, improves load time)
- [ ] HTTPS is enabled (recommended)
- [ ] CORS headers configured if API accessed from different domain

### Distributing settings.json

**Desktop apps:**
- Include `settings.json` in the same directory as the executable
- Or ensure it's in the working directory when running

**Web apps:**
- Include `settings.json` in the `dist/` folder (served as static asset)
- Or include in project root and ensure it's copied to deployment

**Docker:**
- Copy `settings.json` into the container
- Example: `COPY settings.json /usr/share/nginx/html/settings.json`

### Customizing for Your Deployment

1. Edit `settings.json` with your desired cities
2. Rename `settings.json.example` if you want a template for users
3. Commit `settings.json` to version control (it's safe - no secrets)
4. Users can still override by editing their local copy

---

## Troubleshooting

### "Failed to read settings.json"
- Ensure `settings.json` exists in the working directory
- Check file is valid JSON (use jsonlint.com to validate)
- Verify file permissions are readable

### "API key not configured"
- Ensure `.env` file exists with `OPENWEATHER_API_KEY`
- Verify key is active in OpenWeather dashboard

### "City not found"
- Only 6 preset cities supported in v0.2
- Search is case-insensitive (try "london", "LONDON", etc.)

### WASM build fails
- Ensure `wasm32-unknown-unknown` target is installed:
  ```bash
  rustup target add wasm32-unknown-unknown
  ```

### Blank screen after deploy
- Check browser console for errors (F12)
- Verify `index.html` is being served
- Check that WASM file loads correctly in network tab

## Next Steps for Production

1. **Add more cities:** Update location map in `src/main.rs`
2. **Implement geolocation:** Auto-detect user's location
3. **Add historical data:** Store weather history in browser storage
4. **Implement alerts:** Notify on weather changes
5. **PWA support:** Make installable as app
6. **Backend API:** Replace with proper backend for caching/analytics

## Testing

### Unit Tests
```bash
cargo test
```

### Build Tests
```bash
# Test desktop build
cargo build

# Test WASM build
cargo build --release --target wasm32-unknown-unknown
```

### Integration Test
```bash
cargo run --example test_fetch
```

## License

MIT License - See LICENSE file for details

## Support

For issues or feature requests, please open an issue on the repository.
