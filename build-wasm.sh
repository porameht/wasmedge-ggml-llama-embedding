#!/bin/bash
cargo build --bin wasm-embedding --target wasm32-wasip1 --release --features wasm --no-default-features
cp target/wasm32-wasip1/release/wasm-embedding.wasm wasmedge-ggml-llama-embedding.wasm
echo "✅ Built: wasmedge-ggml-llama-embedding.wasm"
