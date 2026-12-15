use std::path::{Path, PathBuf};
use rayon::prelude::*;
use rmcp::{
    Error as McpError, ServerHandler,
    model::{CallToolResult, Content, ServerCapabilities, ServerInfo},
    schemars, tool,
};
use serde::{Deserialize, Serialize};

use crate::audio::{probe_audio_duration_ms, AudioError, HttpTts, TtsProvider};
use crate::export::{export_frames_with_audio, ExportError, NarrationClip};
use crate::layout::{compute_layout, LayoutError};
use crate::render::{render_frame, resolution_for_aspect_ratio};
use crate::schema::{Scene, SchemaError, StepDef, TtsConfig, TtsProviderKind};
use crate::timeline::{effective_duration_ms, Timeline};

#[derive(Debug, thiserror::Error)]
pub enum PipelineError {
    #[error("schema error: {0}")]
    Schema(#[from] SchemaError),
    #[error("layout error: {0}")]
    Layout(#[from] LayoutError),
    #[error("export error: {0}")]
    Export(#[from] ExportError),
    #[error("audio error: {0}")]
    Audio(#[from] AudioError),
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

pub fn render_scene(mut scene: Scene) -> Result<AnimationResult, PipelineError> {
    scene.validate()?;

    let narration_clips = resolve_narration_clips(&mut scene)?;

    let layout = compute_layout(&scene)?;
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

    export_frames_with_audio(
        frames,
        width,
        height,
        scene.fps,
        Path::new(&scene.output_path),
        scene.audio.as_ref(),
        &narration_clips,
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

fn resolve_step_narration(
    step: &mut StepDef,
    tts: Option<&TtsConfig>,
    clip_idx: &mut usize,
) -> Result<Option<PathBuf>, PipelineError> {
    let Some(narration) = &step.narration else {
        return Ok(None);
    };

    if let Some(file) = &narration.file {
        let path = PathBuf::from(file);
        let audio_ms = probe_audio_duration_ms(&path)?;
        let base_dur = step.duration_ms.unwrap_or(500) as u32;
        step.duration_ms = Some(effective_duration_ms(base_dur, Some(audio_ms)) as u64);
        return Ok(Some(path));
    }

    if let (Some(text), Some(tts_cfg)) = (&narration.text, tts) {
        if tts_cfg.provider == TtsProviderKind::Http {
            let endpoint = tts_cfg
                .endpoint
                .as_deref()
                .unwrap_or("http://localhost:8880/v1/audio/speech");
            let voice = tts_cfg.voice.as_deref().unwrap_or("af_heart");
            let mut client = HttpTts::new(endpoint, voice);
            if let Some(env_var) = &tts_cfg.api_key_env {
                if let Ok(key) = std::env::var(env_var) {
                    client = client.with_api_key(key);
                }
            }
            let out_path = std::env::temp_dir().join(format!(
                "flowchart_narration_{}_{}.mp3",
                std::process::id(),
                *clip_idx
            ));
            *clip_idx += 1;
            let audio_ms = client.synthesize(text, &out_path)?;
            let base_dur = step.duration_ms.unwrap_or(500) as u32;
            step.duration_ms = Some(effective_duration_ms(base_dur, Some(audio_ms)) as u64);
            return Ok(Some(out_path));
        }
    }

    Ok(None)
}

fn resolve_narration_clips(scene: &mut Scene) -> Result<Vec<NarrationClip>, PipelineError> {
    let tts = scene.tts.clone();
    let mut clips = Vec::new();
    let mut current_ms: u64 = 0;
    let mut clip_idx: usize = 0;

    for step in &mut scene.steps {
        if step.parallel.is_some() {
            if let Some(path) = resolve_step_narration(step, tts.as_ref(), &mut clip_idx)? {
                clips.push(NarrationClip {
                    path,
                    start_ms: current_ms,
                });
            }
        }
        if let Some(children) = &mut step.parallel {
            let mut max_child_dur = 0u64;
            for child in children.iter_mut() {
                if let Some(path) = resolve_step_narration(child, tts.as_ref(), &mut clip_idx)? {
                    clips.push(NarrationClip {
                        path,
                        start_ms: current_ms,
                    });
                }
                let dur = child.duration_ms.unwrap_or(500);
                max_child_dur = max_child_dur.max(dur);
            }
            if max_child_dur == 0 {
                max_child_dur = step.duration_ms.unwrap_or(500);
            }
            if let Some(parent_dur) = step.duration_ms {
                if parent_dur > max_child_dur {
                    max_child_dur = parent_dur;
                    if let Some(first_child) = children.first_mut() {
                        first_child.duration_ms = Some(parent_dur);
                    }
                }
            }
            current_ms += max_child_dur;
        } else {
            if let Some(path) = resolve_step_narration(step, tts.as_ref(), &mut clip_idx)? {
                clips.push(NarrationClip {
                    path,
                    start_ms: current_ms,
                });
            }
            let dur = step.duration_ms.unwrap_or(500);
            current_ms += dur;
        }
    }

    Ok(clips)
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
