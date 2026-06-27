use std::{io::stdin, fmt::Write};
use dialoguer::Select;
use crate::{theme::CustomTheme, screen::*};
use rand::{RngExt, rngs::ThreadRng};

pub enum PlayerKind
{
    Human,
    Comp(CompKind)
}

impl PlayerKind
{
    pub fn getCompKind(&self) -> &CompKind
    {
        match self
        {
            PlayerKind::Comp(kind) => kind,
            PlayerKind::Human => panic!("Expected kind Comp")
        }
    }
}

pub enum CompKind
{
    Aggressive,
    Safe
}


pub struct Player
{
    name: String,
    kind:PlayerKind,
    score: i32,
    rng: ThreadRng,
    wantsEnd: bool
}

impl Player
{
    pub fn new() -> Self
    {
        let theme = CustomTheme;

        println!("What's the player's name?");

        let mut name = String::new();

        stdin().read_line(&mut name).expect("Failed to read name.");

        name = name.trim().to_string();

        clear();

        let items = vec!["Human", "Computer"];
        let selection = Select::with_theme(&theme).with_prompt("Is the player a human or a computer?").items(&items).default(0).interact().unwrap();
        let mut rng = rand::rng();

        let kind:PlayerKind = match selection
        {
            0 => PlayerKind::Human,
            1 => 
            {
                clear();

                let items = vec!["Aggressive", "Safe", "Random"];
                let selection = Select::with_theme(&theme).with_prompt("What playing style should the computer have?").items(&items).default(0).interact().unwrap();
                
                PlayerKind::Comp(match selection
                    {
                        0 => CompKind::Aggressive,
                        1 => CompKind::Safe,
                        2 =>
                        {
                            match rng.random_range(0..=1)
                            {
                                0 => CompKind::Aggressive,
                                1 => CompKind::Safe,
                                _ => unreachable!()
                            }
                        },
                        _ => unreachable!()
                    })
            },
            _ => unreachable!()
        };



        clear();

        Self {name, kind, score: 0, rng, wantsEnd: false}
    }

    pub fn getName(&self) -> &String
    {
        &self.name
    }

    pub fn pushToName(&mut self, string: &str)
    {
        self.name.push_str(string);
    }

    pub fn getKind(&self) -> &PlayerKind
    {
        &self.kind
    }

    pub fn getScore(&self) -> i32
    {
        self.score
    }

    pub fn getWantsEnd(&self) -> bool
    {
        self.wantsEnd
    }

    pub fn takeTurn(&mut self)
    {
        match &self.kind
        {
            PlayerKind::Human => self.takeTurnHuman(),
            PlayerKind::Comp(_) => self.takeTurnComp(),
        }
    }

    fn takeTurnHuman(&mut self)
    {
        let theme = CustomTheme;
        let items = vec!["Roll the dice", "Bank you round total", "Bank and end the game early"];
        let mut roundTotal:i32 = 0;
        let mut message = String::new();

        let mut playing = true;

        while playing
        {
            println!("{}'s turn:", self.name);
            println!("  Round total: {}", roundTotal);
            println!("  Total score: {}", self.score);
            println!();

            if !message.is_empty()
            {
                println!("{}", message);
                println!();
                message.clear();
            }

            let selection = Select::with_theme(&theme).with_prompt("What would you like to do?").items(&items).default(0).interact().unwrap();

            match selection
            {
                0 =>
                {
                    let roll = self.rng.random_range(1..=6);
                    
                    if roll == 1
                    {
                        message.push_str("You got a 1.");
                        playing = false;
                    }
                    else
                    {
                        write!(message, "You got a {}.", roll).unwrap();

                        roundTotal += roll;
                    }
                },
                1 =>
                {
                    message.push_str("Your points are banked.");
                    self.score += roundTotal;
                    roundTotal = 0;
                    playing = false;
                },
                2 =>
                {
                    message.push_str("Your points are banked and the remaining players will get 1 more turn.");
                    self.score += roundTotal;
                    roundTotal = 0;
                    playing = false;
                },
                _ => unreachable!()
            }

            clear();
        }

        println!("{}'s turn:", self.name);
        println!("  Round total: {}", roundTotal);
        println!("  Total score: {}", self.score);
        println!();

        if !message.is_empty()
        {
            println!("{}", message);
            println!();
        }
    }

    fn takeTurnComp(&mut self)
    {
        let mut roundScore:i32 = 0;
        
        let tolerance:i32 = match self.kind.getCompKind()
        {
            CompKind::Aggressive => 20,
            CompKind::Safe => 10
        };

        while roundScore < tolerance
        {
            let roll = self.rng.random_range(1..=6);

            if roll == 1
            {
                roundScore = 0;
                break;
            }
            
            roundScore += roll;
        }

        self.score += roundScore;

        println!("{}'s summary:", self.name);
        println!("  Points gained: {}", roundScore);
        println!("  Total points: {}", self.score);
    }
}
