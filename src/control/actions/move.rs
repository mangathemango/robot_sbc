use std::{fmt::Display, time::Duration};

use glam::Vec2;

use crate::{
    ROBOT,
    control::{
        actions::Action,
        landmark::Landmark,
        motion::{MotionPolicy, MotionPolicyPreset},
    },
    math::{Pose, Route, Twist},
};

#[derive(Debug, Clone, Default)]
pub struct Move {
    route: Route,
    motion_policy: MotionPolicy,
    policy_preset: MotionPolicyPreset,
}

impl Move {
    pub fn start_from(start: Landmark) -> Self {
        let mut route = Route::new();
        route.push(start.pose());
        Self {
            route,
            ..Default::default()
        }
    }

    pub fn to(mut self, landmark: Landmark) -> Self {
        self.route.push(landmark.pose());
        self
    }

    pub fn policy(mut self, preset: MotionPolicyPreset) -> Self {
        self.policy_preset = preset.clone();
        self.motion_policy = preset.to_motion_policy();
        self
    }
}

impl Action for Move {
    fn start(&mut self) {
        self.route.sample(self.motion_policy.pure_pursuit.lookahead_distance / 5.0);
    }

    fn update(&mut self, dt: Duration) {
        let current_pose = ROBOT.odometry_state().pose;

        // Get PID outputs from motion_policy
        let (mut linear_output, angular_output) =
            self.motion_policy.update(current_pose, &self.route, dt);

        // Rotate linear_output back to world space
        linear_output = linear_output.rotate(Vec2::from_angle(current_pose.rotation));

        let target_twist = Twist::new(linear_output, angular_output);
        ROBOT.stm32_controller().set_twist(target_twist);
    }

    fn is_finished(&self) -> bool {
        self.motion_policy.is_settled()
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
            "Moving to {:?} with policy {:?}\n\nLinear PID: {}\n\nAngular PID: {}\n\nSettle time: {}ms",
            self.route.last(),
            self.policy_preset,
            self.motion_policy.linear_pid,
            self.motion_policy.angular_pid,
            self.motion_policy.settle_time.as_millis()
        )
    }
}