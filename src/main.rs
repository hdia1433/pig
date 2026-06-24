#![allow(non_snake_case)]

mod player;
mod screen;
mod macros;

use screen::Screen;
use std::{sync::atomic::{AtomicBool, Ordering}, thread, time::Duration, io::stdin};

fn main()
{
    let mut screen = Screen::new();

    screen.printTitle();

    titleLoop(&mut screen);
}

fn titleLoop(screen:&mut Screen)
{
    let stopping = AtomicBool::new(false);

    thread::scope(|s|
        {
            s.spawn(||
                {
                    let mut enterText = "Press Enter to begin";
                    while !stopping.load(Ordering::Relaxed)
                    {
                        screen.println(enterText);

                        enterText = if enterText.is_empty() { "Press Enter to begin"} else { "" };

                        thread::sleep(Duration::from_millis(500));

                        screen.clearLines(1);
                    }
                });
            let mut _buf = String::new();

            stdin().read_line(&mut _buf).unwrap();

            stopping.store(true, Ordering::Relaxed);
        });


}
