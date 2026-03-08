#![no_std]
extern crate alloc;

#[macro_use]
extern crate playdate as pd;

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


#[derive(Clone, Copy, PartialEq)]
enum Cell { Empty, Black, White }


/// Game state
struct State {
	board: [[Cell; 8]; 8],
}


impl State {
	fn new() -> Self {
		let mut board = [[Cell::Empty; 8]; 8];
		// Standard Reversi starting position
		board[3][3] = Cell::White;
		board[4][4] = Cell::White;
		board[3][4] = Cell::Black;
		board[4][3] = Cell::Black;
		Self { board }
	}


	/// System event handler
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


	fn draw_board(&self) {
		let black: LCDColor = Color::BLACK.into();
		let white: LCDColor = Color::WHITE.into();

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
		for row in 0..8i32 {
			for col in 0..8i32 {
				let px = BOARD_X + col * CELL_SIZE + PIECE_MARGIN;
				let py = BOARD_Y + row * CELL_SIZE + PIECE_MARGIN;
				match self.board[row as usize][col as usize] {
					Cell::Black => {
						fill_ellipse(px, py, PIECE_SIZE, PIECE_SIZE, 0.0, 360.0, black);
					},
					Cell::White => {
						fill_ellipse(px, py, PIECE_SIZE, PIECE_SIZE, 0.0, 360.0, white);
						draw_ellipse(px, py, PIECE_SIZE, PIECE_SIZE, 2, 0.0, 360.0, black);
					},
					Cell::Empty => {},
				}
			}
		}
	}
}


impl Update for State {
	fn update(&mut self) -> UpdateCtrl {
		clear(Color::WHITE);
		self.draw_board();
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
