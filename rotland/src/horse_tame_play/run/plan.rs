
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RunKind {
    Tame,
    Home,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RunPhase {
    /// Walking up crouched from about 10 m.
    Approach,
    /// Standing crouched near the horse: E feeds it when it can eat.
    Feed,
    /// Tamed: the player walks away and the horse must follow.
    Follow,
    /// The home walk: through the camp's gate to its centre.
    Home,
    Done,
}

/// What the player does this frame: the keys and the turn. The driver turns this into input.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Plan {
    pub forward: bool,
    pub crouch: bool,
    pub press: bool,
    /// The yaw the player should face (Godot convention), or `None` to keep the current one.
    pub aim: Option<f32>,
}
