//! Built-in locale data.

/// Locale settings for formatting.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Locale {
    pub decimal_separator: char,
    pub thousands_separator: char,
    pub currency_symbol: &'static str,
    pub am_string: &'static str,
    pub pm_string: &'static str,
    pub month_names_short: [&'static str; 12],
    pub month_names_full: [&'static str; 12],
    pub day_names_short: [&'static str; 7],
    pub day_names_full: [&'static str; 7],
    /// Format code for built-in numFmtId 14 (locale-aware short date).
    /// Excel marks this with `*` in the Format Cells dialog.
    pub short_date_format: &'static str,
    /// Format code for built-in numFmtId 15 (d-mmm-yy per ECMA-376).
    /// Excel US-English uses dd-mmm-yy (with leading zero on day).
    pub date_dmmmyy_format: &'static str,
    /// Format code for built-in numFmtId 16 (d-mmm per ECMA-376).
    /// Excel US-English uses dd-mmm (with leading zero on day).
    pub date_dmmm_format: &'static str,
    /// Format code for built-in numFmtId 17 (mmm-yy per ECMA-376).
    pub date_mmmyy_format: &'static str,
    /// Format code for built-in numFmtId 22 (locale-aware short date + time).
    /// Excel marks this with `*` in the Format Cells dialog.
    pub short_datetime_format: &'static str,
    /// Format code for built-in numFmtId 37 (accounting without decimals).
    /// ECMA-376: `#,##0 ;(#,##0)` - Excel US uses `_)` padding for column alignment.
    pub accounting_format_37: &'static str,
    /// Format code for built-in numFmtId 38 (accounting without decimals, red negative).
    /// ECMA-376: `#,##0 ;[Red](#,##0)` - Excel US uses `_)` padding.
    pub accounting_format_38: &'static str,
    /// Format code for built-in numFmtId 39 (accounting with decimals).
    /// ECMA-376: `#,##0.00;(#,##0.00)` - Excel US uses `_)` padding.
    pub accounting_format_39: &'static str,
    /// Format code for built-in numFmtId 40 (accounting with decimals, red negative).
    /// ECMA-376: `#,##0.00;[Red](#,##0.00)` - Excel US uses `_)` padding.
    pub accounting_format_40: &'static str,
    /// Format code for built-in numFmtId 47 (time with fractional seconds).
    /// ECMA-376: `mmss.0` - Excel US uses `mm:ss.0` (with colon).
    pub time_format_47: &'static str,
}

impl Default for Locale {
    fn default() -> Self {
        Self::en_us()
    }
}

impl Locale {
    /// US English locale.
    pub fn en_us() -> Self {
        Locale {
            decimal_separator: '.',
            thousands_separator: ',',
            currency_symbol: "$",
            am_string: "AM",
            pm_string: "PM",
            month_names_short: [
                "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
            ],
            month_names_full: [
                "January",
                "February",
                "March",
                "April",
                "May",
                "June",
                "July",
                "August",
                "September",
                "October",
                "November",
                "December",
            ],
            day_names_short: ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"],
            day_names_full: [
                "Sunday",
                "Monday",
                "Tuesday",
                "Wednesday",
                "Thursday",
                "Friday",
                "Saturday",
            ],
            short_date_format: "mm/dd/yyyy",
            // Excel US-English uses leading zeros on day for these formats
            date_dmmmyy_format: "dd-mmm-yy",
            date_dmmm_format: "dd-mmm",
            date_mmmyy_format: "mmm-yy",
            short_datetime_format: "mm/dd/yyyy h:mm",
            // Excel US-English accounting formats use _) for padding to align columns
            accounting_format_37: "#,##0_);(#,##0)",
            accounting_format_38: "#,##0_);[Red](#,##0)",
            accounting_format_39: "#,##0.00_);(#,##0.00)",
            accounting_format_40: "#,##0.00_);[Red](#,##0.00)",
            // Excel US-English uses colon separator in time format 47
            time_format_47: "mm:ss.0",
        }
    }
}
