use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// A single point-in-time weather reading.
/// Designed for extensibility: new metrics added without touching core logic.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct WeatherSample {
    pub location: Location,
    pub observed_at: DateTime<Utc>,
    pub metrics: Vec<Metric>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Location {
    pub name: String,
    pub lat: f64,
    pub lon: f64,
}

/// A single weather metric with value and unit.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Metric {
    pub kind: MetricKind,
    pub value: f64,
    pub unit: Unit,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "PascalCase")]
pub enum MetricKind {
    Temperature,
    Humidity,
    Rainfall,
    // Future: WindSpeed, Pressure, UvIndex, AirQuality, ...
}

impl MetricKind {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Temperature => "Temperature",
            Self::Humidity => "Humidity",
            Self::Rainfall => "Rainfall",
        }
    }

    pub fn icon(&self) -> &'static str {
        match self {
            Self::Temperature => "🌡️",
            Self::Humidity => "💧",
            Self::Rainfall => "🌧️",
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "PascalCase")]
pub enum Unit {
    Celsius,
    Percent,
    Millimeters,
    // Future units as needed
}

impl Unit {
    pub fn symbol(&self) -> &'static str {
        match self {
            Self::Celsius => "°C",
            Self::Percent => "%",
            Self::Millimeters => "mm",
        }
    }
}

/// Response from the OpenWeather Current Weather API.
#[derive(Debug, Deserialize)]
pub struct OpenWeatherResponse {
    pub coord: Coord,
    pub main: Main,
    pub rain: Option<Rain>,
    pub name: String,
}

#[derive(Debug, Deserialize)]
pub struct Coord {
    pub lat: f64,
    pub lon: f64,
}

#[derive(Debug, Deserialize)]
pub struct Main {
    pub temp: f64,
    pub humidity: f64,
}

#[derive(Debug, Deserialize)]
pub struct Rain {
    #[serde(rename = "1h")]
    pub one_hour: Option<f64>,
}
