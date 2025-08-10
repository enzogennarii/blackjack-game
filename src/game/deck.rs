use crate::game::card::Card;
use crate::game::card_value::CardValue;
use crate::game::suit::Suit;

pub struct Deck {
    cards: Vec<Card>,
}

impl Deck {
    pub fn new() -> Self {
        let mut cards = Vec::new();
        for suit in Suit::all() {
            for value in CardValue::all() {
                let card = Card::new(suit, value);
                println!("Adicionando carta: {}", card);
                cards.push(card);
            }
        }
        Self { cards }
    }
}
