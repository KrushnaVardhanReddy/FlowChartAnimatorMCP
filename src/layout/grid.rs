use std::collections::HashMap;

use crate::layout::parser::{EdgeLayout, GroupLayout, LayoutGraph, NodeLayout, Point};
use crate::schema::Scene;

const DEFAULT_NODE_WIDTH: f64 = 160.0;
const DEFAULT_NODE_HEIGHT: f64 = 72.0;
const COL_GAP: f64 = 64.0;
const ROW_GAP: f64 = 56.0;
const OUTER_PADDING: f64 = 48.0;
const GROUP_PAD_X: f64 = 24.0;
const GROUP_PAD_TOP: f64 = 40.0;
const GROUP_PAD_BOTTOM: f64 = 24.0;

pub fn run_grid_layout(scene: &Scene) -> LayoutGraph {
    if scene.objects.is_empty() {
        return LayoutGraph::default();
    }

    let mut placements: Vec<(usize, usize, f64, f64)> = Vec::with_capacity(scene.objects.len());
    let mut next_row = 0usize;
    let mut next_col = 0usize;
    let mut max_row = 0usize;
    let mut max_col = 0usize;

    for obj in &scene.objects {
        let r = obj.row.unwrap_or(next_row);
        let c = obj.col.unwrap_or(if obj.row.is_some() { 0 } else { next_col });
        let w = obj.width.map(f64::from).unwrap_or(DEFAULT_NODE_WIDTH);
        let h = obj.height.map(f64::from).unwrap_or(DEFAULT_NODE_HEIGHT);

        placements.push((r, c, w, h));
        max_row = max_row.max(r);
        max_col = max_col.max(c);
        next_row = r;
        next_col = c + 1;
    }

    let mut col_widths = vec![DEFAULT_NODE_WIDTH; max_col + 1];
    let mut row_heights = vec![DEFAULT_NODE_HEIGHT; max_row + 1];
    for &(r, c, w, h) in &placements {
        col_widths[c] = col_widths[c].max(w);
        row_heights[r] = row_heights[r].max(h);
    }

    let mut col_x = vec![OUTER_PADDING; max_col + 1];
    for c in 1..=max_col {
        col_x[c] = col_x[c - 1] + col_widths[c - 1] + COL_GAP;
    }

    let mut row_y = vec![OUTER_PADDING; max_row + 1];
    for r in 1..=max_row {
        row_y[r] = row_y[r - 1] + row_heights[r - 1] + ROW_GAP;
    }

    let mut nodes = Vec::with_capacity(scene.objects.len());
    let mut node_map: HashMap<String, NodeLayout> = HashMap::with_capacity(scene.objects.len());

    for (obj, &(r, c, w, h)) in scene.objects.iter().zip(placements.iter()) {
        let x = col_x[c] + col_widths[c] / 2.0;
        let y = row_y[r] + row_heights[r] / 2.0;
        let node = NodeLayout {
            id: obj.id.clone(),
            x,
            y,
            width: w,
            height: h,
        };
        node_map.insert(obj.id.clone(), node.clone());
        nodes.push(node);
    }

    let mut groups = Vec::new();
    for group in &scene.groups {
        let members: Vec<&NodeLayout> = scene
            .objects
            .iter()
            .filter(|o| o.group.as_deref() == Some(group.id.as_str()))
            .filter_map(|o| node_map.get(&o.id))
            .collect();

        if members.is_empty() {
            continue;
        }

        let min_x = members
            .iter()
            .map(|n| n.x - n.width / 2.0)
            .fold(f64::INFINITY, f64::min);
        let min_y = members
            .iter()
            .map(|n| n.y - n.height / 2.0)
            .fold(f64::INFINITY, f64::min);
        let max_x = members
            .iter()
            .map(|n| n.x + n.width / 2.0)
            .fold(f64::NEG_INFINITY, f64::max);
        let max_y = members
            .iter()
            .map(|n| n.y + n.height / 2.0)
            .fold(f64::NEG_INFINITY, f64::max);

        groups.push(GroupLayout {
            id: group.id.clone(),
            x: min_x - GROUP_PAD_X,
            y: min_y - GROUP_PAD_TOP,
            width: (max_x - min_x) + 2.0 * GROUP_PAD_X,
            height: (max_y - min_y) + GROUP_PAD_TOP + GROUP_PAD_BOTTOM,
        });
    }

    let mut edges = Vec::new();
    for edge in &scene.edges {
        if let (Some(from_node), Some(to_node)) = (node_map.get(&edge.from), node_map.get(&edge.to))
        {
            let start = rect_border_point(from_node, to_node);
            let end = rect_border_point(to_node, from_node);
            edges.push(EdgeLayout {
                from: edge.from.clone(),
                to: edge.to.clone(),
                points: vec![start, end],
            });
        }
    }

    let total_width = nodes
        .iter()
        .map(|n| n.x + n.width / 2.0)
        .chain(groups.iter().map(|g| g.x + g.width))
        .fold(0.0_f64, f64::max)
        + OUTER_PADDING;
    let total_height = nodes
        .iter()
        .map(|n| n.y + n.height / 2.0)
        .chain(groups.iter().map(|g| g.y + g.height))
        .fold(0.0_f64, f64::max)
        + OUTER_PADDING;

    LayoutGraph {
        width: total_width,
        height: total_height,
        nodes,
        groups,
        edges,
    }
}

fn rect_border_point(from: &NodeLayout, towards: &NodeLayout) -> Point {
    let cx = from.x;
    let cy = from.y;
    let tx = towards.x;
    let ty = towards.y;

    let dx = tx - cx;
    let dy = ty - cy;
    if dx.abs() < f64::EPSILON && dy.abs() < f64::EPSILON {
        return Point { x: cx, y: cy };
    }

    let hw = from.width / 2.0;
    let hh = from.height / 2.0;
    let scale_x = if dx.abs() > f64::EPSILON {
        hw / dx.abs()
    } else {
        f64::INFINITY
    };
    let scale_y = if dy.abs() > f64::EPSILON {
        hh / dy.abs()
    } else {
        f64::INFINITY
    };
    let t = scale_x.min(scale_y);

    Point {
        x: cx + dx * t,
        y: cy + dy * t,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::schema::{EdgeDef, GroupDef, ObjectDef, Scene};

    fn base_scene() -> Scene {
        Scene::from_json(r#"{"output_path": "/tmp/out.mp4"}"#).unwrap()
    }

    fn obj(id: &str, row: Option<usize>, col: Option<usize>, group: Option<&str>) -> ObjectDef {
        ObjectDef {
            id: id.to_string(),
            kind: "card".to_string(),
            label: Some(id.to_string()),
            sublabel: None,
            group: group.map(str::to_string),
            fill: None,
            stroke: None,
            text_color: None,
            width: None,
            height: None,
            row,
            col,
            icon: None,
            font_size: None,
            icon_size: None,
            icon_color: None,
            text_align: None,
        }
    }

    #[test]
    fn grid_layout_places_side_by_side() {
        let mut scene = base_scene();
        scene.objects = vec![
            obj("left", Some(0), Some(0), None),
            obj("right", Some(0), Some(1), None),
        ];

        let graph = run_grid_layout(&scene);
        let left = graph.nodes.iter().find(|n| n.id == "left").unwrap();
        let right = graph.nodes.iter().find(|n| n.id == "right").unwrap();

        assert!(left.x < right.x, "expected left.x ({}) < right.x ({})", left.x, right.x);
        assert_eq!(left.y, right.y, "expected left.y == right.y");
    }

    #[test]
    fn grid_layout_places_rows_vertically() {
        let mut scene = base_scene();
        scene.objects = vec![
            obj("top", Some(0), Some(0), None),
            obj("bottom", Some(1), Some(0), None),
        ];

        let graph = run_grid_layout(&scene);
        let top = graph.nodes.iter().find(|n| n.id == "top").unwrap();
        let bottom = graph.nodes.iter().find(|n| n.id == "bottom").unwrap();

        assert!(top.y < bottom.y, "expected top.y ({}) < bottom.y ({})", top.y, bottom.y);
        assert_eq!(top.x, bottom.x, "expected top.x == bottom.x");
    }

    #[test]
    fn grid_layout_computes_group_bounding_box_and_edges() {
        let mut scene = base_scene();
        scene.groups = vec![GroupDef {
            id: "g1".to_string(),
            label: Some("Group 1".to_string()),
            color: None,
        }];
        scene.objects = vec![
            obj("a", Some(0), Some(0), Some("g1")),
            obj("b", Some(0), Some(1), Some("g1")),
        ];
        scene.edges = vec![EdgeDef {
            id: None,
            from: "a".to_string(),
            to: "b".to_string(),
            label: None,
            color: None,
        }];

        let graph = run_grid_layout(&scene);
        assert_eq!(graph.groups.len(), 1);
        let g = &graph.groups[0];
        let a = graph.nodes.iter().find(|n| n.id == "a").unwrap();
        let b = graph.nodes.iter().find(|n| n.id == "b").unwrap();

        assert!(g.x < a.x - a.width / 2.0 && g.y < a.y - a.height / 2.0);
        assert!(g.x + g.width > b.x + b.width / 2.0);
        assert!(g.y + g.height > b.y + b.height / 2.0);
        assert_eq!((a.x - a.width / 2.0) - g.x, (g.x + g.width) - (b.x + b.width / 2.0));

        assert_eq!(graph.edges.len(), 1);
        let e = &graph.edges[0];
        assert_eq!(e.from, "a");
        assert_eq!(e.to, "b");
        assert!(e.points.len() >= 2);
        assert_eq!(e.points[0].x, a.x + a.width / 2.0);
        assert_eq!(e.points[1].x, b.x - b.width / 2.0);
        assert_eq!(e.points[0].y, a.y);
        assert_eq!(e.points[1].y, b.y);
    }

    #[test]
    fn grid_layout_vertical_edge_connects_dead_center() {
        let mut scene = base_scene();
        scene.objects = vec![
            obj("top", Some(0), Some(0), None),
            obj("bottom", Some(1), Some(0), None),
        ];
        scene.edges = vec![EdgeDef {
            id: None,
            from: "top".to_string(),
            to: "bottom".to_string(),
            label: None,
            color: None,
        }];

        let graph = run_grid_layout(&scene);
        let top = graph.nodes.iter().find(|n| n.id == "top").unwrap();
        let bottom = graph.nodes.iter().find(|n| n.id == "bottom").unwrap();
        let e = &graph.edges[0];

        assert_eq!(e.points[0].x, top.x);
        assert_eq!(e.points[1].x, bottom.x);
        assert_eq!(e.points[0].y, top.y + top.height / 2.0);
        assert_eq!(e.points[1].y, bottom.y - bottom.height / 2.0);
    }
}
