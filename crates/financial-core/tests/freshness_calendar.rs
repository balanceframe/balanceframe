use balanceframe_financial_core::DataFreshness;

#[test]
fn impossible_download_dates_are_stale_without_affecting_valid_bank_dates() {
    for (invalid, reference) in [
        ("2026-02-29", "2026-03-01"),
        ("2026-02-30T12:00:00Z", "2026-03-02"),
        ("2026-04-31", "2026-05-01"),
        ("1900-02-29", "1900-03-01"),
        ("2100-02-29", "2100-03-01"),
    ] {
        let report = DataFreshness::compute(
            Some(invalid.into()),
            Some(reference.into()),
            false,
            reference,
        );
        assert!(report.is_stale, "invalid download {invalid}");
        assert_eq!(report.staleness_days, u32::MAX);
        assert!(!report.bank_sync_stale);
        assert_eq!(report.bank_staleness_days, 0);
        assert_eq!(report.actual_downloaded_at.as_deref(), Some(invalid));
        assert!(!report.pending_transactions_included);
    }
}

#[test]
fn impossible_bank_dates_are_stale_without_affecting_valid_downloads() {
    for (invalid, reference) in [
        ("2026-02-30", "2026-03-02"),
        ("2026-04-31T12:00:00Z", "2026-05-01"),
        ("1900-02-29", "1900-03-01"),
    ] {
        let report = DataFreshness::compute(
            Some(reference.into()),
            Some(invalid.into()),
            true,
            reference,
        );
        assert!(!report.is_stale);
        assert_eq!(report.staleness_days, 0);
        assert!(report.bank_sync_stale, "invalid bank date {invalid}");
        assert_eq!(report.bank_staleness_days, u32::MAX);
        assert_eq!(report.bank_synced_at.as_deref(), Some(invalid));
        assert!(report.pending_transactions_included);
    }
}

#[test]
fn impossible_reference_date_cannot_make_source_dates_fresh() {
    let report = DataFreshness::compute(
        Some("2026-02-28".into()),
        Some("2026-02-28".into()),
        true,
        "2026-02-30",
    );
    assert!(report.is_stale);
    assert!(report.bank_sync_stale);
    assert_eq!(report.staleness_days, u32::MAX);
    assert_eq!(report.bank_staleness_days, u32::MAX);
}

#[test]
fn valid_leap_days_and_century_boundaries_keep_calendar_age() {
    for (download, reference, age) in [
        ("2024-02-29", "2024-03-01", 1),
        ("2024-02-28", "2024-03-01", 2),
        ("2000-02-29", "2000-03-01", 1),
        ("1900-02-28", "1900-03-01", 1),
        ("2100-02-28", "2100-03-01", 1),
        ("0000-02-29", "0000-03-01", 1),
    ] {
        let report = DataFreshness::compute(
            Some(download.into()),
            Some(download.into()),
            true,
            reference,
        );
        assert_eq!(report.staleness_days, age);
        assert_eq!(report.bank_staleness_days, age);
        assert!(!report.is_stale);
        assert!(!report.bank_sync_stale);
    }
}

#[test]
fn threshold_datetime_and_future_clamp_semantics_are_unchanged() {
    for (reference, bank, days, bank_days, stale, bank_stale) in [
        ("2026-04-01", "2026-03-25", 90, 7, false, false),
        ("2026-04-02", "2026-03-25", 91, 8, true, true),
    ] {
        let report = DataFreshness::compute(
            Some("2026-01-01".into()),
            Some(bank.into()),
            true,
            reference,
        );
        assert_eq!(report.staleness_days, days);
        assert_eq!(report.bank_staleness_days, bank_days);
        assert_eq!(report.is_stale, stale);
        assert_eq!(report.bank_sync_stale, bank_stale);
    }
    let report = DataFreshness::compute(
        Some("2026-03-01T23:00:00-12:00".into()),
        Some("2026-03-03T00:00:00Z".into()),
        true,
        "2026-03-02T01:00:00+14:00",
    );
    assert_eq!(report.staleness_days, 1);
    assert_eq!(report.bank_staleness_days, 0);
}

#[test]
fn malformed_dates_remain_stale_without_panicking() {
    for invalid in [
        "",
        "not-a-date",
        "2026-0",
        "２０２６-０２-２８",
        "💰2026-01",
    ] {
        let report = DataFreshness::compute(
            Some(invalid.into()),
            Some(invalid.into()),
            true,
            "2026-03-01",
        );
        assert!(report.is_stale);
        assert!(report.bank_sync_stale);
    }
}
