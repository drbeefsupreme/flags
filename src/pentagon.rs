use crate::geometry::{convex_hull, centroid, Point};
use crate::ley_lines::{Edge, has_edge};

/// Check if 5 points form a convex pentagon
/// Returns the indices in convex hull order if valid, None otherwise
pub fn is_convex_pentagon(points: &[Point]) -> Option<Vec<usize>> {
    if points.len() != 5 {
        return None;
    }

    let hull = convex_hull(points);

    // All 5 points must be on the convex hull
    if hull.len() != 5 {
        return None;
    }

    // Find the original indices in hull order
    let mut indices = Vec::with_capacity(5);
    for hull_point in &hull {
        for (i, p) in points.iter().enumerate() {
            if (p.x - hull_point.x).abs() < 1e-10 && (p.y - hull_point.y).abs() < 1e-10 {
                indices.push(i);
                break;
            }
        }
    }

    if indices.len() == 5 {
        Some(indices)
    } else {
        None
    }
}

/// Check if the ley lines form a pentagram pattern from a pentagon
/// A pentagram has edges connecting each vertex to the two non-adjacent vertices
pub fn is_pentagram(pentagon_indices: &[usize], edges: &[Edge]) -> bool {
    if pentagon_indices.len() != 5 {
        return false;
    }

    // In a pentagram, each vertex connects to vertices that are 2 steps away
    // For indices [0,1,2,3,4] in order: we need edges (0,2), (0,3), (1,3), (1,4), (2,4)
    // That's the star pattern connecting non-adjacent vertices
    for i in 0..5 {
        // Connect to vertex 2 steps away
        let j = (i + 2) % 5;
        if !has_edge(edges, pentagon_indices[i], pentagon_indices[j]) {
            return false;
        }
    }

    true
}

/// Get the required diagonal edges for a pentagram
/// Returns the pairs of indices that need to be connected
pub fn pentagram_diagonals(pentagon_indices: &[usize]) -> Vec<(usize, usize)> {
    let mut diagonals = Vec::new();
    for i in 0..5 {
        let j = (i + 2) % 5;
        diagonals.push((pentagon_indices[i], pentagon_indices[j]));
    }
    diagonals
}

/// Calculate the center of the pentagram (centroid of the pentagon)
pub fn pentagram_center(points: &[Point], pentagon_indices: &[usize]) -> Option<Point> {
    let pentagon_points: Vec<Point> = pentagon_indices.iter().map(|&i| points[i]).collect();
    centroid(&pentagon_points)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn regular_pentagon(center: Point, radius: f64) -> Vec<Point> {
        let mut points = Vec::with_capacity(5);
        for i in 0..5 {
            let angle = std::f64::consts::FRAC_PI_2 + (2.0 * std::f64::consts::PI * i as f64) / 5.0;
            points.push(Point::new(
                center.x + radius * angle.cos(),
                center.y + radius * angle.sin(),
            ));
        }
        points
    }

    #[test]
    fn test_regular_pentagon_detection() {
        let points = regular_pentagon(Point::new(200.0, 200.0), 100.0);
        let result = is_convex_pentagon(&points);
        assert!(result.is_some());
        assert_eq!(result.unwrap().len(), 5);
    }

    #[test]
    fn test_irregular_convex_pentagon() {
        // Irregular but still convex pentagon
        let points = vec![
            Point::new(0.0, 0.0),
            Point::new(100.0, 10.0),
            Point::new(120.0, 80.0),
            Point::new(50.0, 120.0),
            Point::new(-20.0, 60.0),
        ];
        let result = is_convex_pentagon(&points);
        assert!(result.is_some());
    }

    #[test]
    fn test_non_convex_shape_rejected() {
        // 4 points forming a square with 1 point inside
        let points = vec![
            Point::new(0.0, 0.0),
            Point::new(100.0, 0.0),
            Point::new(100.0, 100.0),
            Point::new(0.0, 100.0),
            Point::new(50.0, 50.0), // Interior point
        ];
        let result = is_convex_pentagon(&points);
        assert!(result.is_none());
    }

    #[test]
    fn test_wrong_number_of_points() {
        let points = vec![
            Point::new(0.0, 0.0),
            Point::new(100.0, 0.0),
            Point::new(50.0, 86.6),
        ];
        assert!(is_convex_pentagon(&points).is_none());
    }

    #[test]
    fn test_pentagram_from_pentagon() {
        let points = regular_pentagon(Point::new(200.0, 200.0), 100.0);
        let pentagon_indices = is_convex_pentagon(&points).unwrap();

        // Create all the diagonal edges (pentagram pattern)
        let mut edges = Vec::new();
        for i in 0..5 {
            let j = (i + 2) % 5;
            edges.push(Edge::new(pentagon_indices[i], pentagon_indices[j]));
        }

        assert!(is_pentagram(&pentagon_indices, &edges));
    }

    #[test]
    fn test_incomplete_pentagram() {
        let pentagon_indices = vec![0, 1, 2, 3, 4];

        // Only some diagonal edges
        let edges = vec![
            Edge::new(0, 2),
            Edge::new(0, 3),
            // Missing other diagonals
        ];

        assert!(!is_pentagram(&pentagon_indices, &edges));
    }

    #[test]
    fn test_pentagram_center() {
        let center = Point::new(200.0, 200.0);
        let points = regular_pentagon(center, 100.0);
        let pentagon_indices = is_convex_pentagon(&points).unwrap();

        let calc_center = pentagram_center(&points, &pentagon_indices).unwrap();
        assert!((calc_center.x - center.x).abs() < 1e-10);
        assert!((calc_center.y - center.y).abs() < 1e-10);
    }
}
