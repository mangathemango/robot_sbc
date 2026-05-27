use crate::ROBOT;
use crate::control::actions::general::{OneShot, Sequence};
use crate::control::actions::r#move::Move;
use crate::control::actions::rotate_arm::RotateArm;
use crate::control::landmark::Landmark;

pub fn move_to_qr() -> Sequence {
    Sequence::new("Moving to Qr Zone")
        .then(RotateArm::idle())
        .then(Move::start_from(Landmark::Start).to(Landmark::QrZone))
}

pub fn set_current_landmark(landmark: Landmark) -> OneShot {
    OneShot::new(move || {
        ROBOT.odometry_state_mut().set_current_landmark(landmark);
        ROBOT.odometry_state_mut().set_current_rotation(landmark.pose());
    })
}


pub fn set_current_landmark_position(landmark: Landmark) -> OneShot {
    OneShot::new(move || {
        ROBOT.odometry_state_mut().set_current_landmark(landmark);
    })
}
