use std::collections::HashMap;

use axum::{
    Json,
    extract::State,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use axum_macros::debug_handler;
use k8s_openapi::api::core::v1::ConfigMap;
use kube::{Api, Client};
use log::{debug, error, info};
use serde_json::json;
use validator::Validate;

use super::{errors::CreateError, models::ObjectDefinition};
use crate::utils::list_param_generator;
use crate::{AppState, SYSTEM_NAMESPACE};

// For creation use POST
// For update use PUT. But the request has to carry the etag of the current version
// For delete use DELETE. The request has to carry the etag of the current version

#[debug_handler]
// Creates a new record in the repository.
pub async fn create_object_defn(
    State(state): State<AppState>,
    Json(body): Json<ObjectDefinition>,
) -> Response {
    debug!("Validating request body");

    if let Err(errors) = body.validate() {
        error!("Validation failed");
        return CreateError::InvalidRequest(errors).into_response();
    }

    info!("Creating object definition");

    let client = state.client;

    if let Err(err) = check_new(&body, client.clone()).await {
        error!("Error checking for new object definition: {}", err);
        return err.into_response();
    };

    Json(json!({"status": "success", "message": "Object definition created"})).into_response()
}

/// Check if the version is "new".
/// If it is then ensure that no existing configmap exists with the same org, app, namespace, and name as vapi/*
/// label selectors
/// If such an object definition exists, return an error.

async fn check_new(object_defn: &ObjectDefinition, client: Client) -> Result<(), CreateError> {
    // Check if version is "new"
    if object_defn.version != "new" {
        return Ok(());
    }

    let config_maps: Api<ConfigMap> = Api::namespaced(client, SYSTEM_NAMESPACE);

    let mut labels = HashMap::new();
    labels.insert("org".to_string(), object_defn.org.clone());
    labels.insert("app".to_string(), object_defn.app.clone());
    labels.insert("namespace".to_string(), object_defn.namespace.clone());
    labels.insert("name".to_string(), object_defn.name.clone());

    // Generate ListParams from labels
    let list_params = list_param_generator("vapi/", labels);

    let config_maps = match config_maps.list(&list_params).await {
        Ok(config_maps) => config_maps,
        Err(err) => {
            error!("Error listing config maps: {}", err);
            return Err(CreateError::ReadObjectDefinitions);
        }
    };

    if !config_maps.items.is_empty() {
        error!("Duplicate object definition found");
        return Err(CreateError::DuplicateObject);
    }

    Ok(())
}

async fn create_new() {
    // Create a new object definition with version "new"
}
