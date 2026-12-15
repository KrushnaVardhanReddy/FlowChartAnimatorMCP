use std::path::Path;
use rayon::prelude::*;
use rmcp::{
    Error as McpError, ServerHandler,
    model::{CallToolResult, Content, ServerCapabilities, ServerInfo},
    schemars, tool,
};
use serde::{Deserialize, Serialize};

use crate::export::{export_frames, ExportError};
use crate::layout::{run_dot_layout, LayoutError};
use crate::render::{render_frame, resolution_for_aspect_ratio};
use crate::schema::{Scene, SchemaError};
use crate::timeline::Timeline;

#[derive(Debug, thiserror::Error)]
pub enum PipelineError {
    #[error("schema error: {0}")]
    Schema(#[from] SchemaError),
    #[error("layout error: {0}")]
    Layout(#[from] LayoutError),
    #[error("export error: {0}")]
    Export(#[from] ExportError),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnimationResult {
    pub output_path: String,
    pub duration_ms: u64,
    pub frame_count: u32,
    pub width: u32,
    pub height: u32,
    pub fps: u32,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct CreateFlowchartAnimationArgs {
    /// Declarative JSON or YAML scene definition.
    pub scene: String,
}

pub fn render_scene_from_str(scene_input: &str) -> Result<AnimationResult, PipelineError> {
    let scene = if scene_input.trim_start().starts_with('{') {
        Scene::from_json(scene_input)?
    } else {
        Scene::from_yaml(scene_input)?
    };
    render_scene(scene)
}

pub fn render_scene(scene: Scene) -> Result<AnimationResult, PipelineError> {
    scene.validate()?;

    let layout = run_dot_layout(&scene)?;
    let timeline = Timeline::from_scene(&scene, &layout);
    let (width, height) = resolution_for_aspect_ratio(&scene.aspect_ratio);
    let total_frames = timeline.total_frames();

    let frames: Vec<Vec<u8>> = (0..total_frames)
        .into_par_iter()
        .map(|idx| {
            let frame_state = timeline.frame_at(idx);
            let pixmap = render_frame(&scene, &layout, &frame_state);
            pixmap.take()
        })
        .collect();

    export_frames(
        frames,
        width,
        height,
        scene.fps,
        Path::new(&scene.output_path),
        scene.audio_path.as_deref(),
    )?;

    Ok(AnimationResult {
        output_path: scene.output_path,
        duration_ms: timeline.total_duration_ms,
        frame_count: total_frames,
        width,
        height,
        fps: scene.fps,
    })
}

#[derive(Debug, Clone, Default)]
pub struct FlowchartMcpServer;

#[tool(tool_box)]
impl FlowchartMcpServer {
    pub fn new() -> Self {
        Self
    }

    #[tool(description = "Create an animated flowchart (.mp4 or .gif) from a declarative JSON or YAML scene definition.")]
    async fn create_flowchart_animation(
        &self,
        #[tool(aggr)] args: CreateFlowchartAnimationArgs,
    ) -> Result<CallToolResult, McpError> {
        let result = render_scene_from_str(&args.scene)
            .map_err(|e| McpError::internal_error(e.to_string(), None))?;
        let json = serde_json::to_string_pretty(&result)
            .map_err(|e| McpError::internal_error(e.to_string(), None))?;
        Ok(CallToolResult::success(vec![Content::text(json)]))
    }
}

#[tool(tool_box)]
impl ServerHandler for FlowchartMcpServer {
    fn get_info(&self) -> ServerInfo {
        ServerInfo {
            instructions: Some(
                "FlowChartAnimatorMCP: render declarative JSON/YAML scenes into animated .mp4 or .gif videos."
                    .to_string(),
            ),
            capabilities: ServerCapabilities::builder().enable_tools().build(),
            ..Default::default()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn e2e_create_flowchart_animation_from_yaml() {
        let out = std::env::temp_dir().join("flowchart_mcp_e2e_test.mp4");
        let _ = fs::remove_file(&out);

        let yaml = format!(
            r#"
title: "E2E Test"
theme: "whimsical-dark"
aspect_ratio: "16:9"
fps: 10
output_path: "{}"
objects:
  - id: "client"
    kind: "card"
    label: "Client"
  - id: "api"
    kind: "card"
    label: "API"
edges:
  - id: "e1"
    from: "client"
    to: "api"
    label: "request"
steps:
  - action: "show"
    target: "client"
    duration_ms: 500
"#,
            out.display()
        );

        let res = render_scene_from_str(&yaml).expect("e2e render should succeed");
        assert_eq!(res.output_path, out.to_string_lossy());
        assert!(res.frame_count > 0);
        let meta = fs::metadata(&out).expect("output mp4 should exist");
        assert!(meta.len() > 0);
        let _ = fs::remove_file(&out);
    }
}
