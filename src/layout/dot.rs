use crate::schema::{Direction, ObjectDef, Scene};
use std::fmt::Write;

fn escape_dot(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

fn write_node(out: &mut String, obj: &ObjectDef, indent: &str) {
    let label = obj.label.as_deref().unwrap_or(&obj.id);
    let mut attrs = vec![format!("label=\"{}\"", escape_dot(label))];
    if let Some(w) = obj.width {
        attrs.push(format!("width={:.3}", w / 72.0));
    }
    if let Some(h) = obj.height {
        attrs.push(format!("height={:.3}", h / 72.0));
    }
    if obj.width.is_some() || obj.height.is_some() || label.contains('\n') {
        attrs.push("fixedsize=false".to_string());
    }
    let _ = writeln!(
        out,
        "{indent}\"{}\" [{}];",
        escape_dot(&obj.id),
        attrs.join(", ")
    );
}

pub fn to_dot(scene: &Scene) -> String {
    let mut out = String::new();
    out.push_str("digraph G {\n");

    let rankdir = match scene.direction {
        Direction::LR => "LR",
        Direction::TB => "TB",
    };
    let _ = writeln!(out, "    rankdir={rankdir};");
    out.push_str("    nodesep=0.8;\n");
    out.push_str("    ranksep=1.1;\n");

    for group in &scene.groups {
        let _ = writeln!(out, "    subgraph cluster_{} {{", group.id);
        if let Some(label) = &group.label {
            let _ = writeln!(out, "        label=\"{}\";", escape_dot(label));
        }
        out.push_str("        margin=28;\n");
        for obj in scene
            .objects
            .iter()
            .filter(|o| o.group.as_deref() == Some(group.id.as_str()))
        {
            write_node(&mut out, obj, "        ");
        }
        out.push_str("    }\n");
    }

    for obj in scene.objects.iter().filter(|o| o.group.is_none()) {
        write_node(&mut out, obj, "    ");
    }

    for edge in &scene.edges {
        if let Some(label) = &edge.label {
            let _ = writeln!(
                out,
                "    \"{}\" -> \"{}\" [label=\"{}\"];",
                escape_dot(&edge.from),
                escape_dot(&edge.to),
                escape_dot(label)
            );
        } else {
            let _ = writeln!(
                out,
                "    \"{}\" -> \"{}\";",
                escape_dot(&edge.from),
                escape_dot(&edge.to)
            );
        }
    }

    out.push_str("}\n");
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::schema::{EdgeDef, GroupDef, ObjectDef};

    fn base_scene() -> Scene {
        Scene {
            imports: vec![],
            scenes: vec![],
            title: None,
            theme: Default::default(),
            aspect_ratio: "16:9".to_string(),
            direction: Direction::LR,
            fps: 60,
            output_path: "/tmp/out.mp4".to_string(),
            audio_path: None,
            audio: None,
            tts: None,
            components: Default::default(),
            templates: Default::default(),
            groups: vec![],
            objects: vec![],
            edges: vec![],
            steps: vec![],
        }
    }

    #[test]
    fn generates_dot_with_direction_groups_nodes_and_edges() {
        let mut scene = base_scene();
        scene.direction = Direction::TB;
        scene.groups = vec![GroupDef {
            id: "backend".to_string(),
            label: Some("Backend Services".to_string()),
            color: None,
        }];
        scene.objects = vec![
            ObjectDef {
                id: "client".to_string(),
                kind: "user".to_string(),
                label: Some("Client".to_string()),
                sublabel: None,
                group: None,
                fill: None,
                stroke: None,
                text_color: None,
                width: None,
                height: None,
                row: None,
                col: None,
                icon: None,
                font_size: None,
                icon_size: None,
                icon_color: None,
                text_align: None,
            },
            ObjectDef {
                id: "api".to_string(),
                kind: "card".to_string(),
                label: Some("API \"Gateway\"".to_string()),
                sublabel: None,
                group: Some("backend".to_string()),
                fill: None,
                stroke: None,
                text_color: None,
                width: None,
                height: None,
                row: None,
                col: None,
                icon: None,
                font_size: None,
                icon_size: None,
                icon_color: None,
                text_align: None,
            },
        ];
        scene.edges = vec![EdgeDef {
            id: None,
            from: "client".to_string(),
            to: "api".to_string(),
            label: Some("HTTPS".to_string()),
            color: None,
        }];

        let dot = to_dot(&scene);

        assert!(dot.contains("digraph G {"));
        assert!(dot.contains("rankdir=TB;"));
        assert!(dot.contains("subgraph cluster_backend {"));
        assert!(dot.contains("label=\"Backend Services\";"));
        assert!(dot.contains("\"client\" [label=\"Client\"];"));
        assert!(dot.contains("\"api\" [label=\"API \\\"Gateway\\\"\"];"));
        assert!(dot.contains("\"client\" -> \"api\" [label=\"HTTPS\"];"));
    }

    #[test]
    fn generates_dot_for_lr_and_unlabeled_edges() {
        let mut scene = base_scene();
        scene.direction = Direction::LR;
        scene.objects = vec![
            ObjectDef {
                id: "a".to_string(),
                kind: "card".to_string(),
                label: None,
                sublabel: None,
                group: None,
                fill: None,
                stroke: None,
                text_color: None,
                width: None,
                height: None,
                row: None,
                col: None,
                icon: None,
                font_size: None,
                icon_size: None,
                icon_color: None,
                text_align: None,
            },
            ObjectDef {
                id: "b".to_string(),
                kind: "card".to_string(),
                label: None,
                sublabel: None,
                group: None,
                fill: None,
                stroke: None,
                text_color: None,
                width: None,
                height: None,
                row: None,
                col: None,
                icon: None,
                font_size: None,
                icon_size: None,
                icon_color: None,
                text_align: None,
            },
        ];
        scene.edges = vec![EdgeDef {
            id: None,
            from: "a".to_string(),
            to: "b".to_string(),
            label: None,
            color: None,
        }];

        let dot = to_dot(&scene);

        assert!(dot.contains("rankdir=LR;"));
        assert!(dot.contains("\"a\" [label=\"a\"];"));
        assert!(dot.contains("\"b\" [label=\"b\"];"));
        assert!(dot.contains("\"a\" -> \"b\";"));
    }

    #[test]
    fn generates_dot_with_custom_dimensions_and_multiline_labels() {
        let mut scene = base_scene();
        scene.objects = vec![
            ObjectDef {
                id: "sized".to_string(),
                kind: "card".to_string(),
                label: Some("Sized".to_string()),
                sublabel: None,
                group: None,
                fill: None,
                stroke: None,
                text_color: None,
                width: Some(144.0),
                height: Some(72.0),
                row: None,
                col: None,
                icon: None,
                font_size: None,
                icon_size: None,
                icon_color: None,
                text_align: None,
            },
            ObjectDef {
                id: "multiline".to_string(),
                kind: "card".to_string(),
                label: Some("Line 1\nLine 2".to_string()),
                sublabel: None,
                group: None,
                fill: None,
                stroke: None,
                text_color: None,
                width: None,
                height: None,
                row: None,
                col: None,
                icon: None,
                font_size: None,
                icon_size: None,
                icon_color: None,
                text_align: None,
            },
        ];

        let dot = to_dot(&scene);

        assert!(dot.contains("\"sized\" [label=\"Sized\", width=2.000, height=1.000, fixedsize=false];"));
        assert!(dot.contains("\"multiline\" [label=\"Line 1\nLine 2\", fixedsize=false];"));
    }
}
