use std::io::stdin;
use dialoguer::Select;
use crate::{theme::CustomTheme, screen::*};


pub struct Player
{
    name: String,
    comp: bool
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

        println!();

        let items = vec!["Human", "Computer"];

        let selection = Select::with_theme(&theme).with_prompt("Is the player a human or a computer?").items(&items).default(0).interact().unwrap();

        let comp = matches!(selection, 1);

        clear();

        Self {name, comp}
    }

    pub fn getName(&self) -> &String
    {
        &self.name
    }

    pub fn getComp(&self) -> bool
    {
        self.comp
    }
}
