#![no_std]
extern crate alloc;

#[macro_use]
extern crate playdate as pd;

use core::ffi::*;
use core::ptr::NonNull;
use pd::sys::EventLoopCtrl;
use pd::sys::ffi::PlaydateAPI;
use pd::system::update::UpdateCtrl;
use pd::display::Display;
use pd::graphics::*;
use pd::graphics::text::*;
use pd::graphics::bitmap::*;
use pd::system::prelude::*;
use pd::sound::prelude::*;
use pd::fs::Path;


/// Game state
struct State {
	// TODO: Fill the state
	font: pd::graphics::text::Font,
}


impl State {
	fn new() -> Self {
		// TODO: Init the state
		let font = pd::graphics::text::load_font("/System/Fonts/Asheville-Sans-14-Bold.pft").unwrap();
		Self { font }
	}


	/// System event handler
	fn event(&'static mut self, event: SystemEvent) -> EventLoopCtrl {
		match event {
			// Initial setup
			SystemEvent::Init => {
				// Set FPS to 30
				Display::Default().set_refresh_rate(30.0);

				// Register our update handler that defined below
				self.set_update_handler();

				println!("Game init complete");
			},
			// TODO: React to other events
			_ => {},
		}
		EventLoopCtrl::Continue
	}
}


impl Update for State {
	/// Updates the state
	fn update(&mut self) -> UpdateCtrl {
		clear(Color::WHITE);

		// TODO: update the state of game
		set_font(&self.font);
		draw_text("Hello, World!", 100, 120).ok();

		System::Default().draw_fps(0, 0);

		UpdateCtrl::Continue
	}
}


/// Entry point
#[unsafe(no_mangle)]
pub fn event_handler(_api: NonNull<PlaydateAPI>, event: SystemEvent, _sim_key_code: u32) -> EventLoopCtrl {
	// Unsafe static storage for our state.
	// Usually it's safe because there's only one thread.
	#[allow(static_mut_refs)]
	unsafe {
		pub static mut STATE: Option<State> = None;
		if STATE.is_none() {
			STATE = Some(State::new());
		}
		STATE.as_mut().expect("impossible").event(event)
	}
}


// Needed for debug build, absolutely optional
ll_symbols!();
