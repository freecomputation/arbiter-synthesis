//! Milestone 1. Two private request bits and one exclusive resource.
//! The core uses neither an allocator nor an operating system.
#![no_std]
#![forbid(unsafe_code)]

pub mod direct;
pub mod model;
pub mod runtime;
pub mod synthesis;
pub mod verify;
