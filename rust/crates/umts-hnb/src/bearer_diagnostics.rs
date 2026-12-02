// SPDX-License-Identifier: AGPL-3.0-or-later

use std::fmt::{self, Write as _};
use umts_iuh::ranap::rab::{Assignment, SetupOrModify, qos};
use umts_rrc::capabilities::{
    CapabilityReport, hsdpa::FddHsdpa, hsupa::FddHsupa, rel99::Rel99Limits,
};
use umts_rrc_schema::{
    class_definitions::ULDCCHMessageType,
    information_elements::{
        FailureCauseWithProtErr, InterRATHOFailureCause, ProtocolErrorMoreInformation,
        RBIdentityList,
    },
};

pub(crate) struct CapabilitySummary<'a>(pub &'a CapabilityReport);

impl fmt::Display for CapabilitySummary<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let report = self.0;
        match report.hsdpa() {
            FddHsdpa::Supported(category) => write!(f, "hsdpa=cat{}", category.value())?,
            other => write!(f, "hsdpa={other:?}")?,
        }
        if let Some(category) = report.hsdpa_qam64() {
            write!(f, " hsdpa_64qam=cat{}", category.value())?;
        }
        if let Some(dual) = report.hsdpa_dual_cell() {
            write!(f, " dual_cell={dual:?}")?;
        }
        match report.hsupa() {
            FddHsupa::Supported(category) => write!(f, " hsupa={category:?}")?,
            other => write!(f, " hsupa={other:?}")?,
        }
        match report.simultaneous_dch() {
            Some(simultaneous) => write!(f, " simultaneous_dch={simultaneous:?}")?,
            None => f.write_str(" simultaneous_dch=none")?,
        }
        match Rel99Limits::from_report(report) {
            Ok(limits) => write!(
                f,
                " dl_codes={} dl_physical_bits={} ul_physical_bits={} sf512={} \
                 dl_transport_bits={} ul_transport_bits={} dl_tfc={} ul_tfc={} \
                 am_entities={} am_window={} am_buffer_bytes={}",
                limits.downlink_codes,
                limits.downlink_physical_bits,
                limits.uplink_physical_bits,
                limits.sf512,
                limits.downlink.transport_bits,
                limits.uplink.transport_bits,
                limits.downlink.combinations,
                limits.uplink.combinations,
                limits.am_entities,
                limits.am_window,
                limits.am_buffer_bytes,
            ),
            Err(error) => write!(f, " rel99_limits=Err({error:?})"),
        }
    }
}

pub(crate) struct AssignmentSummary<'a>(pub &'a Assignment);

impl fmt::Display for AssignmentSummary<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut separator = "";
        for item in &self.0.setup {
            write!(f, "{separator}{}", SetupSummary(item))?;
            separator = "; ";
        }
        for item in &self.0.release {
            write!(
                f,
                "{separator}release rab={} cause={:?}",
                item.id.get(),
                item.cause
            )?;
            separator = "; ";
        }
        if separator.is_empty() {
            f.write_str("empty")?;
        }
        Ok(())
    }
}

pub(crate) struct SetupSummary<'a>(pub &'a SetupOrModify);

impl fmt::Display for SetupSummary<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let first = &self.0.first;
        write!(f, "rab={}", first.id.get())?;
        if let Some(nas) = first.nas_synchronization_value() {
            write!(f, " nas_sync={nas}")?;
        }
        match &first.parameters {
            Some(parameters) => write!(f, " {}", ParametersSummary(parameters))?,
            None => f.write_str(" parameters=none")?,
        }
        match &first.user_plane {
            Some(user_plane) => write!(
                f,
                " up_mode={:?} up_versions={:#06x}",
                user_plane.mode,
                user_plane.version_mask()
            )?,
            None => f.write_str(" user_plane=none")?,
        }
        if first.transport.is_none() {
            f.write_str(" transport=none")?;
        }
        if first.handover.is_some() {
            f.write_str(" handover=present")?;
        }
        Ok(())
    }
}

struct ParametersSummary<'a>(&'a qos::Parameters);

impl fmt::Display for ParametersSummary<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let parameters = self.0;
        write!(
            f,
            "class={:?} asymmetry={:?} max_root={:?}",
            parameters.traffic_class,
            parameters.asymmetry,
            parameters.maximum.values().collect::<Vec<_>>(),
        )?;
        match parameters.effective_maximum() {
            Ok(rates) => write!(f, " max={}", RatesSummary(rates))?,
            Err(error) => write!(f, " max=Err({error:?})")?,
        }
        match parameters.effective_guaranteed() {
            Ok(Some(rates)) => write!(f, " guaranteed={}", RatesSummary(rates))?,
            Ok(None) => (),
            Err(error) => write!(f, " guaranteed=Err({error:?})")?,
        }
        for (ie, error) in parameters.ignored_rate_extensions() {
            write!(f, " ignored_rate_ie={ie}({error:?})")?;
        }
        write!(
            f,
            " order={:?} max_sdu_bits={}",
            parameters.delivery_order,
            parameters.maximum_sdu_bits.get()
        )?;
        if let Some(delay) = parameters.transfer_delay {
            write!(f, " transfer_delay_ms={delay}")?;
        }
        if let Ok(signalling) = parameters.signalling()
            && signalling
        {
            f.write_str(" signalling_indication")?;
        }
        let subflows = parameters.subflows.as_slice();
        write!(
            f,
            " subflows={} combinations={}",
            subflows.len(),
            parameters.combination_count()
        )?;
        for (index, flow) in subflows.iter().enumerate() {
            let mut text = format!(
                " sf{index}=[delivery={:?} residual={}e-{}",
                flow.delivery,
                flow.residual_error.mantissa(),
                flow.residual_error.exponent()
            );
            if let Some(sdu) = &flow.sdu_error {
                let _ = write!(text, " sdu_error={}e-{}", sdu.mantissa(), sdu.exponent());
            }
            if let Some(formats) = &flow.formats {
                let _ = write!(text, " formats={}", formats.as_slice().len());
            }
            text.push(']');
            f.write_str(&text)?;
        }
        let unknown: Vec<_> = parameters.unknown_extension_ies().map(|ie| ie.id).collect();
        if !unknown.is_empty() {
            write!(f, " unknown_extensions={unknown:?}")?;
        }
        Ok(())
    }
}

struct RatesSummary(qos::Rates);

impl fmt::Display for RatesSummary {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.0 {
            qos::Rates::Symmetric { both } => write!(f, "{both}"),
            qos::Rates::Downlink(value) => write!(f, "dl:{value}/ul:none"),
            qos::Rates::Uplink(value) => write!(f, "dl:none/ul:{value}"),
            qos::Rates::Asymmetric { downlink, uplink } => write!(f, "dl:{downlink}/ul:{uplink}"),
        }
    }
}

pub(crate) fn rejected_assignment(
    stage: &'static str,
    pending: &crate::rab_handoff::PendingRabAssignment,
    error: &dyn fmt::Debug,
    radio: &crate::signalling::CommonSignalling,
) -> String {
    let request = pending.request();
    let key = request.key();
    let capabilities = radio.capabilities(key).map_or_else(
        || "not received".to_owned(),
        |report| CapabilitySummary(report).to_string(),
    );
    format!(
        "RAB {stage} rejected: key={key:?} domain={:?} context={:?} serial={} cause_to_core=failure-in-the-radio-interface-procedure error={error:?} request=[{}] ue=[{capabilities}]",
        request.domain(),
        request.context(),
        request.serial(),
        AssignmentSummary(pending.assignment()),
    )
}

pub(crate) enum UeFailure<'a> {
    Cause {
        transaction: Option<u8>,
        cause: &'a FailureCauseWithProtErr,
        potentially_successful: Option<&'a RBIdentityList>,
    },
    Status(&'a ProtocolErrorMoreInformation),
    InterRat(Option<&'a InterRATHOFailureCause>),
}

impl<'a> UeFailure<'a> {
    pub(crate) fn from_message(message: &'a ULDCCHMessageType) -> Option<Self> {
        use ULDCCHMessageType as M;
        let cause = |transaction: Option<u8>, cause, potentially_successful| {
            Some(Self::Cause {
                transaction,
                cause,
                potentially_successful,
            })
        };
        match message {
            M::radioBearerSetupFailure(m) => cause(
                Some(m.rrc_transaction_identifier.0),
                &m.failure_cause,
                m.potentially_succesful_bearer_list.as_ref(),
            ),
            M::radioBearerReconfigurationFailure(m) => cause(
                Some(m.rrc_transaction_identifier.0),
                &m.failure_cause,
                m.potentially_succesful_bearer_list.as_ref(),
            ),
            M::radioBearerReleaseFailure(m) => cause(
                Some(m.rrc_transaction_identifier.0),
                &m.failure_cause,
                m.potentially_succesful_bearer_list.as_ref(),
            ),
            M::physicalChannelReconfigurationFailure(m) => cause(
                m.rrc_transaction_identifier.as_ref().map(|id| id.0),
                &m.failure_cause,
                None,
            ),
            M::transportChannelReconfigurationFailure(m) => {
                cause(Some(m.rrc_transaction_identifier.0), &m.failure_cause, None)
            }
            M::transportFormatCombinationControlFailure(m) => {
                cause(Some(m.rrc_transaction_identifier.0), &m.failure_cause, None)
            }
            M::securityModeFailure(m) => {
                cause(Some(m.rrc_transaction_identifier.0), &m.failure_cause, None)
            }
            M::utranMobilityInformationFailure(m) => {
                cause(Some(m.rrc_transaction_identifier.0), &m.failure_cause, None)
            }
            M::activeSetUpdateFailure(m) => {
                cause(Some(m.rrc_transaction_identifier.0), &m.failure_cause, None)
            }
            M::measurementControlFailure(m) => {
                cause(Some(m.rrc_transaction_identifier.0), &m.failure_cause, None)
            }
            M::rrcStatus(m) => Some(Self::Status(&m.protocol_error_information)),
            M::handoverFromUTRANFailure(m) => {
                Some(Self::InterRat(m.inter_rat_ho_failure_cause.as_ref()))
            }
            _ => None,
        }
    }
}

impl fmt::Display for UeFailure<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Cause {
                transaction,
                cause,
                potentially_successful,
            } => {
                let cause = format!("{cause:?}").replace("(())", "");
                write!(f, "cause={cause}")?;
                if let Some(transaction) = transaction {
                    write!(f, " transaction={transaction}")?;
                }
                if let Some(bearers) = potentially_successful {
                    write!(f, " potentially_successful_rbs={bearers:?}")?;
                }
                Ok(())
            }
            Self::Status(information) => write!(f, "protocol_error={information:?}"),
            Self::InterRat(Some(cause)) => write!(f, "inter_rat_cause={cause:?}"),
            Self::InterRat(None) => f.write_str("inter_rat_cause=none"),
        }
    }
}

#[cfg(test)]
mod tests;
