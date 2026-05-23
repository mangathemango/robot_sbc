use std::time::Duration;

use crate::ROBOT;
use crate::control::actions::general::{OneShot, Sequence};
use crate::control::actions::r#move::Move;
use crate::control::actions::rotate_arm::RotateArm;
use crate::control::landmark::Landmark;
use crate::control::motion::{MotionPolicy, MotionPolicyPreset};
use crate::math::PidController;

pub fn move_to_qr() -> Sequence {
    Sequence::new("Moving to Qr Zone")
        .then(RotateArm::idle())
        .then(Move::to(Landmark::QrZone).policy(MotionPolicyPreset::Custom(
            MotionPolicy { 
                linear_pid: PidController::new(1.2, 0.05, 0.2, 0.003, 1.0),
                angular_pid: PidController::new(-0.008, -0.0005, -0.0005, 0.02, 1.0),
                settle_time: Duration::from_millis(200), 
            }
        )))
}

pub fn move_from_qr_to_source_zone() -> Sequence {
    Sequence::new("Moving from Qr zone to Source Zone")
        .then(Move::to(Landmark::SourceZone).policy(MotionPolicyPreset::Custom(
            MotionPolicy { 
                linear_pid: PidController::new(1.2, 0.05, 0.2, 0.003, 1.0),
                angular_pid: PidController::new(-0.008, -0.0005, -0.0005, 0.02, 1.0),
                settle_time: Duration::from_millis(200), 
            }
        )))
}

pub fn move_to_temporary_storage_zone() -> Sequence {
    Sequence::new("Moving to Temporary storage zone")
        .then(RotateArm::idle())
        .then(Move::to(Landmark::CentralRightCrossing).policy(MotionPolicyPreset::Aggressive))
        .then(Move::to(Landmark::TemporaryStorageZone))
}

pub fn move_to_final_processing_zone() -> Sequence {
    Sequence::new("Moving to Final processing zone")
        .then(RotateArm::idle())
        .then(Move::to(Landmark::UpperLeftTurn).policy(MotionPolicyPreset::Aggressive))
        .then(Move::to(Landmark::FinalProcessingZone))
}

pub fn move_from_final_processing_zone_to_source() -> Sequence {
    Sequence::new("Moving from Final processing zone to source zone")
        .then(RotateArm::idle())
        .then(Move::to(Landmark::UpperRightTurn).policy(MotionPolicyPreset::Aggressive))
        .then(Move::to(Landmark::SourceZone))
}

pub fn move_back_to_start() -> Sequence {
    Sequence::new("Moving back to start zone")
        .then(RotateArm::idle())
        .then(Move::to(Landmark::UpperRightTurn).policy(MotionPolicyPreset::Aggressive))
        .then(Move::to(Landmark::Start))
}

pub fn set_current_landmark(landmark: Landmark) -> OneShot {
    OneShot::new(move || {
        ROBOT.odometry_state_mut().set_current_landmark(landmark);
    })
}
