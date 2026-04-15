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

//! REST API for the ECU simulator with OpenAPI/Swagger support.

mod handlers;
mod openapi;
mod routes;
mod types;

use std::sync::Arc;

use axum::{Json, routing};
pub use routes::create_router;
pub use types::*;

use crate::simulator::SimulatorState;

/// Swagger UI route
pub const SWAGGER_UI_ROUTE: &str = "/swagger-ui";
/// OpenAPI JSON route
pub const OPENAPI_JSON_ROUTE: &str = "/openapi.json";

/// Launch the REST API server
pub async fn launch_api_server(
    address: &str,
    port: u16,
    state: Arc<SimulatorState>,
) -> Result<(), crate::error::SimulatorError> {
    let listen_addr = format!("{address}:{port}");

    // Build OpenAPI spec
    let openapi_spec = openapi::build_openapi_spec();

    // Build the router
    let app = create_router(Arc::clone(&state))
        .route(
            OPENAPI_JSON_ROUTE,
            routing::get(move || async move { Json(openapi_spec.clone()) }),
        )
        .route(SWAGGER_UI_ROUTE, routing::get(swagger_ui_html));

    tracing::info!(address = %listen_addr, "Starting REST API server");

    let listener = tokio::net::TcpListener::bind(&listen_addr)
        .await
        .map_err(|e| crate::error::SimulatorError::ApiServer(e.to_string()))?;

    axum::serve(listener, app)
        .await
        .map_err(|e| crate::error::SimulatorError::ApiServer(e.to_string()))?;

    Ok(())
}

/// Serve Swagger UI HTML
async fn swagger_ui_html() -> axum::response::Html<&'static str> {
    axum::response::Html(SWAGGER_UI_HTML)
}

/// Embedded Swagger UI HTML
const SWAGGER_UI_HTML: &str = r#"<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>CDA Simulator API</title>
    <link rel="stylesheet" type="text/css"
      href="https://unpkg.com/swagger-ui-dist@5/swagger-ui.css">
</head>
<body>
    <div id="swagger-ui"></div>
    <script src="https://unpkg.com/swagger-ui-dist@5/swagger-ui-bundle.js"></script>
    <script>
        window.onload = function() {
            SwaggerUIBundle({
                url: "/openapi.json",
                dom_id: '#swagger-ui',
                presets: [
                    SwaggerUIBundle.presets.apis,
                    SwaggerUIBundle.SwaggerUIStandalonePreset
                ],
                layout: "BaseLayout"
            });
        };
    </script>
</body>
</html>"#;
