// Saved settings that the user's own config overrides later.
// Ajustes guardados que la config del usuario pisa después.

use super::hyprctl::{float_option, int_option, workspace_one_monitor};
use super::state::{HyprState, load_state};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Conflicts {
    pub opacity_active: bool,
    pub opacity_inactive: bool,
    pub primary: bool,
    pub border_size: bool,
    pub rounding: bool,
}

fn float_differs(expected: Option<f64>, actual: Option<f64>) -> bool {
    matches!((expected, actual), (Some(expected), Some(actual)) if (expected - actual).abs() > 0.006)
}

fn int_differs(expected: Option<u32>, actual: Option<i64>) -> bool {
    matches!((expected, actual), (Some(expected), Some(actual)) if expected as i64 != actual)
}

fn conflicts_between(
    state: &HyprState,
    active: Option<f64>,
    inactive: Option<f64>,
    primary: Option<&str>,
    border_size: Option<i64>,
    rounding: Option<i64>,
) -> Conflicts {
    Conflicts {
        opacity_active: float_differs(state.opacity_active, active),
        opacity_inactive: float_differs(state.opacity_inactive, inactive),
        primary: matches!((&state.primary, primary), (Some(expected), Some(actual)) if expected != actual),
        border_size: int_differs(state.border_size, border_size),
        rounding: int_differs(state.rounding, rounding),
    }
}

pub fn conflicts() -> Conflicts {
    let primary = workspace_one_monitor();
    conflicts_between(
        &load_state(),
        float_option("decoration:active_opacity"),
        float_option("decoration:inactive_opacity"),
        primary.as_deref(),
        int_option("general:border_size"),
        int_option("decoration:rounding"),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::backend::common::hyprland::test_support::sample;

    #[test]
    fn conflicts_show_only_where_the_session_disagrees() {
        let state = sample();
        assert_eq!(
            conflicts_between(&state, Some(0.95), Some(0.5), Some("HDMI-A-2"), Some(2), Some(8)),
            Conflicts::default()
        );
        let found = conflicts_between(&state, Some(0.80), None, Some("DP-1"), Some(4), Some(8));
        assert!(
            found.opacity_active && found.primary && found.border_size && !found.opacity_inactive && !found.rounding
        );
    }
}
