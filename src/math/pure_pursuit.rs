use crate::math::{Pose, utils::wrap_angle};

#[derive(Debug, Clone)]
pub struct PurePursuitController {
    path: Vec<Pose>,
    current_segment: usize,
    lookahead_distance: f32,
}

impl PurePursuitController {
    pub fn from_waypoints(waypoints: Vec<Pose>, lookahead_distance: f32) -> Self {
        Self {
            path: Self::sample_path(waypoints, lookahead_distance / 5.0),
            lookahead_distance,
            current_segment: 0,
        }
    }

    pub fn sample_path(waypoints: Vec<Pose>, spacing: f32) -> Vec<Pose> {
        assert!(
            waypoints.len() >= 2,
            "sample_path requires at least 2 waypoints"
        );

        assert!(spacing > 0.0, "spacing must be greater than 0");

        let mut sampled_path = Vec::new();

        for pair in waypoints.windows(2) {
            let start = pair[0];
            let end = pair[1];

            let delta = end.position - start.position;
            let distance = delta.length();

            // Prevent division weirdness
            if distance <= f32::EPSILON {
                continue;
            }

            let steps = (distance / spacing).ceil() as usize;

            for i in 0..steps {
                let t = i as f32 / steps as f32;

                // Interpolate position
                let position = start.position.lerp(end.position, t);

                // Interpolate rotation properly
                let rotation_delta = wrap_angle(end.rotation - start.rotation);

                let rotation = wrap_angle(start.rotation + rotation_delta * t);

                sampled_path.push(Pose { position, rotation });
            }
        }

        // Ensure final waypoint is included
        sampled_path.push(*waypoints.last().unwrap());

        sampled_path
    }

    pub fn update(&mut self, current_pose: Pose) -> Pose {
        let current_position = current_pose.position;

        // Iterate through remaining path segments
        for i in self.current_segment..self.path.len() - 1 {
            let start = self.path[i];
            let end = self.path[i + 1];

            let segment = end.position - start.position;
            let segment_length = segment.length();

            if segment_length <= f32::EPSILON {
                continue;
            }

            let direction = segment / segment_length;

            // Circle center relative to segment start
            let f = start.position - current_position;

            // Solve quadratic for line-circle intersection
            let a = direction.dot(direction);
            let b = 2.0 * f.dot(direction);
            let c = f.dot(f) - self.lookahead_distance.powi(2);

            let discriminant = b * b - 4.0 * a * c;

            // No intersection
            if discriminant < 0.0 {
                continue;
            }

            let discriminant_sqrt = discriminant.sqrt();

            let t1 = (-b - discriminant_sqrt) / (2.0 * a);

            let t2 = (-b + discriminant_sqrt) / (2.0 * a);

            // Choose the farther valid intersection
            let mut chosen_t = None;

            for t in [t1, t2] {
                if t >= 0.0 && t <= segment_length {
                    chosen_t = Some(t);
                }
            }

            if let Some(t) = chosen_t {
                self.current_segment = i;

                let position = start.position + direction * t;

                // Interpolate rotation along segment
                let progress = t / segment_length;

                let rotation_delta = wrap_angle(end.rotation - start.rotation);

                let rotation = wrap_angle(start.rotation + rotation_delta * progress);

                return Pose { position, rotation };
            }
        }

        // Fallback to final pose
        *self.path.last().unwrap()
    }
}
