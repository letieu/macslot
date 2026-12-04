mod app;
mod config;
mod macos;
mod picker;
mod trigger;

use std::time::{Duration, Instant};

use tao::event_loop::{ControlFlow, EventLoopBuilder};
use tao::platform::macos::{ActivationPolicy, EventLoopExtMacOS};

use crate::config::Config;

fn main() {
    if !macos::permission::is_trusted() {
        // nothing works without it: ask once, then leave the menu item to retry
        macos::permission::request_accessibility_permission();
    }

    let mut event_loop = EventLoopBuilder::<()>::with_user_event().build();
    event_loop.set_activation_policy(ActivationPolicy::Accessory);

    let mut app = app::App::new(Config::load(), event_loop.create_proxy());

    event_loop.run(move |_event, _, flow| {
        app.tick();
        // the picker waits for the alt key release, which no event tells us about
        *flow = if app.waiting_for_release() {
            ControlFlow::WaitUntil(Instant::now() + Duration::from_millis(8))
        } else {
            ControlFlow::Wait
        };
    })
}
