use std::fmt::Display;

use rand::seq::index;

use crate::{ROBOT, control::actions::Action, devices::maixcam::circle::MaixcamCircleColor};

pub type RetractArm = ExtendArm;

#[derive(Debug, Clone, Default)]
pub struct ExtendArm {
    target_position: u16,
    preset: Option<ArmExtendPreset>,
}

impl ExtendArm {
    pub fn to_position(position: u16) -> Self {
        ExtendArm {
            target_position: position,
            preset: None,
        }
    }

    pub fn to_preset(preset: ArmExtendPreset) -> Self {
        ExtendArm {
            target_position: preset.to_position(),
            preset: Some(preset),
        }
    }

    pub fn to_storage(index: u8) -> Self {
        Self::to_preset(ArmExtendPreset::StoragePlacing(index))
    }

    pub fn to_placement(color: MaixcamCircleColor) -> Self {
        Self::to_preset(ArmExtendPreset::GroundPlacement(color))
    }

    pub fn back() -> Self {
        Self::to_preset(ArmExtendPreset::Back)
    }
}

impl Action for ExtendArm {
    fn start(&mut self) {
        let stm32_controller = ROBOT.stm32_controller();
        stm32_controller.set_horizontal_arm_position(self.target_position);
    }

    fn is_finished(&self) -> bool {
        self.target_position
            .abs_diff(ROBOT.stm32_state().horizontal_arm_position)
            < 10
    }
}

impl Display for ExtendArm {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "Extending Arm to {:?}", self.target_position)
    }
}

#[derive(Debug, Clone, Copy)]
pub enum ArmExtendPreset {
    Back,
    StoragePlacing(u8),
    StorageGrabbing(u8),
    GroundPlacement(MaixcamCircleColor),
}

impl ArmExtendPreset {
    pub fn to_position(&self) -> u16 {
        match self {
            Self::Back => 4450,
            Self::StoragePlacing(index) => match *index {
                0 => 4450,
                1 => 3600,
                2 => 1900,
                _ => 0
            },
            Self::StorageGrabbing(index) => match *index {
                0 => 4600,
                1 => 3650,
                2 => 2000,
                _ => 0
            },
            Self::GroundPlacement(color) => match color {
                MaixcamCircleColor::Blue => todo!("Needs checking"),
                MaixcamCircleColor::Green => todo!("Needs checking"),
                MaixcamCircleColor::Red => todo!("Needs checking"),
            },
        }
    }
}
