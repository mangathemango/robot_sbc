use std::{fmt::Display, time::Duration};

use glam::Vec2;

use crate::{
    ROBOT,
    control::{actions::Action, landmark::Landmark},
    math::{PidController, Pose, PurePursuitController, Route, Twist},
};

#[derive(Debug, Clone)]
pub struct Move {
    route: Route,
    pure_pursuit: PurePursuitController,
    linear_pid: PidController,
    angular_pid: PidController,
    settle_time: Duration,
    max_speed: f32,
}

impl Default for Move {
    fn default() -> Self {
        Self {
            route: Route::new(),
            pure_pursuit: PurePursuitController::new(0.007),
            linear_pid: PidController::new(6.0, 0.0, 0.2, 0.001, 0.0),
            angular_pid: PidController::new(-0.000, -0.0005, -0.0005, 10.0, 1.0),
            settle_time: Duration::from_millis(500),
            max_speed: 0.005,
        }
    }
}

impl Move {
    pub fn start_from(landmark: Landmark) -> Self {
        let mut route = Route::new();
        route.push(landmark.pose());
        Self {
            route,
            ..Default::default()
        }
    }

    pub fn to(mut self, landmark: Landmark) -> Self {
        self.route.push(landmark.pose());
        self
    }

    pub fn linearly_then_angularly_to(mut self, landmark: Landmark) -> Self {
        let last_rotation = self.route.last().unwrap().rotation;
        self.route
            .push(landmark.pose().with_rotation(last_rotation));
        self.route.push(landmark.pose());
        self
    }

    pub fn angularly_then_linearly_to(mut self, landmark: Landmark) -> Self {
        let last_position = self.route.last().unwrap().position;
        self.route
            .push(landmark.pose().with_position(last_position));
        self.route.push(landmark.pose());
        self
    }

    pub fn lookahead_distance(mut self, lookahead_distance: f32) -> Self {
        self.pure_pursuit.lookahead_distance = lookahead_distance;
        self
    }

    pub fn linear_pid(
        mut self,
        kp: f32,
        ki: f32,
        kd: f32,
        tolerance: f32,
        max_integral: f32,
    ) -> Self {
        self.linear_pid = PidController::new(kp, ki, kd, tolerance, max_integral);
        self
    }

    pub fn angular_pid(
        mut self,
        kp: f32,
        ki: f32,
        kd: f32,
        tolerance: f32,
        max_integral: f32,
    ) -> Self {
        self.angular_pid = PidController::new(kp, ki, kd, tolerance, max_integral);
        self
    }

    pub fn settle_time(mut self, settle_time: Duration) -> Self {
        self.settle_time = settle_time;
        self
    }

    pub fn max_speed(mut self, max_speed: f32) -> Self {
        self.max_speed = max_speed;
        self
    }
}

impl Action for Move {
    fn start(&mut self) {
        ROBOT
            .odometry_state_mut()
            .set_current_pose(*self.route.first().unwrap());
        self.route
            .sample(self.pure_pursuit.lookahead_distance / 5.0);
    }

    fn update(&mut self, dt: Duration) {
        let current_pose = ROBOT.odometry_state().current_pose;

        // Get target pose using Pure Pursuit algorithm
        let target_pose = self.pure_pursuit.update(current_pose, &self.route);

        // Calculate linear + angular error
        let (linear_error, angular_error) = current_pose.difference(target_pose).to_components();

        // Get linear velocity vector using PID
        let linear_direction = linear_error.normalize_or_zero();
        let linear_output_speed = self
            .linear_pid
            .update(linear_error.length(), dt)
            .clamp(0.0, self.max_speed);
        let linear_output = (linear_direction * linear_output_speed)
            .rotate(Vec2::from_angle(current_pose.rotation));

        // Get angular velocity using PID
        let angular_output = self.angular_pid.update(angular_error, dt);

        // Set velocity to the robot
        let target_twist = Twist::new(linear_output, angular_output);
        ROBOT.stm32_controller().set_twist(target_twist);

        // Set target_pose to odometry state for debugging
        ROBOT.odometry_state_mut().target_pose = target_pose;
    }

    fn is_finished(&self) -> bool {
        self.linear_pid.is_settled_for(self.settle_time)
            && self.angular_pid.is_settled_for(self.settle_time)
    }

    fn stop(&mut self) {
        let stm32_controller = ROBOT.stm32_controller();
        stm32_controller.set_wheel_velocities([0, 0, 0, 0]);
    }

    fn abort(&mut self) {
        let stm32_controller = ROBOT.stm32_controller();
        stm32_controller.set_wheel_velocities([0, 0, 0, 0]);
    }
}

impl Display for Move {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(
            f,
            "Moving to {:?}\n\nPure Pursuit Controller: {:?}\nLinear PID: {}\n\nAngular PID: {}\n\nSettle time: {}ms",
            self.route.last(),
            self.pure_pursuit,
            self.linear_pid,
            self.angular_pid,
            self.settle_time.as_millis()
        )
    }
}
