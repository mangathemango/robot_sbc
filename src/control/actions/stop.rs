use std::fmt::Display;

use crate::{ROBOT, control::actions::Action, math::Twist};

pub struct Stop {

}

impl Action for Stop {
    fn update(&mut self, dt: std::time::Duration) {
        ROBOT.stm32_controller().set_twist(Twist::ZERO);
    }
}

impl Display for Stop {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Stopping fr\n")
    }
}