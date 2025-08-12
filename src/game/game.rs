use crate::game::deck::Deck;
use crate::game::{hand::Hand, player::Player};
use crate::game::input::{ask_string};

pub struct Game {
    game_running: bool,
    hand_running: bool,
    player: Player,
}

impl Game {
    pub fn new(player: Player) -> Self {
        return Self {
            player,
            game_running: false,
            hand_running: false,
        };
    }

    pub fn start(&mut self) {
        if self.game_running {
            println!("O jogo já está em andamento!");
            return;
        }

        self.game_running = true;
        println!();
        println!("Iniciando jogo de BlackJack! 🃏");
        println!("Bem-vindo {}!", self.player.name);
        println!("Iniciando a mesa com {} fichas.", self.player.chips);

        loop {
            println!();

            if self.player.chips <= 0 {
                println!("Você não tem mais fichas, sua diversão acabou!");
                break;
            }
            println!("Você tem {} fichas.", self.player.chips);

            let input = ask_string("Digite 'start' para iniciar uma nova mão ou 'stop' para encerrar o jogo. Digite: ");
            match input.as_str() {
                "start" => self.start_hand(),
                "stop" => {
                    break;
                }
                _ => println!("Comando inválido!"),
            }
        }

        self.stop();
    }

    pub fn stop(&mut self) {
        if !self.game_running {
            println!("O jogo não está em andamento!");
            return;
        }

        self.game_running = false;
        println!();
        println!("Jogo de BlackJack encerrado. Até a próxima {}! 👋", self.player.name);
    }

    pub fn start_hand(&mut self) {
        if !self.game_running {
            println!("O jogo não está em andamento!");
            return;
        }

        if self.hand_running {
            println!("Uma mão já está em andamento!");
            return;
        }

        self.hand_running = true;
        println!();
        println!("Iniciando nova mão de BlackJack! 🃏");

        let new_full_deck = Deck::new();
        let mut current_hand = Hand::new(&mut self.player, new_full_deck);
        current_hand.play_hand();

        self.hand_running = false;
    }
}
