use crate::schema::{Direction, ObjectDef, Scene};
use std::fmt::Write;

fn escape_dot(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

fn write_node(out: &mut String, obj: &ObjectDef, indent: &str) {
    let label = obj.label.as_deref().unwrap_or(&obj.id);
    let _ = writeln!(
        out,
        "{indent}\"{}\" [label=\"{}\"];",
        escape_dot(&obj.id),
        escape_dot(label)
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

    for group in &scene.groups {
        let _ = writeln!(out, "    subgraph cluster_{} {{", group.id);
        if let Some(label) = &group.label {
            let _ = writeln!(out, "        label=\"{}\";", escape_dot(label));
        }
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
            title: None,
            theme: Default::default(),
            aspect_ratio: "16:9".to_string(),
            direction: Direction::LR,
            fps: 60,
            output_path: "/tmp/out.mp4".to_string(),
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
}
