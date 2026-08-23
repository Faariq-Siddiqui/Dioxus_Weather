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
        // reqwest's wasm (browser fetch-based) client doesn't support a
        // request timeout; only apply one on native builds/tests.
        #[cfg(not(target_arch = "wasm32"))]
        let http_client = Client::builder()
            .timeout(std::time::Duration::from_secs(10))
            .build()
            .unwrap_or_else(|_| Client::new());
        #[cfg(target_arch = "wasm32")]
        let http_client = Client::new();

        Self {
            api_key,
            base_url: "https://api.openweathermap.org/data/2.5".to_string(),
            http_client,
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{Coord, Main, Rain};

    #[test]
    fn converts_response_without_rain_to_zero_mm() {
        let client = OpenWeatherClient::new("test-key".to_string());
        let data = OpenWeatherResponse {
            coord: Coord { lat: 1.0, lon: 2.0 },
            main: Main {
                temp: 20.0,
                humidity: 55.0,
            },
            rain: None,
            name: "Testville".to_string(),
        };

        let sample = client.convert_response(data);

        assert_eq!(sample.metrics.len(), 3);
        let rainfall = sample
            .metrics
            .iter()
            .find(|m| m.kind == MetricKind::Rainfall)
            .expect("rainfall metric should be present even without rain");
        assert_eq!(rainfall.value, 0.0);
    }

    #[test]
    fn converts_response_with_rain() {
        let client = OpenWeatherClient::new("test-key".to_string());
        let data = OpenWeatherResponse {
            coord: Coord { lat: 1.0, lon: 2.0 },
            main: Main {
                temp: 20.0,
                humidity: 55.0,
            },
            rain: Some(Rain {
                one_hour: Some(3.2),
            }),
            name: "Testville".to_string(),
        };

        let sample = client.convert_response(data);

        let rainfall = sample
            .metrics
            .iter()
            .find(|m| m.kind == MetricKind::Rainfall)
            .expect("rainfall metric should be present");
        assert_eq!(rainfall.value, 3.2);
    }
}
