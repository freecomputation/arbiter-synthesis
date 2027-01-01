//! Finite models of direct access, arbiter synthesis and retirement.
//! The core uses neither an allocator nor an operating system.
#![no_std]
#![forbid(unsafe_code)]

pub mod bundles;
pub mod composition;
pub mod direct;
pub mod model;
pub mod ownership;
pub mod runtime;
pub mod synthesis;
pub mod verify;
