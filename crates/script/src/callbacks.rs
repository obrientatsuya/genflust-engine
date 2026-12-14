//! Callbacks globais do projeto (`load/update/draw`).

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Callback {
    Load,
    Update,
    Draw,
}

impl Callback {
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Load => "load",
            Self::Update => "update",
            Self::Draw => "draw",
        }
    }
}
