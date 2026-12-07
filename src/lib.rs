//! kernel-user: userland runtime, init, shell and compositor skeletons.
//!
//! The crate is `no_std` outside tests and depends only on `kernel-abi`. The only
//! `unsafe` lives in [`rt`], in the syscall instruction wrappers; every other
//! module is safe Rust.
#![cfg_attr(not(test), no_std)]
#![deny(unsafe_op_in_unsafe_fn)]

extern crate alloc;

pub mod compositor;
pub mod init;
pub mod io;
pub mod rt;
pub mod sh;
