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

/// A 2D velocity vector
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Velocity {
    pub dx: f64,
    pub dy: f64,
}

impl Velocity {
    pub fn new(dx: f64, dy: f64) -> Self {
        Self { dx, dy }
    }

    pub fn zero() -> Self {
        Self { dx: 0.0, dy: 0.0 }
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
            || (pts[i].y == pts[min_idx].y && pts[i].x < pts[min_idx].x)
        {
            min_idx = i;
        }
    }
    pts.swap(0, min_idx);
    let pivot = pts[0];

    // Sort by polar angle with respect to pivot
    pts[1..].sort_by(|a, b| {
        let angle_a = pivot.angle_to(a);
        let angle_b = pivot.angle_to(b);
        angle_a
            .partial_cmp(&angle_b)
            .unwrap_or(std::cmp::Ordering::Equal)
    });

    // Build the convex hull
    let mut hull: Vec<Point> = Vec::new();
    for p in pts {
        while hull.len() > 1
            && cross_product(&hull[hull.len() - 2], &hull[hull.len() - 1], &p) <= 0.0
        {
            hull.pop();
        }
        hull.push(p);
    }

    hull
}

/// Check if a point is inside a convex polygon (given in order)
pub fn point_in_convex_polygon(point: &Point, polygon: &[Point]) -> bool {
    if polygon.len() < 3 {
        return false;
    }

    let n = polygon.len();
    for i in 0..n {
        let a = &polygon[i];
        let b = &polygon[(i + 1) % n];
        let cross = cross_product(a, b, point);
        if cross < 0.0 {
            return false;
        }
    }
    true
}

/// Calculate the "regularity" of a pentagon (0.0 to 1.0)
/// 1.0 = perfect regular pentagon, lower = more irregular
pub fn pentagon_regularity(points: &[Point]) -> f64 {
    if points.len() != 5 {
        return 0.0;
    }

    // Calculate all 5 side lengths
    let mut sides = Vec::with_capacity(5);
    for i in 0..5 {
        let dist = points[i].distance(&points[(i + 1) % 5]);
        sides.push(dist);
    }

    let avg_side = sides.iter().sum::<f64>() / 5.0;
    if avg_side < 1e-10 {
        return 0.0;
    }

    // Calculate variance of side lengths
    let variance: f64 = sides.iter().map(|s| (s - avg_side).powi(2)).sum::<f64>() / 5.0;
    let std_dev = variance.sqrt();

    // Coefficient of variation (lower = more regular)
    let cv = std_dev / avg_side;

    // Convert to 0-1 score (cv of 0 = score 1, cv of 0.5+ = score ~0)
    (1.0 - cv * 2.0).max(0.0).min(1.0)
}

/// Calculate the inner pentagon formed by pentagram intersections
/// Returns the 5 intersection points of the star's lines
pub fn pentagram_inner_region(pentagon: &[Point]) -> Option<Vec<Point>> {
    if pentagon.len() != 5 {
        return None;
    }

    // The inner pentagon is formed by intersecting the diagonals
    // Each diagonal connects vertex i to vertex (i+2) mod 5
    // The inner vertex opposite to pentagon vertex i is the intersection
    // of diagonals (i+1, i+3) and (i+2, i+4)

    let mut inner = Vec::with_capacity(5);

    for i in 0..5 {
        // Lines forming the inner vertex opposite to pentagon[i]
        let a1 = pentagon[(i + 1) % 5];
        let a2 = pentagon[(i + 3) % 5];
        let b1 = pentagon[(i + 2) % 5];
        let b2 = pentagon[(i + 4) % 5];

        if let Some(intersection) = line_intersection(&a1, &a2, &b1, &b2) {
            inner.push(intersection);
        } else {
            return None;
        }
    }

    Some(inner)
}

/// Find intersection point of two lines (a1-a2) and (b1-b2)
pub fn line_intersection(a1: &Point, a2: &Point, b1: &Point, b2: &Point) -> Option<Point> {
    let d1x = a2.x - a1.x;
    let d1y = a2.y - a1.y;
    let d2x = b2.x - b1.x;
    let d2y = b2.y - b1.y;

    let cross = d1x * d2y - d1y * d2x;
    if cross.abs() < 1e-10 {
        return None; // Parallel lines
    }

    let dx = b1.x - a1.x;
    let dy = b1.y - a1.y;

    let t = (dx * d2y - dy * d2x) / cross;

    Some(Point::new(a1.x + t * d1x, a1.y + t * d1y))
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

    #[test]
    fn test_point_in_convex_polygon() {
        let square = vec![
            Point::new(0.0, 0.0),
            Point::new(10.0, 0.0),
            Point::new(10.0, 10.0),
            Point::new(0.0, 10.0),
        ];

        assert!(point_in_convex_polygon(&Point::new(5.0, 5.0), &square));
        assert!(!point_in_convex_polygon(&Point::new(15.0, 5.0), &square));
    }

    #[test]
    fn test_pentagon_regularity_perfect() {
        // Create a regular pentagon
        let center = Point::new(0.0, 0.0);
        let radius = 100.0;
        let mut points = Vec::with_capacity(5);
        for i in 0..5 {
            let angle =
                std::f64::consts::FRAC_PI_2 + (2.0 * std::f64::consts::PI * i as f64) / 5.0;
            points.push(Point::new(
                center.x + radius * angle.cos(),
                center.y + radius * angle.sin(),
            ));
        }

        let regularity = pentagon_regularity(&points);
        assert!(regularity > 0.95); // Should be very close to 1.0
    }

    #[test]
    fn test_pentagon_regularity_irregular() {
        // Create an irregular pentagon
        let points = vec![
            Point::new(0.0, 0.0),
            Point::new(100.0, 0.0),
            Point::new(150.0, 50.0),
            Point::new(75.0, 120.0),
            Point::new(-30.0, 40.0),
        ];

        let regularity = pentagon_regularity(&points);
        assert!(regularity < 0.9); // Should be noticeably irregular
    }

    #[test]
    fn test_line_intersection() {
        let a1 = Point::new(0.0, 0.0);
        let a2 = Point::new(10.0, 10.0);
        let b1 = Point::new(0.0, 10.0);
        let b2 = Point::new(10.0, 0.0);

        let intersection = line_intersection(&a1, &a2, &b1, &b2).unwrap();
        assert!((intersection.x - 5.0).abs() < 1e-10);
        assert!((intersection.y - 5.0).abs() < 1e-10);
    }

    #[test]
    fn test_pentagram_inner_region() {
        // Create a regular pentagon
        let center = Point::new(200.0, 200.0);
        let radius = 100.0;
        let mut pentagon = Vec::with_capacity(5);
        for i in 0..5 {
            let angle =
                std::f64::consts::FRAC_PI_2 + (2.0 * std::f64::consts::PI * i as f64) / 5.0;
            pentagon.push(Point::new(
                center.x + radius * angle.cos(),
                center.y + radius * angle.sin(),
            ));
        }

        let inner = pentagram_inner_region(&pentagon).unwrap();
        assert_eq!(inner.len(), 5);

        // The inner pentagon should be centered at the same point
        let inner_center = centroid(&inner).unwrap();
        assert!((inner_center.x - center.x).abs() < 1.0);
        assert!((inner_center.y - center.y).abs() < 1.0);
    }
}
