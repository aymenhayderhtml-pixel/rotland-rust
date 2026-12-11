/// The one answer to what the player rides (a car, a motorbike, a boat, the owner's horse or the train).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Riding {
    #[default]
    None,
    Car(String),
    Boat(String),
    Horse(String),
    /// R101: riding the passenger train (the id is the one train, "main").
    Train(String),
    /// V1: riding a motorbike (the id is the bike's).
    Bike(String),
    /// V6: riding a cargo raft or skiff (the id is the raft's).
    Raft(String),
}

impl Riding {
    /// The car id when the player drives a car.
    pub fn car_id(&self) -> Option<&str> {
        match self {
            Riding::Car(id) => Some(id.as_str()),
            _ => None,
        }
    }

    /// The boat id when the player rows a boat.
    pub fn boat_id(&self) -> Option<&str> {
        match self {
            Riding::Boat(id) => Some(id.as_str()),
            _ => None,
        }
    }

    /// The tamed horse's id when the player rides a horse (R52-07a).
    pub fn horse_id(&self) -> Option<&str> {
        match self {
            Riding::Horse(id) => Some(id.as_str()),
            _ => None,
        }
    }

    /// The train id when the player rides the passenger train (R101).
    pub fn train_id(&self) -> Option<&str> {
        match self {
            Riding::Train(id) => Some(id.as_str()),
            _ => None,
        }
    }

    /// The motorbike id when the player rides a motorbike (V1).
    pub fn bike_id(&self) -> Option<&str> {
        match self {
            Riding::Bike(id) => Some(id.as_str()),
            _ => None,
        }
    }

    /// The raft id when the player rides a raft or skiff (V6).
    pub fn raft_id(&self) -> Option<&str> {
        match self {
            Riding::Raft(id) => Some(id.as_str()),
            _ => None,
        }
    }

    /// True when the player rides nothing.
    pub fn is_none(&self) -> bool {
        matches!(self, Riding::None)
    }
}
