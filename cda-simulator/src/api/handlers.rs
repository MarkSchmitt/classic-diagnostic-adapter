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

//! API endpoint handlers.

use std::sync::Arc;

use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
};

use super::types::*;
use crate::{mdd::ParameterValue, simulator::SimulatorState};

/// GET / - Get simulator information
pub async fn get_info(State(state): State<Arc<SimulatorState>>) -> impl IntoResponse {
    Json(SimulatorInfo::from_state(&state))
}

/// GET /stats - Get statistics
pub async fn get_stats(State(state): State<Arc<SimulatorState>>) -> impl IntoResponse {
    let stats = state.get_stats().await;
    Json(StatsResponse::from(stats))
}

/// DELETE /stats - Reset statistics
pub async fn reset_stats(State(state): State<Arc<SimulatorState>>) -> impl IntoResponse {
    state.reset_stats().await;
    StatusCode::NO_CONTENT
}

/// GET /variant - Get current variant info
pub async fn get_variant(State(state): State<Arc<SimulatorState>>) -> impl IntoResponse {
    Json(VariantInfo {
        name: state.variant.name.clone(),
        is_base: state.variant.is_base,
        is_active: true,
    })
}

/// GET /services - List all services
pub async fn list_services(State(state): State<Arc<SimulatorState>>) -> impl IntoResponse {
    let services: Vec<ServiceInfo> = state
        .services
        .values()
        .map(ServiceInfo::from_definition)
        .collect();
    Json(services)
}

/// GET /services/:name - Get service details
pub async fn get_service(
    State(state): State<Arc<SimulatorState>>,
    Path(name): Path<String>,
) -> Result<impl IntoResponse, (StatusCode, Json<ErrorResponse>)> {
    let service = state.get_service_by_name(&name).ok_or_else(|| {
        (
            StatusCode::NOT_FOUND,
            Json(ErrorResponse::new(format!("Service not found: {name}"))),
        )
    })?;

    // Get overrides for this service
    let overrides = state.get_all_overrides().await;

    let parameters: Vec<ParameterInfo> = service
        .response_params
        .iter()
        .map(|param| {
            let override_value = overrides.get(&(service.name.clone(), param.name.clone()));
            ParameterInfo::from_parameter(param, override_value)
        })
        .collect();

    Ok(Json(ServiceDetailInfo {
        service: ServiceInfo::from_definition(service),
        parameters,
    }))
}

/// GET /services/:name/parameters - List parameters for a service
pub async fn list_parameters(
    State(state): State<Arc<SimulatorState>>,
    Path(name): Path<String>,
) -> Result<impl IntoResponse, (StatusCode, Json<ErrorResponse>)> {
    let service = state.get_service_by_name(&name).ok_or_else(|| {
        (
            StatusCode::NOT_FOUND,
            Json(ErrorResponse::new(format!("Service not found: {name}"))),
        )
    })?;

    let overrides = state.get_all_overrides().await;

    let parameters: Vec<ParameterInfo> = service
        .response_params
        .iter()
        .map(|param| {
            let override_value = overrides.get(&(service.name.clone(), param.name.clone()));
            ParameterInfo::from_parameter(param, override_value)
        })
        .collect();

    Ok(Json(parameters))
}

/// GET /services/:name/parameters/:param - Get parameter details
pub async fn get_parameter(
    State(state): State<Arc<SimulatorState>>,
    Path((service_name, param_name)): Path<(String, String)>,
) -> Result<impl IntoResponse, (StatusCode, Json<ErrorResponse>)> {
    let service = state.get_service_by_name(&service_name).ok_or_else(|| {
        (
            StatusCode::NOT_FOUND,
            Json(ErrorResponse::new(format!(
                "Service not found: {service_name}"
            ))),
        )
    })?;

    let param = service
        .response_params
        .iter()
        .find(|p| p.name == param_name)
        .ok_or_else(|| {
            (
                StatusCode::NOT_FOUND,
                Json(ErrorResponse::new(format!(
                    "Parameter not found: {param_name}"
                ))),
            )
        })?;

    let override_value = state.get_override(&service_name, &param_name).await;

    Ok(Json(ParameterInfo::from_parameter(
        param,
        override_value.as_ref(),
    )))
}

/// PUT /services/:name/parameters/:param - Set parameter override
pub async fn set_parameter(
    State(state): State<Arc<SimulatorState>>,
    Path((service_name, param_name)): Path<(String, String)>,
    Json(body): Json<SetParameterValue>,
) -> Result<impl IntoResponse, (StatusCode, Json<ErrorResponse>)> {
    // Verify service exists
    let service = state.get_service_by_name(&service_name).ok_or_else(|| {
        (
            StatusCode::NOT_FOUND,
            Json(ErrorResponse::new(format!(
                "Service not found: {service_name}"
            ))),
        )
    })?;

    // Verify parameter exists
    let param = service
        .response_params
        .iter()
        .find(|p| p.name == param_name)
        .ok_or_else(|| {
            (
                StatusCode::NOT_FOUND,
                Json(ErrorResponse::new(format!(
                    "Parameter not found: {param_name}"
                ))),
            )
        })?;

    // Store the physical value as the override
    state
        .set_override(
            &service_name,
            &param_name,
            ParameterValue::Float(body.value),
        )
        .await;

    tracing::info!(
        service = %service_name,
        parameter = %param_name,
        value = body.value,
        "Parameter override set"
    );

    // Return updated parameter info
    let override_value = state.get_override(&service_name, &param_name).await;
    Ok(Json(ParameterInfo::from_parameter(
        param,
        override_value.as_ref(),
    )))
}

/// DELETE /services/:name/parameters/:param - Remove parameter override
pub async fn delete_parameter_override(
    State(state): State<Arc<SimulatorState>>,
    Path((service_name, param_name)): Path<(String, String)>,
) -> Result<impl IntoResponse, (StatusCode, Json<ErrorResponse>)> {
    // Verify service and parameter exist
    let service = state.get_service_by_name(&service_name).ok_or_else(|| {
        (
            StatusCode::NOT_FOUND,
            Json(ErrorResponse::new(format!(
                "Service not found: {service_name}"
            ))),
        )
    })?;

    let _param = service
        .response_params
        .iter()
        .find(|p| p.name == param_name)
        .ok_or_else(|| {
            (
                StatusCode::NOT_FOUND,
                Json(ErrorResponse::new(format!(
                    "Parameter not found: {param_name}"
                ))),
            )
        })?;

    let removed = state.remove_override(&service_name, &param_name).await;

    if removed {
        tracing::info!(
            service = %service_name,
            parameter = %param_name,
            "Parameter override removed"
        );
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err((
            StatusCode::NOT_FOUND,
            Json(ErrorResponse::new("No override was set for this parameter")),
        ))
    }
}

/// GET /overrides - List all overrides
pub async fn list_overrides(State(state): State<Arc<SimulatorState>>) -> impl IntoResponse {
    let overrides = state.get_all_overrides().await;

    let override_list: Vec<OverrideInfo> = overrides
        .into_iter()
        .map(|((service, param), value)| OverrideInfo {
            service,
            parameter: param,
            value: value.as_f64(),
        })
        .collect();

    Json(OverrideList {
        count: override_list.len(),
        overrides: override_list,
    })
}

/// DELETE /overrides - Clear all overrides
pub async fn clear_overrides(State(state): State<Arc<SimulatorState>>) -> impl IntoResponse {
    state.clear_overrides().await;
    tracing::info!("All overrides cleared");
    StatusCode::NO_CONTENT
}
