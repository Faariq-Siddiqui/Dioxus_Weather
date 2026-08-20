use dioxus::prelude::*;

#[component]
pub fn MetricCard(kind: String, value: f64, unit: String) -> Element {
    let (icon, label) = get_metric_display(&kind);
    let formatted_value = format!("{:.1}", value);

    rsx! {
        div { class: "metric-card",
            div { class: "metric-icon", "{icon}" }
            div { class: "metric-label", "{label}" }
            div { class: "metric-value", "{formatted_value}" }
            div { class: "metric-unit", "{unit}" }
        }
    }
}

fn get_metric_display(kind: &str) -> (&'static str, &'static str) {
    match kind {
        "Temperature" => ("🌡️", "Temperature"),
        "Humidity" => ("💧", "Humidity"),
        "Rainfall" => ("🌧️", "Rainfall"),
        _ => ("📊", "Unknown"),
    }
}
