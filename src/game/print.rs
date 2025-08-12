use std::{thread, time::Duration};
use std::io::{self, Write};

fn typewriter_print(text: &str, delay_ms: u64) {
    for c in text.chars() {
        print!("{c}");
        io::stdout().flush().unwrap(); // força saída imediata
        thread::sleep(Duration::from_millis(delay_ms));
    }
}

macro_rules! typewriter {
    ($delay:expr, $($arg:tt)*) => {{
        let formatted = format!($($arg)*);
        typewriter_print(&formatted, $delay);
    }};
}
