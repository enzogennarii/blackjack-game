use crate::game::deck::Deck;
use crate::game::card::Card;
use crate::game::input::{ask_string, ask_unsigned_int};
use crate::game::player::{Player};

pub struct Hand<'a> {
    player: &'a mut Player,
    deck: Deck,
    player_bet: u32,
    player_hand: Vec<Card>,
    dealer_hand: Vec<Card>,
}

impl<'a> Hand<'a> {
    pub fn new(player: &'a mut Player, deck: Deck) -> Self {
        Self {
            player,
            deck,
            player_bet: 0,
            player_hand: Vec::new(),
            dealer_hand: Vec::new(),
        }
    }

    pub fn play_hand(&mut self) {
        self.ask_players_bet();
        self.initial_deal();

        let player_hand_value = self.player_hand_value();
        let dealer_hand_value = self.dealer_hand_value();
        println!("Valor da sua mão: {}", player_hand_value);
        println!("Valor da mão do dealer: {}", dealer_hand_value);

        loop {
            let player_choice = ask_string("Digite 'hit' para comprar uma carta ou 'stand' para parar: ");
            match player_choice.as_str() {
                "hit" => {
                    let card = self.deal_card(true);
                    println!("Você comprou a carta: {:?}", card);
                    let new_hand_value = self.player_hand_value();
                    println!("Valor da sua mão agora: {}", new_hand_value);
                    if new_hand_value > 21 {
                        println!("Você estourou! Sua mão vale mais de 21.");
                        break;
                    }
                }
                "stand" => {
                    println!("Você decidiu parar.");
                    break;
                }
                _ => println!("Comando inválido!"),
            }
        }

        self.reveal_dealer_hand();
        self.dealers_turn();

        self.determine_winner();
    }

    fn deal_card(&mut self, to_player: bool) -> &Card {
        let card = self.deck.deal_card();

        if to_player {
            self.player_hand.push(card);
            return self.player_hand.last().unwrap();
        } else {
            self.dealer_hand.push(card);
            return self.dealer_hand.last().unwrap();
        }
    }

    fn calculate_hand_value(&self, is_dealer: bool) -> u32 {
        let hand = if is_dealer {
            &self.dealer_hand
        } else {
            &self.player_hand
        };
        hand.iter().map(|card| card.value.value()).sum()
    }

    fn player_hand_value(&self) -> u32 {
        self.calculate_hand_value(false)
    }

    fn dealer_hand_value(&self) -> u32 {
        self.calculate_hand_value(true)
    }

    fn ask_players_bet(&mut self) {
        let bet = ask_unsigned_int("Digite o valor da sua aposta: ");
        self.player_bet = bet;
    }

    fn initial_deal(&mut self) {
        let fst_card_player  = self.deal_card(true);
        println!("O Crupiê entrega a sua primeira carta: {}", fst_card_player);

        let fst_card_dealer = self.deal_card(false);
        println!("O Crupiê entrega a carta do dealer: {}", fst_card_dealer);

        let snd_card_player = self.deal_card(true);
        println!("O Crupiê entrega a sua segunda carta: {}", snd_card_player);

        let snd_card_dealer = self.deal_card(false);
        println!("O Crupiê deixa a segunda carta do dealer virada para a mesa: | ? ? |");

        print!("Suas cartas: ");
        for card in &self.player_hand {
            print!("{} ", card);
        }
        println!();
    }

    fn reveal_dealer_hand(&self) {
        println!("Revelando a mão do dealer...");
        print!("Cartas do dealer: ");
        for card in &self.dealer_hand {
            print!("{} ", card);
        }
        println!();
    }

    fn dealers_turn(&mut self) {
        println!("É a vez do dealer...");
        while self.dealer_hand_value() < 17 {
            let card = self.deal_card(false);
            println!("O dealer comprou a carta: {}", card);
        }
        let dealer_hand_value = self.dealer_hand_value();
        println!("Valor da mão do dealer: {}", dealer_hand_value);
    }

    fn determine_winner(&mut self) {
        let player_hand_value = self.player_hand_value();
        let dealer_hand_value = self.dealer_hand_value();

        let mut player_winner = false;
        let mut bet_diff: u32 = 0;

        if player_hand_value > 21 && dealer_hand_value <= 21 {
            println!("Você estourou! O dealer ganha.");
            bet_diff += self.player_bet;
        } else if dealer_hand_value > 21 && player_hand_value <= 21 {
            println!("O dealer estourou! Você ganha.");
            player_winner = true;
            bet_diff += self.player_bet;
        } else if player_hand_value > 21 && dealer_hand_value > 21 {
            println!("Ambos estouraram! Ninguém ganha.");
        } else if player_hand_value > dealer_hand_value {
            println!("Você ganha!");
            player_winner = true;
            bet_diff += self.player_bet;
        } else if player_hand_value < dealer_hand_value {
            println!("O dealer ganha.");
            bet_diff += self.player_bet;
        } else {
            println!("Empate!");
        }

        self.pay_bets(player_winner, bet_diff);
    }

    fn pay_bets(&mut self, player_winner: bool, bet_diff: u32) {
        let bet = self.player_bet;
        if player_winner {
            println!("Você ganhou a aposta de {} fichas!", bet);
            self.player.chips += bet_diff;
        } else {
            println!("Você perdeu a aposta de {} fichas.", bet);
            self.player.chips -= bet_diff;
        }
    }
}
