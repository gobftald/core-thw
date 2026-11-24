#![no_core]
#![feature(no_core)]

pub extern crate core;

pub mod rt;
pub use rt::_start;

pub mod uart;
