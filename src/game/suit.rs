use std::fmt;


#[derive(Debug, Clone, Copy)]
pub enum Suit {
    Diamonds,
    Spades,
    Hearts,
    Clubs,
}

impl fmt::Display for Suit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Suit::Diamonds => write!(f, "♦️"),
            Suit::Spades => write!(f, "♠️"),
            Suit::Hearts => write!(f, "♥️"),
            Suit::Clubs => write!(f, "♣️"),
        }
    }
}

impl Suit {
    pub fn all() -> Vec<Suit> {
        vec![
            Suit::Diamonds,
            Suit::Spades,
            Suit::Hearts,
            Suit::Clubs
        ]
    }
}
