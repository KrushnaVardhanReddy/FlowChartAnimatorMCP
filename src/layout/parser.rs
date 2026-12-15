use crate::layout::dot::to_dot;
use crate::schema::Scene;
use serde::Deserialize;
use std::collections::HashMap;
use std::io::{ErrorKind, Write};
use std::process::{Command, Stdio};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum LayoutError {
    #[error("Failed to execute `dot`: {0}")]
    DotExecution(String),

    #[error("`dot` exited with non-zero status: {0}")]
    DotFailed(String),

    #[error("Failed to parse `dot -Tjson` output: {0}")]
    JsonParse(#[from] serde_json::Error),

    #[error("Invalid `dot -Tjson` layout data: {0}")]
    InvalidData(String),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct NodeLayout {
    pub id: String,
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct GroupLayout {
    pub id: String,
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct EdgeLayout {
    pub from: String,
    pub to: String,
    pub points: Vec<Point>,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct LayoutGraph {
    pub width: f64,
    pub height: f64,
    pub nodes: Vec<NodeLayout>,
    pub groups: Vec<GroupLayout>,
    pub edges: Vec<EdgeLayout>,
}

#[derive(Debug, Deserialize)]
struct DotGraph {
    bb: Option<String>,
    #[serde(default)]
    objects: Vec<DotObject>,
    #[serde(default)]
    edges: Vec<DotEdge>,
}

#[derive(Debug, Deserialize)]
struct DotObject {
    _gvid: usize,
    name: String,
    bb: Option<String>,
    pos: Option<String>,
    width: Option<String>,
    height: Option<String>,
}

#[derive(Debug, Deserialize)]
struct DotEdge {
    tail: usize,
    head: usize,
    pos: Option<String>,
}

fn parse_point(s: &str) -> Result<Point, LayoutError> {
    let mut parts = s.split(',');
    let x = parts
        .next()
        .and_then(|v| v.trim().parse::<f64>().ok())
        .ok_or_else(|| LayoutError::InvalidData(format!("invalid point x in '{s}'")))?;
    let y = parts
        .next()
        .and_then(|v| v.trim().parse::<f64>().ok())
        .ok_or_else(|| LayoutError::InvalidData(format!("invalid point y in '{s}'")))?;
    Ok(Point { x, y })
}

fn parse_bb(bb: &str) -> Result<(f64, f64, f64, f64), LayoutError> {
    let nums: Vec<f64> = bb
        .split(',')
        .map(|s| {
            s.trim()
                .parse::<f64>()
                .map_err(|_| LayoutError::InvalidData(format!("invalid bb '{bb}'")))
        })
        .collect::<Result<Vec<_>, _>>()?;
    if nums.len() != 4 {
        return Err(LayoutError::InvalidData(format!(
            "expected 4 values in bb '{bb}'"
        )));
    }
    let (llx, lly, urx, ury) = (nums[0], nums[1], nums[2], nums[3]);
    Ok((llx, lly, urx - llx, ury - lly))
}

fn parse_edge_points(pos: &str) -> Result<Vec<Point>, LayoutError> {
    let mut start_point: Option<Point> = None;
    let mut end_point: Option<Point> = None;
    let mut points = Vec::new();

    for token in pos.split_whitespace() {
        if let Some(rest) = token.strip_prefix("s,") {
            start_point = Some(parse_point(rest)?);
        } else if let Some(rest) = token.strip_prefix("e,") {
            end_point = Some(parse_point(rest)?);
        } else {
            points.push(parse_point(token)?);
        }
    }

    if let Some(s) = start_point {
        points.insert(0, s);
    }
    if let Some(e) = end_point {
        points.push(e);
    }

    Ok(points)
}

pub fn parse_dot_json(json_str: &str) -> Result<LayoutGraph, LayoutError> {
    let dot_graph: DotGraph = serde_json::from_str(json_str)?;

    let (_, _, width, height) = match dot_graph.bb.as_deref() {
        Some(bb) => parse_bb(bb)?,
        None => (0.0, 0.0, 0.0, 0.0),
    };

    let mut gvid_to_name: HashMap<usize, String> = HashMap::new();
    let mut nodes = Vec::new();
    let mut groups = Vec::new();

    for obj in dot_graph.objects {
        if let Some(cluster_id) = obj.name.strip_prefix("cluster_") {
            if let Some(bb) = obj.bb.as_deref() {
                let (x, y, w, h) = parse_bb(bb)?;
                groups.push(GroupLayout {
                    id: cluster_id.to_string(),
                    x,
                    y,
                    width: w,
                    height: h,
                });
            }
            continue;
        }

        gvid_to_name.insert(obj._gvid, obj.name.clone());

        if let Some(pos_str) = obj.pos.as_deref() {
            let center = parse_point(pos_str)?;
            let w_inches = obj
                .width
                .as_deref()
                .and_then(|s| s.parse::<f64>().ok())
                .unwrap_or(1.0);
            let h_inches = obj
                .height
                .as_deref()
                .and_then(|s| s.parse::<f64>().ok())
                .unwrap_or(0.5);

            nodes.push(NodeLayout {
                id: obj.name,
                x: center.x,
                y: center.y,
                width: w_inches * 72.0,
                height: h_inches * 72.0,
            });
        }
    }

    let mut edges = Vec::new();
    for edge in dot_graph.edges {
        let from = gvid_to_name
            .get(&edge.tail)
            .cloned()
            .ok_or_else(|| LayoutError::InvalidData(format!("unknown tail gvid {}", edge.tail)))?;
        let to = gvid_to_name
            .get(&edge.head)
            .cloned()
            .ok_or_else(|| LayoutError::InvalidData(format!("unknown head gvid {}", edge.head)))?;

        let points = match edge.pos.as_deref() {
            Some(pos) => parse_edge_points(pos)?,
            None => Vec::new(),
        };

        edges.push(EdgeLayout { from, to, points });
    }

    Ok(LayoutGraph {
        width,
        height,
        nodes,
        groups,
        edges,
    })
}

pub fn run_dot_layout(scene: &Scene) -> Result<LayoutGraph, LayoutError> {
    let dot_src = to_dot(scene);

    let mut child = Command::new("dot")
        .arg("-Tjson")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| {
            if e.kind() == ErrorKind::NotFound {
                LayoutError::DotExecution(
                    "`dot` (Graphviz) not found in $PATH. Please install Graphviz.".to_string(),
                )
            } else {
                LayoutError::DotExecution(e.to_string())
            }
        })?;

    if let Some(mut stdin) = child.stdin.take() {
        stdin
            .write_all(dot_src.as_bytes())
            .map_err(|e| LayoutError::DotExecution(format!("failed to write to dot stdin: {e}")))?;
    }

    let output = child
        .wait_with_output()
        .map_err(|e| LayoutError::DotExecution(e.to_string()))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(LayoutError::DotFailed(stderr.trim().to_string()));
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    parse_dot_json(&stdout)
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIXTURE_DOT_JSON: &str = r#"{
        "name": "G",
        "directed": true,
        "strict": false,
        "bb": "0,0,300,200",
        "objects": [
            {
                "name": "cluster_backend",
                "bb": "120,10,280,190",
                "label": "Backend Services",
                "_gvid": 0,
                "nodes": [2]
            },
            {
                "_gvid": 1,
                "name": "client",
                "label": "Client",
                "pos": "50,100",
                "width": "1.5",
                "height": "0.75"
            },
            {
                "_gvid": 2,
                "name": "api",
                "label": "API",
                "pos": "200,100",
                "width": "1.0",
                "height": "0.5"
            }
        ],
        "edges": [
            {
                "_gvid": 0,
                "tail": 1,
                "head": 2,
                "pos": "e,164,100 104,100 124,100 144,100 154,100"
            }
        ]
    }"#;

    #[test]
    fn parses_dot_json_fixture_into_layout_graph() {
        let graph = parse_dot_json(FIXTURE_DOT_JSON).expect("should parse fixture");

        assert_eq!(graph.width, 300.0);
        assert_eq!(graph.height, 200.0);

        assert_eq!(graph.groups.len(), 1);
        assert_eq!(
            graph.groups[0],
            GroupLayout {
                id: "backend".to_string(),
                x: 120.0,
                y: 10.0,
                width: 160.0,
                height: 180.0,
            }
        );

        assert_eq!(graph.nodes.len(), 2);
        assert_eq!(
            graph.nodes[0],
            NodeLayout {
                id: "client".to_string(),
                x: 50.0,
                y: 100.0,
                width: 108.0,
                height: 54.0,
            }
        );
        assert_eq!(
            graph.nodes[1],
            NodeLayout {
                id: "api".to_string(),
                x: 200.0,
                y: 100.0,
                width: 72.0,
                height: 36.0,
            }
        );

        assert_eq!(graph.edges.len(), 1);
        assert_eq!(graph.edges[0].from, "client");
        assert_eq!(graph.edges[0].to, "api");
        assert_eq!(
            graph.edges[0].points,
            vec![
                Point { x: 104.0, y: 100.0 },
                Point { x: 124.0, y: 100.0 },
                Point { x: 144.0, y: 100.0 },
                Point { x: 154.0, y: 100.0 },
                Point { x: 164.0, y: 100.0 },
            ]
        );
    }
}
