use ssfmt::{NumberFormat, FormatOptions};

fn main() {
    let format = r#"_("$"* #,##0.00_);_("$"* \(#,##0.00\);_("$"* "-"??_);_(@_)"#;
    println!("Format code: {}", format);

    let fmt = NumberFormat::parse(format).unwrap();
    println!("\nParsed format: {:#?}", fmt);

    let opts = FormatOptions::default();
    let result = fmt.format(459214.04, &opts);
    println!("\nFormatted 459214.04: [{}]", result);
    println!("Expected:            [$ 459,214.04]");

    // Let's also test with a simpler format to isolate the Fill issue
    let simple_format = r#"* #,##0"#;
    println!("\n\nSimple format: {}", simple_format);
    if let Ok(simple_fmt) = NumberFormat::parse(simple_format) {
        println!("Parsed: {:#?}", simple_fmt);
        let result = simple_fmt.format(123.0, &opts);
        println!("Formatted 123: [{}]", result);
    }

    // Test with fill after literal
    let fill_format = r#""$"* #,##0"#;
    println!("\n\nFill after literal format: {}", fill_format);
    if let Ok(fill_fmt) = NumberFormat::parse(fill_format) {
        println!("Parsed: {:#?}", fill_fmt);
        let result = fill_fmt.format(123.0, &opts);
        println!("Formatted 123: [{}]", result);
        println!("Expected:      [$ 123]");
    }
}
