use crate::components::MetricCard;
use crate::styles::CSS;
use dioxus::prelude::*;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};
use weather_dashboard::models::WeatherSample;
use weather_dashboard::openweather::OpenWeatherClient;
use weather_dashboard::persistence::{load_city, save_city, SelectedCity};
use weather_dashboard::settings::{load_settings, CityIndex};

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

    let (init_lat, init_lon, init_name) = if let Ok(saved) = load_city() {
        log::info!("Loaded city from persistence: {}", saved.name);
        (saved.latitude, saved.longitude, saved.name)
    } else {
        log::info!("No saved city, using Hyderabad as default");
        (17.385_f64, 78.4867_f64, "Hyderabad".to_string())
    };

    let mut location = use_signal(move || (init_lat, init_lon));
    let mut location_name = use_signal(move || init_name);
    let mut input_value = use_signal(|| "".to_string());
    let mut last_refresh_time = use_signal(|| get_current_timestamp());
    let mut countdown_secs = use_signal(|| 0u64);
    let version_counter = Arc::new(AtomicU32::new(0));
    let version_counter_effect = version_counter.clone();

    let mut prev_location = use_signal(move || (init_lat, init_lon));

    use_effect(move || {
        let (current_lat, current_lon) = location();
        let (prev_lat, prev_lon) = prev_location();

        if (current_lat - prev_lat).abs() > 0.0001 || (current_lon - prev_lon).abs() > 0.0001 {
            log::info!("Location changed to ({}, {})", current_lat, current_lon);
            prev_location.set((current_lat, current_lon));
            last_refresh_time.set(get_current_timestamp());
            countdown_secs.set(5);
            let version = version_counter_effect.fetch_add(1, Ordering::SeqCst) + 1;
            spawn_fetch_weather(
                current_lat,
                current_lon,
                weather_state,
                last_refresh_time,
                version_counter_effect.clone(),
                version,
            );
        }
    });

    use_effect(move || {
        spawn(async move {
            loop {
                tokio::time::sleep(tokio::time::Duration::from_millis(500)).await;
                let now = get_current_timestamp();
                let elapsed = now.saturating_sub(last_refresh_time());
                let remaining = 5_u64.saturating_sub(elapsed);
                countdown_secs.set(remaining);
            }
        });
    });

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
                                let city = input_value();
                                log::info!("Search pressed for: {}", city);
                                if !city.trim().is_empty() {
                                    let index = city_index();
                                    if let Some(found_city) = index.find(&city) {
                                        log::info!("City found: {} at ({}, {})", found_city.name, found_city.latitude, found_city.longitude);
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
                                        weather_state.set(WeatherData::Error(
                                            format!("City not found. {}", hints),
                                        ));
                                    }
                                    input_value.set("".to_string());
                                }
                            }
                        },
                    }
                    button {
                        class: "search-btn",
                        onclick: move |_| {
                            let city = input_value();
                            log::info!("Search button clicked for: {}", city);
                            if !city.trim().is_empty() {
                                let index = city_index();
                                if let Some(found_city) = index.find(&city) {
                                    log::info!("City found: {} at ({}, {})", found_city.name, found_city.latitude, found_city.longitude);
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
                                    weather_state.set(WeatherData::Error(
                                        format!("City not found. {}", hints),
                                    ));
                                }
                                input_value.set("".to_string());
                            }
                        },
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
                                        kind: format!("{:?}", metric.kind),
                                        value: metric.value,
                                        unit: format!("{:?}", metric.unit),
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
                                    let (lat, lon) = location();
                                    last_refresh_time.set(get_current_timestamp());
                                    countdown_secs.set(5);
                                    let version = version_counter.fetch_add(1, Ordering::SeqCst) + 1;
                                    spawn_fetch_weather(lat, lon, weather_state, last_refresh_time, version_counter.clone(), version);
                                },
                                "🔄 Retry"
                            }
                        }
                    },
                }
            }

            footer {
                p { "Weather Dashboard v0.3 • Material Expressive • Powered by OpenWeather API" }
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
) {
    log::info!("spawn_fetch_weather called for ({}, {}), version {}", lat, lon, my_version);
    spawn(async move {
        log::info!("spawn_fetch_weather async task started for ({}, {}), my_version={}", lat, lon, my_version);
        if version_counter.load(Ordering::SeqCst) != my_version {
            log::warn!("Version mismatch on start (current: {}, mine: {}), canceling fetch", version_counter.load(Ordering::SeqCst), my_version);
            return;
        }

        log::info!("Calling fetch_weather for ({}, {})", lat, lon);
        match fetch_weather(lat, lon).await {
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

            tokio::time::sleep(tokio::time::Duration::from_secs(5)).await;

            // Check version AGAIN after sleep
            if version_counter.load(Ordering::SeqCst) != my_version {
                log::info!("Version mismatch after sleep, breaking periodic loop");
                break;
            }

            last_refresh_time.set(get_current_timestamp());
            log::info!("Periodic fetch for ({}, {}), version={}", lat, lon, my_version);
            match fetch_weather(lat, lon).await {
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

async fn fetch_weather(lat: f64, lon: f64) -> Result<WeatherSample, String> {
    let api_key =
        std::env::var("OPENWEATHER_API_KEY").map_err(|_| "API key not configured".to_string())?;

    let client = OpenWeatherClient::new(api_key);
    client
        .fetch_current_weather(lat, lon)
        .await
        .map_err(|e| e.to_string())
}

fn get_current_timestamp() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}
