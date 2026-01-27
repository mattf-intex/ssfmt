use ssfmt::{NumberFormat, FormatOptions};

fn main() {
    let format = "General";
    let fmt = NumberFormat::parse(format).unwrap();
    let opts = FormatOptions::default();
    
    let values = [403683063.11, 11410824.88, 403683063.1100, 1234567890.12];
    for v in values {
        let result = fmt.format(v, &opts);
        println!("{} -> [{}]", v, result);
    }
}
