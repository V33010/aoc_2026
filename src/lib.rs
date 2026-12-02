pub fn parse_input(input: &str) -> Vec<&str> {
    input.trim_end().lines().collect()
}

#[macro_export]
macro_rules! dprintln {
    ($($arg:tt)*) => {
        if DEBUG {
            println!($($arg)*);
        }
    };
}
