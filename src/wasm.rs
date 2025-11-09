use serde_json::{json, Value};
use std::env;
use wasmedge_wasi_nn::{
    BackendError, Error, ExecutionTarget, GraphBuilder, GraphEncoding, GraphExecutionContext,
    TensorType,
};

fn get_options_from_env() -> Value {
    let mut options = json!({});
    if let Ok(val) = env::var("enable_log") {
        options["enable-log"] = serde_json::from_str(val.as_str()).unwrap()
    }
    if let Ok(val) = env::var("ctx_size") {
        options["ctx-size"] = serde_json::from_str(val.as_str()).unwrap()
    }
    if let Ok(val) = env::var("batch_size") {
        options["batch-size"] = serde_json::from_str(val.as_str()).unwrap()
    }
    if let Ok(val) = env::var("threads") {
        options["threads"] = serde_json::from_str(val.as_str()).unwrap()
    }

    options
}

fn get_data_from_context(context: &GraphExecutionContext, index: usize) -> String {
    const MAX_OUTPUT_BUFFER_SIZE: usize = 4096 * 20 + 128;
    let mut output_buffer = vec![0u8; MAX_OUTPUT_BUFFER_SIZE];
    let mut output_size = context.get_output(index, &mut output_buffer).unwrap();
    output_size = std::cmp::min(MAX_OUTPUT_BUFFER_SIZE, output_size);

    String::from_utf8_lossy(&output_buffer[..output_size]).to_string()
}

fn get_output_from_context(context: &GraphExecutionContext) -> String {
    get_data_from_context(context, 0)
}

// Core embedding generation function (library API)
fn generate_embedding_internal(text: &str, model_name: &str) -> Result<String, Error> {
    let mut options = get_options_from_env();
    options["embedding"] = serde_json::Value::Bool(true);

    // Create graph and initialize context
    let graph = GraphBuilder::new(GraphEncoding::Ggml, ExecutionTarget::AUTO)
        .config(options.to_string())
        .build_from_cache(model_name)?;

    let mut context = graph.init_execution_context()?;

    // Set input text
    let tensor_data = text.as_bytes().to_vec();
    context.set_input(0, TensorType::U8, &[tensor_data.len()], &tensor_data)?;

    // Compute embedding
    match context.compute() {
        Ok(_) => (),
        Err(Error::BackendError(BackendError::ContextFull)) => {
            return Err(Error::BackendError(BackendError::ContextFull));
        }
        Err(Error::BackendError(BackendError::PromptTooLong)) => {
            return Err(Error::BackendError(BackendError::PromptTooLong));
        }
        Err(err) => return Err(err),
    }

    // Return JSON output
    Ok(get_output_from_context(&context))
}

// Export function for wasmedge-sdk (no_mangle for C ABI)
#[no_mangle]
pub extern "C" fn infer(text_ptr: *const u8, text_len: usize) -> *const u8 {
    // Convert pointer to string
    let text = unsafe {
        let slice = std::slice::from_raw_parts(text_ptr, text_len);
        std::str::from_utf8(slice).unwrap_or("")
    };

    // Generate embedding
    let result = match generate_embedding_internal(text, "default") {
        Ok(output) => output,
        Err(Error::BackendError(BackendError::ContextFull)) => {
            r#"{"error":"Context full"}"#.to_string()
        }
        Err(Error::BackendError(BackendError::PromptTooLong)) => {
            r#"{"error":"Prompt too long"}"#.to_string()
        }
        Err(err) => {
            format!(r#"{{"error":"{}"}}"#, err)
        }
    };

    // Return as C string (caller must free)
    let c_string = std::ffi::CString::new(result).unwrap();
    c_string.into_raw() as *const u8
}

// CLI mode for backward compatibility
fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        eprintln!("Usage: {} <model_name> [text]", args[0]);
        eprintln!("Examples:");
        eprintln!("  {} default \"What is Rust?\"", args[0]);
        std::process::exit(1);
    }

    let model_name = &args[1];

    if args.len() >= 3 {
        let text = &args[2];

        match generate_embedding_internal(text, model_name) {
            Ok(output) => {
                println!("{}", output.trim());
            }
            Err(Error::BackendError(BackendError::ContextFull)) => {
                eprintln!(r#"{{"error":"Context full"}}"#);
                std::process::exit(1);
            }
            Err(Error::BackendError(BackendError::PromptTooLong)) => {
                eprintln!(r#"{{"error":"Prompt too long"}}"#);
                std::process::exit(1);
            }
            Err(err) => {
                eprintln!(r#"{{"error":"{}"}}"#, err);
                std::process::exit(1);
            }
        }
    } else {
        eprintln!("Error: Text argument required");
        eprintln!("Usage: {} <model_name> <text>", args[0]);
        std::process::exit(1);
    }
}
