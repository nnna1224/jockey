//! JocKey の Domain：各機能の型と純粋な規則（ADR-0003）。I/O・時計・OS に触れない。
#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

pub mod appearance;
pub mod control;
pub mod display;
pub mod key;
pub mod mouse;
pub mod shared;
