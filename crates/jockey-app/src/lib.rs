//! JocKey の Application：純粋な `Engine`（ADR-0003）。Shell から見える唯一の窓口（構成 5.2）。
#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

mod engine;
mod event;
mod flows;
mod frame;
mod item;
pub mod settings_doc;

pub use engine::Engine;
pub use event::{Effect, Event, Notice, SaveFailed, SystemInfo, UiCommand};
pub use frame::{Frame, ItemView, Placed, PlacedItem, Screen};
pub use jockey_domain::appearance::{
    Anchor, AppearanceSettings, Monitor, MonitorId, MonitorLayout, MonitorRef, Rect, Size, Target,
    TextSize,
};
pub use jockey_domain::key::{FunctionKey, Key, KeyEvent, MainKey, NamedKey, PressedKeys, Side};
pub use jockey_domain::mouse::{
    DoubleClickSpec, MouseButton, MouseInput, Point, PressedButtons, WheelDirection,
};
pub use jockey_domain::shared::{Millis, Modifier, Span};
