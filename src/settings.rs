use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct City {
    pub name: String,
    pub aliases: Vec<String>,
    pub latitude: f64,
    pub longitude: f64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Settings {
    pub cities: Vec<City>,
}

#[derive(Clone)]
pub struct CityIndex {
    pub cities: Vec<City>,
    lookup: HashMap<String, usize>,
}

impl CityIndex {
    pub fn new(cities: Vec<City>) -> Self {
        let mut lookup = HashMap::new();

        for (index, city) in cities.iter().enumerate() {
            let name_lower = city.name.to_lowercase();
            lookup.insert(name_lower.clone(), index);

            for alias in &city.aliases {
                lookup.insert(alias.to_lowercase(), index);
            }
        }

        Self { cities, lookup }
    }

    pub fn find(&self, query: &str) -> Option<&City> {
        let query_lower = query.trim().to_lowercase();
        self.lookup
            .get(&query_lower)
            .and_then(|&idx| self.cities.get(idx))
    }

    pub fn get_hints(&self) -> String {
        let names: Vec<_> = self.cities.iter().map(|c| c.name.as_str()).collect();
        format!("Try: {}", names.join(", "))
    }
}

/// Bundled into the WASM binary at compile time — a browser has no
/// filesystem to load `settings.json` from at runtime, so the city list
/// must ship inside the build itself. Edit `settings.json` and rebuild to
/// change it.
const DEFAULT_SETTINGS: &str = include_str!("../settings.json");

pub fn load_settings() -> Result<Settings, String> {
    serde_json::from_str(DEFAULT_SETTINGS)
        .map_err(|e| format!("Failed to parse embedded default settings: {}", e))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_cities() -> Vec<City> {
        vec![
            City {
                name: "New York".to_string(),
                aliases: vec!["nyc".to_string()],
                latitude: 40.7128,
                longitude: -74.0060,
            },
            City {
                name: "London".to_string(),
                aliases: vec![],
                latitude: 51.5074,
                longitude: -0.1278,
            },
        ]
    }

    #[test]
    fn finds_city_by_exact_name_case_insensitive() {
        let index = CityIndex::new(sample_cities());
        assert!(index.find("london").is_some());
        assert!(index.find("LONDON").is_some());
    }

    #[test]
    fn finds_city_by_alias() {
        let index = CityIndex::new(sample_cities());
        let city = index.find("nyc").expect("should find by alias");
        assert_eq!(city.name, "New York");
    }

    #[test]
    fn trims_whitespace_before_lookup() {
        let index = CityIndex::new(sample_cities());
        assert!(index.find("  london  ").is_some());
    }

    #[test]
    fn returns_none_for_unknown_city() {
        let index = CityIndex::new(sample_cities());
        assert!(index.find("Atlantis").is_none());
    }

    #[test]
    fn embedded_default_settings_parse_successfully() {
        let settings: Settings =
            serde_json::from_str(DEFAULT_SETTINGS).expect("embedded settings.json must be valid");
        assert!(!settings.cities.is_empty());
    }
}
