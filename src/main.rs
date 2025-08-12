pub mod game;

use crate::game::input::{ask_string};
use crate::game::game::Game;
use crate::game::player::Player;

fn main() {
    let player_name = ask_string("Digite o seu nickname: ");
    let starting_chips: u32 = 1000;
    let player = Player::new(player_name, starting_chips);

    let mut blackjack_game = Game::new(player);
    blackjack_game.start();
}
