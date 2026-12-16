// Copyright (C) 2026 x@xscriptor.com
// SPDX-License-Identifier: GPL-3.0-only

//! Document health checks specialized in detecting internal flaws in documents
//! and doc formats.
//!
//! The crate performs no IO: callers read the text and pass it to [`validate`].
#![forbid(unsafe_code)]

pub mod formats;

pub use formats::{DocFormat, detect_format, parse_format, validate};
