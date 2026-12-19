use super::easing::ease_in_out_cubic;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Camera {
    pub x: f32,
    pub y: f32,
    pub zoom: f32,
}

impl Default for Camera {
    fn default() -> Self {
        Self {
            x: 0.0,
            y: 0.0,
            zoom: 1.0,
        }
    }
}

impl Camera {
    pub fn interpolate(from: &Camera, to: &Camera, t: f32) -> Camera {
        let e = ease_in_out_cubic(t);
        Camera {
            x: from.x + (to.x - from.x) * e,
            y: from.y + (to.y - from.y) * e,
            zoom: from.zoom + (to.zoom - from.zoom) * e,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn camera_interpolate_endpoints_and_midpoint() {
        let from = Camera {
            x: 0.0,
            y: 0.0,
            zoom: 1.0,
        };
        let to = Camera {
            x: 100.0,
            y: 200.0,
            zoom: 2.0,
        };

        assert_eq!(Camera::interpolate(&from, &to, 0.0), from);
        assert_eq!(Camera::interpolate(&from, &to, 1.0), to);

        let mid = Camera::interpolate(&from, &to, 0.5);
        assert!((mid.x - 50.0).abs() < 1e-5);
        assert!((mid.y - 100.0).abs() < 1e-5);
        assert!((mid.zoom - 1.5).abs() < 1e-5);
    }
}
