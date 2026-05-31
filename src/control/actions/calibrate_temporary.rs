use std::{cmp::Ordering, collections::HashMap, f32::consts::FRAC_PI_2, fmt::Display, time::Duration};

use glam::Vec2;

use crate::{
    ROBOT,
    control::{
        actions::{
            Action,
            calibrate_temporary::CalibrateState::{Calibrate, Wiggle},
            general::Sequence,
        },
        routines::material_handling::pick_up_all_materials_from_ground,
    },
    devices::maixcam::circle::MaixcamCircleColor,
    math::{PidController, Pose, Twist},
};

pub struct CalibrateTemporary {
    linear_pid: PidController,
    angular_pid: PidController,
    color_order: Option<[MaixcamCircleColor; 3]>,
    initial_rotation: f32,
    angular_offset: f32,
    state: CalibrateState,
    pickup_sequence: Sequence,

    current_speed: i16,
    current_direction: i16,
    period: Duration,
    timer: Duration,
}

impl CalibrateTemporary {
    pub fn new() -> Self {
        Self {
            linear_pid: PidController::new(0.008, 0.0001, 0.0001, 0.01, 1.0),
            angular_pid: PidController::new(-0.004, -0.0005, -0.0005, 0.02, 1.0),
            color_order: None,
            initial_rotation: 0.0,
            angular_offset: 0.0,
            state: Wiggle,
            pickup_sequence: Sequence::new("yes"),
            current_speed: 0,
            current_direction: 1,
            period: Duration::from_millis(1000),
            timer: Duration::ZERO
        }
    }
}

impl Action for CalibrateTemporary {
    fn update(&mut self, dt: std::time::Duration) {
        match self.state {
            CalibrateState::Wiggle => {
                let maixcam = ROBOT.maixcam_state();
                let mut circles = maixcam.circles.clone();
                if circles.len() != 3 {
                    self.timer += dt;
                    if self.timer > self.period {
                        self.timer = Duration::ZERO;
                        self.current_speed += 5;
                        self.current_direction *= -1;
                    }


                    let v = self.current_speed * self.current_direction;
                    ROBOT.stm32_controller().set_wheel_velocities([v,v,v,v]);
                } else {
                    circles.sort_by(|a, b| {
                        a.position
                            .x
                            .partial_cmp(&b.position.x)
                            .unwrap_or(Ordering::Equal)
                    });
                    let maixcam_queue = [circles[0].color, circles[1].color, circles[2].color];
                    let mut map = HashMap::new();

                    map.insert(maixcam_queue[0], MaixcamCircleColor::Blue);
                    map.insert(maixcam_queue[1], MaixcamCircleColor::Green);
                    map.insert(maixcam_queue[2], MaixcamCircleColor::Red);

                    let qr_queue = ROBOT.qr_state().color_queue_1.unwrap();
                    let preset_queue = qr_queue
                        .into_iter()
                        .map(|color| *map.get(&color).unwrap())
                        .collect();

                    self.color_order = Some(maixcam_queue);
                    self.pickup_sequence = pick_up_all_materials_from_ground(preset_queue);
                    self.state = CalibrateState::Calibrate;
                }
            }
            CalibrateState::Calibrate => {
                let color_order = self.color_order.unwrap();
                let current_rotation = ROBOT.odometry_state().current_pose.rotation;
                let maixcam_state = ROBOT.maixcam_state();
                let chosen_circle = maixcam_state.find_priority_ring(&[
                    color_order[1],
                    color_order[2],
                    color_order[0],
                ]);

                if let Some(circle) = chosen_circle {
                    let circle_position = circle.position;


                    // Move the robot linearly so that the circle ends up in the target position while keeping the initial rotation stable
                    let current_state = Pose {
                        position: circle_position,
                        rotation: current_rotation,
                    };

                    let target_state = Pose {
                        position: Vec2::new(0.46562, 0.60417),
                        rotation: self.initial_rotation,
                    };

                    let (linear_error, angular_error) =
                        current_state.difference(target_state).to_components();

                    let linear_direction = linear_error.normalize_or_zero();
                    let linear_correction_speed = self
                        .linear_pid
                        .update(linear_error.length(), dt)
                        .clamp(0.0, 0.01);
                    let mut linear_correction = linear_direction * linear_correction_speed;

                    linear_correction = linear_correction.rotate(Vec2::from_angle(-FRAC_PI_2));

                    let angular_correction = self
                        .angular_pid
                        .update(angular_error + self.angular_offset, dt);

                    let target_twist = Twist::new(linear_correction, angular_correction);
                    ROBOT.stm32_controller().set_twist(target_twist);
                } else {
                    ROBOT.stm32_controller().set_twist(Twist::ZERO);
                }

                if self.linear_pid.is_settled_for(Duration::from_millis(1000)) && self.angular_pid.is_settled_for(Duration::from_millis(1000)) {
                    self.state = CalibrateState::Pickup;
                }
            }
            CalibrateState::Pickup => {
                self.pickup_sequence.update(dt);
            }
        }
    }

    fn is_finished(&self) -> bool {
        self.state == CalibrateState::Pickup && self.pickup_sequence.is_finished()
    }
}

impl Display for CalibrateTemporary {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "=== CalibrateTemporary ===")?;
        writeln!(f, "State           : {:?}", self.state)?;
        writeln!(f, "Color Order     : {:?}", self.color_order)?;
        writeln!(f, "Initial Rot     : {:.3} rad", self.initial_rotation)?;
        writeln!(f, "Angular Offset  : {:.3} rad", self.angular_offset)?;

        writeln!(f, "Current Speed   : {}", self.current_speed)?;
        writeln!(f, "Direction       : {}", self.current_direction)?;

        writeln!(
            f,
            "Timer           : {:.2?} / {:.2?}",
            self.timer,
            self.period
        )?;

        writeln!(
            f,
            "Pickup Finished : {}",
            self.pickup_sequence.is_finished()
        )?;

        Ok(())
    }
}

#[derive(PartialEq, Eq, Debug)]
enum CalibrateState {
    Wiggle,
    Calibrate,
    Pickup,
}
