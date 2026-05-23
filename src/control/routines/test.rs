use std::{f32::consts::{FRAC_PI_2, PI}, time::{Duration, Instant}};

use glam::Vec2;

use crate::{ROBOT, control::{actions::{calibrate_source::CalibrateSource, extend_arm::ExtendArm, general::{OneShot, RuntimeSequence, Sequence, WaitFor}, lift_arm::{LiftArm, LowerArm}, r#move::{ControlMode, Move}, rotate_claw::RotateClaw}, landmark::Landmark, motion::{MotionPolicy, MotionPolicyPreset}, routines::{calibration::{calibrate_at_final_processing_zone, calibrate_at_source_zone}, navigation::{move_back_to_start, move_from_qr_to_source_zone, move_to_qr, set_current_landmark}, utils::{beep, set_oled_display_text_qr, set_oled_display_text_start, set_oled_display_text_stop, wait_for_qr}}}, math::{PidController, Pose}};

pub fn test_sequence() -> Sequence {
    Sequence::new("Test Sequence")
        .then(beep())
        .then(set_oled_display_text_start())
        .then(full_movement_sequence())
}   

pub fn test_horizontal_arm() -> Sequence {
    Sequence::new("Test")
        .then(ExtendArm::to_position(10000))
}

pub fn full_movement_sequence() -> Sequence {
    Sequence::new("Full movement sequences")
        .then(set_current_landmark(Landmark::Start))
        .then(Move::to(Landmark::SourceZone).policy(MotionPolicyPreset::Custom(
            MotionPolicy { 
                linear_pid: PidController::new(1.5, 0.00, 0.3, 0.001, 1.0),
                angular_pid: PidController::new(-0.008, -0.0005, -0.0005, 0.02, 1.0),
                settle_time: Duration::from_millis(200), 
            }
        )))
        .then(Move::to(Landmark::Start))
        // .then(Move::to(Landmark::CentralRightCrossing))
        // .then(Move::to(Landmark::TemporaryStorageZone).policy(MotionPolicyPreset::Custom(
        //     MotionPolicy { 
        //         linear_pid: PidController::new(0.6, 0.0, 0.1, 0.002, 0.0),
        //         angular_pid: PidController::new(-0.002, -0.0005, -0.0005, 0.01, 1.0),
        //         settle_time: Duration::from_millis(500),  
        //     }
        // )).mode(ControlMode::TranslateOnly))
        // .then(Move::to(Landmark::TemporaryStorageZone))
        // .then(Move::to(Landmark::UpperLeftTurn))
        // .then(Move::to(Landmark::FinalProcessingZone)   )
        // .then(Move::to(Landmark::UpperRightTurn)        )
        // .then(Move::to(Landmark::SourceZone)            )
        // .then(Move::to(Landmark::CentralRightCrossing)  )
        // .then(Move::to(Landmark::TemporaryStorageZone).policy(MotionPolicyPreset::Custom(
        //     MotionPolicy { 
        //         linear_pid: PidController::new(0.6, 0.0, 0.1, 0.002, 0.0),
        //         angular_pid: PidController::new(-0.002, -0.0005, -0.0005, 0.01, 1.0),
        //         settle_time: Duration::from_millis(500),  
        //     }
        // )).mode(ControlMode::TranslateOnly))
        // .then(Move::to(Landmark::TemporaryStorageZone))
        // .then(Move::to(Landmark::UpperLeftTurn)         )
        // .then(Move::to(Landmark::FinalProcessingZone)   )
        // .then(Move::to(Landmark::UpperRightTurn)        )
        // .then(Move::to(Landmark::Start)                 )
}

pub fn test_movement() -> Sequence {
    Sequence::new("Movement")
        .then(OneShot::new(|| {
            ROBOT.stm32_controller().set_wheel_velocities([100,100,100,100]);
        }))
        .then(WaitFor::new(Duration::from_millis(500)))
        .then(OneShot::new(|| {
            ROBOT.stm32_controller().set_wheel_velocities([0,0,0,0]);
        }))
}

pub fn test_gyro() -> Sequence {
    let policy = MotionPolicy {
        linear_pid: PidController::new(0.0, 0.0, 0.0, 10.0, 0.0),
        angular_pid: PidController::new(-0.008, -0.0005, -0.0005, 0.01, 1.0),
        settle_time: Duration::from_millis(1000), 
    };
    Sequence::new("Testing gyro fr")
        .then(set_current_landmark(Landmark::Custom(Pose {
            position: Vec2::ZERO,
            rotation: 0.0,
        })))
        .then(Move::to(Landmark::Custom(Pose {position: Vec2::ZERO,rotation: 0.0,}))
            .policy(MotionPolicyPreset::Custom(policy)))
        .then(Move::to(Landmark::Custom(Pose {position: Vec2::ZERO,rotation: FRAC_PI_2,}))
            .policy(MotionPolicyPreset::Custom(policy)))
        .then(Move::to(Landmark::Custom(Pose {position: Vec2::ZERO,rotation: PI,}))
            .policy(MotionPolicyPreset::Custom(policy)))
        .then(Move::to(Landmark::Custom(Pose {position: Vec2::ZERO,rotation: -FRAC_PI_2,}))
            .policy(MotionPolicyPreset::Custom(policy)))
        .then(Move::to(Landmark::Custom(Pose {position: Vec2::ZERO,rotation: 0.0,}))
            .policy(MotionPolicyPreset::Custom(policy)))
}