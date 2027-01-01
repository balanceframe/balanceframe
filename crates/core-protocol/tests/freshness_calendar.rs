use balanceframe_core_protocol::{
    analyze_deterministic, AnalysisOptions, DeterministicAnalysisRequest, ProtocolSnapshot,
};

#[test]
fn impossible_dates_propagate_stale_metadata_and_existing_blockers() {
    for download_invalid in [true, false] {
        for max_results in [None, Some(1)] {
            let mut snapshot: ProtocolSnapshot = serde_json::from_str(include_str!(
                "../../../protocol/fixtures/representative.json"
            ))
            .unwrap();
            snapshot.snapshot_date = "2026-03-02T12:00:00Z".into();
            snapshot.actual_downloaded_at = Some(
                if download_invalid {
                    "2026-02-30T12:00:00Z"
                } else {
                    "2026-03-02T12:00:00Z"
                }
                .into(),
            );
            snapshot.bank_synced_at = Some(
                if download_invalid {
                    "2026-03-02T12:00:00Z"
                } else {
                    "2026-02-30T12:00:00Z"
                }
                .into(),
            );
            let response = analyze_deterministic(DeterministicAnalysisRequest {
                snapshot,
                options: AnalysisOptions {
                    include_pending: true,
                    include_cleared: true,
                    max_results,
                },
                request_id: Some("calendar-fixture".into()),
                actor_id: None,
            });
            assert_eq!(response.status, "error");
            assert_eq!(
                response.error.as_ref().map(|error| error.code.as_str()),
                Some("analysis_error")
            );
            assert_eq!(response.freshness, response.analysis.freshness);
            let (code, flag, days) = if download_invalid {
                (
                    "stale_snapshot",
                    response.freshness.is_stale,
                    response.freshness.staleness_days,
                )
            } else {
                (
                    "stale_bank_sync",
                    response.freshness.bank_sync_stale,
                    response.freshness.bank_staleness_days,
                )
            };
            assert!(flag);
            assert_eq!(days, u32::MAX);
            assert!(response.reason_codes.iter().any(|reason| reason == code));
            assert!(response
                .analysis
                .blockers
                .iter()
                .any(|blocker| blocker.code == code));
            let json = serde_json::to_value(response).unwrap();
            assert_eq!(json["freshness"], json["analysis"]["freshness"]);
        }
    }
}
