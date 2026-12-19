use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

use serde::Deserialize;

use crate::schema::{EdgeDef, GroupDef, ObjectDef, Scene, SchemaError, StepDef, TemplateDef};

#[derive(Debug, Default, Deserialize)]
struct PartialScene {
    #[serde(default)]
    imports: Vec<String>,
    #[serde(default)]
    components: HashMap<String, serde_json::Value>,
    #[serde(default)]
    templates: HashMap<String, TemplateDef>,
    #[serde(default)]
    groups: Vec<GroupDef>,
    #[serde(default)]
    objects: Vec<ObjectDef>,
    #[serde(default)]
    edges: Vec<EdgeDef>,
    #[serde(default)]
    steps: Vec<StepDef>,
}

fn read_file_str(path: &Path) -> Result<String, SchemaError> {
    fs::read_to_string(path)
        .map_err(|e| SchemaError::Validation(format!("Failed to read {}: {}", path.display(), e)))
}

fn extract_inline_values_block(raw_root: &str) -> Option<String> {
    let mut lines = raw_root.lines();
    while let Some(line) = lines.next() {
        if line.trim_end() == "values:" {
            let mut block = String::from("values:\n");
            for sub in lines {
                if sub.is_empty() || sub.starts_with(' ') || sub.starts_with('\t') {
                    block.push_str(sub);
                    block.push('\n');
                } else {
                    break;
                }
            }
            return Some(block);
        }
    }
    None
}

fn load_values(root_path: &Path, raw_root: &str) -> Result<serde_json::Value, SchemaError> {
    let mut merged = serde_json::Map::new();

    if let Some(parent) = root_path.parent() {
        let values_path = parent.join("values.yaml");
        if values_path.exists() {
            let content = read_file_str(&values_path)?;
            let parsed: serde_json::Value = serde_yaml::from_str(&content)?;
            if let serde_json::Value::Object(map) = parsed {
                merged.extend(map);
            }
        }
    }

    if let Some(block) = extract_inline_values_block(raw_root) {
        if let Ok(serde_json::Value::Object(root_map)) = serde_yaml::from_str::<serde_json::Value>(&block) {
            if let Some(serde_json::Value::Object(inline_values)) = root_map.get("values") {
                for (k, v) in inline_values {
                    merged.insert(k.clone(), v.clone());
                }
            }
        }
    }

    Ok(serde_json::Value::Object(merged))
}

fn render_template(raw: &str, values: &serde_json::Value) -> Result<String, SchemaError> {
    let mut env = minijinja::Environment::new();
    env.add_template("scene", raw)
        .map_err(|e| SchemaError::Validation(format!("Template parse error: {}", e)))?;
    let tmpl = env
        .get_template("scene")
        .map_err(|e| SchemaError::Validation(format!("Template lookup error: {}", e)))?;
    tmpl.render(minijinja::context!(values => values))
        .map_err(|e| SchemaError::Validation(format!("Template render error: {}", e)))
}

fn parse_partial(rendered: &str) -> Result<PartialScene, SchemaError> {
    if rendered.trim_start().starts_with('{') {
        Ok(serde_json::from_str(rendered)?)
    } else {
        Ok(serde_yaml::from_str(rendered)?)
    }
}

fn parse_scene(rendered: &str) -> Result<Scene, SchemaError> {
    if rendered.trim_start().starts_with('{') {
        Scene::from_json(rendered)
    } else {
        Scene::from_yaml(rendered)
    }
}

fn resolve_import(
    path: &Path,
    values: &serde_json::Value,
    visited: &mut HashSet<PathBuf>,
    acc: &mut PartialScene,
) -> Result<(), SchemaError> {
    let canonical = fs::canonicalize(path)
        .map_err(|e| SchemaError::Validation(format!("Failed to resolve import {}: {}", path.display(), e)))?;
    if !visited.insert(canonical.clone()) {
        return Ok(());
    }

    let raw = read_file_str(&canonical)?;
    let rendered = render_template(&raw, values)?;
    let partial = parse_partial(&rendered)?;

    let base_dir = canonical.parent().unwrap_or_else(|| Path::new("."));
    for imp in &partial.imports {
        let imp_path = base_dir.join(imp);
        resolve_import(&imp_path, values, visited, acc)?;
    }

    acc.components.extend(partial.components);
    acc.templates.extend(partial.templates);
    acc.groups.extend(partial.groups);
    acc.objects.extend(partial.objects);
    acc.edges.extend(partial.edges);
    acc.steps.extend(partial.steps);

    Ok(())
}

/// Loads a scene file, rendering Jinja2 templates with `values.yaml` / inline `values:`
/// and recursively merging `imports:` in order before validating.
pub fn load_scene_from_file(path: &Path) -> Result<Scene, SchemaError> {
    let raw = read_file_str(path)?;
    let values = load_values(path, &raw)?;
    let rendered = render_template(&raw, &values)?;
    let mut scene = parse_scene(&rendered)?;

    let mut visited = HashSet::new();
    if let Ok(canonical) = fs::canonicalize(path) {
        visited.insert(canonical);
    }

    let base_dir = path.parent().unwrap_or_else(|| Path::new("."));
    let mut imported = PartialScene::default();
    for imp in &scene.imports {
        let imp_path = base_dir.join(imp);
        resolve_import(&imp_path, &values, &mut visited, &mut imported)?;
    }

    for entry in &scene.scenes {
        if let Some(tr) = &entry.transition {
            if tr.r#type != crate::schema::TransitionType::None && tr.duration_ms > 0 {
                imported.steps.push(StepDef {
                    action: Some("transition".to_string()),
                    target: None,
                    from: None,
                    to: None,
                    duration_ms: Some(tr.duration_ms as u64),
                    caption: None,
                    parallel: None,
                    use_template: None,
                    with: None,
                    transition: Some(tr.clone()),
                    narration: None,
                    text: None,
                    prompt: None,
                    append: None,
                    cursor: None,
                });
            }
        }
        let entry_path = base_dir.join(&entry.file);
        resolve_import(&entry_path, &values, &mut visited, &mut imported)?;
    }

    if !imported.components.is_empty() {
        imported.components.extend(scene.components);
        scene.components = imported.components;
    }
    if !imported.templates.is_empty() {
        imported.templates.extend(scene.templates);
        scene.templates = imported.templates;
    }
    if !imported.groups.is_empty() {
        imported.groups.extend(scene.groups);
        scene.groups = imported.groups;
    }
    if !imported.objects.is_empty() {
        imported.objects.extend(scene.objects);
        scene.objects = imported.objects;
    }
    if !imported.edges.is_empty() {
        imported.edges.extend(scene.edges);
        scene.edges = imported.edges;
    }
    if !imported.steps.is_empty() {
        imported.steps.extend(scene.steps);
        scene.steps = imported.steps;
    }

    scene.validate()?;
    Ok(scene)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicUsize, Ordering};

    static COUNTER: AtomicUsize = AtomicUsize::new(0);

    struct TestDir(PathBuf);

    impl TestDir {
        fn new() -> Self {
            let n = COUNTER.fetch_add(1, Ordering::Relaxed);
            let dir = std::env::temp_dir().join(format!(
                "flowchart_mcp_loader_{}_{}",
                std::process::id(),
                n
            ));
            let _ = fs::remove_dir_all(&dir);
            fs::create_dir_all(&dir).unwrap();
            Self(dir)
        }
        fn path(&self) -> &Path {
            &self.0
        }
    }

    impl Drop for TestDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn loads_scene_with_values_yaml_and_jinja_templates() {
        let dir = TestDir::new();
        let values_path = dir.path().join("values.yaml");
        fs::write(
            &values_path,
            r#"
title: "My Jinja Scene"
nodes:
  - id: a
    label: "Alpha"
  - id: b
    label: "Beta"
"#,
        )
        .unwrap();

        let main_path = dir.path().join("main.yaml");
        fs::write(
            &main_path,
            r#"
title: "{{ values.title }}"
output_path: /tmp/jinja_test.mp4
objects:
{% for node in values.nodes %}
  - id: {{ node.id }}
    label: "{{ node.label }}"
{% endfor %}
edges:
  - from: a
    to: b
steps:
  - action: appear
    target: a
    duration_ms: 300
"#,
        )
        .unwrap();

        let scene = load_scene_from_file(&main_path).expect("should load scene with values.yaml");
        assert_eq!(scene.title.as_deref(), Some("My Jinja Scene"));
        assert_eq!(scene.objects.len(), 2);
        assert_eq!(scene.objects[0].id, "a");
        assert_eq!(scene.objects[1].label.as_deref(), Some("Beta"));
        assert_eq!(scene.edges.len(), 1);
    }

    #[test]
    fn loads_scene_with_inline_values_block() {
        let dir = TestDir::new();
        let main_path = dir.path().join("main.yaml");
        fs::write(
            &main_path,
            r#"
values:
  title: "Inline Values Title"
  fps: 30
title: "{{ values.title }}"
fps: {{ values.fps }}
output_path: /tmp/inline_values.mp4
objects:
  - id: n1
    label: "Node 1"
steps:
  - action: appear
    target: n1
    duration_ms: 200
"#,
        )
        .unwrap();

        let scene = load_scene_from_file(&main_path).expect("should load scene with inline values");
        assert_eq!(scene.title.as_deref(), Some("Inline Values Title"));
        assert_eq!(scene.fps, 30);
    }

    #[test]
    fn resolves_recursive_imports_and_merges_in_order() {
        let dir = TestDir::new();
        let sub_dir = dir.path().join("sub");
        fs::create_dir_all(&sub_dir).unwrap();

        fs::write(
            sub_dir.join("leaf.yaml"),
            r#"
groups:
  - id: g1
    label: "Group 1"
objects:
  - id: obj1
    label: "First"
    group: g1
"#,
        )
        .unwrap();

        fs::write(
            sub_dir.join("mid.yaml"),
            r#"
imports:
  - ./leaf.yaml
objects:
  - id: obj2
    label: "Second"
edges:
  - from: obj1
    to: obj2
"#,
        )
        .unwrap();

        let main_path = dir.path().join("main.yaml");
        fs::write(
            &main_path,
            r#"
imports:
  - ./sub/mid.yaml
output_path: /tmp/imports_test.mp4
objects:
  - id: obj3
    label: "Third"
steps:
  - action: appear
    target: obj1
    duration_ms: 300
"#,
        )
        .unwrap();

        let scene = load_scene_from_file(&main_path).expect("should resolve recursive imports");
        assert_eq!(scene.groups.len(), 1);
        assert_eq!(scene.objects.len(), 3);
        assert_eq!(scene.objects[0].id, "obj1");
        assert_eq!(scene.objects[1].id, "obj2");
        assert_eq!(scene.objects[2].id, "obj3");
        assert_eq!(scene.edges.len(), 1);
        assert_eq!(scene.steps.len(), 1);
    }

    #[test]
    fn loads_scenes_with_transitions() {
        let dir = TestDir::new();
        let s1_path = dir.path().join("s1.yaml");
        let main_path = dir.path().join("main.yaml");

        fs::write(
            &s1_path,
            r#"
objects:
  - id: n1
    label: "Node 1"
steps:
  - action: appear
    target: n1
    duration_ms: 300
"#,
        )
        .unwrap();

        fs::write(
            &main_path,
            r#"
scenes:
  - file: ./s1.yaml
    transition:
      type: fade
      duration_ms: 400
output_path: /tmp/scenes_test.mp4
"#,
        )
        .unwrap();

        let scene = load_scene_from_file(&main_path).expect("should load scenes with transitions");
        assert_eq!(scene.objects.len(), 1);
        assert_eq!(scene.steps.len(), 2);
        assert_eq!(scene.steps[0].action.as_deref(), Some("transition"));
        assert_eq!(scene.steps[0].duration_ms, Some(400));
        let tr = scene.steps[0].transition.as_ref().expect("transition def");
        assert_eq!(tr.r#type, crate::schema::TransitionType::Fade);
        assert_eq!(tr.duration_ms, 400);
    }
}
