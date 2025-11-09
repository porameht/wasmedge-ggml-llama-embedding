# WasmEdge GGML Embedding

> Transform text into vectors with WebAssembly. Built with Rust, powered by WasmEdge.

## Quick Start

```bash
# 1. Install WasmEdge with WASI-NN plugin
curl -sSf https://raw.githubusercontent.com/WasmEdge/WasmEdge/master/utils/install.sh | bash -s -- --plugins wasi_nn-ggml
source $HOME/.wasmedge/env

# 2. Install Rust target
rustup target add wasm32-wasip1

# 3. Build
cargo build --target wasm32-wasip1 --release
cp target/wasm32-wasip1/release/wasmedge-ggml-llama-embedding.wasm .

# 4. Download model
curl -LO https://huggingface.co/second-state/All-MiniLM-L6-v2-Embedding-GGUF/resolve/main/all-MiniLM-L6-v2-ggml-model-f16.gguf

# 5. Run
wasmedge --dir .:. \
  --nn-preload default:GGML:AUTO:all-MiniLM-L6-v2-ggml-model-f16.gguf \
  wasmedge-ggml-llama-embedding.wasm default
```

## What It Does

Converts natural language into 384-dimensional vectors for:
- Semantic search
- Similarity matching
- Clustering & recommendations
- RAG applications

## Usage

### Interactive Mode
```bash
wasmedge --dir .:. \
  --nn-preload default:GGML:AUTO:all-MiniLM-L6-v2-ggml-model-f16.gguf \
  wasmedge-ggml-llama-embedding.wasm default
```

```
Prompt:
What's the capital of the United States?

Raw Embedding Output: {"n_embedding": 384, "embedding": [0.5426, -0.0384, ...]}

Interact with Embedding:
N_Embd: 384
embd[0] = 0.5426152349
embd[1] = -0.03840282559
embd[2] = -0.03644151986
```

### Non-Interactive Mode
```bash
wasmedge --dir .:. \
  --nn-preload default:GGML:AUTO:all-MiniLM-L6-v2-ggml-model-f16.gguf \
  wasmedge-ggml-llama-embedding.wasm default "Your text here"
```

### Configuration
```bash
export enable_log=true    # Detailed logging
export ctx_size=2048      # Context size
export batch_size=512     # Batch size
export threads=4          # CPU threads
```

## Installation

### Step 1: Install WasmEdge
```bash
curl -sSf https://raw.githubusercontent.com/WasmEdge/WasmEdge/master/utils/install.sh | bash -s -- --plugins wasi_nn-ggml
```

After installation, source the environment:
```bash
source $HOME/.wasmedge/env
```

Verify installation:
```bash
wasmedge --version
# Should show: wasmedge version 0.15.0 with wasi_nn plugin
```

### Step 2: Install Rust Target
```bash
rustup target add wasm32-wasip1
```

### Step 3: Build
```bash
cargo build --target wasm32-wasip1 --release
cp target/wasm32-wasip1/release/wasmedge-ggml-llama-embedding.wasm .
```

Build time: ~6 seconds
Output: `wasmedge-ggml-llama-embedding.wasm` (148KB)

### Step 4: Download Model
```bash
curl -LO https://huggingface.co/second-state/All-MiniLM-L6-v2-Embedding-GGUF/resolve/main/all-MiniLM-L6-v2-ggml-model-f16.gguf
```

Download size: ~44MB

### Step 5: Run
```bash
wasmedge --dir .:. \
  --nn-preload default:GGML:AUTO:all-MiniLM-L6-v2-ggml-model-f16.gguf \
  wasmedge-ggml-llama-embedding.wasm default
```

## Project Structure

```
wasmedge-ggml-llama-embedding/
├── .gitignore
├── Cargo.toml
├── README.md
├── src/
│   └── main.rs
├── all-MiniLM-L6-v2-ggml-model-f16.gguf     (44MB, generated)
└── wasmedge-ggml-llama-embedding.wasm        (148KB, generated)
```

## Architecture

```
Environment config → Graph builder → Execution context → Embeddings
```

**Core Components:**
- Configuration: Load env vars (ctx_size, threads, etc.)
- Dual Modes: Interactive loop or single-shot
- Tensor Processing: Proper dimensions [data.len()]
- Error Handling: Context full, prompt too long detection

**Features:**
- Environment-based config
- Dual execution modes
- Metadata extraction (tokens, llama version)
- Optimized build (LTO + strip)
- Advanced error handling

## Output Format

```json
{
  "n_embedding": 384,
  "embedding": [0.08203713596, 0.0360500887, -0.003858349053, ...]
}
```

Example output:
```
N_Embd: 384
embd[0] = 0.08203713596
embd[1] = 0.0360500887
embd[2] = -0.003858349053
embd[3] = -0.004874533508
embd[4] = 0.02568065375
```

## Use Cases

| Use Case | Description |
|----------|-------------|
| Semantic Search | Pinecone, Weaviate, Milvus, Qdrant |
| RAG Systems | Retrieval-Augmented Generation |
| Similarity | Find related documents/sentences |
| Clustering | Auto-group content by meaning |

## Tech Stack

- **Runtime**: WasmEdge 0.15.0+ with WASI-NN plugin
- **Language**: Rust (wasm32-wasip1)
- **Model**: all-MiniLM-L6-v2 GGUF (384 dimensions)
- **Dependencies**: wasmedge-wasi-nn 0.7.1, serde_json 1.0

## Troubleshooting

### "command not found: wasmedge"
```bash
source $HOME/.wasmedge/env
```

### "unknown option: nn-preload"
You need to install WasmEdge with the WASI-NN plugin:
```bash
curl -sSf https://raw.githubusercontent.com/WasmEdge/WasmEdge/master/utils/install.sh | bash -s -- --plugins wasi_nn-ggml
source $HOME/.wasmedge/env
```

Verify the plugin is installed:
```bash
wasmedge --version
# Should show: (plugin "wasi_nn") version X.X.X
```

## Clean Up

Remove build artifacts:
```bash
rm -rf target Cargo.lock
```

Remove everything including model:
```bash
rm -rf target Cargo.lock wasmedge-ggml-llama-embedding.wasm all-MiniLM-L6-v2-ggml-model-f16.gguf
```

## Resources

- [WasmEdge Docs](https://wasmedge.org/)
- [Official Examples](https://github.com/second-state/WasmEdge-WASINN-examples/tree/master/wasmedge-ggml/embedding)
- [Model on HuggingFace](https://huggingface.co/second-state/All-MiniLM-L6-v2-Embedding-GGUF)

## License

Follows [WasmEdge-WASINN-examples](https://github.com/second-state/WasmEdge-WASINN-examples) licensing.
