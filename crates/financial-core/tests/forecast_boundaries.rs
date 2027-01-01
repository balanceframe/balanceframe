use balanceframe_financial_core::{
    compute_forecast_calibration, compute_multidimensional_health, AnalysisAvailability,
    BudgetCategory, BudgetMonth, ForecastCalibration, Money, Transaction,
};
use serde_json::Value;

fn month(date: &str, amounts: &[i64]) -> BudgetMonth {
    BudgetMonth {
        id: date.into(),
        month: date.into(),
        categories: amounts
            .iter()
            .enumerate()
            .map(|(i, amount)| {
                let id = format!("category-{i}");
                (
                    id.clone(),
                    BudgetCategory {
                        category_id: id,
                        amount: Money::new(*amount, "USD"),
                        carryover: Money::new(0, "USD"),
                        carryover_from_previous: Money::new(0, "USD"),
                        carries_over: false,
                    },
                )
            })
            .collect(),
    }
}

fn transaction(date: &str, amount: i64) -> Transaction {
    let fixture: Value = serde_json::from_str(include_str!(
        "../../../protocol/fixtures/representative.json"
    ))
    .unwrap();
    let mut tx: Transaction = serde_json::from_value(fixture["transactions"][0].clone()).unwrap();
    tx.date = date.into();
    tx.amount = Money::new(amount, "USD");
    tx
}

fn assert_unknown(report: ForecastCalibration) {
    assert_eq!(report.availability, AnalysisAvailability::Unknown);
    assert!(!report.overall_calibrated);
    assert!(report.metrics.is_empty());
    assert!(!report.recommendations.is_empty());
    let health = compute_multidimensional_health(None, None, None, Some(&report), None);
    assert!(health.dimensions.is_empty());
}

#[test]
fn forecast_income_sum_overflow_is_unknown() {
    assert_unknown(compute_forecast_calibration(
        &[month("2026-01", &[i64::MAX, 1]), month("2026-02", &[])],
        &[],
    ));
}

#[test]
fn actual_income_sum_overflow_is_unknown() {
    assert_unknown(compute_forecast_calibration(
        &[month("2026-01", &[]), month("2026-02", &[])],
        &[
            transaction("2026-01-01", i64::MAX),
            transaction("2026-01-02", 1),
        ],
    ));
}

#[test]
fn forecast_expense_sum_overflow_is_unknown() {
    assert_unknown(compute_forecast_calibration(
        &[month("2026-01", &[-i64::MAX, -1]), month("2026-02", &[])],
        &[],
    ));
}

#[test]
fn actual_expense_sum_overflow_is_unknown() {
    assert_unknown(compute_forecast_calibration(
        &[month("2026-01", &[]), month("2026-02", &[])],
        &[
            transaction("2026-01-01", -i64::MAX),
            transaction("2026-01-02", -1),
        ],
    ));
}

#[test]
fn minimum_forecast_expense_magnitude_is_unknown() {
    assert_unknown(compute_forecast_calibration(
        &[month("2026-01", &[i64::MIN]), month("2026-02", &[])],
        &[],
    ));
}

#[test]
fn minimum_actual_expense_magnitude_is_unknown() {
    assert_unknown(compute_forecast_calibration(
        &[month("2026-01", &[]), month("2026-02", &[])],
        &[transaction("2026-01-01", i64::MIN)],
    ));
}

#[test]
fn representable_income_and_expense_boundaries_stay_calibrated() {
    for sign in [1, -1] {
        let amounts = [sign * (i64::MAX - 1), sign];
        let months = [month("2026-01", &amounts), month("2026-02", &amounts)];
        let actual = [
            transaction("2026-01-01", amounts[0]),
            transaction("2026-01-02", amounts[1]),
            transaction("2026-02-01", amounts[0]),
            transaction("2026-02-02", amounts[1]),
        ];
        let report = compute_forecast_calibration(&months, &actual);
        assert_eq!(report.availability, AnalysisAvailability::Available);
        assert!(report.overall_calibrated);
        assert_eq!(report.metrics.len(), 1);
        assert_eq!(report.metrics[0].periods_compared, 2);
        assert_eq!(report.metrics[0].mape, Some(0.0));
        assert_eq!(report.metrics[0].bias, Some(0.0));
    }
}

#[test]
fn out_of_period_extremes_do_not_invalidate_calibration() {
    let months = [month("2026-01", &[1]), month("2026-02", &[1])];
    let actual = [
        transaction("2026-01-01", 1),
        transaction("2026-02-01", 1),
        transaction("2027-01-01", i64::MAX),
        transaction("2027-01-02", 1),
        transaction("2027-01-03", i64::MIN),
    ];
    let report = compute_forecast_calibration(&months, &actual);
    assert_eq!(report.availability, AnalysisAvailability::Available);
    assert!(report.overall_calibrated);
    assert_eq!(report.metrics[0].periods_compared, 2);
}

#[test]
fn late_expense_failure_withholds_prior_income_metric() {
    let months = [month("2026-01", &[10, i64::MIN]), month("2026-02", &[10])];
    let actual = [transaction("2026-01-01", 10), transaction("2026-02-01", 10)];
    assert_unknown(compute_forecast_calibration(&months, &actual));
}

#[test]
fn insufficient_periods_keep_precedence_over_extreme_amounts() {
    let report = compute_forecast_calibration(
        &[month("2026-01", &[i64::MIN])],
        &[transaction("2026-01-01", i64::MIN)],
    );
    assert_eq!(report.availability, AnalysisAvailability::InsufficientData);
    assert!(!report.overall_calibrated);
    assert!(report.metrics.is_empty());
}
