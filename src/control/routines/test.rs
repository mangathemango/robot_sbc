use std::time::Duration;

use crate::{
    ROBOT,
    control::{
        actions::{
            extend_arm::ExtendArm,
            general::{OneShot, Sequence, WaitFor},
            r#move::Move, rotate_arm::RotateArm,
        },
        landmark::Landmark,
        routines::{calibration::calibrate_at_temporary_storage_zone, utils::{beep, set_oled_display_text_start}},
    },
};

pub fn test_sequence() -> Sequence {
    Sequence::new("Test Sequence")
        .then(beep())
        .then(calibrate_at_temporary_storage_zone())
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
        .then(
            Move::start_from(Landmark::SourceZone)
                .to(Landmark::CentralRightCrossing)
                .linearly_then_angularly_to(Landmark::TemporaryStorageZone),
        )
        .then(
            Move::start_from(Landmark::TemporaryStorageZone)
                .to(Landmark::UpperLeftTurn)
                .to(Landmark::FinalProcessingZone),
        )
        .then(
            Move::start_from(Landmark::FinalProcessingZone)
                .to(Landmark::UpperRightTurn)
                .to(Landmark::SourceZone)   
        )
        .then(
            Move::start_from(Landmark::SourceZone)
                .to(Landmark::CentralRightCrossing)
                .linearly_then_angularly_to(Landmark::TemporaryStorageZone),
        )
        .then(
            Move::start_from(Landmark::TemporaryStorageZone)
                .to(Landmark::UpperLeftTurn)
                .to(Landmark::FinalProcessingZone),
        )
        .then(
            Move::start_from(Landmark::FinalProcessingZone)
                .to(Landmark::UpperRightTurn)
                .to(Landmark::Start)   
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
