// Which windows a setting applies to.
// A qué ventanas se aplica un ajuste.

// Focused window or the rest / Ventana enfocada o las demás
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WindowState {
    Active,
    Inactive,
}
