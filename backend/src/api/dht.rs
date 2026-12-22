use axum::{
    extract::{Json, Path},
    routing::{get, post},
    Router,
};
use serde_json::json;
use std::sync::Arc;
use crate::{AppState, Command};

#[derive(serde::Deserialize)]
pub struct DhtPutRequest {
    pub key: String,
    pub value: String,
}

pub fn routes(state: Arc<AppState>) -> Router {
    Router::new()
        .route("/api/profile", get({
            let s = Arc::clone(&state);
            move || async move {
                let profiles = s.profiles.lock().unwrap().clone();
                Json(profiles)
            }
        }))
        .route("/api/dht/put", post({
            let s = Arc::clone(&state);
            move |Json(payload): Json<DhtPutRequest>| {
                let s = Arc::clone(&s);
                async move {
                    eprintln!("[API] DHT PUT Request: {} = {}", payload.key, payload.value);
                    let _ = s.command_tx.send(Command::PutRecord {
                        key: payload.key.clone(),
                        value: payload.value.clone(),
                    }).await;

                    if payload.key.starts_with("profile:") {
                        let mut p = s.profiles.lock().unwrap();
                        p.insert(payload.key, payload.value);
                    } else if payload.key.starts_with("job:") {
                        let mut j = s.jobs.lock().unwrap();
                        j.insert(payload.key, payload.value);
                    }

                    Json(json!({ "status": "sent to protocol swarm" }))
                }
            }
        }))
        .route("/api/dht/get/:key", get({
            let s = Arc::clone(&state);
            move |Path(key): Path<String>| async move {
                // Truthful read-back over locally cached maps first (profiles, then jobs).
                // Returns 404-style JSON when the key is unknown so callers stop masking misses as success.
                if let Some(v) = s.profiles.lock().unwrap().get(&key).cloned() {
                    Json(json!({ "key": key, "value": v, "source": "profiles" }))
                } else if let Some(v) = s.jobs.lock().unwrap().get(&key).cloned() {
                    Json(json!({ "key": key, "value": v, "source": "jobs" }))
                } else {
                    Json(json!({ "key": key, "value": null, "error": "not_found" }))
                }
            }
        }))
}
