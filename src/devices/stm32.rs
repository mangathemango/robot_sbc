pub mod command;
pub mod controller;
pub mod driver;
pub mod message;
pub mod state;

const STM32_DOTENV_KEY: &str = "STM32_PATH";
const STM32_START_BYTE: u8 = 0x67;