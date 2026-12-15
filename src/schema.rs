use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::path::Path;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum SchemaError {
    #[error("JSON parse error: {0}")]
    JsonParse(#[from] serde_json::Error),

    #[error("YAML parse error: {0}")]
    YamlParse(#[from] serde_yaml::Error),

    #[error("Validation error: {0}")]
    Validation(String),

    #[error("Invalid color: {0}")]
    InvalidColor(String),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Theme {
    WhimsicalDark,
    WhimsicalLight,
}

impl Default for Theme {
    fn default() -> Self {
        Theme::WhimsicalDark
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Direction {
    LR,
    TB,
}

impl Default for Direction {
    fn default() -> Self {
        Direction::LR
    }
}

fn default_aspect_ratio() -> String {
    "16:9".to_string()
}

fn default_fps() -> u32 {
    60
}

fn default_audio_volume() -> f32 {
    0.15
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AudioConfig {
    pub path: String,
    #[serde(default = "default_audio_volume")]
    pub volume: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TtsProviderKind {
    #[default]
    Local,
    Http,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TtsConfig {
    #[serde(default)]
    pub provider: TtsProviderKind,
    #[serde(default)]
    pub voice: Option<String>,
    #[serde(default)]
    pub endpoint: Option<String>,
    #[serde(default)]
    pub api_key_env: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NarrationDef {
    #[serde(default)]
    pub text: Option<String>,
    #[serde(default)]
    pub file: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Scene {
    #[serde(default)]
    pub imports: Vec<String>,
    #[serde(default)]
    pub scenes: Vec<SceneEntry>,
    pub title: Option<String>,
    #[serde(default)]
    pub theme: Theme,
    #[serde(default = "default_aspect_ratio")]
    pub aspect_ratio: String,
    #[serde(default)]
    pub direction: Direction,
    #[serde(default = "default_fps")]
    pub fps: u32,
    pub output_path: String,
    #[serde(default)]
    pub audio_path: Option<String>,
    #[serde(default)]
    pub audio: Option<AudioConfig>,
    #[serde(default)]
    pub tts: Option<TtsConfig>,
    #[serde(default)]
    pub components: HashMap<String, serde_json::Value>,
    #[serde(default)]
    pub templates: HashMap<String, TemplateDef>,
    #[serde(default)]
    pub groups: Vec<GroupDef>,
    #[serde(default)]
    pub objects: Vec<ObjectDef>,
    #[serde(default)]
    pub edges: Vec<EdgeDef>,
    #[serde(default)]
    pub steps: Vec<StepDef>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TemplateDef {
    #[serde(default)]
    pub params: Vec<String>,
    #[serde(default)]
    pub steps: Vec<StepDef>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GroupDef {
    pub id: String,
    pub label: Option<String>,
    pub color: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TextAlign {
    Start,
    #[serde(alias = "middle")]
    Center,
    End,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ObjectDef {
    pub id: String,
    #[serde(rename = "type", default = "default_object_type")]
    pub kind: String,
    pub label: Option<String>,
    pub sublabel: Option<String>,
    pub group: Option<String>,
    pub fill: Option<String>,
    pub stroke: Option<String>,
    pub text_color: Option<String>,
    #[serde(default)]
    pub width: Option<f32>,
    #[serde(default)]
    pub height: Option<f32>,
    #[serde(default)]
    pub row: Option<usize>,
    #[serde(default)]
    pub col: Option<usize>,
    #[serde(default)]
    pub icon: Option<String>,
    #[serde(default)]
    pub font_size: Option<f32>,
    #[serde(default)]
    pub icon_size: Option<f32>,
    #[serde(default)]
    pub icon_color: Option<String>,
    #[serde(default)]
    pub text_align: Option<TextAlign>,
}

fn default_object_type() -> String {
    "card".to_string()
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EdgeDef {
    pub id: Option<String>,
    pub from: String,
    pub to: String,
    pub label: Option<String>,
    pub color: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum TransitionType {
    #[default]
    None,
    Fade,
    SlideLeft,
    ZoomOut,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TransitionDef {
    #[serde(rename = "type")]
    pub r#type: TransitionType,
    pub duration_ms: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SceneEntry {
    pub file: String,
    #[serde(default)]
    pub transition: Option<TransitionDef>,
    #[serde(default)]
    pub narration: Option<NarrationDef>,
    #[serde(default)]
    pub text: Option<String>,
    #[serde(default)]
    pub prompt: Option<String>,
    #[serde(default)]
    pub append: Option<bool>,
    #[serde(default)]
    pub cursor: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StepDef {
    pub action: Option<String>,
    pub target: Option<String>,
    pub from: Option<String>,
    pub to: Option<String>,
    pub duration_ms: Option<u64>,
    pub caption: Option<String>,
    pub parallel: Option<Vec<StepDef>>,
    #[serde(rename = "use")]
    pub use_template: Option<String>,
    pub with: Option<HashMap<String, serde_json::Value>>,
    #[serde(default)]
    pub transition: Option<TransitionDef>,
    #[serde(default)]
    pub narration: Option<NarrationDef>,
    #[serde(default)]
    pub text: Option<String>,
    #[serde(default)]
    pub prompt: Option<String>,
    #[serde(default)]
    pub append: Option<bool>,
    #[serde(default)]
    pub cursor: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Color {
    Rgba { r: u8, g: u8, b: u8, a: u8 },
    Token(ThemeToken),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ThemeToken {
    Primary,
    Accent,
    Success,
    Warning,
    Danger,
    Muted,
}

impl Color {
    pub fn parse(input: &str) -> Result<Self, SchemaError> {
        let trimmed = input.trim();
        if let Some(hex) = trimmed.strip_prefix('#') {
            return match hex.len() {
                6 => {
                    let r = u8::from_str_radix(&hex[0..2], 16)
                        .map_err(|_| SchemaError::InvalidColor(input.to_string()))?;
                    let g = u8::from_str_radix(&hex[2..4], 16)
                        .map_err(|_| SchemaError::InvalidColor(input.to_string()))?;
                    let b = u8::from_str_radix(&hex[4..6], 16)
                        .map_err(|_| SchemaError::InvalidColor(input.to_string()))?;
                    Ok(Color::Rgba { r, g, b, a: 0xFF })
                }
                8 => {
                    let r = u8::from_str_radix(&hex[0..2], 16)
                        .map_err(|_| SchemaError::InvalidColor(input.to_string()))?;
                    let g = u8::from_str_radix(&hex[2..4], 16)
                        .map_err(|_| SchemaError::InvalidColor(input.to_string()))?;
                    let b = u8::from_str_radix(&hex[4..6], 16)
                        .map_err(|_| SchemaError::InvalidColor(input.to_string()))?;
                    let a = u8::from_str_radix(&hex[6..8], 16)
                        .map_err(|_| SchemaError::InvalidColor(input.to_string()))?;
                    Ok(Color::Rgba { r, g, b, a })
                }
                _ => Err(SchemaError::InvalidColor(input.to_string())),
            };
        }

        match trimmed {
            "primary" => Ok(Color::Token(ThemeToken::Primary)),
            "accent" => Ok(Color::Token(ThemeToken::Accent)),
            "success" => Ok(Color::Token(ThemeToken::Success)),
            "warning" => Ok(Color::Token(ThemeToken::Warning)),
            "danger" => Ok(Color::Token(ThemeToken::Danger)),
            "muted" => Ok(Color::Token(ThemeToken::Muted)),
            _ => Err(SchemaError::InvalidColor(input.to_string())),
        }
    }
}

impl Scene {
    pub fn from_json(input: &str) -> Result<Self, SchemaError> {
        Ok(serde_json::from_str(input)?)
    }

    pub fn from_yaml(input: &str) -> Result<Self, SchemaError> {
        Ok(serde_yaml::from_str(input)?)
    }

    pub fn validate(&self) -> Result<(), SchemaError> {
        let out_path = Path::new(&self.output_path);
        if !out_path.is_absolute() {
            return Err(SchemaError::Validation(format!(
                "output_path must be an absolute path: {}",
                self.output_path
            )));
        }

        match out_path.extension().and_then(|e| e.to_str()) {
            Some("mp4") | Some("gif") => {}
            _ => {
                return Err(SchemaError::Validation(format!(
                    "output_path must end in .mp4 or .gif: {}",
                    self.output_path
                )));
            }
        }

        match self.aspect_ratio.as_str() {
            "16:9" | "9:16" | "1:1" => {}
            _ => {
                return Err(SchemaError::Validation(format!(
                    "invalid aspect_ratio '{}': must be 16:9, 9:16, or 1:1",
                    self.aspect_ratio
                )));
            }
        }

        if self.fps == 0 {
            return Err(SchemaError::Validation("fps must be > 0".to_string()));
        }

        if let Some(audio) = &self.audio {
            if !(0.0..=1.0).contains(&audio.volume) {
                return Err(SchemaError::Validation(format!(
                    "audio.volume must be between 0.0 and 1.0, got {}",
                    audio.volume
                )));
            }
        }

        let group_ids: HashSet<&str> = self.groups.iter().map(|g| g.id.as_str()).collect();
        let object_ids: HashSet<&str> = self.objects.iter().map(|o| o.id.as_str()).collect();

        for obj in &self.objects {
            if let Some(group) = &obj.group {
                if !group_ids.contains(group.as_str()) {
                    return Err(SchemaError::Validation(format!(
                        "object '{}' references unknown group '{}'",
                        obj.id, group
                    )));
                }
            }
        }

        for edge in &self.edges {
            if !object_ids.contains(edge.from.as_str()) {
                return Err(SchemaError::Validation(format!(
                    "edge.from references unknown object '{}'",
                    edge.from
                )));
            }
            if !object_ids.contains(edge.to.as_str()) {
                return Err(SchemaError::Validation(format!(
                    "edge.to references unknown object '{}'",
                    edge.to
                )));
            }
        }

        let edge_ids: HashSet<&str> = self
            .edges
            .iter()
            .filter_map(|e| e.id.as_deref())
            .collect();

        for step in &self.steps {
            validate_step(step, &object_ids, &edge_ids)?;
        }

        Ok(())
    }
}

fn validate_step(
    step: &StepDef,
    object_ids: &HashSet<&str>,
    edge_ids: &HashSet<&str>,
) -> Result<(), SchemaError> {
    if let Some(0) = step.duration_ms {
        return Err(SchemaError::Validation(
            "step duration_ms must be > 0".to_string(),
        ));
    }

    if let Some(target) = &step.target {
        if !object_ids.contains(target.as_str()) && !edge_ids.contains(target.as_str()) {
            return Err(SchemaError::Validation(format!(
                "step target '{}' references unknown object or edge",
                target
            )));
        }
    }

    if let Some(from) = &step.from {
        if !object_ids.contains(from.as_str()) {
            return Err(SchemaError::Validation(format!(
                "step.from references unknown object '{}'",
                from
            )));
        }
    }

    if let Some(to) = &step.to {
        if !object_ids.contains(to.as_str()) {
            return Err(SchemaError::Validation(format!(
                "step.to references unknown object '{}'",
                to
            )));
        }
    }

    if let Some(children) = &step.parallel {
        for child in children {
            validate_step(child, object_ids, edge_ids)?;
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn valid_yaml_scene() -> &'static str {
        r#"
title: "Auth Flow"
theme: whimsical-dark
aspect_ratio: "16:9"
direction: LR
fps: 60
output_path: /tmp/out.mp4
components:
  service:
    fill: primary
templates:
  highlight_step:
    params: [node]
    steps:
      - action: highlight
        target: "{{node}}"
        duration_ms: 400
groups:
  - id: backend
    label: "Backend"
objects:
  - id: client
    type: user
    label: "Client"
  - id: api
    type: card
    label: "API Gateway"
    group: backend
edges:
  - id: req
    from: client
    to: api
    label: "HTTPS"
steps:
  - action: appear
    target: client
    duration_ms: 300
  - action: send_packet
    from: client
    to: api
    duration_ms: 500
    caption: "Send request"
"#
    }

    fn valid_json_scene() -> &'static str {
        r#"{
  "title": "Auth Flow",
  "theme": "whimsical-light",
  "aspect_ratio": "9:16",
  "direction": "TB",
  "fps": 30,
  "output_path": "/tmp/out.gif",
  "components": {},
  "templates": {},
  "groups": [
    { "id": "g1", "label": "Core" }
  ],
  "objects": [
    { "id": "a", "type": "card", "label": "A", "group": "g1" },
    { "id": "b", "type": "database", "label": "B" }
  ],
  "edges": [
    { "from": "a", "to": "b" }
  ],
  "steps": [
    { "action": "appear", "target": "a", "duration_ms": 250 }
  ]
}"#
    }

    #[test]
    fn parse_and_validate_valid_yaml() {
        let scene = Scene::from_yaml(valid_yaml_scene()).expect("valid yaml");
        assert_eq!(scene.title.as_deref(), Some("Auth Flow"));
        assert_eq!(scene.theme, Theme::WhimsicalDark);
        assert_eq!(scene.aspect_ratio, "16:9");
        assert_eq!(scene.direction, Direction::LR);
        assert_eq!(scene.fps, 60);
        assert_eq!(scene.output_path, "/tmp/out.mp4");
        assert_eq!(scene.groups.len(), 1);
        assert_eq!(scene.objects.len(), 2);
        assert_eq!(scene.edges.len(), 1);
        assert_eq!(scene.steps.len(), 2);
        assert!(scene.components.contains_key("service"));
        assert!(scene.templates.contains_key("highlight_step"));
        scene.validate().expect("scene should validate");
    }

    #[test]
    fn parse_and_validate_valid_json() {
        let scene = Scene::from_json(valid_json_scene()).expect("valid json");
        assert_eq!(scene.theme, Theme::WhimsicalLight);
        assert_eq!(scene.aspect_ratio, "9:16");
        assert_eq!(scene.direction, Direction::TB);
        assert_eq!(scene.fps, 30);
        assert_eq!(scene.output_path, "/tmp/out.gif");
        scene.validate().expect("scene should validate");
    }

    #[test]
    fn reject_relative_output_path() {
        let mut scene = Scene::from_yaml(valid_yaml_scene()).unwrap();
        scene.output_path = "relative/out.mp4".to_string();
        assert!(matches!(scene.validate(), Err(SchemaError::Validation(_))));
    }

    #[test]
    fn reject_invalid_extension() {
        let mut scene = Scene::from_yaml(valid_yaml_scene()).unwrap();
        scene.output_path = "/tmp/out.avi".to_string();
        assert!(matches!(scene.validate(), Err(SchemaError::Validation(_))));
    }

    #[test]
    fn reject_invalid_aspect_ratio() {
        let mut scene = Scene::from_yaml(valid_yaml_scene()).unwrap();
        scene.aspect_ratio = "4:3".to_string();
        assert!(matches!(scene.validate(), Err(SchemaError::Validation(_))));
    }

    #[test]
    fn reject_zero_fps() {
        let mut scene = Scene::from_yaml(valid_yaml_scene()).unwrap();
        scene.fps = 0;
        assert!(matches!(scene.validate(), Err(SchemaError::Validation(_))));
    }

    #[test]
    fn reject_unknown_edge_from_or_to() {
        let mut scene = Scene::from_yaml(valid_yaml_scene()).unwrap();
        scene.edges[0].from = "missing_node".to_string();
        assert!(matches!(scene.validate(), Err(SchemaError::Validation(_))));

        let mut scene2 = Scene::from_yaml(valid_yaml_scene()).unwrap();
        scene2.edges[0].to = "missing_node".to_string();
        assert!(matches!(scene2.validate(), Err(SchemaError::Validation(_))));
    }

    #[test]
    fn reject_unknown_object_group() {
        let mut scene = Scene::from_yaml(valid_yaml_scene()).unwrap();
        scene.objects[1].group = Some("nonexistent_group".to_string());
        assert!(matches!(scene.validate(), Err(SchemaError::Validation(_))));
    }

    #[test]
    fn reject_zero_duration_ms() {
        let mut scene = Scene::from_yaml(valid_yaml_scene()).unwrap();
        scene.steps[0].duration_ms = Some(0);
        assert!(matches!(scene.validate(), Err(SchemaError::Validation(_))));
    }

    #[test]
    fn parse_hex_and_theme_colors() {
        assert_eq!(
            Color::parse("#3B82F6").unwrap(),
            Color::Rgba {
                r: 0x3B,
                g: 0x82,
                b: 0xF6,
                a: 0xFF
            }
        );
        assert_eq!(
            Color::parse("#00000080").unwrap(),
            Color::Rgba {
                r: 0x00,
                g: 0x00,
                b: 0x00,
                a: 0x80
            }
        );
        assert_eq!(
            Color::parse("primary").unwrap(),
            Color::Token(ThemeToken::Primary)
        );
        assert_eq!(
            Color::parse("accent").unwrap(),
            Color::Token(ThemeToken::Accent)
        );
        assert_eq!(
            Color::parse("success").unwrap(),
            Color::Token(ThemeToken::Success)
        );
        assert_eq!(
            Color::parse("warning").unwrap(),
            Color::Token(ThemeToken::Warning)
        );
        assert_eq!(
            Color::parse("danger").unwrap(),
            Color::Token(ThemeToken::Danger)
        );
        assert_eq!(
            Color::parse("muted").unwrap(),
            Color::Token(ThemeToken::Muted)
        );
        assert!(Color::parse("not-a-color").is_err());
        assert!(Color::parse("#12345").is_err());
    }

    #[test]
    fn parse_audio_tts_and_narration_fields() {
        let yaml = r#"
output_path: /tmp/out.mp4
audio:
  path: /tmp/bg.mp3
tts:
  provider: http
  voice: af_heart
  endpoint: http://localhost:8880/v1/audio/speech
  api_key_env: OPENAI_API_KEY
objects:
  - id: a
    type: card
    label: "A"
steps:
  - action: appear
    target: a
    duration_ms: 500
    narration:
      text: "Hello world"
  - action: highlight
    target: a
    duration_ms: 500
    narration:
      file: /tmp/step2.mp3
"#;
        let scene = Scene::from_yaml(yaml).unwrap();
        scene.validate().unwrap();

        let audio = scene.audio.as_ref().unwrap();
        assert_eq!(audio.path, "/tmp/bg.mp3");
        assert!((audio.volume - 0.15).abs() < f32::EPSILON);

        let tts = scene.tts.as_ref().unwrap();
        assert_eq!(tts.provider, TtsProviderKind::Http);
        assert_eq!(tts.voice.as_deref(), Some("af_heart"));
        assert_eq!(
            tts.endpoint.as_deref(),
            Some("http://localhost:8880/v1/audio/speech")
        );
        assert_eq!(tts.api_key_env.as_deref(), Some("OPENAI_API_KEY"));

        assert_eq!(
            scene.steps[0].narration.as_ref().and_then(|n| n.text.as_deref()),
            Some("Hello world")
        );
        assert_eq!(
            scene.steps[1].narration.as_ref().and_then(|n| n.file.as_deref()),
            Some("/tmp/step2.mp3")
        );
    }

    #[test]
    fn reject_invalid_audio_volume() {
        let low_yaml = r#"
output_path: /tmp/out.mp4
audio:
  path: /tmp/bg.mp3
  volume: -0.1
"#;
        let low_scene = Scene::from_yaml(low_yaml).unwrap();
        assert!(low_scene.validate().is_err());

        let high_yaml = r#"
output_path: /tmp/out.mp4
audio:
  path: /tmp/bg.mp3
  volume: 1.5
"#;
        let high_scene = Scene::from_yaml(high_yaml).unwrap();
        assert!(high_scene.validate().is_err());
    }

    #[test]
    fn parse_object_styling_fields() {
        let yaml = r##"
output_path: /tmp/out.mp4
objects:
  - id: a
    label: Start
    font_size: 18.5
    icon_size: 32.0
    icon_color: "#FF5500"
    text_align: start
  - id: b
    label: Center
    text_align: center
  - id: c
    label: Middle
    text_align: middle
  - id: d
    label: End
    text_align: end
"##;
        let scene = Scene::from_yaml(yaml).unwrap();
        scene.validate().unwrap();

        assert_eq!(scene.objects[0].font_size, Some(18.5));
        assert_eq!(scene.objects[0].icon_size, Some(32.0));
        assert_eq!(scene.objects[0].icon_color.as_deref(), Some("#FF5500"));
        assert_eq!(scene.objects[0].text_align, Some(TextAlign::Start));
        assert_eq!(scene.objects[1].text_align, Some(TextAlign::Center));
        assert_eq!(scene.objects[2].text_align, Some(TextAlign::Center));
        assert_eq!(scene.objects[3].text_align, Some(TextAlign::End));
    }

    #[test]
    fn parse_terminal_object_and_type_text_step() {
        let yaml = r##"
title: "Terminal Demo"
output_path: /tmp/term.mp4
objects:
  - id: term
    type: terminal
    width: 480
    height: 240
steps:
  - action: type_text
    target: term
    prompt: "$ "
    text: "echo hi"
    append: false
    cursor: true
    duration_ms: 1000
"##;
        let scene = Scene::from_yaml(yaml).unwrap();
        scene.validate().unwrap();
        assert_eq!(scene.objects[0].kind, "terminal");
        assert_eq!(scene.steps[0].action.as_deref(), Some("type_text"));
        assert_eq!(scene.steps[0].prompt.as_deref(), Some("$ "));
        assert_eq!(scene.steps[0].text.as_deref(), Some("echo hi"));
        assert_eq!(scene.steps[0].append, Some(false));
        assert_eq!(scene.steps[0].cursor, Some(true));
    }
}
