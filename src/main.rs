use std::env;
use std::fs;
use std::process;

use flowchart_mcp::mcp::{render_scene_from_str, FlowchartMcpServer};
use rmcp::{transport::stdio, ServiceExt};

#[tokio::main]
async fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() >= 2 && args[1] == "render" {
        if args.len() < 3 {
            eprintln!("Usage: flowchart-mcp render <scene-file>");
            process::exit(1);
        }
        let path = &args[2];
        let content = match fs::read_to_string(path) {
            Ok(c) => c,
            Err(e) => {
                eprintln!("Failed to read {}: {}", path, e);
                process::exit(1);
            }
        };
        match render_scene_from_str(&content) {
            Ok(res) => {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&res).unwrap_or_else(|_| res.output_path.clone())
                );
            }
            Err(e) => {
                eprintln!("Render failed: {}", e);
                process::exit(1);
            }
        }
        return;
    }

    let service = FlowchartMcpServer::new()
        .serve(stdio())
        .await
        .expect("failed to start MCP stdio server");

    if let Err(e) = service.waiting().await {
        eprintln!("MCP server error: {}", e);
        process::exit(1);
    }
}
