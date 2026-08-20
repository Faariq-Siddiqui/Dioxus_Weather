use crate::models::{Location, Metric, MetricKind, OpenWeatherResponse, Unit, WeatherSample};
use chrono::Utc;
use reqwest::Client;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum WeatherError {
    #[error("HTTP request failed: {0}")]
    RequestFailed(#[from] reqwest::Error),
    #[error("Invalid API key")]
    InvalidApiKey,
    #[error("Location not found")]
    LocationNotFound,
    #[error("API rate limit exceeded")]
    RateLimitExceeded,
    #[error("Unknown error: {0}")]
    Unknown(String),
}

pub struct OpenWeatherClient {
    api_key: String,
    base_url: String,
    http_client: Client,
}

impl OpenWeatherClient {
    pub fn new(api_key: String) -> Self {
        Self {
            api_key,
            base_url: "https://api.openweathermap.org/data/2.5".to_string(),
            http_client: Client::new(),
        }
    }

    /// Fetch current weather for a location (lat, lon).
    pub async fn fetch_current_weather(
        &self,
        lat: f64,
        lon: f64,
    ) -> Result<WeatherSample, WeatherError> {
        let url = format!(
            "{}/weather?lat={}&lon={}&appid={}&units=metric",
            self.base_url, lat, lon, self.api_key
        );

        let response = self.http_client.get(&url).send().await?;

        match response.status().as_u16() {
            200 => {
                let weather_data: OpenWeatherResponse = response.json().await?;
                Ok(self.convert_response(weather_data))
            }
            401 => Err(WeatherError::InvalidApiKey),
            404 => Err(WeatherError::LocationNotFound),
            429 => Err(WeatherError::RateLimitExceeded),
            status => Err(WeatherError::Unknown(format!("HTTP {}", status))),
        }
    }

    fn convert_response(&self, data: OpenWeatherResponse) -> WeatherSample {
        let mut metrics = vec![
            Metric {
                kind: MetricKind::Temperature,
                value: data.main.temp,
                unit: Unit::Celsius,
            },
            Metric {
                kind: MetricKind::Humidity,
                value: data.main.humidity,
                unit: Unit::Percent,
            },
        ];

        // Add rainfall if present (OpenWeather omits this field if there's no rain)
        if let Some(rain) = data.rain {
            if let Some(amount) = rain.one_hour {
                metrics.push(Metric {
                    kind: MetricKind::Rainfall,
                    value: amount,
                    unit: Unit::Millimeters,
                });
            }
        } else {
            // No rain, add 0mm
            metrics.push(Metric {
                kind: MetricKind::Rainfall,
                value: 0.0,
                unit: Unit::Millimeters,
            });
        }

        WeatherSample {
            location: Location {
                name: data.name,
                lat: data.coord.lat,
                lon: data.coord.lon,
            },
            observed_at: Utc::now(),
            metrics,
        }
    }
}
