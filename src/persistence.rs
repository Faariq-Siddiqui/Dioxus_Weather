use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SelectedCity {
    pub name: String,
    pub latitude: f64,
    pub longitude: f64,
}

// The app only ever runs compiled to wasm32 (served via `dx serve`), where
// this uses the browser's localStorage. The native fallback below exists
// solely so `cargo test --lib` (and any other native tooling) can still
// compile this module without pulling in wasm-only web-sys bindings.

#[cfg(target_arch = "wasm32")]
const STORAGE_KEY: &str = "weather_dashboard_selected_city";

#[cfg(target_arch = "wasm32")]
pub fn save_city(city: &SelectedCity) -> Result<(), String> {
    use gloo_storage::{LocalStorage, Storage};
    LocalStorage::set(STORAGE_KEY, city).map_err(|e| e.to_string())
}

#[cfg(target_arch = "wasm32")]
pub fn load_city() -> Result<SelectedCity, String> {
    use gloo_storage::{LocalStorage, Storage};
    LocalStorage::get(STORAGE_KEY).map_err(|e| e.to_string())
}

#[cfg(not(target_arch = "wasm32"))]
pub fn save_city(_city: &SelectedCity) -> Result<(), String> {
    Err("City persistence requires a browser (wasm32) build".to_string())
}

#[cfg(not(target_arch = "wasm32"))]
pub fn load_city() -> Result<SelectedCity, String> {
    Err("City persistence requires a browser (wasm32) build".to_string())
}
