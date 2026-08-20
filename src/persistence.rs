use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SelectedCity {
    pub name: String,
    pub latitude: f64,
    pub longitude: f64,
}

fn get_state_file() -> PathBuf {
    PathBuf::from("state.json")
}

pub fn save_city(city: &SelectedCity) -> Result<(), Box<dyn std::error::Error>> {
    let file_path = get_state_file();
    log::info!("Saving city to: {:?}", file_path);

    if let Some(parent) = file_path.parent() {
        fs::create_dir_all(parent)?;
    }

    let json = serde_json::to_string_pretty(city)?;
    log::info!("Writing JSON: {}", json);
    fs::write(&file_path, json)?;
    log::info!("City saved successfully!");

    Ok(())
}

pub fn load_city() -> Result<SelectedCity, Box<dyn std::error::Error>> {
    let file_path = get_state_file();

    if !file_path.exists() {
        return Err("State file not found".into());
    }

    let json = fs::read_to_string(file_path)?;
    let city = serde_json::from_str(&json)?;

    Ok(city)
}
