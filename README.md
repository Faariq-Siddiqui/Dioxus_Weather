# 🌤️ Weather Dashboard

A fast, modern weather application built with **Rust**, **Dioxus**, and the **OpenWeather API**. Get real-time weather data with automatic periodic updates and persistent city selection.

## Features

✨ **Real-time Weather Data**
- Fetch current weather conditions from OpenWeather API
- Display temperature, humidity, wind speed, and more
- Automatic refresh every 5 seconds

💾 **Persistent City Selection**
- Saves your last selected city to local JSON storage
- App remembers your city across restarts
- No database required

🔍 **Smart City Search**
- Type city names and press Enter or click Search
- Autocomplete hints for available cities
- Error handling with helpful messages

⚡ **Built with Rust**
- Blazing-fast desktop application
- Memory-safe and concurrent
- Cross-platform support (Windows, macOS, Linux)

## Tech Stack

- **Frontend**: [Dioxus](https://dioxuslabs.com/) - Rust UI framework with reactive signals
- **HTTP Client**: [reqwest](https://github.com/seanmonstar/reqwest) - Async HTTP requests
- **Weather API**: [OpenWeather Current Weather API](https://openweathermap.org/current)
- **Async Runtime**: [Tokio](https://tokio.rs/) - Async task management
- **Serialization**: [serde_json](https://github.com/serde-rs/json) - JSON parsing
- **Logging**: [dioxus_logger](https://github.com/DioxusLabs/dioxus/tree/main/packages/logger)

## Project Structure

```
src/
├── main.rs              # App entry point with logging setup
├── app.rs               # Main App component with weather state management
├── lib.rs               # Library exports
├── persistence.rs       # Save/load city state to JSON
├── components.rs        # UI components (MetricCard, etc.)
├── styles.rs            # CSS styling
├── models.rs            # Data structures (WeatherSample, Metric)
├── openweather.rs       # OpenWeather API client
└── settings.rs          # City index and search functionality
```

## Getting Started

### Prerequisites

- Rust 1.70+ ([Install here](https://rustup.rs/))
- OpenWeather API key ([Get free key](https://openweathermap.org/api))

### Installation

1. **Clone the repo**
   ```bash
   git clone https://github.com/Faariq-Siddiqui/Dioxus_Weather.git
   cd Dioxus_Weather
   ```

2. **Set up environment variables**
   ```bash
   cp .env.example .env
   ```
   Edit `.env` and add your OpenWeather API key:
   ```env
   OPENWEATHER_API_KEY=your_api_key_here
   ```

3. **Run the app**
   ```bash
   cargo run
   ```

## Usage

1. **Launch the app** - Starts with Hyderabad (or your last selected city)
2. **Search for a city** - Type a city name and press Enter or click Search
3. **View weather** - Displays current conditions with 5-second auto-refresh countdown
4. **Auto-save** - Your selection is saved locally in `state.json`
5. **Retry on error** - Click the retry button if fetch fails

## How It Works

### State Management
- Uses **Dioxus signals** for reactive state updates
- Combines latitude/longitude into single signal to prevent duplicate effect runs
- Version counter pattern prevents race conditions in async tasks

### Persistence Layer
- `persistence.rs` handles save/load to `state.json`
- Stores city name, latitude, and longitude
- Loads on startup; uses Hyderabad as fallback

### Weather Fetching
- Initial fetch on location change
- Periodic fetch every 5 seconds using async task loop
- Version counter ensures old tasks cancel when location changes
- Multiple version checks to prevent stale data from updating state

### Async Architecture
- Spawns background task for each location change
- Each task has unique version number
- Old versions check counter and exit gracefully
- Non-blocking periodic updates with sleep between fetches

## Development

### Run tests
```bash
cargo test
```

### Build release
```bash
cargo build --release
```

### Check logs
Enable debug logging:
```bash
RUST_LOG=weather_dashboard=debug cargo run
```

## API Documentation

### OpenWeatherClient
```rust
let client = OpenWeatherClient::new(api_key);
let weather = client.fetch_current_weather(lat, lon).await?;
```

Returns `WeatherSample` with:
- `location` - Name, latitude, longitude
- `observed_at` - Timestamp
- `metrics` - Temperature, humidity, wind speed, etc.

## Configuration

- **Polling Interval**: 5 seconds (hardcoded in `app.rs` line 262)
- **Default City**: Hyderabad (line 36 in `app.rs`)
- **State File**: `state.json` (project root)

## Troubleshooting

**"API key not configured"**
- Verify `.env` file exists and has valid `OPENWEATHER_API_KEY`
- Run `dotenvy::dotenv().ok()` loads it on startup

**"City not found"**
- Check spelling and capitalization
- See hint list for available preset cities

**Multiple periodic fetches**
- Check logs: `RUST_LOG=weather_dashboard=info cargo run`
- Version counter should prevent old tasks from updating state

## License

MIT

## Author

Faariq Siddiqui (thehellswrongwithtaj@gmail.com)

---

Built as a learning project for Rust async programming, Dioxus UI framework, and desktop application development.
