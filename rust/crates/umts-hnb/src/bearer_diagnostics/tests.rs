// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;
use crate::rel99_planner::tests::{cs_request, ps_request};

#[test]
fn packet_setup_summary_names_the_qos_the_planner_reads() {
    let request = ps_request(384_000);
    let text = SetupSummary(&request).to_string();
    for expected in [
        "rab=",
        "class=Background",
        "asymmetry=SymmetricBidirectional",
        "max=384000",
        "max_sdu_bits=12000",
        "subflows=1",
        "up_mode=Transparent",
    ] {
        assert!(text.contains(expected), "{expected} missing from {text}");
    }
}

#[test]
fn assignment_summary_lists_every_setup_item() {
    let assignment = Assignment {
        setup: vec![cs_request(), ps_request(64_000)],
        release: Vec::new(),
    };
    let text = AssignmentSummary(&assignment).to_string();
    assert_eq!(text.matches("rab=").count(), 2, "{text}");
    assert!(text.contains("up_mode=PredefinedSdu"), "{text}");
    assert!(text.contains("; "), "{text}");
}

#[test]
fn ue_bearer_setup_failure_names_cause_transaction_and_bearers() {
    use umts_rrc_schema::{information_elements as ie, pdu_definitions as pdu};
    let message = ULDCCHMessageType::radioBearerSetupFailure(pdu::RadioBearerSetupFailure::new(
        ie::RRCTransactionIdentifier(2),
        ie::FailureCauseWithProtErr::configurationUnsupported(()),
        Some(ie::RBIdentityList(vec![ie::RBIdentity(10)])),
        None,
    ));
    let text = UeFailure::from_message(&message).unwrap().to_string();
    assert!(
        text.starts_with("cause=configurationUnsupported transaction=2"),
        "{text}"
    );
    assert!(
        text.contains("potentially_successful_rbs=") && text.contains("10"),
        "{text}"
    );
}

#[test]
fn security_mode_failure_prints_a_unit_cause_by_name() {
    use umts_rrc_schema::{information_elements as ie, pdu_definitions as pdu};
    let message = ULDCCHMessageType::securityModeFailure(pdu::SecurityModeFailure::new(
        ie::RRCTransactionIdentifier(1),
        ie::FailureCauseWithProtErr::invalidConfiguration(()),
        None,
    ));
    assert_eq!(
        UeFailure::from_message(&message).unwrap().to_string(),
        "cause=invalidConfiguration transaction=1"
    );
}
