// src/lib.rs
//
// A minimal, fast webhook receiver for Cloudflare Workers (Rust/WASM).
// Validates method, reads JSON or raw body, logs it, responds immediately.

use worker::*;

#[event(fetch)]
async fn main(req: Request, _env: Env, _ctx: Context) -> Result<Response> {
    match req.method() {
        Method::Post => handle_webhook(req).await,
        Method::Get => Response::ok("Webhook alive. POST here."),
        _ => Response::error("Method Not Allowed", 405),
    }
}

async fn handle_webhook(mut req: Request) -> Result<Response> {
    let body_result: std::result::Result<serde_json::Value, _> = req.json().await;

    match body_result {
        Ok(json) => {
            console_log!("Webhook JSON: {}", json);
            Response::from_json(&serde_json::json!({ "status": "ok", "echo": json }))
        }
        Err(_) => {
            let text = req.text().await.unwrap_or_default();
            console_log!("Webhook raw: {}", text);
            Response::from_json(&serde_json::json!({ "status": "ok", "echo": text }))
        }
    }
}