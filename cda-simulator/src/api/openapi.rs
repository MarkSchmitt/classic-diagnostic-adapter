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

//! OpenAPI specification configuration.

use serde_json::{Value, json};

/// Build the OpenAPI specification
pub fn build_openapi_spec() -> Value {
    json!({
        "openapi": "3.1.0",
        "info": {
            "title": "CDA Simulator - MDD-based ECU Simulator",
            "version": "0.1.0",
            "summary": "A simulator that emulates any ECU defined by an MDD file.",
            "description": concat!(
                "## Overview\n\n",
                "This API allows you to:\n",
                "- View simulator information and statistics\n",
                "- List available services and their parameters (all from MDD)\n",
                "- Override parameter values for testing\n",
                "- Monitor and control the simulated ECU\n\n",
                "## Value Format\n\n",
                "All values use **physical units**. ",
                "Conversions are applied automatically based on ",
                "the MDD's computational methods (CompuMethod).",
            ),
            "contact": {
                "name": "Eclipse OpenSOVD",
                "url": "https://github.com/eclipse-opensovd/classic-diagnostic-adapter/",
                "email": "opensovd-dev@eclipse.org"
            },
            "license": {
                "name": "Apache 2.0",
                "identifier": "Apache-2.0"
            }
        },
        "servers": [
            {
                "url": "http://localhost:8080",
                "description": "Local development server"
            }
        ],
        "tags": [
            {"name": "Simulator", "description": "Simulator information and control"},
            {"name": "Services", "description": "MDD service definitions and parameters"},
            {"name": "Overrides", "description": "Parameter value overrides"}
        ],
        "paths": {
            "/": {
                "get": {
                    "tags": ["Simulator"],
                    "summary": "Get simulator information",
                    "operationId": "getInfo",
                    "responses": {
                        "200": {
                            "description": "Simulator information",
                            "content": {
                                "application/json": {
                                    "schema": {"$ref": "#/components/schemas/SimulatorInfo"}
                                }
                            }
                        }
                    }
                }
            },
            "/stats": {
                "get": {
                    "tags": ["Simulator"],
                    "summary": "Get request/response statistics",
                    "operationId": "getStats",
                    "responses": {
                        "200": {
                            "description": "Statistics",
                            "content": {
                                "application/json": {
                                    "schema": {"$ref": "#/components/schemas/StatsResponse"}
                                }
                            }
                        }
                    }
                },
                "delete": {
                    "tags": ["Simulator"],
                    "summary": "Reset statistics",
                    "operationId": "resetStats",
                    "responses": {
                        "204": {"description": "Statistics reset"}
                    }
                }
            },
            "/variant": {
                "get": {
                    "tags": ["Simulator"],
                    "summary": "Get current variant info",
                    "operationId": "getVariant",
                    "responses": {
                        "200": {
                            "description": "Current variant",
                            "content": {
                                "application/json": {
                                    "schema": {"$ref": "#/components/schemas/VariantInfo"}
                                }
                            }
                        }
                    }
                }
            },
            "/services": {
                "get": {
                    "tags": ["Services"],
                    "summary": "List all services from MDD",
                    "operationId": "listServices",
                    "responses": {
                        "200": {
                            "description": "List of services",
                            "content": {
                                "application/json": {
                                    "schema": {
                                        "type": "array",
                                        "items": {"$ref": "#/components/schemas/ServiceInfo"}
                                    }
                                }
                            }
                        }
                    }
                }
            },
            "/services/{name}": {
                "get": {
                    "tags": ["Services"],
                    "summary": "Get service details with parameters",
                    "operationId": "getService",
                    "parameters": [
                        {
                            "name": "name",
                            "in": "path",
                            "required": true,
                            "schema": {"type": "string"},
                            "description": "Service name from MDD"
                        }
                    ],
                    "responses": {
                        "200": {
                            "description": "Service details",
                            "content": {
                                "application/json": {
                                    "schema": {"$ref": "#/components/schemas/ServiceDetailInfo"}
                                }
                            }
                        },
                        "404": {
                            "description": "Service not found",
                            "content": {
                                "application/json": {
                                    "schema": {"$ref": "#/components/schemas/ErrorResponse"}
                                }
                            }
                        }
                    }
                }
            },
            "/services/{name}/parameters": {
                "get": {
                    "tags": ["Services"],
                    "summary": "List parameters for a service",
                    "operationId": "listParameters",
                    "parameters": [
                        {
                            "name": "name",
                            "in": "path",
                            "required": true,
                            "schema": {"type": "string"},
                            "description": "Service name"
                        }
                    ],
                    "responses": {
                        "200": {
                            "description": "List of parameters",
                            "content": {
                                "application/json": {
                                    "schema": {
                                        "type": "array",
                                        "items": {"$ref": "#/components/schemas/ParameterInfo"}
                                    }
                                }
                            }
                        },
                        "404": {
                            "description": "Service not found"
                        }
                    }
                }
            },
            "/services/{name}/parameters/{param}": {
                "get": {
                    "tags": ["Services"],
                    "summary": "Get parameter details",
                    "operationId": "getParameter",
                    "parameters": [
                        {
                            "name": "name",
                            "in": "path",
                            "required": true,
                            "schema": {"type": "string"}
                        },
                        {
                            "name": "param",
                            "in": "path",
                            "required": true,
                            "schema": {"type": "string"}
                        }
                    ],
                    "responses": {
                        "200": {
                            "description": "Parameter details",
                            "content": {
                                "application/json": {
                                    "schema": {"$ref": "#/components/schemas/ParameterInfo"}
                                }
                            }
                        },
                        "404": {"description": "Service or parameter not found"}
                    }
                },
                "put": {
                    "tags": ["Overrides"],
                    "summary": "Set parameter override (physical value)",
                    "operationId": "setParameter",
                    "parameters": [
                        {
                            "name": "name",
                            "in": "path",
                            "required": true,
                            "schema": {"type": "string"}
                        },
                        {
                            "name": "param",
                            "in": "path",
                            "required": true,
                            "schema": {"type": "string"}
                        }
                    ],
                    "requestBody": {
                        "required": true,
                        "content": {
                            "application/json": {
                                "schema": {"$ref": "#/components/schemas/SetParameterValue"}
                            }
                        }
                    },
                    "responses": {
                        "200": {
                            "description": "Updated parameter",
                            "content": {
                                "application/json": {
                                    "schema": {"$ref": "#/components/schemas/ParameterInfo"}
                                }
                            }
                        },
                        "404": {"description": "Service or parameter not found"}
                    }
                },
                "delete": {
                    "tags": ["Overrides"],
                    "summary": "Remove parameter override",
                    "operationId": "deleteParameterOverride",
                    "parameters": [
                        {
                            "name": "name",
                            "in": "path",
                            "required": true,
                            "schema": {"type": "string"}
                        },
                        {
                            "name": "param",
                            "in": "path",
                            "required": true,
                            "schema": {"type": "string"}
                        }
                    ],
                    "responses": {
                        "204": {"description": "Override removed"},
                        "404": {"description": "No override set"}
                    }
                }
            },
            "/overrides": {
                "get": {
                    "tags": ["Overrides"],
                    "summary": "List all active overrides",
                    "operationId": "listOverrides",
                    "responses": {
                        "200": {
                            "description": "List of overrides",
                            "content": {
                                "application/json": {
                                    "schema": {"$ref": "#/components/schemas/OverrideList"}
                                }
                            }
                        }
                    }
                },
                "delete": {
                    "tags": ["Overrides"],
                    "summary": "Clear all overrides",
                    "operationId": "clearOverrides",
                    "responses": {
                        "204": {"description": "All overrides cleared"}
                    }
                }
            }
        },
        "components": {
            "schemas": {
                "SimulatorInfo": {
                    "type": "object",
                    "properties": {
                        "ecu_name": {"type": "string", "description": "ECU name from MDD"},
                        "mdd_path": {"type": "string", "description": "Path to loaded MDD file"},
                        "variant": {"type": "string", "description": "Active variant name"},
                        "interface": {"type": "string", "description": "CAN interface"},
                        "request_id": {"type": "string", "description": "CAN request ID (hex)"},
                        "response_id": {"type": "string", "description": "CAN response ID (hex)"},
                        "service_count": {"type": "integer", "description": "Number of services"}
                    }
                },
                "StatsResponse": {
                    "type": "object",
                    "properties": {
                        "requests_received": {"type": "integer"},
                        "responses_sent": {"type": "integer"},
                        "errors": {"type": "integer"},
                        "unsupported_services": {"type": "integer"}
                    }
                },
                "VariantInfo": {
                    "type": "object",
                    "properties": {
                        "name": {"type": "string"},
                        "is_base": {"type": "boolean"},
                        "is_active": {"type": "boolean"}
                    }
                },
                "ServiceInfo": {
                    "type": "object",
                    "properties": {
                        "name": {"type": "string", "description": "Service name from MDD"},
                        "sid": {"type": "string", "description": "Service ID (hex)"},
                        "sub_function": {
                            "type": "string",
                            "nullable": true,
                            "description": "DID/LID (hex)"
                        },
                        "description": {"type": "string", "nullable": true},
                        "is_multiframe": {"type": "boolean"},
                        "parameter_count": {"type": "integer"}
                    }
                },
                "ServiceDetailInfo": {
                    "type": "object",
                    "properties": {
                        "service": {"$ref": "#/components/schemas/ServiceInfo"},
                        "parameters": {
                            "type": "array",
                            "items": {"$ref": "#/components/schemas/ParameterInfo"}
                        }
                    }
                },
                "ParameterInfo": {
                    "type": "object",
                    "properties": {
                        "name": {"type": "string", "description": "Parameter name from MDD"},
                        "byte_position": {"type": "integer"},
                        "bit_length": {"type": "integer"},
                        "current_value": {
                            "type": "number",
                            "description": "Current physical value"
                        },
                        "raw_value": {"type": "integer", "description": "Current raw value"},
                        "unit": {
                            "type": "string",
                            "nullable": true,
                            "description": "Unit from MDD"
                        },
                        "conversion": {"$ref": "#/components/schemas/ConversionInfo"},
                        "has_override": {"type": "boolean"}
                    }
                },
                "ConversionInfo": {
                    "type": "object",
                    "nullable": true,
                    "properties": {
                        "category": {
                            "type": "string",
                            "description": "Linear, Identical, TextTable, etc."
                        },
                        "multiplier": {"type": "number", "nullable": true},
                        "offset": {"type": "number", "nullable": true}
                    }
                },
                "SetParameterValue": {
                    "type": "object",
                    "required": ["value"],
                    "properties": {
                        "value": {
                            "type": "number",
                            "description": "Physical value (auto-converted)"
                        }
                    }
                },
                "OverrideList": {
                    "type": "object",
                    "properties": {
                        "count": {"type": "integer"},
                        "overrides": {
                            "type": "array",
                            "items": {"$ref": "#/components/schemas/OverrideInfo"}
                        }
                    }
                },
                "OverrideInfo": {
                    "type": "object",
                    "properties": {
                        "service": {"type": "string"},
                        "parameter": {"type": "string"},
                        "value": {"type": "number"}
                    }
                },
                "ErrorResponse": {
                    "type": "object",
                    "properties": {
                        "error": {"type": "string"}
                    }
                }
            }
        }
    })
}
