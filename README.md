# WasmEdge GGML Embedding API

> Transform text into vectors with WebAssembly

Production-ready HTTP API for generating text embeddings using WasmEdge + GGML + all-MiniLM-L6-v2 model.

## Features

- **Fast** - Async Rust HTTP server with tokio
- **CORS Enabled** - Ready for browser integration
- **Lightweight** - 136KB WASM + 1.8MB server binary
- **API-First** - Clean JSON-only interface
- **WebAssembly** - Portable and secure runtime

## Quick Start

### 1. Install WasmEdge

```bash
curl -sSf https://raw.githubusercontent.com/WasmEdge/WasmEdge/master/utils/install.sh | bash -s -- --plugins wasi_nn-ggml
source $HOME/.wasmedge/env
```

### 2. Install Rust Target

```bash
rustup target add wasm32-wasip1
```

### 3. Download Model

```bash
curl -LO https://huggingface.co/second-state/All-MiniLM-L6-v2-Embedding-GGUF/resolve/main/all-MiniLM-L6-v2-ggml-model-f16.gguf
```

### 4. Build

```bash
./build-wasm.sh
cargo build --bin embedding-api-server --release
```

### 5. Run

```bash
source $HOME/.wasmedge/env
./target/release/embedding-api-server
```

Server starts on `http://0.0.0.0:3000`

## API Usage

### POST /embed

```bash
curl -X POST http://localhost:3000/embed \
  -H "Content-Type: application/json" \
  -d '{"text":"What is the capital of France?"}'
```

**Response:**
```json
{
  "n_embedding": 384,
  "embedding": [0.5426, -0.0384, 0.1234, ...]
}
```

### GET /health

```bash
curl http://localhost:3000/health
```

**Response:**
```json
{
  "status": "healthy",
  "model": "/path/to/model.gguf",
  "wasm": "/path/to/module.wasm"
}
```

## Configuration

Set via environment variables:

```bash
export WASM_PATH="./wasmedge-ggml-llama-embedding.wasm"
export MODEL_PATH="./all-MiniLM-L6-v2-ggml-model-f16.gguf"
export PORT=3000  # Optional (default: 3000)
```

## Project Structure

```
wasmedge-ggml-llama-embedding/
├── src/
│   ├── wasm.rs                         # WASM embedding module
│   └── server.rs                       # HTTP server
├── build-wasm.sh                       # Build script
├── Cargo.toml                          # Dependencies + features
└── all-MiniLM-L6-v2-ggml-model-f16.gguf # Model (44MB)
```

## Use Cases

- **Semantic Search** - Find similar documents by meaning
- **RAG Systems** - Retrieval-Augmented Generation
- **Similarity Matching** - Product recommendations, duplicate detection
- **Clustering** - Auto-group content by semantic similarity

## Performance

- Cold start: ~2-3s (model load)
- Inference: ~100-200ms per request
- Embedding dimensions: 384
- WASM binary: 136KB
- Server binary: 1.8MB

## Tech Stack

- **Runtime**: WasmEdge 0.15.0+ with WASI-NN plugin
- **Language**: Rust (wasm32-wasip1 + native)
- **HTTP Server**: warp + tokio (async)
- **Model**: all-MiniLM-L6-v2 GGUF

## Resources

- [WasmEdge Docs](https://wasmedge.org/)
- [Model on HuggingFace](https://huggingface.co/second-state/All-MiniLM-L6-v2-Embedding-GGUF)
- [Cargo Features](https://doc.rust-lang.org/cargo/reference/features.html)

## License

Follows [WasmEdge-WASINN-examples](https://github.com/second-state/WasmEdge-WASINN-examples) licensing.
