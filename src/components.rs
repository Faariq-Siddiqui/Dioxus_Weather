use dioxus::prelude::*;
use weather_dashboard::models::{MetricKind, Unit};

#[component]
pub fn MetricCard(kind: MetricKind, value: f64, unit: Unit) -> Element {
    let formatted_value = format!("{:.1}", value);

    rsx! {
        div { class: "metric-card",
            div { class: "metric-icon", "{kind.icon()}" }
            div { class: "metric-label", "{kind.label()}" }
            div { class: "metric-value", "{formatted_value}" }
            div { class: "metric-unit", "{unit.symbol()}" }
        }
    }
}
