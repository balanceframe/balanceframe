use balanceframe_core_protocol::{compute_income_reliability_from_snapshot, ProtocolSnapshot};
use balanceframe_financial_core::{AnalysisAvailability, Money};
use serde_json::Value;

fn snapshot() -> ProtocolSnapshot {
    let fixture: Value = serde_json::from_str(include_str!(
        "../../../protocol/fixtures/representative.json"
    ))
    .unwrap();
    let mut snapshot: ProtocolSnapshot = serde_json::from_value(fixture).unwrap();
    snapshot.categories.truncate(1);
    snapshot.categories[0].is_income = true;
    snapshot.categories[0].deleted = false;
    snapshot.transactions.truncate(1);
    snapshot.transactions[0].category_id = Some(snapshot.categories[0].id.clone());
    snapshot.schedules.clear();
    snapshot
}

#[test]
fn income_snapshot_preserves_exact_money_in_serialized_report() {
    for amount in [9_007_199_254_740_993, i64::MAX] {
        let mut snapshot = snapshot();
        snapshot.transactions[0].amount = Money::new(amount, "USD");
        let mut second = snapshot.transactions[0].clone();
        second.id = "second-income".into();
        snapshot.transactions.push(second);
        let report = compute_income_reliability_from_snapshot(&snapshot);
        assert_eq!(report.availability, AnalysisAvailability::Available);
        let json = serde_json::to_value(report).unwrap();
        assert_eq!(json["totalMonthly"]["minorUnits"], amount.to_string());
        assert_eq!(
            json["sources"][0]["typicalMonthly"]["minorUnits"],
            amount.to_string()
        );
        assert_eq!(json["sources"][0]["paymentCount"], 2);
    }
}

#[test]
fn income_snapshot_withholds_cross_currency_conclusions() {
    let mut snapshot = snapshot();
    snapshot.transactions[0].amount = Money::new(100, "USD");
    let mut second = snapshot.transactions[0].clone();
    second.id = "eur-income".into();
    second.amount = Money::new(100, "EUR");
    snapshot.transactions.push(second);
    let report = compute_income_reliability_from_snapshot(&snapshot);
    assert_eq!(report.availability, AnalysisAvailability::Unknown);
    let json = serde_json::to_value(report).unwrap();
    assert_eq!(json["totalMonthly"], Value::Null);
    assert_eq!(json["overallScore"], Value::Null);
    assert_eq!(json["sources"], serde_json::json!([]));
}
