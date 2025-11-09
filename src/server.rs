use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::env;
use std::path::PathBuf;
use std::process::Stdio;
use std::sync::Arc;
use tokio::io::AsyncReadExt;
use tokio::process::Command;
use warp::{http::Method, Filter};

#[derive(Debug, Deserialize)]
struct EmbedRequest {
    text: String,
}

#[derive(Debug, Serialize)]
struct EmbedResponse {
    n_embedding: usize,
    embedding: Vec<f64>,
}

#[derive(Debug, Serialize)]
struct ErrorResponse {
    error: String,
}

#[derive(Debug, Serialize)]
struct HealthResponse {
    status: String,
    model: String,
    wasm: String,
}

struct AppState {
    wasm_path: PathBuf,
    model_path: PathBuf,
    work_dir: PathBuf,
}

impl AppState {
    fn new(wasm_path: PathBuf, model_path: PathBuf) -> Self {
        let work_dir = wasm_path
            .parent()
            .unwrap_or_else(|| std::path::Path::new("."))
            .to_path_buf();

        Self {
            wasm_path,
            model_path,
            work_dir,
        }
    }

    async fn generate_embedding(&self, text: &str) -> Result<EmbedResponse> {
        // Build WasmEdge command
        let model_name = "default";
        let preload_arg = format!(
            "{}:GGML:AUTO:{}",
            model_name,
            self.model_path.display()
        );

        let mut child = Command::new("wasmedge")
            .arg("--dir")
            .arg(".:.")
            .arg("--nn-preload")
            .arg(&preload_arg)
            .arg(&self.wasm_path)
            .arg(model_name)
            .arg(text)
            .current_dir(&self.work_dir)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()?;

        // Read output
        let mut stdout = Vec::new();
        let mut stderr = Vec::new();

        if let Some(mut out) = child.stdout.take() {
            out.read_to_end(&mut stdout).await?;
        }

        if let Some(mut err) = child.stderr.take() {
            err.read_to_end(&mut stderr).await?;
        }

        let status = child.wait().await?;

        if !status.success() {
            let error_msg = String::from_utf8_lossy(&stderr);
            return Err(anyhow::anyhow!("WasmEdge failed: {}", error_msg));
        }

        // Parse output - find JSON line with embedding
        let output = String::from_utf8_lossy(&stdout);

        for line in output.lines() {
            let trimmed = line.trim();
            if trimmed.starts_with('{') && trimmed.contains("n_embedding") {
                let parsed: serde_json::Value = serde_json::from_str(trimmed)?;

                let n_embedding = parsed["n_embedding"]
                    .as_u64()
                    .ok_or_else(|| anyhow::anyhow!("Missing n_embedding"))? as usize;

                let embedding: Vec<f64> = parsed["embedding"]
                    .as_array()
                    .ok_or_else(|| anyhow::anyhow!("Missing embedding array"))?
                    .iter()
                    .filter_map(|v| v.as_f64())
                    .collect();

                return Ok(EmbedResponse {
                    n_embedding,
                    embedding,
                });
            }
        }

        Err(anyhow::anyhow!("Failed to parse embedding from output"))
    }
}

async fn handle_embed(
    req: EmbedRequest,
    state: Arc<AppState>,
) -> Result<impl warp::Reply, warp::Rejection> {
    match state.generate_embedding(&req.text).await {
        Ok(response) => Ok(warp::reply::json(&response)),
        Err(e) => Ok(warp::reply::json(&ErrorResponse {
            error: e.to_string(),
        })),
    }
}

async fn health_check(state: Arc<AppState>) -> Result<impl warp::Reply, warp::Rejection> {
    Ok(warp::reply::json(&HealthResponse {
        status: "healthy".to_string(),
        model: state.model_path.display().to_string(),
        wasm: state.wasm_path.display().to_string(),
    }))
}

#[tokio::main]
async fn main() -> Result<()> {
    let wasm_path = env::var("WASM_PATH")
        .unwrap_or_else(|_| "../wasmedge-ggml-llama-embedding.wasm".to_string());
    let model_path = env::var("MODEL_PATH")
        .unwrap_or_else(|_| "../all-MiniLM-L6-v2-ggml-model-f16.gguf".to_string());

    let wasm_path = PathBuf::from(wasm_path).canonicalize()?;
    let model_path = PathBuf::from(model_path).canonicalize()?;

    println!("🚀 WasmEdge Embedding API Server");
    println!("📦 WASM: {}", wasm_path.display());
    println!("🤖 Model: {}", model_path.display());

    let state = Arc::new(AppState::new(wasm_path, model_path));

    // CORS configuration
    let cors = warp::cors()
        .allow_any_origin()
        .allow_methods(vec![Method::GET, Method::POST, Method::OPTIONS])
        .allow_headers(vec!["Content-Type", "Authorization"]);

    // Health check endpoint
    let state_health = Arc::clone(&state);
    let health = warp::path("health")
        .and(warp::get())
        .and(warp::any().map(move || Arc::clone(&state_health)))
        .and_then(health_check);

    // Embedding endpoint
    let state_embed = Arc::clone(&state);
    let embed = warp::path("embed")
        .and(warp::post())
        .and(warp::body::json())
        .and(warp::any().map(move || Arc::clone(&state_embed)))
        .and_then(handle_embed);

    // Root endpoint
    let root = warp::path::end()
        .and(warp::get())
        .map(|| {
            warp::reply::json(&serde_json::json!({
                "name": "WasmEdge Embedding API",
                "version": "1.0.0",
                "endpoints": {
                    "GET /": "API info",
                    "GET /health": "Health check",
                    "POST /embed": "Generate embedding"
                }
            }))
        });

    // Combine routes
    let routes = root.or(health).or(embed).with(cors);

    println!("🌐 Server running on http://0.0.0.0:3000");
    println!("📍 POST /embed - Generate embeddings");
    println!("📍 GET /health - Health check");

    warp::serve(routes).run(([0, 0, 0, 0], 3000)).await;

    Ok(())
}
