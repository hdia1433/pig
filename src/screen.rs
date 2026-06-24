use crossterm::{ExecutableCommand, cursor::MoveTo, terminal::{Clear, ClearType}};
use std::io::{stdout, Write};

use crate::printf;

pub fn clear()
{
    stdout().execute(Clear(ClearType::All)).unwrap();
    stdout().execute(MoveTo(0, 0)).unwrap();
}

pub fn clearLine()
{
    stdout().execute(Clear(ClearType::CurrentLine)).unwrap();
    printf!("\r");
}
