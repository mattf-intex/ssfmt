use ssfmt::{NumberFormat, FormatOptions};

fn main() {
    // Test text format with fill character: @*.
    let format = "@*.";
    println!("Format code: {}", format);

    let fmt = NumberFormat::parse(format).unwrap();
    println!("\nParsed format: {:#?}", fmt);

    let opts = FormatOptions::default();
    let result = fmt.format_text("Class Payment Summary", &opts);
    println!("\nFormatted text: [{}]", result);
    println!("Expected:       [Class Payment Summary...]  (with many dots)");
    println!("Result length:  {}", result.len());
}
