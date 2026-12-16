use std::env;
use std::path::Path;
use std::process;

use flowchart_mcp::loader::load_scene_from_file;
use flowchart_mcp::mcp::{render_scene, FlowchartMcpServer};
use rmcp::{transport::stdio, ServiceExt};

#[tokio::main]
async fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() >= 2 && args[1] == "render" {
        if args.len() < 3 {
            eprintln!("Usage: flowchart-mcp render <scene-file> [output-path]");
            process::exit(1);
        }
        let path = &args[2];
        let mut scene = match load_scene_from_file(Path::new(path)) {
            Ok(s) => s,
            Err(e) => {
                eprintln!("Failed to load {}: {}", path, e);
                process::exit(1);
            }
        };
        if let Some(out) = args.get(3) {
            scene.output_path = out.clone();
        }
        match render_scene(scene) {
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
