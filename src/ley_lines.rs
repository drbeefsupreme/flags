use crate::geometry::Point;

/// Default threshold distance for ley line connections
pub const LEY_LINE_THRESHOLD: f64 = 150.0;

/// Represents an edge between two flags (by index)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Edge {
    pub a: usize,
    pub b: usize,
}

impl Edge {
    pub fn new(a: usize, b: usize) -> Self {
        // Always store with smaller index first for consistency
        if a < b {
            Self { a, b }
        } else {
            Self { a: b, b: a }
        }
    }

    /// Check if this edge connects the given two indices
    pub fn connects(&self, i: usize, j: usize) -> bool {
        (self.a == i && self.b == j) || (self.a == j && self.b == i)
    }
}

/// Find all ley lines (edges) between flags that are within the threshold distance
pub fn find_ley_lines(flags: &[Point], threshold: f64) -> Vec<Edge> {
    let mut edges = Vec::new();

    for i in 0..flags.len() {
        for j in (i + 1)..flags.len() {
            if flags[i].distance(&flags[j]) < threshold {
                edges.push(Edge::new(i, j));
            }
        }
    }

    edges
}

/// Check if an edge exists in a list of edges
pub fn has_edge(edges: &[Edge], a: usize, b: usize) -> bool {
    edges.iter().any(|e| e.connects(a, b))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_no_ley_lines_for_distant_flags() {
        let flags = vec![
            Point::new(0.0, 0.0),
            Point::new(200.0, 200.0),
        ];
        let edges = find_ley_lines(&flags, LEY_LINE_THRESHOLD);
        assert!(edges.is_empty());
    }

    #[test]
    fn test_ley_line_for_close_flags() {
        let flags = vec![
            Point::new(0.0, 0.0),
            Point::new(50.0, 50.0),
        ];
        let edges = find_ley_lines(&flags, LEY_LINE_THRESHOLD);
        assert_eq!(edges.len(), 1);
        assert!(edges[0].connects(0, 1));
    }

    #[test]
    fn test_multiple_ley_lines() {
        // Triangle of close flags
        let flags = vec![
            Point::new(0.0, 0.0),
            Point::new(100.0, 0.0),
            Point::new(50.0, 86.6),
        ];
        let edges = find_ley_lines(&flags, LEY_LINE_THRESHOLD);
        assert_eq!(edges.len(), 3);
        assert!(has_edge(&edges, 0, 1));
        assert!(has_edge(&edges, 0, 2));
        assert!(has_edge(&edges, 1, 2));
    }

    #[test]
    fn test_edge_consistency() {
        let e1 = Edge::new(2, 5);
        let e2 = Edge::new(5, 2);
        assert_eq!(e1, e2);
        assert!(e1.connects(2, 5));
        assert!(e1.connects(5, 2));
    }
}
