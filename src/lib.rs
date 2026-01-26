//! # ssfmt
//!
//! Excel-compatible ECMA-376 number format codes for Rust.
//!
//! This crate provides parsing and formatting of spreadsheet number format codes,
//! matching Excel's actual behavior including undocumented quirks.
//!
//! ## Quick Start
//!
//! ```rust
//! use ssfmt::{format_default, NumberFormat, FormatOptions};
//!
//! // One-off formatting
//! let result = format_default(1234.56, "#,##0.00").unwrap();
//! assert_eq!(result, "1,234.56");
//!
//! // Compile once, format many
//! let fmt = NumberFormat::parse("#,##0.00").unwrap();
//! let opts = FormatOptions::default();
//! assert_eq!(fmt.format(1234.56, &opts), "1,234.56");
//! assert_eq!(fmt.format(9876.54, &opts), "9,876.54");
//! ```
//!
//! ## Format Code Syntax
//!
//! Format codes can have up to 4 sections separated by semicolons:
//! 1. Positive numbers
//! 2. Negative numbers
//! 3. Zero
//! 4. Text
//!
//! ### Number Placeholders
//! - `0` - Display digit or zero
//! - `#` - Display digit or nothing
//! - `?` - Display digit or space
//!
//! ### Date/Time Codes
//! - `yyyy` - Four-digit year
//! - `mm` - Two-digit month
//! - `dd` - Two-digit day
//! - `hh` - Two-digit hour
//! - `mm` - Two-digit minute (after hour)
//! - `ss` - Two-digit second
//!
//! ## Feature Flags
//!
//! - `chrono` (default) - Enable chrono type support
//! - `bigint` - Enable BigInt support for arbitrary precision integers

pub mod ast;
pub mod builtin_formats;
pub mod error;
pub mod options;
pub mod value;

pub mod date_serial;
mod hijri;

mod cache;
mod formatter;
mod locale;
pub mod parser;

// Re-exports will be added once types are defined:
pub use ast::{NumberFormat, Section};
pub use builtin_formats::{format_code_from_id, is_builtin_format_id};
pub use error::{FormatError, ParseError};
pub use locale::Locale;
pub use options::{DateSystem, FormatOptions};
pub use value::Value;

// Convenience functions

/// Parse and format a value in one call.
///
/// This function caches recently used format codes for efficiency.
pub fn format(value: f64, format_code: &str, opts: &FormatOptions) -> Result<String, ParseError> {
    let fmt = cache::get_or_parse(format_code)?;
    Ok(fmt.format(value, opts))
}

/// Format a value with default options (1900 date system, en-US locale).
///
/// This function caches recently used format codes for efficiency.
pub fn format_default(value: f64, format_code: &str) -> Result<String, ParseError> {
    let opts = FormatOptions::default();
    format(value, format_code, &opts)
}

/// Format a value using a built-in format ID.
///
/// Excel stores built-in format IDs (0-49) in .xlsx files. This function
/// looks up the format code for the given ID and formats the value.
///
/// For locale-dependent format IDs (14 and 22), the format code is taken from
/// `opts.locale` (e.g., `short_date_format` for ID 14). For all other IDs,
/// the static built-in format table is used.
///
/// # Arguments
/// * `value` - The numeric value to format
/// * `format_id` - The built-in format ID (e.g., 0 for "General", 14 for short date)
/// * `opts` - Format options (date system, locale)
///
/// # Returns
/// * `Ok(String)` - The formatted value
/// * `Err(ParseError::InvalidFormatId)` - If the format ID is not a recognized built-in format
///
/// # Examples
/// ```
/// use ssfmt::{format_with_id, FormatOptions};
///
/// let opts = FormatOptions::default(); // en-US locale
/// assert_eq!(format_with_id(1234.56, 0, &opts).unwrap(), "1234.56"); // General
/// assert_eq!(format_with_id(46027.0, 14, &opts).unwrap(), "01/05/2026"); // Short date (US)
/// ```
pub fn format_with_id(
    value: f64,
    format_id: u32,
    opts: &FormatOptions,
) -> Result<String, ParseError> {
    // Check locale-dependent format IDs first, then fall back to static table
    let format_code = locale_format_code(format_id, &opts.locale)
        .or_else(|| format_code_from_id(format_id))
        .ok_or(ParseError::InvalidFormatId(format_id))?;
    format(value, format_code, opts)
}

/// Get the locale-dependent format code for a built-in format ID.
///
/// Some built-in format IDs are locale-dependent in Excel. IDs 14 and 22 are
/// marked with `*` in the Format Cells dialog. Other format IDs (15-17, 37-40, 47)
/// vary between ECMA-376 spec and Excel's actual implementation per locale.
///
/// This function returns the locale-specific format code for those IDs,
/// or `None` for IDs that are not locale-dependent.
pub fn locale_format_code<'a>(format_id: u32, locale: &'a Locale) -> Option<&'a str> {
    match format_id {
        14 => Some(locale.short_date_format),
        15 => Some(locale.date_dmmmyy_format),
        16 => Some(locale.date_dmmm_format),
        17 => Some(locale.date_mmmyy_format),
        22 => Some(locale.short_datetime_format),
        37 => Some(locale.accounting_format_37),
        38 => Some(locale.accounting_format_38),
        39 => Some(locale.accounting_format_39),
        40 => Some(locale.accounting_format_40),
        47 => Some(locale.time_format_47),
        _ => None,
    }
}

/// Format a value using a built-in format ID with default options.
///
/// Convenience wrapper around `format_with_id` using default options
/// (1900 date system, en-US locale).
///
/// # Examples
/// ```
/// use ssfmt::format_with_id_default;
///
/// assert_eq!(format_with_id_default(1234.56, 0).unwrap(), "1234.56"); // General
/// assert_eq!(format_with_id_default(0.5, 10).unwrap(), "50.00%"); // 0.00%
/// ```
pub fn format_with_id_default(value: f64, format_id: u32) -> Result<String, ParseError> {
    let opts = FormatOptions::default();
    format_with_id(value, format_id, &opts)
}

// BigInt convenience functions (requires `bigint` feature)

/// Re-export BigInt type for convenience (requires `bigint` feature).
#[cfg(feature = "bigint")]
pub use num_bigint::BigInt;

/// Format a BigInt value with a format code.
///
/// For values within f64's safe integer range (±2^53), converts to f64 and uses
/// standard formatting. For larger values, uses string-based formatting to
/// preserve precision.
///
/// This function caches recently used format codes for efficiency.
///
/// # Example
/// ```ignore
/// use ssfmt::{format_bigint, BigInt, FormatOptions};
///
/// let big = BigInt::parse_bytes(b"123456822333333000", 10).unwrap();
/// let opts = FormatOptions::default();
/// let result = format_bigint(&big, "#,##0", &opts).unwrap();
/// assert_eq!(result, "123,456,822,333,333,000");
/// ```
#[cfg(feature = "bigint")]
pub fn format_bigint(
    value: &num_bigint::BigInt,
    format_code: &str,
    opts: &FormatOptions,
) -> Result<String, ParseError> {
    let fmt = cache::get_or_parse(format_code)?;
    Ok(fmt.format_bigint(value, opts))
}

/// Format a BigInt value with a format code using default options.
///
/// Convenience wrapper around `format_bigint` using default options
/// (1900 date system, en-US locale).
#[cfg(feature = "bigint")]
pub fn format_bigint_default(
    value: &num_bigint::BigInt,
    format_code: &str,
) -> Result<String, ParseError> {
    let opts = FormatOptions::default();
    format_bigint(value, format_code, &opts)
}
