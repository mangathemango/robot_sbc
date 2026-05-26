use std::{f32::consts::PI, time::Duration};

use glam::Vec2;

use crate::{
    ROBOT,
    control::{
        actions::{
            extend_arm::{ExtendArm, RetractArm}, find_qr::FindQr, general::{OneShot, Sequence, WaitFor}, lift_arm::{LiftArm, LowerArm}, r#move::Move, rotate_arm::RotateArm, rotate_claw::RotateClaw, stop::Stop
        },
        landmark::Landmark,
        routines::{
            calibration::{calibrate_at_final_processing_zone, calibrate_at_source_zone, calibrate_at_temporary_storage_zone}, material_handling::pick_up_all_materials_from_source_1, navigation::set_current_landmark, utils::{beep, set_oled_display_text_qr, set_oled_display_text_start, set_oled_display_text_stop}
        },
    }, math::Pose,
};

pub fn test_sequence() -> Sequence {
    Sequence::new("Test Sequence")
        .then(set_current_landmark(Landmark::TemporaryStorageZone))
        .then(RotateArm::to_calibration())
        .then(calibrate_at_temporary_storage_zone())

}

fn temp() -> Sequence {
    Sequence::new("Test Sequence")
        .then(beep())
        .then(set_oled_display_text_start())
        .then(LiftArm::up())
        .then(RetractArm::to_calibration())
        .then(RotateArm::idle())
        .then(RotateClaw::open())
        .then(
            Move::start_from(Landmark::Start)
                .to(Landmark::QrZone)
        )
        .then(FindQr::new())
        .then(set_oled_display_text_qr())
        .then(
            Move::start_from(Landmark::QrZone)
                .to(Landmark::SourceZone)
        )
        .then(RotateArm::to_calibration())
        .then(calibrate_at_source_zone())
        .then(pick_up_all_materials_from_source_1())
        .then(RotateArm::idle())
        .then(
            Move::start_from(Landmark::SourceZone)
                .to(Landmark::CentralRightCrossing)
                .to(Landmark::TemporaryStorageZone).rotate_between(0.8, 0.9),
        )
        .then(RotateArm::to_calibration())
        .then(calibrate_at_temporary_storage_zone())
        .then(RotateArm::idle())
        .then(WaitFor::new(Duration::from_secs(100)))
        .then(
            Move::start_from(Landmark::TemporaryStorageZone)
                .to(Landmark::UpperLeftTurn)
                .to(Landmark::FinalProcessingZone),
        )
        .then(RotateArm::to_calibration())
        .then(calibrate_at_final_processing_zone())
        .then(RotateArm::idle())
        .then(
            Move::start_from(Landmark::FinalProcessingZone)
                .to(Landmark::UpperRightTurn)
                .to(Landmark::Custom(Pose {
                    position: Vec2::new(0.05, 0.02),
                    rotation: PI,
                }))
                .to(Landmark::Custom(Pose {
                    position: Vec2::new(-0.01, 0.0),
                    rotation: PI,
                }))
        )
        .then(set_oled_display_text_stop())
        .then(Stop {})
}

fn reset() -> Sequence {
    Sequence::new("Resetting...")
        .then(LiftArm::up())
        .then(RotateArm::to_calibration())
        .then(ExtendArm::forward())
}

pub fn movement_sequence() -> Sequence {
    Sequence::new("Movement Sequence")
        .then(beep())
        .then(set_oled_display_text_start())
        // .then(RotateArm::idle())
        .then(
            Move::start_from(Landmark::Start)
                .to(Landmark::QrZone)
                .to(Landmark::SourceZone),
        )
        .then(RotateArm::to_calibration())
        .then(calibrate_at_source_zone())
        .then(
            Move::start_from(Landmark::SourceZone)
                .to(Landmark::CentralRightCrossing)
                .to(Landmark::TemporaryStorageZone).rotate_between(0.5, 0.8),
        )
        .then(
            Move::start_from(Landmark::TemporaryStorageZone)
                .to(Landmark::UpperLeftTurn)
                .to(Landmark::FinalProcessingZone),
        )
        .then(
            Move::start_from(Landmark::FinalProcessingZone)
                .to(Landmark::UpperRightTurn)
                .to(Landmark::SourceZone),
        )
        .then(
            Move::start_from(Landmark::SourceZone)
                .to(Landmark::CentralRightCrossing)
                .to(Landmark::TemporaryStorageZone),
        )
        .then(
            Move::start_from(Landmark::TemporaryStorageZone)
                .to(Landmark::UpperLeftTurn)
                .to(Landmark::FinalProcessingZone),
        )
        .then(
            Move::start_from(Landmark::FinalProcessingZone)
                .to(Landmark::UpperRightTurn)
                .to(Landmark::Start),
        )
}

pub fn test_horizontal_arm() -> Sequence {
    Sequence::new("Test").then(ExtendArm::to_position(10000))
}

pub fn test_movement() -> Sequence {
    Sequence::new("Movement")
        .then(OneShot::new(|| {
            ROBOT
                .stm32_controller()
                .set_wheel_velocities([100, 100, 100, 100]);
        }))
        .then(WaitFor::new(Duration::from_millis(500)))
        .then(OneShot::new(|| {
            ROBOT.stm32_controller().set_wheel_velocities([0, 0, 0, 0]);
        }))
}
