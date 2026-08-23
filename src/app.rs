use crate::components::MetricCard;
use crate::styles::CSS;
use dioxus::prelude::*;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;
use std::time::Duration;
use web_time::{SystemTime, UNIX_EPOCH};
use weather_dashboard::models::WeatherSample;
use weather_dashboard::openweather::{OpenWeatherClient, WeatherError};
use weather_dashboard::persistence::{load_city, save_city, SelectedCity};
use weather_dashboard::settings::{load_settings, CityIndex};

const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Clone, Debug, serde::Deserialize)]
struct AppConfig {
    openweather_api_key: String,
}

/// `assets/config.json` (gitignored — copy from `config.json.example` and
/// fill in your key) holds the real OpenWeather API key. Referencing it via
/// `asset!()` bundles it as a separate file the browser fetches at runtime,
/// rather than a Rust compile-time constant baked into the wasm binary — so
/// the key can be swapped by editing that one file (dx serve's watcher
/// picks up the change) instead of touching source and rebuilding.
const CONFIG_ASSET: Asset = asset!("/assets/config.json");

/// reqwest requires an absolute URL — unlike the browser's own `fetch()`,
/// it won't resolve a root-relative path against the current page itself.
fn absolute_url(path: &str) -> Result<String, String> {
    let origin = web_sys::window()
        .and_then(|w| w.location().origin().ok())
        .ok_or_else(|| "Failed to determine window origin".to_string())?;
    Ok(format!("{}{}", origin, path))
}

async fn load_config() -> Result<AppConfig, String> {
    let url = absolute_url(&CONFIG_ASSET.to_string())?;
    let response = reqwest::get(&url)
        .await
        .map_err(|e| format!("Failed to fetch {}: {}", url, e))?;

    if !response.status().is_success() {
        return Err(format!(
            "{} not found (HTTP {}). Copy config.json.example to assets/config.json and set your OpenWeather API key.",
            url,
            response.status()
        ));
    }

    response
        .json::<AppConfig>()
        .await
        .map_err(|e| format!("Failed to parse {}: {}", url, e))
}

/// Default weather refresh cadence, in seconds. Overridable via
/// `POLLING_INTERVAL_SECS` (baked in at compile time, same as the API key)
/// so deployments can trade freshness for staying under the OpenWeather
/// free-tier rate limit.
const DEFAULT_POLLING_INTERVAL_SECS: u64 = 300;

/// Cross-platform async sleep. `tokio::time::sleep` doesn't work on
/// wasm32-unknown-unknown, so this uses the browser's `setTimeout` instead.
async fn sleep(duration: Duration) {
    gloo_timers::future::TimeoutFuture::new(duration.as_millis() as u32).await;
}

#[derive(Clone, Debug)]
enum WeatherData {
    Loading,
    Success(WeatherSample),
    Error(String),
}

#[component]
pub fn App() -> Element {
    let city_index = use_signal(|| match load_settings() {
        Ok(settings) => CityIndex::new(settings.cities),
        Err(e) => {
            log::error!("Failed to load settings: {}", e);
            CityIndex::new(vec![])
        }
    });

    let mut weather_state = use_signal(|| WeatherData::Loading);
    let config = use_resource(|| async move { load_config().await });

    // Reads localStorage once on mount; a plain (non-signal) call here
    // would re-read it on every re-render (e.g. every 500ms countdown tick).
    let initial_city = use_signal(|| {
        if let Ok(saved) = load_city() {
            log::info!("Loaded city from persistence: {}", saved.name);
            (saved.latitude, saved.longitude, saved.name)
        } else {
            log::info!("No saved city, using Hyderabad as default");
            (17.385_f64, 78.4867_f64, "Hyderabad".to_string())
        }
    });
    let (init_lat, init_lon, init_name) = initial_city();

    let polling_interval_secs = get_polling_interval_secs();

    let mut location = use_signal(move || (init_lat, init_lon));
    let mut location_name = use_signal(move || init_name);
    let mut input_value = use_signal(|| "".to_string());
    let mut last_refresh_time = use_signal(|| get_current_timestamp());
    let mut countdown_secs = use_signal(|| 0u64);
    // Must be a persisted hook, not a plain `let` — App() re-renders on
    // every countdown tick (every 500ms), and a plain `Arc::new(...)` here
    // would be recreated fresh each time, silently disconnecting any
    // already-spawned polling loop from future version bumps so it could
    // never be cancelled (it'd keep polling its old city forever).
    let version_counter = use_signal(|| Arc::new(AtomicU32::new(0)));

    // `None` means "no fetch has happened yet" so the very first render
    // always triggers a fetch instead of only fetching after the user
    // changes location.
    let mut prev_location: Signal<Option<(f64, f64)>> = use_signal(|| None);

    use_effect(move || {
        // `None` = config.json hasn't loaded yet; wait rather than fetching
        // weather with no key. Re-runs (and proceeds) once it resolves.
        let Some(config_result) = config() else {
            return;
        };
        let api_key = match config_result {
            Ok(cfg) => cfg.openweather_api_key,
            Err(e) => {
                weather_state.set(WeatherData::Error(e));
                return;
            }
        };

        let (current_lat, current_lon) = location();
        let changed = match prev_location() {
            None => true,
            Some((prev_lat, prev_lon)) => {
                (current_lat - prev_lat).abs() > 0.0001 || (current_lon - prev_lon).abs() > 0.0001
            }
        };

        if changed {
            log::info!("Fetching weather for ({}, {})", current_lat, current_lon);
            prev_location.set(Some((current_lat, current_lon)));
            last_refresh_time.set(get_current_timestamp());
            countdown_secs.set(polling_interval_secs);
            let counter = version_counter();
            let version = counter.fetch_add(1, Ordering::SeqCst) + 1;
            spawn_fetch_weather(
                current_lat,
                current_lon,
                weather_state,
                last_refresh_time,
                counter,
                version,
                polling_interval_secs,
                api_key,
            );
        }
    });

    use_effect(move || {
        spawn(async move {
            loop {
                sleep(Duration::from_millis(500)).await;
                let now = get_current_timestamp();
                let elapsed = now.saturating_sub(last_refresh_time());
                let remaining = polling_interval_secs.saturating_sub(elapsed);
                countdown_secs.set(remaining);
            }
        });
    });

    let mut do_search = move || {
        let city = input_value();
        log::info!("Search triggered for: {}", city);
        if !city.trim().is_empty() {
            let index = city_index();
            if let Some(found_city) = index.find(&city) {
                log::info!(
                    "City found: {} at ({}, {})",
                    found_city.name,
                    found_city.latitude,
                    found_city.longitude
                );
                location.set((found_city.latitude, found_city.longitude));
                location_name.set(found_city.name.clone());
                match save_city(&SelectedCity {
                    name: found_city.name.clone(),
                    latitude: found_city.latitude,
                    longitude: found_city.longitude,
                }) {
                    Ok(_) => log::info!("City saved to persistence"),
                    Err(e) => log::error!("Failed to save city: {}", e),
                }
            } else {
                let hints = index.get_hints();
                log::warn!("City not found: {}", city);
                weather_state.set(WeatherData::Error(format!("City not found. {}", hints)));
            }
            input_value.set("".to_string());
        }
    };

    rsx! {
        style { {CSS} }
        div { class: "container",
            header {
                h1 { "🌤️ Weather Dashboard" }
                p { "Live weather data from OpenWeather API" }
            }

            div { class: "search-section",
                div { class: "search-box",
                    input {
                        class: "search-input",
                        placeholder: "Search city (e.g., London, Tokyo, Sydney...)",
                        value: "{input_value}",
                        oninput: move |evt| input_value.set(evt.value()),
                        onkeydown: move |evt: dioxus::prelude::KeyboardEvent| {
                            if evt.key() == Key::Enter {
                                do_search();
                            }
                        },
                    }
                    button {
                        class: "search-btn",
                        onclick: move |_| do_search(),
                        "Search"
                    }
                }
                p { class: "search-hint", "Preset cities: {city_index().get_hints()}" }
            }

            main {
                match weather_state() {
                    WeatherData::Loading => rsx! {
                        div { class: "loading",
                            div { class: "spinner" }
                            "Loading weather for {location_name()}..."
                        }
                    },
                    WeatherData::Success(sample) => {
                        let timestamp = sample.observed_at.format("%Y-%m-%d %H:%M:%S UTC").to_string();
                        let mins = countdown_secs() / 60;
                        let secs = countdown_secs() % 60;
                        rsx! {
                            div { class: "weather-info",
                                h2 { "{sample.location.name}" }
                                p { class: "timestamp", "📍 Lat: {sample.location.lat:.4}, Lon: {sample.location.lon:.4}" }
                                p { class: "timestamp", "🕐 Updated: {timestamp}" }
                                div { class: "countdown",
                                    "⏱️ Next refresh in {mins:02}:{secs:02}"
                                }
                            }
                            div { class: "metrics-grid",
                                for metric in sample.metrics.iter() {
                                    MetricCard {
                                        kind: metric.kind.clone(),
                                        value: metric.value,
                                        unit: metric.unit.clone(),
                                    }
                                }
                            }
                        }
                    },
                    WeatherData::Error(err) => rsx! {
                        div { class: "error",
                            div { class: "error-icon", "⚠️" }
                            h3 { "Failed to load weather" }
                            p { "{err}" }
                            button {
                                class: "retry-btn",
                                onclick: move |_| {
                                    let Some(Ok(cfg)) = config() else {
                                        return;
                                    };
                                    let (lat, lon) = location();
                                    last_refresh_time.set(get_current_timestamp());
                                    countdown_secs.set(polling_interval_secs);
                                    let counter = version_counter();
                                    let version = counter.fetch_add(1, Ordering::SeqCst) + 1;
                                    spawn_fetch_weather(
                                        lat,
                                        lon,
                                        weather_state,
                                        last_refresh_time,
                                        counter,
                                        version,
                                        polling_interval_secs,
                                        cfg.openweather_api_key,
                                    );
                                },
                                "🔄 Retry"
                            }
                        }
                    },
                }
            }

            footer {
                p { "Weather Dashboard v{APP_VERSION} • Material Expressive • Powered by OpenWeather API" }
            }
        }
    }
}

fn spawn_fetch_weather(
    lat: f64,
    lon: f64,
    mut state: Signal<WeatherData>,
    mut last_refresh_time: Signal<u64>,
    version_counter: Arc<AtomicU32>,
    my_version: u32,
    polling_interval_secs: u64,
    api_key: String,
) {
    log::info!("spawn_fetch_weather called for ({}, {}), version {}", lat, lon, my_version);
    spawn(async move {
        log::info!("spawn_fetch_weather async task started for ({}, {}), my_version={}", lat, lon, my_version);
        if version_counter.load(Ordering::SeqCst) != my_version {
            log::warn!("Version mismatch on start (current: {}, mine: {}), canceling fetch", version_counter.load(Ordering::SeqCst), my_version);
            return;
        }

        log::info!("Calling fetch_weather for ({}, {})", lat, lon);
        match fetch_weather(lat, lon, &api_key).await {
            Ok(sample) => {
                log::info!("fetch_weather succeeded for ({}, {})", lat, lon);
                if version_counter.load(Ordering::SeqCst) == my_version {
                    state.set(WeatherData::Success(sample));
                } else {
                    log::warn!("Version changed after fetch, discarding result");
                }
            }
            Err(e) => {
                log::error!("fetch_weather failed for ({}, {}): {}", lat, lon, e);
                if version_counter.load(Ordering::SeqCst) == my_version {
                    state.set(WeatherData::Error(e));
                }
            }
        }

        loop {
            if version_counter.load(Ordering::SeqCst) != my_version {
                log::info!("Version mismatch in loop (current: {}, mine: {}), breaking periodic loop", version_counter.load(Ordering::SeqCst), my_version);
                break;
            }

            sleep(Duration::from_secs(polling_interval_secs)).await;

            // Check version AGAIN after sleep
            if version_counter.load(Ordering::SeqCst) != my_version {
                log::info!("Version mismatch after sleep, breaking periodic loop");
                break;
            }

            last_refresh_time.set(get_current_timestamp());
            log::info!("Periodic fetch for ({}, {}), version={}", lat, lon, my_version);
            match fetch_weather(lat, lon, &api_key).await {
                Ok(sample) => {
                    if version_counter.load(Ordering::SeqCst) == my_version {
                        log::info!("Periodic fetch succeeded for ({}, {})", lat, lon);
                        state.set(WeatherData::Success(sample));
                    } else {
                        log::warn!("Version changed during periodic fetch, discarding result");
                    }
                }
                Err(e) => {
                    if version_counter.load(Ordering::SeqCst) == my_version {
                        log::error!("Periodic fetch failed for ({}, {}): {}", lat, lon, e);
                        state.set(WeatherData::Error(e));
                    }
                }
            }
        }
        log::info!("Periodic fetch loop ended for ({}, {})", lat, lon);
    });
}

async fn fetch_weather(lat: f64, lon: f64, api_key: &str) -> Result<WeatherSample, String> {
    let client = OpenWeatherClient::new(api_key.to_string());
    client.fetch_current_weather(lat, lon).await.map_err(|e| match e {
        WeatherError::InvalidApiKey => {
            "Invalid OpenWeather API key. Check assets/config.json.".to_string()
        }
        WeatherError::LocationNotFound => "Location not found.".to_string(),
        WeatherError::RateLimitExceeded => {
            "OpenWeather API rate limit exceeded. Please wait and try again.".to_string()
        }
        WeatherError::RequestFailed(err) => format!("Network error: {}", err),
        WeatherError::Unknown(msg) => format!("Unexpected error: {}", msg),
    })
}

fn get_polling_interval_secs() -> u64 {
    option_env!("POLLING_INTERVAL_SECS")
        .and_then(|v| v.parse::<u64>().ok())
        .filter(|&v| v > 0)
        .unwrap_or(DEFAULT_POLLING_INTERVAL_SECS)
}

fn get_current_timestamp() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}
