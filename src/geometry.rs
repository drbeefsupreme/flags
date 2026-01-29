use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

impl Point {
    pub fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }

    /// Calculate Euclidean distance to another point
    pub fn distance(&self, other: &Point) -> f64 {
        let dx = self.x - other.x;
        let dy = self.y - other.y;
        (dx * dx + dy * dy).sqrt()
    }

    /// Calculate angle from this point to another (in radians)
    pub fn angle_to(&self, other: &Point) -> f64 {
        let dx = other.x - self.x;
        let dy = other.y - self.y;
        dy.atan2(dx)
    }
}

/// Calculate the centroid of a set of points
pub fn centroid(points: &[Point]) -> Option<Point> {
    if points.is_empty() {
        return None;
    }
    let sum_x: f64 = points.iter().map(|p| p.x).sum();
    let sum_y: f64 = points.iter().map(|p| p.y).sum();
    let n = points.len() as f64;
    Some(Point::new(sum_x / n, sum_y / n))
}

/// Calculate the cross product of vectors OA and OB
pub fn cross_product(o: &Point, a: &Point, b: &Point) -> f64 {
    (a.x - o.x) * (b.y - o.y) - (a.y - o.y) * (b.x - o.x)
}

/// Compute the convex hull of a set of points using Graham scan
/// Returns points in counter-clockwise order
pub fn convex_hull(points: &[Point]) -> Vec<Point> {
    if points.len() < 3 {
        return points.to_vec();
    }

    let mut pts: Vec<Point> = points.to_vec();

    // Find the bottom-most point (or left-most in case of tie)
    let mut min_idx = 0;
    for i in 1..pts.len() {
        if pts[i].y < pts[min_idx].y
            || (pts[i].y == pts[min_idx].y && pts[i].x < pts[min_idx].x) {
            min_idx = i;
        }
    }
    pts.swap(0, min_idx);
    let pivot = pts[0];

    // Sort by polar angle with respect to pivot
    pts[1..].sort_by(|a, b| {
        let angle_a = pivot.angle_to(a);
        let angle_b = pivot.angle_to(b);
        angle_a.partial_cmp(&angle_b).unwrap_or(std::cmp::Ordering::Equal)
    });

    // Build the convex hull
    let mut hull: Vec<Point> = Vec::new();
    for p in pts {
        while hull.len() > 1 && cross_product(&hull[hull.len() - 2], &hull[hull.len() - 1], &p) <= 0.0 {
            hull.pop();
        }
        hull.push(p);
    }

    hull
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_distance_calculation() {
        let p1 = Point::new(0.0, 0.0);
        let p2 = Point::new(3.0, 4.0);
        assert!((p1.distance(&p2) - 5.0).abs() < 1e-10);

        let p3 = Point::new(1.0, 1.0);
        let p4 = Point::new(1.0, 1.0);
        assert!((p3.distance(&p4)).abs() < 1e-10);
    }

    #[test]
    fn test_angle_between_points() {
        let origin = Point::new(0.0, 0.0);
        let right = Point::new(1.0, 0.0);
        let up = Point::new(0.0, 1.0);

        assert!((origin.angle_to(&right) - 0.0).abs() < 1e-10);
        assert!((origin.angle_to(&up) - std::f64::consts::FRAC_PI_2).abs() < 1e-10);
    }

    #[test]
    fn test_centroid_calculation() {
        let points = vec![
            Point::new(0.0, 0.0),
            Point::new(2.0, 0.0),
            Point::new(1.0, 2.0),
        ];
        let c = centroid(&points).unwrap();
        assert!((c.x - 1.0).abs() < 1e-10);
        assert!((c.y - 2.0 / 3.0).abs() < 1e-10);

        assert!(centroid(&[]).is_none());
    }

    #[test]
    fn test_convex_hull_triangle() {
        let points = vec![
            Point::new(0.0, 0.0),
            Point::new(2.0, 0.0),
            Point::new(1.0, 2.0),
        ];
        let hull = convex_hull(&points);
        assert_eq!(hull.len(), 3);
    }

    #[test]
    fn test_convex_hull_with_interior_point() {
        let points = vec![
            Point::new(0.0, 0.0),
            Point::new(4.0, 0.0),
            Point::new(4.0, 4.0),
            Point::new(0.0, 4.0),
            Point::new(2.0, 2.0), // Interior point
        ];
        let hull = convex_hull(&points);
        assert_eq!(hull.len(), 4); // Interior point excluded
    }
}
