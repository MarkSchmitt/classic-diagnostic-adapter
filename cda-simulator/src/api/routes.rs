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

//! API route definitions.

use std::sync::Arc;

use axum::{Router, routing};

use super::handlers;
use crate::simulator::SimulatorState;

/// Create the API router with all routes
pub fn create_router(state: Arc<SimulatorState>) -> Router {
    Router::new()
        // Simulator info and stats
        .route("/", routing::get(handlers::get_info))
        .route(
            "/stats",
            routing::get(handlers::get_stats).delete(handlers::reset_stats),
        )
        // Variant info
        .route("/variant", routing::get(handlers::get_variant))
        // Services
        .route("/services", routing::get(handlers::list_services))
        .route("/services/{name}", routing::get(handlers::get_service))
        .route(
            "/services/{name}/parameters",
            routing::get(handlers::list_parameters),
        )
        .route(
            "/services/{name}/parameters/{param}",
            routing::get(handlers::get_parameter)
                .put(handlers::set_parameter)
                .delete(handlers::delete_parameter_override),
        )
        // Overrides
        .route(
            "/overrides",
            routing::get(handlers::list_overrides).delete(handlers::clear_overrides),
        )
        .with_state(state)
}
