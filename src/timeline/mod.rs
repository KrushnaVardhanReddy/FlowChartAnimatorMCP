pub mod camera;
pub mod easing;

use std::collections::{HashMap, HashSet};

use crate::layout::parser::LayoutGraph;
use crate::schema::{Scene, StepDef};
use camera::Camera;
use easing::ease_in_out_cubic;

#[derive(Debug, Clone, PartialEq)]
pub struct ActivePacket {
    pub from: String,
    pub to: String,
    pub progress: f32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TerminalTextState {
    pub text: String,
    pub show_cursor: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FrameState {
    pub camera: Camera,
    pub highlighted_ids: HashSet<String>,
    pub active_packets: Vec<ActivePacket>,
    pub caption: Option<String>,
    pub terminal_texts: HashMap<String, TerminalTextState>,
}

#[derive(Debug, Clone)]
enum TimelineAction {
    Highlight { target: String },
    SendPacket { from: String, to: String },
    ZoomTo { from_cam: Camera, to_cam: Camera },
    TypeText {
        target: String,
        text: String,
        prompt: String,
        append: bool,
        cursor: bool,
    },
    Caption,
    Wait,
}

#[derive(Debug, Clone)]
struct TimelineEvent {
    start_ms: u64,
    end_ms: u64,
    caption: Option<String>,
    action: TimelineAction,
}

#[derive(Debug, Clone)]
pub struct Timeline {
    pub fps: u32,
    pub total_duration_ms: u64,
    default_camera: Camera,
    events: Vec<TimelineEvent>,
}

impl Timeline {
    pub fn from_scene(scene: &Scene, layout: &LayoutGraph) -> Self {
        let fps = if scene.fps == 0 { 60 } else { scene.fps };
        let default_camera = Camera {
            x: (layout.width / 2.0) as f32,
            y: (layout.height / 2.0) as f32,
            zoom: 1.0,
        };

        let mut events = Vec::new();
        let mut current_ms: u64 = 0;
        let mut current_camera = default_camera;

        for step in &scene.steps {
            if let Some(children) = &step.parallel {
                let mut max_child_dur = 0u64;
                for child in children {
                    let dur = child.duration_ms.unwrap_or(500);
                    max_child_dur = max_child_dur.max(dur);
                    let child_caption = child.caption.clone().or_else(|| step.caption.clone());
                    Self::push_step_event(
                        child,
                        current_ms,
                        current_ms + dur,
                        child_caption,
                        layout,
                        &mut current_camera,
                        &mut events,
                    );
                }
                if max_child_dur == 0 {
                    max_child_dur = step.duration_ms.unwrap_or(500);
                }
                current_ms += max_child_dur;
            } else {
                let dur = step.duration_ms.unwrap_or(500);
                Self::push_step_event(
                    step,
                    current_ms,
                    current_ms + dur,
                    step.caption.clone(),
                    layout,
                    &mut current_camera,
                    &mut events,
                );
                current_ms += dur;
            }
        }

        Self {
            fps,
            total_duration_ms: current_ms,
            default_camera,
            events,
        }
    }

    fn push_step_event(
        step: &StepDef,
        start_ms: u64,
        end_ms: u64,
        caption: Option<String>,
        layout: &LayoutGraph,
        current_camera: &mut Camera,
        events: &mut Vec<TimelineEvent>,
    ) {
        let action_name = step.action.as_deref().unwrap_or("wait");
        let action = match action_name {
            "highlight" => TimelineAction::Highlight {
                target: step.target.clone().unwrap_or_default(),
            },
            "send_packet" => TimelineAction::SendPacket {
                from: step.from.clone().unwrap_or_default(),
                to: step.to.clone().unwrap_or_default(),
            },
            "zoom_to" => {
                let to_cam = Self::camera_for_target(step.target.as_deref(), layout, *current_camera);
                let from_cam = *current_camera;
                *current_camera = to_cam;
                TimelineAction::ZoomTo { from_cam, to_cam }
            }
            "caption" => TimelineAction::Caption,
            "type_text" => TimelineAction::TypeText {
                target: step.target.clone().unwrap_or_default(),
                text: step.text.clone().unwrap_or_default(),
                prompt: step.prompt.clone().unwrap_or_default(),
                append: step.append.unwrap_or(false),
                cursor: step.cursor.unwrap_or(true),
            },
            _ => TimelineAction::Wait,
        };

        events.push(TimelineEvent {
            start_ms,
            end_ms,
            caption,
            action,
        });
    }

    fn camera_for_target(target: Option<&str>, layout: &LayoutGraph, fallback: Camera) -> Camera {
        if let Some(target_id) = target {
            if let Some(node) = layout.nodes.iter().find(|n| n.id == target_id) {
                return Camera {
                    x: node.x as f32,
                    y: node.y as f32,
                    zoom: 1.5,
                };
            }
        }
        fallback
    }

    pub fn total_frames(&self) -> u32 {
        if self.total_duration_ms == 0 {
            return 0;
        }
        ((self.total_duration_ms as f64 / 1000.0) * self.fps as f64).ceil() as u32
    }

    pub fn frame_at(&self, frame_idx: u32) -> FrameState {
        let time_ms = ((frame_idx as f64 / self.fps as f64) * 1000.0)
            .min(self.total_duration_ms as f64);

        let mut camera = self.default_camera;
        let mut highlighted_ids = HashSet::new();
        let mut active_packets = Vec::new();
        let mut caption = None;
        let mut terminal_texts: HashMap<String, TerminalTextState> = HashMap::new();

        for ev in &self.events {
            let start = ev.start_ms as f64;
            let end = ev.end_ms as f64;

            if time_ms >= end {
                match &ev.action {
                    TimelineAction::ZoomTo { to_cam, .. } => {
                        camera = *to_cam;
                    }
                    TimelineAction::TypeText {
                        target,
                        text,
                        prompt,
                        append,
                        ..
                    } => {
                        if !target.is_empty() {
                            let entry = terminal_texts.entry(target.clone()).or_insert_with(|| {
                                TerminalTextState {
                                    text: String::new(),
                                    show_cursor: false,
                                }
                            });
                            if *append && !entry.text.is_empty() {
                                entry.text.push('\n');
                            } else if !*append {
                                entry.text.clear();
                            }
                            entry.text.push_str(prompt);
                            entry.text.push_str(text);
                            entry.show_cursor = false;
                        }
                    }
                    _ => {}
                }
                continue;
            }

            if time_ms >= start && time_ms < end {
                let dur = (end - start).max(1.0);
                let raw_t = ((time_ms - start) / dur) as f32;

                if let Some(ref cap) = ev.caption {
                    caption = Some(cap.clone());
                }

                match &ev.action {
                    TimelineAction::Highlight { target } => {
                        if !target.is_empty() {
                            highlighted_ids.insert(target.clone());
                        }
                    }
                    TimelineAction::SendPacket { from, to } => {
                        active_packets.push(ActivePacket {
                            from: from.clone(),
                            to: to.clone(),
                            progress: ease_in_out_cubic(raw_t),
                        });
                    }
                    TimelineAction::ZoomTo { from_cam, to_cam } => {
                        camera = Camera::interpolate(from_cam, to_cam, raw_t);
                    }
                    TimelineAction::TypeText {
                        target,
                        text,
                        prompt,
                        append,
                        cursor,
                    } => {
                        if !target.is_empty() {
                            let total_chars = text.chars().count();
                            let reveal = ((total_chars as f32) * raw_t).floor() as usize;
                            let partial: String = text.chars().take(reveal.min(total_chars)).collect();
                            let entry = terminal_texts.entry(target.clone()).or_insert_with(|| {
                                TerminalTextState {
                                    text: String::new(),
                                    show_cursor: false,
                                }
                            });
                            if *append && !entry.text.is_empty() {
                                entry.text.push('\n');
                            } else if !*append {
                                entry.text.clear();
                            }
                            entry.text.push_str(prompt);
                            entry.text.push_str(&partial);
                            entry.show_cursor = *cursor;
                        }
                    }
                    TimelineAction::Caption | TimelineAction::Wait => {}
                }
            }
        }

        FrameState {
            camera,
            highlighted_ids,
            active_packets,
            caption,
            terminal_texts,
        }
    }
}

/// Computes the effective step duration in milliseconds, stretching to fit
/// narration audio plus a 200ms buffer when `audio_ms` is present.
pub fn effective_duration_ms(step_duration_ms: u32, audio_ms: Option<u32>) -> u32 {
    match audio_ms {
        Some(audio) => step_duration_ms.max(audio.saturating_add(200)),
        None => step_duration_ms,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::parser::NodeLayout;
    use crate::schema::{Direction, Theme};
    use std::collections::HashMap;

    fn sample_layout() -> LayoutGraph {
        LayoutGraph {
            width: 800.0,
            height: 600.0,
            nodes: vec![
                NodeLayout {
                    id: "client".to_string(),
                    x: 100.0,
                    y: 300.0,
                    width: 120.0,
                    height: 60.0,
                },
                NodeLayout {
                    id: "api".to_string(),
                    x: 500.0,
                    y: 300.0,
                    width: 120.0,
                    height: 60.0,
                },
            ],
            groups: vec![],
            edges: vec![],
        }
    }

    fn sample_scene(steps: Vec<StepDef>) -> Scene {
        Scene {
            imports: vec![],
            scenes: vec![],
            title: None,
            theme: Theme::WhimsicalDark,
            aspect_ratio: "16:9".to_string(),
            direction: Direction::LR,
            fps: 10,
            output_path: "/tmp/out.mp4".to_string(),
            audio_path: None,
            audio: None,
            tts: None,
            components: HashMap::new(),
            templates: HashMap::new(),
            groups: vec![],
            objects: vec![],
            edges: vec![],
            steps,
        }
    }

    fn step(action: &str, duration_ms: u64) -> StepDef {
        StepDef {
            action: Some(action.to_string()),
            target: None,
            from: None,
            to: None,
            duration_ms: Some(duration_ms),
            caption: None,
            parallel: None,
            use_template: None,
            with: None,
            transition: None,
            narration: None,
            text: None,
            prompt: None,
            append: None,
            cursor: None,
        }
    }

    #[test]
    fn sequential_steps_sum_durations() {
        let mut s1 = step("wait", 500);
        s1.caption = Some("First".to_string());
        let mut s2 = step("wait", 1000);
        s2.caption = Some("Second".to_string());

        let timeline = Timeline::from_scene(&sample_scene(vec![s1, s2]), &sample_layout());
        assert_eq!(timeline.total_duration_ms, 1500);
        assert_eq!(timeline.total_frames(), 15);

        assert_eq!(timeline.frame_at(0).caption.as_deref(), Some("First"));
        assert_eq!(timeline.frame_at(5).caption.as_deref(), Some("Second"));
    }

    #[test]
    fn parallel_step_uses_max_duration_and_activates_all_children() {
        let mut c1 = step("send_packet", 800);
        c1.from = Some("client".to_string());
        c1.to = Some("api".to_string());

        let mut c2 = step("highlight", 400);
        c2.target = Some("api".to_string());

        let parallel_step = StepDef {
            action: None,
            target: None,
            from: None,
            to: None,
            duration_ms: None,
            caption: Some("Parallel!".to_string()),
            parallel: Some(vec![c1, c2]),
            use_template: None,
            with: None,
            transition: None,
            narration: None,
            text: None,
            prompt: None,
            append: None,
            cursor: None,
        };

        let timeline = Timeline::from_scene(&sample_scene(vec![parallel_step]), &sample_layout());
        assert_eq!(timeline.total_duration_ms, 800);

        // At frame 2 (200ms): both send_packet and highlight are active
        let f2 = timeline.frame_at(2);
        assert!(f2.highlighted_ids.contains("api"));
        assert_eq!(f2.active_packets.len(), 1);
        assert_eq!(f2.caption.as_deref(), Some("Parallel!"));

        // At frame 6 (600ms): highlight (400ms) ended, send_packet (800ms) still active
        let f6 = timeline.frame_at(6);
        assert!(!f6.highlighted_ids.contains("api"));
        assert_eq!(f6.active_packets.len(), 1);
    }

    #[test]
    fn send_packet_progress_moves_from_zero_to_one() {
        let mut pkt = step("send_packet", 1000);
        pkt.from = Some("client".to_string());
        pkt.to = Some("api".to_string());

        let timeline = Timeline::from_scene(&sample_scene(vec![pkt]), &sample_layout());
        let f0 = timeline.frame_at(0);
        let f5 = timeline.frame_at(5);
        let f9 = timeline.frame_at(9);

        assert!((f0.active_packets[0].progress - 0.0).abs() < 1e-6);
        assert!((f5.active_packets[0].progress - 0.5).abs() < 1e-6);
        assert!(f9.active_packets[0].progress > 0.9 && f9.active_packets[0].progress <= 1.0);
    }

    #[test]
    fn zoom_to_interpolates_camera_toward_target_node() {
        let mut z = step("zoom_to", 1000);
        z.target = Some("client".to_string());

        let timeline = Timeline::from_scene(&sample_scene(vec![z]), &sample_layout());
        // Default center is (400, 300, zoom 1.0); client is at (100, 300, zoom 1.5)
        let f0 = timeline.frame_at(0);
        assert!((f0.camera.x - 400.0).abs() < 1e-5);
        assert!((f0.camera.zoom - 1.0).abs() < 1e-5);

        let f5 = timeline.frame_at(5);
        assert!((f5.camera.x - 250.0).abs() < 1e-4);
        assert!((f5.camera.zoom - 1.25).abs() < 1e-4);
    }

    #[test]
    fn effective_duration_ms_stretches_for_audio() {
        assert_eq!(effective_duration_ms(1000, Some(2400)), 2600);
        assert_eq!(effective_duration_ms(1000, Some(500)), 1000);
        assert_eq!(effective_duration_ms(1000, None), 1000);
    }

    #[test]
    fn type_text_reveals_characters_and_appends_across_steps() {
        let scene = Scene::from_yaml(
            r#"
title: "Type Text"
fps: 10
output_path: /tmp/type.mp4
objects:
  - id: term
    type: terminal
steps:
  - action: type_text
    target: term
    prompt: "$ "
    text: "ls -la"
    duration_ms: 1000
  - action: type_text
    target: term
    text: "ok"
    append: true
    duration_ms: 500
"#,
        )
        .unwrap();

        let timeline = Timeline::from_scene(&scene, &sample_layout());
        assert_eq!(timeline.total_duration_ms, 1500);

        let f0 = timeline.frame_at(0);
        let t0 = f0.terminal_texts.get("term").expect("term state at f0");
        assert_eq!(t0.text, "$ ");
        assert!(t0.show_cursor);

        let f5 = timeline.frame_at(5);
        let t5 = f5.terminal_texts.get("term").expect("term state at f5");
        assert_eq!(t5.text, "$ ls ");
        assert!(t5.show_cursor);

        let f15 = timeline.frame_at(15);
        let t15 = f15.terminal_texts.get("term").expect("term state at f15");
        assert_eq!(t15.text, "$ ls -la\nok");
    }
}
