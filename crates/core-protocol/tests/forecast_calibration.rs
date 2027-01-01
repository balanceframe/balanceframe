use balanceframe_core_protocol::{compute_forecast_calibration_from_snapshot, ProtocolSnapshot};
use balanceframe_financial_core::AnalysisAvailability;
use serde_json::{json, Value};

fn snapshot(amounts: &[&str]) -> ProtocolSnapshot {
    let mut fixture: Value = serde_json::from_str(include_str!(
        "../../../protocol/fixtures/representative.json"
    ))
    .unwrap();
    fixture["transactions"] = json!([]);
    fixture["budgets"] =
        Value::Array(
            ["2026-01", "2026-02"]
                .iter()
                .map(|date| {
                    let categories = amounts.iter().enumerate().map(|(i, amount)| {
            let id = format!("category-{i}");
            (id.clone(), json!({
                "categoryId": id,
                "amount": { "minorUnits": amount, "currency": "USD" },
                "carryover": { "minorUnits": "0", "currency": "USD" },
                "carryoverFromPrevious": { "minorUnits": "0", "currency": "USD" },
                "carriesOver": false
            }))
        }).collect::<serde_json::Map<String, Value>>();
                    json!({"id": date, "month": date, "categories": categories})
                })
                .collect(),
        );
    serde_json::from_value(fixture).unwrap()
}

#[test]
fn forecast_protocol_serializes_unknown_without_success_metrics() {
    for amounts in [
        vec!["9223372036854775807", "1"],
        vec!["-9223372036854775808"],
    ] {
        let report = compute_forecast_calibration_from_snapshot(&snapshot(&amounts));
        assert_eq!(report.availability, AnalysisAvailability::Unknown);
        let result = serde_json::to_value(report).unwrap();
        assert_eq!(result["availability"], "unknown");
        assert_eq!(result["overallCalibrated"], false);
        assert_eq!(result["metrics"], json!([]));
        assert!(result["recommendations"]
            .as_array()
            .unwrap()
            .iter()
            .all(|r| { !r.as_str().unwrap().contains("well-calibrated") }));
    }
}

#[test]
fn forecast_protocol_preserves_representable_extreme_magnitudes() {
    for amount in ["9223372036854775807", "-9223372036854775807"] {
        let report = compute_forecast_calibration_from_snapshot(&snapshot(&[amount]));
        assert_eq!(report.availability, AnalysisAvailability::Available);
        assert!(!report.overall_calibrated);
        assert_eq!(report.metrics.len(), 1);
        assert_eq!(report.metrics[0].periods_compared, 2);
        assert_eq!(report.metrics[0].mape, Some(1.0));
        assert_eq!(report.metrics[0].bias, Some(1.0));
    }
}
