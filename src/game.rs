use serde::{Deserialize, Serialize};

use crate::geometry::{Point, Velocity};
use crate::ley_lines::{find_ley_lines, Edge, LEY_LINE_THRESHOLD};
use crate::pentagon::{find_all_pentagrams, is_point_captured};

/// Maximum number of flags allowed
pub const MAX_FLAGS: usize = 25;

/// Number of focus points in the game
pub const NUM_FOCUS_POINTS: usize = 5;

/// Map dimensions
pub const MAP_WIDTH: f64 = 800.0;
pub const MAP_HEIGHT: f64 = 600.0;

/// Focus point drift speed
pub const DRIFT_SPEED: f64 = 0.5;

/// A crystal focus point that drifts around the map
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FocusPoint {
    pub id: usize,
    pub position: Point,
    pub velocity: Velocity,
    pub captured: bool,
    pub capturing_pentagram: Option<Vec<usize>>, // flag indices of capturing pentagram
}

impl FocusPoint {
    pub fn new(id: usize, x: f64, y: f64, dx: f64, dy: f64) -> Self {
        Self {
            id,
            position: Point::new(x, y),
            velocity: Velocity::new(dx, dy),
            captured: false,
            capturing_pentagram: None,
        }
    }

    /// Update position based on velocity, bounce off walls
    pub fn update(&mut self) {
        if self.captured {
            return;
        }

        self.position.x += self.velocity.dx;
        self.position.y += self.velocity.dy;

        // Bounce off walls
        if self.position.x < 50.0 || self.position.x > MAP_WIDTH - 50.0 {
            self.velocity.dx = -self.velocity.dx;
            self.position.x = self.position.x.clamp(50.0, MAP_WIDTH - 50.0);
        }
        if self.position.y < 50.0 || self.position.y > MAP_HEIGHT - 50.0 {
            self.velocity.dy = -self.velocity.dy;
            self.position.y = self.position.y.clamp(50.0, MAP_HEIGHT - 50.0);
        }
    }

    /// Capture this focus point with a pentagram
    pub fn capture(&mut self, pentagram_indices: Vec<usize>) {
        self.captured = true;
        self.velocity = Velocity::zero();
        self.capturing_pentagram = Some(pentagram_indices);
    }

    /// Release this focus point
    pub fn release(&mut self, new_dx: f64, new_dy: f64) {
        self.captured = false;
        self.velocity = Velocity::new(new_dx, new_dy);
        self.capturing_pentagram = None;
    }
}

/// A manifested crystal
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Crystal {
    pub id: usize,
    pub position: Point,
    pub size: f64, // Based on pentagram regularity (0.0 to 1.0)
    pub focus_point_id: usize,
    pub pentagram_indices: Vec<usize>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GameState {
    pub flags: Vec<Point>,
    pub ley_lines: Vec<(usize, usize)>,
    pub focus_points: Vec<FocusPoint>,
    pub crystals: Vec<Crystal>,
    pub cmi: f64, // Crystal Manifestation Index
    pub debug_mode: bool,
}

impl Default for GameState {
    fn default() -> Self {
        Self::new()
    }
}

impl GameState {
    pub fn new() -> Self {
        let mut state = Self {
            flags: Vec::new(),
            ley_lines: Vec::new(),
            focus_points: Vec::new(),
            crystals: Vec::new(),
            cmi: 0.0,
            debug_mode: false,
        };
        state.initialize_focus_points();
        state
    }

    /// Initialize focus points with random positions and velocities
    fn initialize_focus_points(&mut self) {
        use std::f64::consts::PI;

        self.focus_points.clear();

        // Deterministic but varied starting positions
        for i in 0..NUM_FOCUS_POINTS {
            let angle = (i as f64 / NUM_FOCUS_POINTS as f64) * 2.0 * PI;
            let radius = 150.0 + (i as f64 * 30.0);
            let x = MAP_WIDTH / 2.0 + radius * angle.cos();
            let y = MAP_HEIGHT / 2.0 + radius * angle.sin();

            // Varied velocities
            let vel_angle = angle + PI / 3.0;
            let speed = DRIFT_SPEED * (0.5 + (i as f64 * 0.2));
            let dx = speed * vel_angle.cos();
            let dy = speed * vel_angle.sin();

            self.focus_points.push(FocusPoint::new(i, x, y, dx, dy));
        }
    }

    /// Place a new flag and update game state
    pub fn place_flag(&mut self, position: Point) -> bool {
        if self.flags.len() >= MAX_FLAGS {
            return false;
        }

        // Clamp position to map bounds
        let clamped = Point::new(
            position.x.clamp(20.0, MAP_WIDTH - 20.0),
            position.y.clamp(20.0, MAP_HEIGHT - 20.0),
        );

        self.flags.push(clamped);
        self.update_ley_lines();
        self.check_captures();
        true
    }

    /// Remove a flag by index
    pub fn remove_flag(&mut self, index: usize) -> bool {
        if index >= self.flags.len() {
            return false;
        }

        // Find any crystals that depend on this flag and release them
        let mut crystals_to_remove = Vec::new();
        for (i, crystal) in self.crystals.iter().enumerate() {
            if crystal.pentagram_indices.contains(&index) {
                crystals_to_remove.push(i);
                // Release the focus point
                if let Some(fp) = self
                    .focus_points
                    .iter_mut()
                    .find(|fp| fp.id == crystal.focus_point_id)
                {
                    // Give it a new random-ish velocity
                    let angle = (crystal.focus_point_id as f64 * 1.5) % std::f64::consts::TAU;
                    fp.release(DRIFT_SPEED * angle.cos(), DRIFT_SPEED * angle.sin());
                }
            }
        }

        // Remove crystals in reverse order to maintain indices
        for i in crystals_to_remove.into_iter().rev() {
            self.crystals.remove(i);
        }

        // Remove the flag
        self.flags.remove(index);

        // Update all crystal pentagram indices that are > index
        for crystal in &mut self.crystals {
            for idx in &mut crystal.pentagram_indices {
                if *idx > index {
                    *idx -= 1;
                }
            }
        }

        // Update focus point capturing_pentagram indices
        for fp in &mut self.focus_points {
            if let Some(ref mut indices) = fp.capturing_pentagram {
                if indices.contains(&index) {
                    // This pentagram is broken
                    fp.capturing_pentagram = None;
                } else {
                    // Adjust indices
                    for idx in indices.iter_mut() {
                        if *idx > index {
                            *idx -= 1;
                        }
                    }
                }
            }
        }

        self.update_ley_lines();
        self.update_cmi();
        self.check_captures();
        true
    }

    /// Update a flag's position (for dragging)
    pub fn update_flag_position(&mut self, index: usize, position: Point) -> bool {
        if index >= self.flags.len() {
            return false;
        }

        let clamped = Point::new(
            position.x.clamp(20.0, MAP_WIDTH - 20.0),
            position.y.clamp(20.0, MAP_HEIGHT - 20.0),
        );

        self.flags[index] = clamped;
        self.update_ley_lines();

        // Check if any crystals' pentagrams are now broken
        self.validate_crystals();
        self.check_captures();
        true
    }

    /// Update ley lines based on current flag positions
    fn update_ley_lines(&mut self) {
        let edges = find_ley_lines(&self.flags, LEY_LINE_THRESHOLD);
        self.ley_lines = edges.iter().map(|e| (e.a, e.b)).collect();
    }

    /// Validate existing crystals - release any whose pentagrams are broken
    fn validate_crystals(&mut self) {
        let edges: Vec<Edge> = self
            .ley_lines
            .iter()
            .map(|&(a, b)| Edge::new(a, b))
            .collect();

        let valid_pentagrams = find_all_pentagrams(&self.flags, &edges);

        let mut crystals_to_remove = Vec::new();

        for (i, crystal) in self.crystals.iter().enumerate() {
            // Check if this crystal's pentagram still exists
            let still_valid = valid_pentagrams.iter().any(|p| {
                let mut sorted_crystal = crystal.pentagram_indices.clone();
                sorted_crystal.sort();
                let mut sorted_pentagram = p.flag_indices.clone();
                sorted_pentagram.sort();
                sorted_crystal == sorted_pentagram
            });

            if !still_valid {
                crystals_to_remove.push(i);
                // Release the focus point
                if let Some(fp) = self
                    .focus_points
                    .iter_mut()
                    .find(|fp| fp.id == crystal.focus_point_id)
                {
                    let angle = (crystal.focus_point_id as f64 * 1.7) % std::f64::consts::TAU;
                    fp.release(DRIFT_SPEED * angle.cos(), DRIFT_SPEED * angle.sin());
                }
            }
        }

        for i in crystals_to_remove.into_iter().rev() {
            self.crystals.remove(i);
        }

        self.update_cmi();
    }

    /// Check if any focus points are captured by pentagrams
    fn check_captures(&mut self) {
        let edges: Vec<Edge> = self
            .ley_lines
            .iter()
            .map(|&(a, b)| Edge::new(a, b))
            .collect();

        let pentagrams = find_all_pentagrams(&self.flags, &edges);

        for fp in &mut self.focus_points {
            if fp.captured {
                continue;
            }

            for pentagram in &pentagrams {
                if is_point_captured(&fp.position, pentagram) {
                    // Check if this pentagram already has a crystal
                    let mut sorted_indices = pentagram.flag_indices.clone();
                    sorted_indices.sort();

                    let already_has_crystal = self.crystals.iter().any(|c| {
                        let mut sorted_crystal = c.pentagram_indices.clone();
                        sorted_crystal.sort();
                        sorted_crystal == sorted_indices
                    });

                    if !already_has_crystal {
                        fp.capture(pentagram.flag_indices.clone());

                        // Create a crystal
                        let crystal = Crystal {
                            id: self.crystals.len(),
                            position: pentagram.center,
                            size: pentagram.regularity,
                            focus_point_id: fp.id,
                            pentagram_indices: pentagram.flag_indices.clone(),
                        };
                        self.crystals.push(crystal);
                        break;
                    }
                }
            }
        }

        self.update_cmi();
    }

    /// Update the Crystal Manifestation Index
    fn update_cmi(&mut self) {
        self.cmi = self.crystals.iter().map(|c| c.size).sum();
    }

    /// Update game simulation (call periodically)
    pub fn tick(&mut self) {
        // Update focus point positions
        for fp in &mut self.focus_points {
            fp.update();
        }

        // Check for new captures
        self.check_captures();
    }

    /// Reset the game to initial state
    pub fn reset(&mut self) {
        self.flags.clear();
        self.ley_lines.clear();
        self.crystals.clear();
        self.cmi = 0.0;
        self.initialize_focus_points();
    }

    /// Toggle debug mode
    pub fn toggle_debug(&mut self) -> bool {
        self.debug_mode = !self.debug_mode;
        self.debug_mode
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn regular_pentagon_flags(center: Point, radius: f64) -> Vec<Point> {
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
    fn test_place_flag() {
        let mut game = GameState::new();
        assert_eq!(game.flags.len(), 0);

        assert!(game.place_flag(Point::new(100.0, 100.0)));
        assert_eq!(game.flags.len(), 1);

        assert!(game.place_flag(Point::new(200.0, 200.0)));
        assert_eq!(game.flags.len(), 2);
    }

    #[test]
    fn test_max_flags_limit() {
        let mut game = GameState::new();

        for i in 0..MAX_FLAGS {
            assert!(game.place_flag(Point::new((i * 30) as f64, 100.0)));
        }

        assert_eq!(game.flags.len(), MAX_FLAGS);
        assert!(!game.place_flag(Point::new(0.0, 0.0))); // Should fail
        assert_eq!(game.flags.len(), MAX_FLAGS);
    }

    #[test]
    fn test_remove_flag() {
        let mut game = GameState::new();
        game.place_flag(Point::new(100.0, 100.0));
        game.place_flag(Point::new(200.0, 100.0));
        game.place_flag(Point::new(300.0, 100.0));

        assert_eq!(game.flags.len(), 3);
        assert!(game.remove_flag(1)); // Remove middle flag
        assert_eq!(game.flags.len(), 2);

        // Verify remaining flags
        assert!((game.flags[0].x - 100.0).abs() < 1e-10);
        assert!((game.flags[1].x - 300.0).abs() < 1e-10);
    }

    #[test]
    fn test_remove_invalid_flag() {
        let mut game = GameState::new();
        game.place_flag(Point::new(100.0, 100.0));

        assert!(!game.remove_flag(5)); // Invalid index
        assert_eq!(game.flags.len(), 1);
    }

    #[test]
    fn test_update_flag_position() {
        let mut game = GameState::new();
        game.place_flag(Point::new(100.0, 100.0));

        assert!(game.update_flag_position(0, Point::new(200.0, 200.0)));
        assert!((game.flags[0].x - 200.0).abs() < 1e-10);
        assert!((game.flags[0].y - 200.0).abs() < 1e-10);
    }

    #[test]
    fn test_ley_lines_update() {
        let mut game = GameState::new();

        game.place_flag(Point::new(100.0, 100.0));
        game.place_flag(Point::new(150.0, 100.0));
        assert_eq!(game.ley_lines.len(), 1);

        game.place_flag(Point::new(500.0, 500.0));
        assert_eq!(game.ley_lines.len(), 1);
    }

    #[test]
    fn test_focus_points_initialized() {
        let game = GameState::new();
        assert_eq!(game.focus_points.len(), NUM_FOCUS_POINTS);

        for fp in &game.focus_points {
            assert!(!fp.captured);
            assert!(fp.position.x > 0.0 && fp.position.x < MAP_WIDTH);
            assert!(fp.position.y > 0.0 && fp.position.y < MAP_HEIGHT);
        }
    }

    #[test]
    fn test_focus_point_drifting() {
        let mut fp = FocusPoint::new(0, 100.0, 100.0, 1.0, 0.5);
        let initial_x = fp.position.x;
        let initial_y = fp.position.y;

        fp.update();

        assert!((fp.position.x - initial_x - 1.0).abs() < 1e-10);
        assert!((fp.position.y - initial_y - 0.5).abs() < 1e-10);
    }

    #[test]
    fn test_focus_point_wall_bounce() {
        let mut fp = FocusPoint::new(0, 45.0, 100.0, -10.0, 0.0);
        fp.update();

        // Should have bounced
        assert!(fp.velocity.dx > 0.0);
        assert!(fp.position.x >= 50.0);
    }

    #[test]
    fn test_focus_point_capture_stops_movement() {
        let mut fp = FocusPoint::new(0, 100.0, 100.0, 1.0, 1.0);
        fp.capture(vec![0, 1, 2, 3, 4]);

        assert!(fp.captured);
        assert!((fp.velocity.dx).abs() < 1e-10);
        assert!((fp.velocity.dy).abs() < 1e-10);

        let pos_before = fp.position;
        fp.update();
        assert!((fp.position.x - pos_before.x).abs() < 1e-10);
    }

    #[test]
    fn test_reset_game() {
        let mut game = GameState::new();
        game.place_flag(Point::new(100.0, 100.0));
        game.place_flag(Point::new(150.0, 100.0));

        game.reset();
        assert_eq!(game.flags.len(), 0);
        assert_eq!(game.ley_lines.len(), 0);
        assert_eq!(game.crystals.len(), 0);
        assert!((game.cmi).abs() < 1e-10);
        assert_eq!(game.focus_points.len(), NUM_FOCUS_POINTS);
    }

    #[test]
    fn test_cmi_calculation() {
        let mut game = GameState::new();

        // Manually add some crystals to test CMI
        game.crystals.push(Crystal {
            id: 0,
            position: Point::new(100.0, 100.0),
            size: 0.5,
            focus_point_id: 0,
            pentagram_indices: vec![0, 1, 2, 3, 4],
        });
        game.crystals.push(Crystal {
            id: 1,
            position: Point::new(200.0, 200.0),
            size: 0.8,
            focus_point_id: 1,
            pentagram_indices: vec![5, 6, 7, 8, 9],
        });

        game.update_cmi();
        assert!((game.cmi - 1.3).abs() < 1e-10);
    }

    #[test]
    fn test_toggle_debug() {
        let mut game = GameState::new();
        assert!(!game.debug_mode);

        assert!(game.toggle_debug());
        assert!(game.debug_mode);

        assert!(!game.toggle_debug());
        assert!(!game.debug_mode);
    }

    #[test]
    fn test_crystal_created_when_focus_point_captured() {
        let mut game = GameState::new();

        // Position a focus point at a known location
        game.focus_points[0].position = Point::new(300.0, 300.0);
        game.focus_points[0].captured = false;

        // Place flags in a small pentagon around that position
        let pentagon = regular_pentagon_flags(Point::new(300.0, 300.0), 70.0);
        for p in pentagon {
            game.place_flag(p);
        }

        // The focus point should now be captured and a crystal created
        assert!(game.focus_points[0].captured);
        assert_eq!(game.crystals.len(), 1);
        assert!(game.cmi > 0.0);
    }

    #[test]
    fn test_crystal_removed_when_flag_removed() {
        let mut game = GameState::new();

        game.focus_points[0].position = Point::new(300.0, 300.0);
        game.focus_points[0].captured = false;

        let pentagon = regular_pentagon_flags(Point::new(300.0, 300.0), 70.0);
        for p in pentagon {
            game.place_flag(p);
        }

        assert_eq!(game.crystals.len(), 1);

        // Remove one of the pentagon flags
        game.remove_flag(0);

        // Crystal should be gone and focus point released
        assert_eq!(game.crystals.len(), 0);
        assert!(!game.focus_points[0].captured);
        assert!((game.cmi).abs() < 1e-10);
    }
}
