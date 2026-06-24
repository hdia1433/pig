use std::{cmp::min, io::{Stdout, Write}};
use crate::printf;
use crossterm::{cursor::MoveUp, terminal::{Clear, ClearType}, ExecutableCommand};
use std::io::stdout;


pub struct Screen
{
    currentHeight:i32,
    out:Stdout
}

impl Screen
{
    pub fn new() -> Self
    {
        Self {currentHeight: 0, out: stdout()}
    }

    pub fn printTitle(&mut self)
    {
        println!("$$$$$$$\\ $$$$$$\\  $$$$$$\\");
        println!("$$  __$$\\\\_$$  _|$$  __$$\\");
        println!("$$ |  $$ | $$ |  $$ /  \\__|");
        println!("$$$$$$$  | $$ |  $$ |$$$$\\");
        println!("$$  ____/  $$ |  $$ |\\_$$ |");
        println!("$$ |       $$ |  $$ |  $$ |");
        println!("$$ |     $$$$$$\\ \\$$$$$$  |");
        println!("\\__|     \\______| \\______/");

        self.currentHeight += 8;
    }

    pub fn print(&mut self, text: &str)
    {
        printf!("{}", text);
        self.currentHeight += 1
    }

    pub fn println(&mut self, text: &str)
    {
        println!("{}", text);
        self.currentHeight += 1;
    }

    pub fn clear(&mut self)
    {
        for _ in 0..self.currentHeight
        {
            self.out.execute(MoveUp(1)).unwrap();
            self.out.execute(Clear(ClearType::CurrentLine)).unwrap();
        }

        self.currentHeight = 0;
    }

    pub fn clearLines(&mut self, lines: i32)
    {
        let removed:i32 = min(self.currentHeight, lines);

        for _ in 0..removed
        {
            self.out.execute(MoveUp(1)).unwrap();
            self.out.execute(Clear(ClearType::CurrentLine)).unwrap();
        }

        self.currentHeight = removed;
    }
}
