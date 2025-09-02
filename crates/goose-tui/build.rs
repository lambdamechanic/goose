use std::env;
use std::path::PathBuf;

fn main() {
    let manifest_dir = env::var("CARGO_MANIFEST_DIR").unwrap();
    let openapi_path = PathBuf::from(&manifest_dir)
        .join("..") 
        .join("..")
        .join("ui")
        .join("desktop")
        .join("openapi.json");
    
    let out_dir = env::var("OUT_DIR").unwrap();
    let generated_path = PathBuf::from(&out_dir).join("client.rs");
    
    // For now, always use fallback generation to avoid progenitor complications
    if openapi_path.exists() {
        println!("cargo:rerun-if-changed={}", openapi_path.display());
        println!("OpenAPI schema found, using basic client stub for now");
    } else {
        eprintln!("Warning: OpenAPI schema not found at {}", openapi_path.display());
        eprintln!("Run 'just generate-openapi' to generate the schema first");
    }
    
    fallback_generation(&generated_path);
}

fn fallback_generation(generated_path: &PathBuf) {
    // Create a minimal stub file that can be extended later
    let stub_content = r#"
// Generated client stub
// Run 'just generate-openapi' to generate the full client

use progenitor_client::ResponseValue;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Tool {
    pub name: String,
    pub description: Option<String>,
}

pub struct Client {
    pub client: reqwest::Client,
    pub baseurl: String,
}

impl Client {
    pub fn new(baseurl: &str) -> Self {
        Self {
            client: reqwest::Client::new(),
            baseurl: baseurl.to_string(),
        }
    }
    
    pub async fn agent_tools(&self) -> Result<ResponseValue<Vec<Tool>>, progenitor_client::Error<()>> {
        let url = format!("{}/agent/tools", self.baseurl);
        
        let request = self
            .client
            .request(Method::GET, url);
            
        let result = request.send().await?;
        let response_value = ResponseValue::from_response(result).await?;
        Ok(response_value)
    }
}
"#;
    
    std::fs::write(generated_path, stub_content).unwrap();
    println!("Generated fallback client stub");
}