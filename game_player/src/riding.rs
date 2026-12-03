/// The one answer to what the player rides (a car, a boat or the owner's horse).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Riding {
    #[default]
    None,
    Car(String),
    Boat(String),
    Horse(String),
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

    /// True when the player rides nothing.
    pub fn is_none(&self) -> bool {
        matches!(self, Riding::None)
    }
}
