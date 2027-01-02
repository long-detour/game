//! Reads each shader file named and says whether it's right. `tools/shaders.py` makes them.

use naga::valid::{Capabilities, ValidationFlags, Validator};

fn check(source: &str) -> Result<(), String> {
    let module = naga::front::wgsl::parse_str(source).map_err(|e| e.emit_to_string(source))?;
    Validator::new(ValidationFlags::all(), Capabilities::all())
        .validate(&module)
        .map_err(|e| e.emit_to_string(source))?;
    Ok(())
}

fn main() {
    let mut wrong = 0;
    for file in std::env::args().skip(1) {
        let source = std::fs::read_to_string(&file).expect("the file is there");
        match check(&source) {
            Ok(()) => println!("{file}: fine"),
            Err(said) => {
                println!("{file}:\n{said}");
                wrong = 1;
            }
        }
    }
    std::process::exit(wrong);
}
