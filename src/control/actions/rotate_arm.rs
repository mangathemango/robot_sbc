use std::{fmt::Display, time::Duration};

use crate::{ROBOT, control::actions::Action, devices::maixcam::circle::MaixcamCircleColor};

#[derive(Clone, Copy, Debug, Default)]
pub struct RotateArm {
    pub initial_angle: u8,
    pub target_angle: u8,
    pub elapsed_time: Duration,
    pub preset: Option<ArmRotationPreset>,
}

impl RotateArm {
    pub fn to_angle(target_angle: u8) -> Self {
        Self {
            target_angle,
            ..Default::default()
        }
    }

    pub fn to_preset(target_position: ArmRotationPreset) -> Self {
        Self::to_angle(target_position.to_angle())
    }

    pub fn to_storage(index: u8) -> Self {
        Self::to_preset(ArmRotationPreset::Storage(index))
    }

    pub fn to_placement(color: MaixcamCircleColor) -> Self {
        Self::to_preset(ArmRotationPreset::Placement(color))
    }

    pub fn to_source() -> Self {
        Self::to_preset(ArmRotationPreset::Calibration)
    }

    pub fn to_calibration() -> Self {
        Self::to_preset(ArmRotationPreset::Calibration)
    }

    pub fn idle() -> Self {
        Self::to_preset(ArmRotationPreset::Idle)
    }
}

impl Action for RotateArm {
    fn start(&mut self) {
        self.initial_angle = ROBOT.stm32_state().yaw_servo_current_angle;
        let stm32_controller = ROBOT.stm32_controller();
        stm32_controller.set_yaw_servo(self.target_angle);
    }

    fn update(&mut self, dt: Duration) {
        let stm32_controller = ROBOT.stm32_controller();
        stm32_controller.set_yaw_servo(self.target_angle);
        self.elapsed_time += dt
    }

    fn is_finished(&self) -> bool {
        self.elapsed_time > Duration::from_millis(500)
    }

    fn stop(&mut self) {}
}

impl Display for RotateArm {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "Rotating Arm to {:?}", self.preset)
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub enum ArmRotationPreset {
    #[default]
    Idle,
    Storage(u8),
    Placement(MaixcamCircleColor),
    Calibration,
}

impl ArmRotationPreset {
    pub fn to_angle(&self) -> u8 {
        match self {
            Self::Idle => 180,
            Self::Storage(index) => match index {
                0 => 129,
                1 => 152,
                2 => 163,
                _ => 180
            },
            Self::Placement(color) => match color {
                MaixcamCircleColor::Blue => todo!("Needs checking"),
                MaixcamCircleColor::Green => todo!("Needs checking"),
                MaixcamCircleColor::Red => todo!("Needs checking"),
            },
            Self::Calibration => 63,
        }
    }

    pub fn from_angle(angle: u8) -> Self {
        match angle {
            _ => Self::Idle,
        }
    }
}
