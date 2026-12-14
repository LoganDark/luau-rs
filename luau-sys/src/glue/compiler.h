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

#pragma once

#include "common.h"

#include "stdbool.h" // NOLINT(modernize-deprecated-headers)

enum gluau_CompileResultType {
	SUCCESS = 0,
	PARSE_FAILURE = 1,
	COMPILE_FAILURE = 2
};

struct gluau_CompileSuccess {
	struct gluau_Buffer bytecode;
};

struct gluau_Span {
	unsigned int start_line;
	unsigned int start_column;
	unsigned int end_line;
	unsigned int end_column;
};

struct gluau_Error {
	struct gluau_Buffer message;
	struct gluau_Span span;
};

struct gluau_Errors {
	struct gluau_Error* errors;
	size_t len;
};

union gluau_CompileUnion {
	struct gluau_CompileSuccess success;
	struct gluau_Errors parse_failure;
	struct gluau_Error compile_failure;
};

struct gluau_CompileResult {
	enum gluau_CompileResultType type;
	union gluau_CompileUnion data;
};

// opaque; only ever handed to a gluau_LibraryMemberConstantCallback, which is
// supposed to pass it to one of Luau's setCompileConstant*** functions (or to
// one of the luau_set_compile_constant_*** functions from luacode.h)
typedef void* gluau_CompileConstant;

// return a type identifier for a global library member
// values are defined by 'enum LuauBytecodeType' in Bytecode.h
typedef int (*gluau_LibraryMemberTypeCallback)(const char* library, const char* member);

// setup a value of a constant for a global library member
typedef void (*gluau_LibraryMemberConstantCallback)(const char* library, const char* member, gluau_CompileConstant* constant);

// Note: this structure mirrors Luau::CompileOptions from Luau/Compiler.h (and
// therefore also lua_CompileOptions from luacode.h), keep the fields in sync!
struct gluau_CompileOpts {
	int optimizationLevel;
	int debugLevel;
	int typeInfoLevel;
	int coverageLevel;
	const char* vectorLib;
	const char* vectorCtor;
	const char* vectorType;
	int vectorPrecision;
	const char* const* mutableGlobals;
	const char* const* userdataTypes;
	const char* const* librariesWithKnownMembers;
	gluau_LibraryMemberTypeCallback libraryMemberTypeCb;
	gluau_LibraryMemberConstantCallback libraryMemberConstantCb;
	const char* const* disabledBuiltins;
};

// Note: this structure mirrors Luau::ParseOptions from Luau/ParseOptions.h,
// keep the fields in sync!
//
// parseFragment is missing because it is made out of C++ containers that point
// into an existing AST, so there is no way to describe one from here
struct gluau_ParseOpts {
	bool allowDeclarationSyntax;
	bool captureComments;
	bool storeCstData;
	bool noErrorLimit;
};

GLUE_API struct gluau_CompileResult gluau_compile(struct gluau_Buffer source, struct gluau_CompileOpts compile_opts, struct gluau_ParseOpts parse_opts);
GLUE_API struct gluau_Buffer gluau_compile_sneakily(struct gluau_Buffer source, struct gluau_CompileOpts compile_opts, struct gluau_ParseOpts parse_opts);
