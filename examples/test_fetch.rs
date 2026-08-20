use weather_dashboard::openweather::OpenWeatherClient;

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();

    let api_key = std::env::var("OPENWEATHER_API_KEY")
        .expect("OPENWEATHER_API_KEY not set");

    let client = OpenWeatherClient::new(api_key);

    println!("Testing OpenWeather fetch for New York (40.7128, -74.0060)...\n");

    match client.fetch_current_weather(40.7128, -74.0060).await {
        Ok(sample) => {
            println!("✅ SUCCESS! Fetched weather for: {}", sample.location.name);
            println!("  Location: ({}, {})", sample.location.lat, sample.location.lon);
            println!("  Timestamp: {}", sample.observed_at);
            println!("\n  Metrics:");
            for metric in &sample.metrics {
                let kind_str = format!("{:?}", metric.kind);
                let unit_str = format!("{:?}", metric.unit);
                println!(
                    "    - {}: {} {}",
                    kind_str, metric.value, unit_str
                );
            }
            println!("\n📊 Full JSON response:");
            println!("{}", serde_json::to_string_pretty(&sample).unwrap());
        }
        Err(e) => {
            println!("❌ FAILED to fetch weather: {}", e);
            std::process::exit(1);
        }
    }
}
