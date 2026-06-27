#![allow(non_snake_case)]

mod player;
mod macros;
mod theme;
mod screen;

use std::{collections::hash_map::HashMap, io::{Write, stdin, stdout}, sync::atomic::{AtomicBool, Ordering}, thread, time::Duration};
use player::{Player, PlayerKind, CompKind};
use dialoguer::Select;
use crossterm::{cursor::{Hide, Show}, ExecutableCommand};
use rand::{RngExt, rng};
use theme::CustomTheme;
use screen::*;

fn main()
{
    clear();

    printTitle();

    enterLoop("Press Enter to begin");

    clear();

    let theme = CustomTheme;

    let items = vec!["Start", "Add Player", "Quit Game"];
    let mut players: Vec<Player> = vec![];

    let mut error: &str = "";

    let mut nameAmount:HashMap<String, u32> = HashMap::new();

    loop
    {
        if !players.is_empty()
        {
            println!("Players:");

            for (i, player) in players.iter().enumerate()
            {
                match player.getKind()
                {
                    PlayerKind::Comp(kind) => println!(" {}. {} ({} Comp.)", i + 1, player.getName(), match &kind
                        {
                            CompKind::Aggressive => "Aggressive",
                            CompKind::Safe => "Safe"
                        }),
                    PlayerKind::Human => println!(" {}. {}", i + 1, player.getName())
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
            1 => 
            {
                let mut player = Player::new();
                let name = player.getName();
                *nameAmount.entry(name.clone()).or_default() += 1;
                let amount = nameAmount[name];
                if amount > 1
                {
                    player.pushToName(&amount.to_string());
                }

                players.push(player);
            },
            2 => return,
            _ => unreachable!()
        }
    }

    let mut playing = true;

    while playing
    {
        for player in &mut players
        {
            player.takeTurn();

            if player.getScore() >= 100 || player.getWantsEnd()
            {
                playing = false;
            }

            println!();

            enterLoop("Press enter to continue");

            clear();
        }
    }

    quickSort(&mut players);

    println!("Leaderboard:");

    for (i, player) in players.iter().rev().enumerate()
    {
        println!("  {}. {} {} {} pts.", i + 1, player.getName(), match player.getKind()
            {
                PlayerKind::Comp(kind) => match kind
                {
                    CompKind::Aggressive => "(Aggressive Comp.)",
                    CompKind::Safe => "(Safe Comp.)"
                },
                PlayerKind::Human => ""
            }, player.getScore());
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

fn enterLoop(message: &str)
{
    let stopping = AtomicBool::new(false);
    stdout().execute(Hide).unwrap();

    thread::scope(|s|
        {
            s.spawn(||
                {
                    let mut enterText = message;
                    while !stopping.load(Ordering::Relaxed)
                    {
                        printf!("{}", enterText);

                        enterText = if enterText.is_empty() { message} else { "" };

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

fn quickSort(players: &mut [Player])
{
    if players.len() <= 1
    {
        return;
    }

    let partition = partition(players);

    quickSort(&mut players[..partition]);
    quickSort(&mut players[partition + 1..]);
}

fn partition(players: &mut [Player]) -> usize
{

    let pivot = players[rng().random_range(0..players.len())].getScore();

    let mut i:usize = 0;
    let mut j:usize = players.len() - 1;

    loop
    {
        while i < players.len() && players[i].getScore() < pivot
        {
            i += 1;
        }

        while j > 0 && players[j].getScore() > pivot
        {
            j -= 1;
        }

        if i >= j
        {
            break i;
        }

        players.swap(i, j);
    }
}
