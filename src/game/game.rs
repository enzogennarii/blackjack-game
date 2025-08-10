use crate::game::{card::Card, deck::Deck, player::Player};

pub struct Game {
    game_running: bool,
    hand_running: bool,
    deck: Deck,
    player_hand: Vec<Card>,
    dealer_hand: Vec<Card>,
    player: Player,
}

impl Game {
    pub fn new(player: Player) -> Self {
        return Self {
            player,
            game_running: false,
            hand_running: false,
            deck: Deck::new(),
            player_hand: Vec::new(),
            dealer_hand: Vec::new(),
        };
    }

    pub fn start(&mut self) {
        if self.game_running {
            println!("O jogo já está em andamento!");
            return;
        }

        self.game_running = true;
        println!("Iniciando jogo de BlackJack! 🃏");
        println!("Bem-vindo {}!", self.player.name);
    }

    pub fn stop(&mut self) {
        if !self.game_running {
            println!("O jogo não está em andamento!");
            return;
        }

        self.game_running = false;
        println!("Jogo de BlackJack encerrado. Até a próxima {}! 👋", self.player.name);
    }

    pub fn start_hand(&mut self) {
        if !self.game_running {
            println!("O jogo não está em andamento!");
            return;
        }

        if self.hand_running {
            println!("A mão já está em andamento!");
            return;
        }

        self.hand_running = true;
        println!("Iniciando nova mão de BlackJack! 🃏");
    }
}
