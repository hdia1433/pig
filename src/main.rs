#![allow(non_snake_case)]

mod player;
mod macros;
mod theme;
mod screen;

use std::{io::{Write, stdin, stdout}, sync::atomic::{AtomicBool, Ordering}, thread, time::Duration};
use player::Player;
use dialoguer::Select;
use crossterm::{cursor::{Hide, Show}, ExecutableCommand};
use theme::CustomTheme;
use screen::*;

fn main()
{
    clear();

    printTitle();

    titleLoop();

    clear();

    let theme = CustomTheme;

    let items = vec!["Start", "Add Player", "Quit Game"];
    let mut players: Vec<Player> = vec![];

    let mut error: &str = "";

    loop
    {
        if !players.is_empty()
        {
            println!("Players:");

            for (i, player) in players.iter().enumerate()
            {
                if player.getComp()
                {
                    println!(" {}. {} (Comp.)", i + 1, player.getName());
                }
                else
                {
                    println!(" {}. {}", i + 1, player.getName());
                }
            }

            println!();
        }

        if !error.is_empty()
        {
            println!("{}", error);
            println!();
        }

        let selection = Select::with_theme(&theme).with_prompt("Choose an option (use the arrow keys).").items(&items).default(0).interact().expect("Failed to navigate menu.");

        clear();

        match selection
        {
            0 => 
            {
                if players.len() < 2
                {
                    error = "Cannot start with less than 2 players. Computer players are available if needed.";
                }
                else
                {
                    break;
                }
            },
            1 => players.push(Player::new()),
            2 => return,
            _ => unreachable!()
        }
    }
}

fn printTitle()
{
        println!("$$$$$$$\\ $$$$$$\\  $$$$$$\\");
        println!("$$  __$$\\\\_$$  _|$$  __$$\\");
        println!("$$ |  $$ | $$ |  $$ /  \\__|");
        println!("$$$$$$$  | $$ |  $$ |$$$$\\");
        println!("$$  ____/  $$ |  $$ |\\_$$ |");
        println!("$$ |       $$ |  $$ |  $$ |");
        println!("$$ |     $$$$$$\\ \\$$$$$$  |");
        println!("\\__|     \\______| \\______/");
        println!();
}

fn titleLoop()
{
    let stopping = AtomicBool::new(false);
    stdout().execute(Hide).unwrap();

    thread::scope(|s|
        {
            s.spawn(||
                {
                    let mut enterText = "Press Enter to begin";
                    while !stopping.load(Ordering::Relaxed)
                    {
                        printf!("{}", enterText);

                        enterText = if enterText.is_empty() { "Press Enter to begin"} else { "" };

                        thread::sleep(Duration::from_millis(500));

                        clearLine();
                    }
                });
            let mut _buf = String::new();

            stdin().read_line(&mut _buf).unwrap();

            stopping.store(true, Ordering::Relaxed);
        });

    stdout().execute(Show).unwrap();
}
