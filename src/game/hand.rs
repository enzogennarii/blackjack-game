use crate::game::deck::Deck;
use crate::game::card::Card;

pub struct Hand {
    deck: Deck,
    player_hand: Vec<Card>,
    dealer_hand: Vec<Card>,
}

impl Hand {
    pub fn new(deck: Deck) -> Self {
        Self {
            deck,
            player_hand: Vec::new(),
            dealer_hand: Vec::new(),
        }
    }

    pub fn play_hand(&mut self) {
        let fst_card_player  = self.deal_card(true);
        println!("O Crupiê entrega a sua primeira carta: {:?}", fst_card_player);

        let fst_card_dealer = self.deal_card(false);
        println!("O Crupiê entrega a carta do dealer: {:?}", fst_card_dealer);

        let snd_card_player = self.deal_card(true);
        println!("O Crupiê entrega a sua segunda carta: {:?}", snd_card_player);

        let snd_card_dealer = self.deal_card(false);
        println!("O Crupiê deixa a segunda carta do dealer virada para a mesa: | ? ? |");

        print!("Suas cartas: ");
        for card in &self.player_hand {
            print!("{} ", card);
        }
    }

    pub fn deal_card(&mut self, to_player: bool) -> Option<&Card> {
        let card = self.deck.deal_card()?;

        if to_player {
            self.player_hand.push(card);
            return self.player_hand.last();
        } else {
            self.dealer_hand.push(card);
            return self.dealer_hand.last();
        }
    }

    pub fn player_hand_value(&self) -> u32 {
        self.player_hand.iter().map(|card| card.value.value()).sum()
    }

    pub fn dealer_hand_value(&self) -> u32 {
        self.dealer_hand.iter().map(|card| card.value.value()).sum()
    }
}
