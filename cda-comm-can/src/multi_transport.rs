/*
 * Copyright (c) 2025 The Contributors to Eclipse OpenSOVD (see CONTRIBUTORS)
 *
 * See the NOTICE file(s) distributed with this work for additional
 * information regarding copyright ownership.
 *
 * This program and the accompanying materials are made available under the
 * terms of the Apache License Version 2.0 which is available at
 * https://www.apache.org/licenses/LICENSE-2.0
 *
 * SPDX-License-Identifier: Apache-2.0
 */

//! Multi-transport gateway that can route UDS messages over `DoIP` or CAN.
//!
//! This module provides `MultiTransportGateway` which implements the `EcuGateway`
//! trait and can route messages to ECUs over multiple transports (`DoIP` and/or CAN).
//!
//! # Routing Strategy
//!
//! The gateway uses the following priority for routing:
//! 1. **`DoIP`** - If the ECU is reachable via `DoIP`, use `DoIP` (lower latency, higher bandwidth)
//! 2. **CAN** - Fall back to CAN if `DoIP` is unavailable for the ECU
//!
//! # Usage
//!
//! ```ignore
//! let gateway = MultiTransportGateway::new()
//!     .with_doip(doip_gateway)
//!     .with_can(can_gateway);
//! ```

use std::sync::Arc;

use cda_interfaces::{
    CanComParamProvider, DiagServiceError, DoipComParamProvider, EcuAddressProvider, EcuGateway,
    ServicePayload, TransmissionParameters, UdsResponse,
};
use tokio::sync::{RwLock, mpsc};

use crate::CanDiagGateway;

/// Identifies which transport is being used for an ECU.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransportType {
    /// Diagnostics over IP (Ethernet)
    DoIP,
    /// CAN bus with ISO-TP
    Can,
}

/// A gateway that can route diagnostic messages over multiple transports.
///
/// This gateway wraps both `DoIP` and CAN gateways and routes messages based on
/// ECU availability. `DoIP` is preferred when available due to its higher
/// bandwidth and lower latency.
pub struct MultiTransportGateway<T, D>
where
    T: EcuAddressProvider + CanComParamProvider,
    D: EcuGateway,
{
    /// Optional `DoIP` gateway
    doip_gateway: Option<D>,
    /// Optional CAN gateway
    can_gateway: Option<CanDiagGateway<T>>,
    /// ECU database reference (needed for address lookups)
    ecus: Arc<cda_interfaces::HashMap<String, RwLock<T>>>,
}

impl<T, D> MultiTransportGateway<T, D>
where
    T: EcuAddressProvider + CanComParamProvider + DoipComParamProvider,
    D: EcuGateway,
{
    /// Creates a new multi-transport gateway with the given ECU database.
    #[must_use]
    pub fn new(ecus: Arc<cda_interfaces::HashMap<String, RwLock<T>>>) -> Self {
        Self {
            doip_gateway: None,
            can_gateway: None,
            ecus,
        }
    }

    /// Adds a `DoIP` gateway to this multi-transport gateway.
    #[must_use]
    pub fn with_doip(mut self, gateway: D) -> Self {
        self.doip_gateway = Some(gateway);
        self
    }

    /// Adds a CAN gateway to this multi-transport gateway.
    #[must_use]
    pub fn with_can(mut self, gateway: CanDiagGateway<T>) -> Self {
        self.can_gateway = Some(gateway);
        self
    }

    /// Returns whether `DoIP` transport is configured.
    #[must_use]
    pub fn has_doip(&self) -> bool {
        self.doip_gateway.is_some()
    }

    /// Returns whether CAN transport is configured.
    #[must_use]
    pub fn has_can(&self) -> bool {
        self.can_gateway.is_some()
    }

    /// Determines which transport to use for a given ECU.
    ///
    /// Returns the transport type and whether the ECU is online on that transport.
    async fn select_transport(&self, ecu_name: &str, logical_addr: u16) -> Option<TransportType> {
        // First, try DoIP (preferred for higher bandwidth)
        if let Some(ref doip) = self.doip_gateway
            && doip
                .get_gateway_network_address(logical_addr)
                .await
                .is_some()
        {
            tracing::debug!(
                ecu = %ecu_name,
                logical_addr = logical_addr,
                transport = "DoIP",
                "Selected DoIP transport for ECU"
            );
            return Some(TransportType::DoIP);
        }

        // Fall back to CAN
        if let Some(ref can) = self.can_gateway
            && can
                .get_gateway_network_address(logical_addr)
                .await
                .is_some()
        {
            tracing::debug!(
                ecu = %ecu_name,
                logical_addr = logical_addr,
                transport = "CAN",
                "Selected CAN transport for ECU"
            );
            return Some(TransportType::Can);
        }

        tracing::debug!(
            ecu = %ecu_name,
            logical_addr = logical_addr,
            "No transport available for ECU"
        );
        None
    }

    /// Returns statistics about transport availability.
    pub async fn transport_stats(&self) -> TransportStats {
        let mut stats = TransportStats::default();

        if self.doip_gateway.is_some() {
            stats.doip_configured = true;
        }

        if let Some(ref can) = self.can_gateway {
            stats.can_configured = true;
            stats.can_connections = can.connection_count().await;
            stats.can_discovered = can.discovered_count().await;
        }

        stats
    }
}

/// Statistics about transport configuration and connectivity.
#[derive(Debug, Default, Clone)]
pub struct TransportStats {
    /// Whether `DoIP` transport is configured
    pub doip_configured: bool,
    /// Whether CAN transport is configured
    pub can_configured: bool,
    /// Number of CAN connections configured
    pub can_connections: usize,
    /// Number of CAN ECUs discovered
    pub can_discovered: usize,
}

impl<T, D> EcuGateway for MultiTransportGateway<T, D>
where
    T: EcuAddressProvider + CanComParamProvider + DoipComParamProvider,
    D: EcuGateway,
{
    async fn get_gateway_network_address(&self, logical_address: u16) -> Option<String> {
        // Try DoIP first
        if let Some(ref doip) = self.doip_gateway
            && let Some(addr) = doip.get_gateway_network_address(logical_address).await
        {
            return Some(format!("doip://{addr}"));
        }

        // Try CAN
        if let Some(ref can) = self.can_gateway
            && let Some(addr) = can.get_gateway_network_address(logical_address).await
        {
            return Some(format!("can://{addr}"));
        }

        None
    }

    #[tracing::instrument(skip_all, fields(
        ecu = %transmission_params.ecu_name,
        gateway_addr = transmission_params.gateway_address
    ))]
    async fn send(
        &self,
        transmission_params: TransmissionParameters,
        message: ServicePayload,
        response_sender: mpsc::Sender<Result<Option<UdsResponse>, DiagServiceError>>,
        expect_uds_reply: bool,
    ) -> Result<(), DiagServiceError> {
        let transport = self
            .select_transport(
                &transmission_params.ecu_name,
                transmission_params.gateway_address,
            )
            .await
            .ok_or_else(|| DiagServiceError::EcuOffline(transmission_params.ecu_name.clone()))?;

        match transport {
            TransportType::DoIP => {
                let doip = self.doip_gateway.as_ref().ok_or_else(|| {
                    DiagServiceError::EcuOffline(transmission_params.ecu_name.clone())
                })?;
                tracing::debug!(transport = "DoIP", "Routing message via DoIP");
                doip.send(
                    transmission_params,
                    message,
                    response_sender,
                    expect_uds_reply,
                )
                .await
            }
            TransportType::Can => {
                let can = self.can_gateway.as_ref().ok_or_else(|| {
                    DiagServiceError::EcuOffline(transmission_params.ecu_name.clone())
                })?;
                tracing::debug!(transport = "CAN", "Routing message via CAN");
                can.send(
                    transmission_params,
                    message,
                    response_sender,
                    expect_uds_reply,
                )
                .await
            }
        }
    }

    async fn ecu_online<E: EcuAddressProvider>(
        &self,
        ecu_name: &str,
        ecu_db: &RwLock<E>,
    ) -> Result<(), DiagServiceError> {
        // Check DoIP first
        if let Some(ref doip) = self.doip_gateway
            && doip.ecu_online(ecu_name, ecu_db).await.is_ok()
        {
            return Ok(());
        }

        // Check CAN
        if let Some(ref can) = self.can_gateway
            && can.ecu_online(ecu_name, ecu_db).await.is_ok()
        {
            return Ok(());
        }

        Err(DiagServiceError::EcuOffline(ecu_name.to_owned()))
    }
}

impl<T, D> Clone for MultiTransportGateway<T, D>
where
    T: EcuAddressProvider + CanComParamProvider,
    D: EcuGateway,
{
    fn clone(&self) -> Self {
        Self {
            doip_gateway: self.doip_gateway.clone(),
            can_gateway: self.can_gateway.clone(),
            ecus: Arc::clone(&self.ecus),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_transport_type_debug() {
        assert_eq!(format!("{:?}", TransportType::DoIP), "DoIP");
        assert_eq!(format!("{:?}", TransportType::Can), "Can");
    }
}
