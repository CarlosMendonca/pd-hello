#![no_std]
extern crate alloc;

#[macro_use]
extern crate playdate as pd;

use bevy_ecs::prelude::*;
use core::ffi::*;
use core::ptr::NonNull;
use pd::sys::EventLoopCtrl;
use pd::sys::ffi::{PlaydateAPI, LCDColor};
use pd::system::update::UpdateCtrl;
use pd::display::Display;
use pd::graphics::*;
use pd::graphics::color::Color;
use pd::system::prelude::*;


const CELL_SIZE: i32 = 26;
const BOARD_SIZE: i32 = CELL_SIZE * 8;                 // 208
const BOARD_X: i32 = (400 - BOARD_SIZE) / 2;           // 96
const BOARD_Y: i32 = (240 - BOARD_SIZE) / 2;           // 16
const PIECE_MARGIN: i32 = 3;
const PIECE_SIZE: i32 = CELL_SIZE - PIECE_MARGIN * 2;  // 20


// --- Components ---

#[derive(Component, Clone, Copy)]
struct Position { row: u8, col: u8 }

#[derive(Clone, Copy, PartialEq, Eq)]
enum PieceColor { Black, White }

#[derive(Component, Clone, Copy)]
struct Piece(PieceColor);


// --- Resources ---

#[derive(Resource)]
struct CurrentPlayer(PieceColor);


// --- Systems ---

fn render_system(pieces: Query<(&Position, &Piece)>) {
	let black: LCDColor = Color::BLACK.into();
	let white: LCDColor = Color::WHITE.into();

	clear(Color::WHITE);

	// Board background
	fill_rect(BOARD_X, BOARD_Y, BOARD_SIZE, BOARD_SIZE, white);

	// Grid lines
	for i in 0..=8 {
		let x = BOARD_X + i * CELL_SIZE;
		let y = BOARD_Y + i * CELL_SIZE;
		draw_line(x, BOARD_Y, x, BOARD_Y + BOARD_SIZE, 1, black);
		draw_line(BOARD_X, y, BOARD_X + BOARD_SIZE, y, 1, black);
	}

	// Pieces
	for (pos, piece) in &pieces {
		let px = BOARD_X + pos.col as i32 * CELL_SIZE + PIECE_MARGIN;
		let py = BOARD_Y + pos.row as i32 * CELL_SIZE + PIECE_MARGIN;
		match piece.0 {
			PieceColor::Black => {
				fill_ellipse(px, py, PIECE_SIZE, PIECE_SIZE, 0.0, 360.0, black);
			},
			PieceColor::White => {
				fill_ellipse(px, py, PIECE_SIZE, PIECE_SIZE, 0.0, 360.0, white);
				draw_ellipse(px, py, PIECE_SIZE, PIECE_SIZE, 2, 0.0, 360.0, black);
			},
		}
	}
}


// --- App ---

struct State {
	world: World,
	schedule: Schedule,
}

impl State {
	fn new() -> Self {
		let mut world = World::new();

		world.insert_resource(CurrentPlayer(PieceColor::Black));

		// Standard Reversi starting position
		world.spawn((Position { row: 3, col: 3 }, Piece(PieceColor::White)));
		world.spawn((Position { row: 4, col: 4 }, Piece(PieceColor::White)));
		world.spawn((Position { row: 3, col: 4 }, Piece(PieceColor::Black)));
		world.spawn((Position { row: 4, col: 3 }, Piece(PieceColor::Black)));

		let mut schedule = Schedule::default();
		schedule.add_systems(render_system);

		Self { world, schedule }
	}

	fn event(&'static mut self, event: SystemEvent) -> EventLoopCtrl {
		match event {
			SystemEvent::Init => {
				Display::Default().set_refresh_rate(30.0);
				self.set_update_handler();
			},
			_ => {},
		}
		EventLoopCtrl::Continue
	}
}

impl Update for State {
	fn update(&mut self) -> UpdateCtrl {
		self.schedule.run(&mut self.world);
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
