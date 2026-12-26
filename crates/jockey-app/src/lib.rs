//! JocKey の Application：純粋な `Engine`（ADR-0003）。Shell から見える唯一の窓口（構成 5.2）。
#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

mod engine;
mod event;
mod flows;
mod frame;
mod item;

pub use engine::Engine;
pub use event::{Effect, Event, SystemInfo, UiCommand};
pub use frame::{Frame, ItemView};
pub use jockey_domain::key::{FunctionKey, Key, KeyEvent, MainKey, NamedKey, PressedKeys, Side};
pub use jockey_domain::mouse::{
    DoubleClickSpec, MouseButton, MouseInput, Point, PressedButtons, WheelDirection,
};
pub use jockey_domain::shared::{Millis, Modifier, Span};
