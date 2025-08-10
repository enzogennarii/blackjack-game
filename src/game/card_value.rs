use std::fmt;


#[derive(Debug, Clone, Copy)]
pub enum CardValue {
    Ace,
    Two,
    Three,
    Four,
    Five,
    Six,
    Seven,
    Eight,
    Nine,
    Ten,
    Jack,
    Queen,
    King
}

impl CardValue {
    pub fn all() -> Vec<CardValue> {
        vec![
            CardValue::Ace,
            CardValue::Two,
            CardValue::Three,
            CardValue::Four,
            CardValue::Five,
            CardValue::Six,
            CardValue::Seven,
            CardValue::Eight,
            CardValue::Nine,
            CardValue::Ten,
            CardValue::Jack,
            CardValue::Queen,
            CardValue::King
        ]
    }
}

impl fmt::Display for CardValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CardValue::Ace => write!(f, "A"),
            CardValue::Two => write!(f, "2"),
            CardValue::Three => write!(f, "3"),
            CardValue::Four => write!(f, "4"),
            CardValue::Five => write!(f, "5"),
            CardValue::Six => write!(f, "6"),
            CardValue::Seven => write!(f, "7"),
            CardValue::Eight => write!(f, "8"),
            CardValue::Nine => write!(f, "9"),
            CardValue::Ten => write!(f, "10"),
            CardValue::Jack => write!(f, "J"),
            CardValue::Queen => write!(f, "Q"),
            CardValue::King => write!(f, "K")
        }
    }
}
