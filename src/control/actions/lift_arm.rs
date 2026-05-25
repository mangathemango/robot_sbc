use std::fmt::Display;

use crate::{ROBOT, control::actions::Action};

pub type LowerArm = LiftArm;

#[derive(Debug, Clone, Default)]
pub struct LiftArm {
    target_position: u16,
    preset: Option<ArmLiftPreset>
}

impl LiftArm {
    pub fn to_position(position: u16) -> Self {
        Self {
            target_position: position,
            preset: None
        }
    }

    pub fn to_preset(preset: ArmLiftPreset) -> Self {
        Self {
            target_position: preset.to_position(),
            preset: Some(preset)
        }
    }

    pub fn up() -> Self {
        Self::to_preset(ArmLiftPreset::Up)
    }

    pub fn to_source() -> Self {
        Self::to_preset(ArmLiftPreset::Source)
    }
    pub fn to_storage() -> Self {
        Self::to_preset(ArmLiftPreset::StoragePlacing)
    }

    pub fn to_ground() -> Self {
        Self::to_preset(ArmLiftPreset::Ground)
    }

    pub fn to_stacked() -> Self {
        Self::to_preset(ArmLiftPreset::Stack)
    }
}

impl Action for LiftArm {
    fn start(&mut self) {
        let stm32_controller = ROBOT.stm32_controller();
        stm32_controller.set_vertical_arm_position(self.target_position);
    }

    fn is_finished(&self) -> bool {
        self.target_position
            .abs_diff(ROBOT.stm32_state().vertical_arm_position)
            < 10
    }
}

impl Display for LiftArm {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "Lifting Arm to {:?}", self.preset)
    }
}

#[derive(Debug, Clone, Copy)]
pub enum ArmLiftPreset {
    Up,
    StoragePlacing,
    StorageGrabbing,
    Source,
    Ground,
    Stack,
}

impl ArmLiftPreset {
    pub fn to_position(&self) -> u16 {
        match self {
            ArmLiftPreset::Up => 0,
            ArmLiftPreset::StoragePlacing => 0,
            ArmLiftPreset::StorageGrabbing => 7500,
            ArmLiftPreset::Ground => 36400,
            ArmLiftPreset::Source => todo!("Needs checking"),
            ArmLiftPreset::Stack => todo!("Needs checking"),
        }
    }
}
