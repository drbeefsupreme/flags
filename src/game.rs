use serde::{Deserialize, Serialize};
use crate::geometry::Point;
use crate::ley_lines::{find_ley_lines, Edge, LEY_LINE_THRESHOLD};
use crate::pentagon::{is_convex_pentagon, is_pentagram, pentagram_center};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GameState {
    pub flags: Vec<Point>,
    pub ley_lines: Vec<(usize, usize)>,
    pub won: bool,
    pub crystal_position: Option<Point>,
}

impl Default for GameState {
    fn default() -> Self {
        Self::new()
    }
}

impl GameState {
    pub fn new() -> Self {
        Self {
            flags: Vec::new(),
            ley_lines: Vec::new(),
            won: false,
            crystal_position: None,
        }
    }

    /// Place a new flag and update game state
    pub fn place_flag(&mut self, position: Point) {
        if self.won {
            return; // Can't place flags after winning
        }

        self.flags.push(position);
        self.update_ley_lines();
        self.check_win_condition();
    }

    /// Update ley lines based on current flag positions
    fn update_ley_lines(&mut self) {
        let edges = find_ley_lines(&self.flags, LEY_LINE_THRESHOLD);
        self.ley_lines = edges.iter().map(|e| (e.a, e.b)).collect();
    }

    /// Check if the win condition is met
    fn check_win_condition(&mut self) {
        if self.flags.len() != 5 {
            return;
        }

        // Check if we have a valid pentagon
        if let Some(pentagon_indices) = is_convex_pentagon(&self.flags) {
            // Convert ley_lines to Edge format
            let edges: Vec<Edge> = self.ley_lines.iter()
                .map(|&(a, b)| Edge::new(a, b))
                .collect();

            // Check if ley lines form a pentagram
            if is_pentagram(&pentagon_indices, &edges) {
                self.won = true;
                self.crystal_position = pentagram_center(&self.flags, &pentagon_indices);
            }
        }
    }

    /// Reset the game to initial state
    pub fn reset(&mut self) {
        self.flags.clear();
        self.ley_lines.clear();
        self.won = false;
        self.crystal_position = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_place_flag() {
        let mut game = GameState::new();
        assert_eq!(game.flags.len(), 0);

        game.place_flag(Point::new(100.0, 100.0));
        assert_eq!(game.flags.len(), 1);

        game.place_flag(Point::new(200.0, 200.0));
        assert_eq!(game.flags.len(), 2);
    }

    #[test]
    fn test_ley_lines_update() {
        let mut game = GameState::new();

        // Place two close flags
        game.place_flag(Point::new(100.0, 100.0));
        game.place_flag(Point::new(150.0, 100.0));
        assert_eq!(game.ley_lines.len(), 1);

        // Place a distant flag
        game.place_flag(Point::new(500.0, 500.0));
        assert_eq!(game.ley_lines.len(), 1); // Still just one line
    }

    #[test]
    fn test_reset_game() {
        let mut game = GameState::new();
        game.place_flag(Point::new(100.0, 100.0));
        game.place_flag(Point::new(150.0, 100.0));

        game.reset();
        assert_eq!(game.flags.len(), 0);
        assert_eq!(game.ley_lines.len(), 0);
        assert!(!game.won);
        assert!(game.crystal_position.is_none());
    }

    #[test]
    fn test_win_condition() {
        let mut game = GameState::new();

        // Create a regular pentagon with radius small enough for ley lines
        let center = Point::new(300.0, 300.0);
        let radius = 70.0; // Small enough that diagonals are within ley line threshold

        for i in 0..5 {
            let angle = std::f64::consts::FRAC_PI_2 + (2.0 * std::f64::consts::PI * i as f64) / 5.0;
            let x = center.x + radius * angle.cos();
            let y = center.y + radius * angle.sin();
            game.place_flag(Point::new(x, y));
        }

        // With radius 70, all vertices are close enough to connect
        assert!(game.won);
        assert!(game.crystal_position.is_some());

        let crystal = game.crystal_position.unwrap();
        assert!((crystal.x - center.x).abs() < 1.0);
        assert!((crystal.y - center.y).abs() < 1.0);
    }

    #[test]
    fn test_no_win_with_large_pentagon() {
        let mut game = GameState::new();

        // Pentagon too large for ley lines to form pentagram
        let center = Point::new(300.0, 300.0);
        let radius = 200.0; // Too large - diagonals won't connect

        for i in 0..5 {
            let angle = std::f64::consts::FRAC_PI_2 + (2.0 * std::f64::consts::PI * i as f64) / 5.0;
            let x = center.x + radius * angle.cos();
            let y = center.y + radius * angle.sin();
            game.place_flag(Point::new(x, y));
        }

        assert!(!game.won);
    }

    #[test]
    fn test_cannot_place_after_win() {
        let mut game = GameState::new();

        // Create winning pentagon
        let center = Point::new(300.0, 300.0);
        let radius = 70.0;

        for i in 0..5 {
            let angle = std::f64::consts::FRAC_PI_2 + (2.0 * std::f64::consts::PI * i as f64) / 5.0;
            let x = center.x + radius * angle.cos();
            let y = center.y + radius * angle.sin();
            game.place_flag(Point::new(x, y));
        }

        assert!(game.won);
        let flag_count = game.flags.len();

        // Try to place another flag
        game.place_flag(Point::new(0.0, 0.0));
        assert_eq!(game.flags.len(), flag_count); // Should not change
    }
}
