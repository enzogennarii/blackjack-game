pub struct Player {
    pub name: String,
    pub chips: u32,
}

impl Player {
    pub fn new(name: String, chips: u32) -> Self {
        Self {
            name,
            chips,
        }
    }
}
