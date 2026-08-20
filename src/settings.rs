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
        let query_lower = query.to_lowercase();
        self.lookup
            .get(&query_lower)
            .and_then(|&idx| self.cities.get(idx))
    }

    pub fn get_hints(&self) -> String {
        let names: Vec<_> = self.cities.iter().map(|c| c.name.as_str()).collect();
        format!("Try: {}", names.join(", "))
    }
}

pub fn load_settings() -> Result<Settings, String> {
    let settings_path = "settings.json";

    let contents = std::fs::read_to_string(settings_path)
        .map_err(|e| format!("Failed to read settings.json: {}", e))?;

    serde_json::from_str(&contents).map_err(|e| format!("Failed to parse settings.json: {}", e))
}
