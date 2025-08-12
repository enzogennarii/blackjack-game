use std::fmt;
use crate::game::suit::Suit;
use crate::game::card_value::CardValue;

#[derive(Debug)]
pub struct Card {
    pub suit: Suit,
    pub value: CardValue,
}

impl fmt::Display for Card {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "| {} {}  |", self.value, self.suit)
    }
}

impl Card {
    pub fn new(suit: Suit, value: CardValue) -> Self {
        Self {
            suit,
            value,
        }
    }
}
