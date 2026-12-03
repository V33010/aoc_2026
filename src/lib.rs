// basic input parser
pub fn parse_input(input: &str) -> Vec<&str> {
    input.trim_end().lines().collect()
}

// debug print: set DEBUG flag to switch dprintln on and off
#[macro_export]
macro_rules! dprintln {
    ($($arg:tt)*) => {
        if DEBUG {
            println!($($arg)*);
        }
    };
}
