pub mod dot;
pub mod grid;
pub mod parser;

pub use dot::to_dot;
pub use grid::run_grid_layout;
pub use parser::{
    parse_dot_json, run_dot_layout, EdgeLayout, GroupLayout, LayoutError, LayoutGraph, NodeLayout,
    Point,
};

use crate::schema::Scene;

pub fn compute_layout(scene: &Scene) -> Result<LayoutGraph, LayoutError> {
    if scene
        .objects
        .iter()
        .any(|obj| obj.row.is_some() || obj.col.is_some())
    {
        Ok(run_grid_layout(scene))
    } else {
        run_dot_layout(scene)
    }
}
