// luau-rs - Rust bindings to Roblox's Luau
// Copyright (C) 2021 LoganDark
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of version 3 of the GNU General Public License as
// published by the Free Software Foundation.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
// GNU General Public License for more details.
//
// You should have received a copy of the GNU General Public License
// along with this program.  If not, see <https://www.gnu.org/licenses/>.

use std::fmt::{Debug, Display, Formatter, Write};

use luau_sys::glue::gluau_ParseOpts;

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum Mode {
	// No type checking or analysis is performed.
	NoCheck,
	// Lenient type checking and analysis is performed.
	Nonstrict,
	// Strict type checking and analysis is performed.
	Strict,
	// Type definition module, has special parsing rules
	Definition
}

#[derive(Copy, Clone, Debug)]
pub struct ParseOptions(pub(crate) gluau_ParseOpts);

impl Default for ParseOptions {
	fn default() -> Self {
		Self(gluau_ParseOpts {
			allowDeclarationSyntax: false,
			captureComments: false,
			storeCstData: false,
			noErrorLimit: false
		})
	}
}

impl ParseOptions {
	/// Sets whether to enable a new `declare` keyword to declare the existence
	/// of a global function or variable. This hasn't yet been announced.
	pub fn set_allow_declaration_syntax(&mut self, value: bool) -> &mut Self {
		self.0.allowDeclarationSyntax = value;
		self
	}

	/// Sets whether to capture comments during parsing and retain them in the
	/// parse result.
	pub fn set_capture_comments(&mut self, value: bool) -> &mut Self {
		self.0.captureComments = value;
		self
	}

	/// Sets whether to store CST data during parsing.
	pub fn set_store_cst_data(&mut self, value: bool) -> &mut Self {
		self.0.storeCstData = value;
		self
	}

	/// Sets whether to disable the parser error limit.
	pub fn set_no_error_limit(&mut self, value: bool) -> &mut Self {
		self.0.noErrorLimit = value;
		self
	}

	pub fn allow_declaration_syntax(&self) -> bool {
		self.0.allowDeclarationSyntax
	}

	pub fn capture_comments(&self) -> bool {
		self.0.captureComments
	}

	pub fn store_cst_data(&self) -> bool {
		self.0.storeCstData
	}

	pub fn no_error_limit(&self) -> bool {
		self.0.noErrorLimit
	}
}

/// Represents a position in the source code.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub struct Position {
	pub line: u32,
	pub column: u32
}

impl Display for Position {
	fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
		f.write_char('(')?;
		Display::fmt(&self.line, f)?;
		f.write_char(',')?;
		Display::fmt(&self.column, f)?;
		f.write_char(')')
	}
}

/// Represents a span in the source code, from one position (the start) to the
/// next (the end).
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub struct Span(pub Position, pub Position);

impl Display for Span {
	fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
		Display::fmt(&self.0, f)?;
		f.write_str("..")?;
		Display::fmt(&self.1, f)
	}
}

impl Span {
	pub fn new(start_line: u32, start_column: u32, end_line: u32, end_column: u32) -> Self {
		Self(Position {
			line: start_line,
			column: start_column
		}, Position {
			line: end_line,
			column: end_column
		})
	}
}
