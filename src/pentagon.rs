use crate::geometry::{centroid, convex_hull, pentagon_regularity, pentagram_inner_region, Point};
use crate::ley_lines::{has_edge, Edge};

/// A detected pentagram with its properties
#[derive(Debug, Clone)]
pub struct Pentagram {
    /// Indices of the 5 flags forming this pentagram (in hull order)
    pub flag_indices: Vec<usize>,
    /// Center point of the pentagram
    pub center: Point,
    /// Regularity score (0.0 to 1.0, higher = more perfect)
    pub regularity: f64,
    /// The inner pentagon region (for capture detection)
    pub inner_region: Vec<Point>,
}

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
    for i in 0..5 {
        let j = (i + 2) % 5;
        if !has_edge(edges, pentagon_indices[i], pentagon_indices[j]) {
            return false;
        }
    }

    true
}

/// Get the required diagonal edges for a pentagram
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

/// Find all valid pentagrams among a set of flags
/// Returns a list of Pentagram structs for each valid pentagram found
pub fn find_all_pentagrams(flags: &[Point], edges: &[Edge]) -> Vec<Pentagram> {
    let mut pentagrams = Vec::new();

    if flags.len() < 5 {
        return pentagrams;
    }

    // Generate all combinations of 5 flags
    let n = flags.len();
    for i0 in 0..n {
        for i1 in (i0 + 1)..n {
            for i2 in (i1 + 1)..n {
                for i3 in (i2 + 1)..n {
                    for i4 in (i3 + 1)..n {
                        let indices = vec![i0, i1, i2, i3, i4];
                        let points: Vec<Point> = indices.iter().map(|&i| flags[i]).collect();

                        // Check if these 5 points form a convex pentagon
                        if let Some(hull_order) = is_convex_pentagon(&points) {
                            // Map back to original flag indices in hull order
                            let ordered_indices: Vec<usize> =
                                hull_order.iter().map(|&i| indices[i]).collect();

                            // Check if ley lines form a pentagram
                            if is_pentagram(&ordered_indices, edges) {
                                let ordered_points: Vec<Point> =
                                    ordered_indices.iter().map(|&i| flags[i]).collect();

                                if let (Some(center), Some(inner)) = (
                                    centroid(&ordered_points),
                                    pentagram_inner_region(&ordered_points),
                                ) {
                                    let regularity = pentagon_regularity(&ordered_points);

                                    pentagrams.push(Pentagram {
                                        flag_indices: ordered_indices,
                                        center,
                                        regularity,
                                        inner_region: inner,
                                    });
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    pentagrams
}

/// Check if a point is captured by a pentagram (inside its inner region)
pub fn is_point_captured(point: &Point, pentagram: &Pentagram) -> bool {
    use crate::geometry::point_in_convex_polygon;
    point_in_convex_polygon(point, &pentagram.inner_region)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn regular_pentagon(center: Point, radius: f64) -> Vec<Point> {
        let mut points = Vec::with_capacity(5);
        for i in 0..5 {
            let angle =
                std::f64::consts::FRAC_PI_2 + (2.0 * std::f64::consts::PI * i as f64) / 5.0;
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
        let points = vec![
            Point::new(0.0, 0.0),
            Point::new(100.0, 0.0),
            Point::new(100.0, 100.0),
            Point::new(0.0, 100.0),
            Point::new(50.0, 50.0),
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

        let edges = vec![Edge::new(0, 2), Edge::new(0, 3)];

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

    #[test]
    fn test_find_all_pentagrams_single() {
        let flags = regular_pentagon(Point::new(200.0, 200.0), 70.0);

        // Create all edges for a pentagram
        let mut edges = Vec::new();
        for i in 0..5 {
            let j = (i + 2) % 5;
            edges.push(Edge::new(i, j));
        }

        let pentagrams = find_all_pentagrams(&flags, &edges);
        assert_eq!(pentagrams.len(), 1);
        assert!(pentagrams[0].regularity > 0.95);
    }

    #[test]
    fn test_find_all_pentagrams_with_extra_flags() {
        // 5 flags forming a pentagon + 1 extra flag far away
        let mut flags = regular_pentagon(Point::new(200.0, 200.0), 70.0);
        flags.push(Point::new(500.0, 500.0));

        // Create edges only between the first 5 flags
        let mut edges = Vec::new();
        for i in 0..5 {
            let j = (i + 2) % 5;
            edges.push(Edge::new(i, j));
        }

        let pentagrams = find_all_pentagrams(&flags, &edges);
        assert_eq!(pentagrams.len(), 1);
    }

    #[test]
    fn test_point_captured_in_pentagram() {
        let flags = regular_pentagon(Point::new(200.0, 200.0), 100.0);

        let mut edges = Vec::new();
        for i in 0..5 {
            let j = (i + 2) % 5;
            edges.push(Edge::new(i, j));
        }

        let pentagrams = find_all_pentagrams(&flags, &edges);
        assert_eq!(pentagrams.len(), 1);

        let pentagram = &pentagrams[0];

        // Center should be captured
        assert!(is_point_captured(&Point::new(200.0, 200.0), pentagram));

        // Point far away should not be captured
        assert!(!is_point_captured(&Point::new(500.0, 500.0), pentagram));
    }
}
