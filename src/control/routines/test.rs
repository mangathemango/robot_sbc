use std::{f32::consts::PI, time::Duration};

use glam::Vec2;

use crate::{
    ROBOT,
    control::{
        actions::{
            extend_arm::{ExtendArm, RetractArm},
            find_qr::FindQr,
            general::{OneShot, Sequence, WaitFor},
            lift_arm::{LiftArm, LowerArm},
            r#move::Move,
            rotate_arm::RotateArm,
            rotate_claw::RotateClaw,
            stop::StopMovement,
        },
        landmark::Landmark,
        routines::{
            calibration::{
                calibrate_at_final_processing_zone, calibrate_at_source_zone,
                calibrate_at_temporary_storage_zone,
            },
            material_handling::{
                grab_material_from_ground, grab_material_from_storage, pick_up_all_materials_from_ground_1, pick_up_all_materials_from_ground_2, pick_up_all_materials_from_source_1, pick_up_all_materials_from_source_2, place_all_materials_on_ground_1, place_all_materials_on_ground_2, place_all_materials_stacked, place_material_ground, place_material_into_storage
            },
            navigation::set_current_landmark,
            utils::{
                beep, set_oled_display_text_qr, set_oled_display_text_start,
                set_oled_display_text_stop,
            },
        },
    },
    devices::maixcam::circle::MaixcamCircleColor,
    math::Pose,
};

pub fn test_sequence() -> Sequence {
    Sequence::new("Test Sequence").then(movement_sequence())
    // .then(place_material_ground(MaixcamCircleColor::Green))
}

fn movement_sequence() -> Sequence {
    Sequence::new("Test Sequence")
        .then(beep())
        .then(set_oled_display_text_start())
        .then(reset())
        .then(Move::start_from(Landmark::Start).to(Landmark::QrZone))
        .then(FindQr::new())
        .then(set_oled_display_text_qr())
        .then(Move::start_from(Landmark::QrZone).to(Landmark::SourceZone))
        .then(RotateArm::to_calibration())
        .then(calibrate_at_source_zone())
        .then(pick_up_all_materials_from_source_1())
        .then(RotateArm::idle())
        .then(
            Move::start_from(Landmark::SourceZone)
                .to(Landmark::CentralRightCrossing)
                .to(Landmark::TemporaryStorageZone)
                .rotate_between(0.95, 1.0),
        )
        .then(RotateArm::to_calibration())
        .then(calibrate_at_temporary_storage_zone())
        .then(place_all_materials_on_ground_1())
        .then(pick_up_all_materials_from_ground_1())
        .then(reset_runtime())
        .then(
            Move::start_from(Landmark::TemporaryStorageZone)
                .to(Landmark::UpperLeftTurn)
                .to(Landmark::FinalProcessingZone),
        )
        .then(RotateArm::to_calibration())
        .then(calibrate_at_final_processing_zone())
        .then(place_all_materials_on_ground_1())
        .then(reset_runtime())
        .then(
            Move::start_from(Landmark::FinalProcessingZone)
                .to(Landmark::UpperRightTurn)
                .to(Landmark::SourceZone),
        )
        .then(RotateArm::to_calibration())
        .then(calibrate_at_source_zone())
        .then(pick_up_all_materials_from_source_2())
        .then(RotateArm::idle())
        .then(
            Move::start_from(Landmark::SourceZone)
                .to(Landmark::CentralRightCrossing)
                .to(Landmark::TemporaryStorageZone)
                .rotate_between(0.95, 1.0),
        )
        .then(RotateArm::to_calibration())
        .then(calibrate_at_temporary_storage_zone())
        .then(place_all_materials_on_ground_2())
        .then(pick_up_all_materials_from_ground_2())
        .then(reset_runtime())
        .then(
            Move::start_from(Landmark::TemporaryStorageZone)
                .to(Landmark::UpperLeftTurn)
                .to(Landmark::FinalProcessingZone),
        )
        .then(RotateArm::to_calibration())
        .then(calibrate_at_final_processing_zone())
        .then(place_all_materials_stacked())
        .then(reset_runtime())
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
                })),
        )
    // .then(set_oled_display_text_stop())
    // .then(StopMovement::new())
}

pub fn reset() -> Sequence {
    Sequence::new("Resetting...")
        .then(set_current_landmark(Landmark::Start))
        .then(StopMovement::new())
        .then(ExtendArm::forward())
        .then(LiftArm::up())
        .then(RotateArm::idle())
        .then(ExtendArm::to_calibration())
        .then(RotateClaw::open())
        .then(beep())
}

pub fn reset_runtime() -> Sequence {
    Sequence::new("Resetting...")
        .then(StopMovement::new())
        .then(LiftArm::up())
        .then(RotateArm::idle().slow())
        .then(ExtendArm::to_calibration())
        .then(beep())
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
