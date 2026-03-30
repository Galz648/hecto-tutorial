use std::io::{self, Write};
use std::thread;
use std::time::Duration;

use crossterm::queue;

fn main() {
    // Case 1: println! — always works, newline triggers auto-flush
    println!("This appears immediately");

    // // Case 2: print! without flush — MAY be stuck in the buffer
    // print!("This might not appear yet...");
    thread::sleep(Duration::from_secs(2));
    // // ^ During this sleep, the text might not be on screen at all!
    // println!(); // newline finally flushes it

    // Case 3: escape sequence — same problem, worse consequences
    // Move cursor to top-left of terminal:
    print!("\x1B[H");
    // Clear screen:
    print!("\x1B[2J");
    println!("new text");
    // These are just bytes sitting in a buffer until flushed.
    // If you don't flush, the screen won't actually clear yet.

    // // The fix: flush explicitly after escape sequences
    // print!("\x1B[H");
    // print!("\x1B[2J");
    // io::stdout().flush().unwrap(); // now the terminal actually acts on them
}
