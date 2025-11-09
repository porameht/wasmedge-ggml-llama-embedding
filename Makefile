.PHONY: all build model run clean clean-all

WASM_FILE = wasmedge-ggml-llama-embedding.wasm
MODEL_FILE = all-MiniLM-L6-v2-ggml-model-f16.gguf
MODEL_URL = https://huggingface.co/second-state/All-MiniLM-L6-v2-Embedding-GGUF/resolve/main/$(MODEL_FILE)

all: build model

build:
	@rustup target list --installed | grep -q "wasm32-wasip1" || rustup target add wasm32-wasip1
	@cargo build --target wasm32-wasip1 --release
	@cp target/wasm32-wasip1/release/$(WASM_FILE) .

model:
	@if [ ! -f "$(MODEL_FILE)" ]; then \
		curl -LO $(MODEL_URL); \
	fi

run:
	@test -f $(WASM_FILE) || (echo "Error: WASM file not found. Run 'make build' first." && exit 1)
	@test -f $(MODEL_FILE) || (echo "Error: Model file not found. Run 'make model' first." && exit 1)
	@wasmedge --dir .:. --nn-preload default:GGML:AUTO:$(MODEL_FILE) $(WASM_FILE) default

clean:
	@rm -rf target
	@rm -f $(WASM_FILE) Cargo.lock

clean-all: clean
	@rm -f $(MODEL_FILE)
