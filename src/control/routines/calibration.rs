use std::f32::consts::FRAC_PI_2;

use crate::control::{
    actions::{
        calibrate_placement::CalibratePlacement, calibrate_source::CalibrateSource,
        general::Sequence, rotate_arm::RotateArm, stop::StopMovement,
    },
    landmark::Landmark,
    routines::navigation::set_current_landmark_position,
};

pub fn calibrate_at_finished_product_zone() -> Sequence {
    Sequence::new("Calibrating at source zone")
        .then(RotateArm::to_calibration())
        .then(CalibrateSource::new())
        .then(set_current_landmark_position(Landmark::FinishedProductZone))
        .then(StopMovement::new())
}

pub fn calibrate_at_temporary_storage_zone() -> Sequence {
    todo!("Needs reimplentation wiggle wiggle wiggle");
    Sequence::new("Calibrating at temporary storage zone")
        .then(RotateArm::to_calibration())
        .then(
            CalibratePlacement::ground()
                .while_keeping_rotation(0.0)
                .with_angular_offset(1.0_f32.to_radians()),
        )
        .then(set_current_landmark_position(
            Landmark::TemporaryStorageZone,
        ))
}

pub fn calibrate_at_final_processing_zone() -> Sequence {
    Sequence::new("Calibrating at final processing zone (first round)")
        .then(RotateArm::to_calibration())
        .then(
            CalibratePlacement::ground()
                .while_keeping_rotation(-FRAC_PI_2)
                .with_angular_offset(1.0_f32.to_radians()),
        )
        .then(set_current_landmark_position(Landmark::FinalProcessingZone))
}

pub fn calibrate_at_final_processing_zone_stacked() -> Sequence {
    Sequence::new("Calibrating at final processing zone (second round)")
        .then(RotateArm::to_calibration())
        .then(
            CalibratePlacement::stack()
                .while_keeping_rotation(-FRAC_PI_2)
                .with_angular_offset(1.0_f32.to_radians()),
        )
        .then(set_current_landmark_position(Landmark::FinalProcessingZone))
}
