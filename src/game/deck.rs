use core::{fmt, panic};
use rand::seq::SliceRandom;
use rand::thread_rng;

use crate::game::card::Card;
use crate::game::card_value::CardValue;
use crate::game::suit::Suit;

pub struct Deck {
    cards: Vec<Card>,
}

impl Deck {
    pub fn new() -> Self {
        Self::shuffle()
    }

    pub fn shuffle() -> Self {
        println!("Embaralhando o baralho...");
        let mut cards = Vec::new();
        for suit in Suit::all() {
            for value in CardValue::all() {
                let card = Card::new(suit, value);
                cards.push(card);
            }
        }
        let mut rng = thread_rng();
        cards.shuffle(&mut rng);
        println!("Baralho embaralhado com sucesso!");
        Self { cards }
    }

    pub fn deal_card(&mut self) -> Card {
        if self.cards.is_empty() {
            panic!("O baralho está vazio, não é possível receber mais cartas.");
        }
        let card: Card = self.cards.pop().unwrap();
        return card;
    }
}

impl fmt::Display for Deck {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for card in &self.cards {
            write!(f, "{} ", card)?;
        }
        Ok(())
    }
}
