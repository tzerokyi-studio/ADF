use crate::Theme;
use egui::epaint::Shadow;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Surface {
    Joined,
    Island,
    Popup,
    Dialog,
}

pub fn shadow(theme: Theme, role: Surface) -> Shadow {
    let (offset, blur, spread) = match role {
        Surface::Joined => return Shadow::NONE,
        Surface::Island => ([0, 3], 12, 1),
        Surface::Popup => ([0, 5], 16, 2),
        Surface::Dialog => ([0, 8], 24, 3),
    };
    Shadow {
        offset,
        blur,
        spread,
        color: theme.shadow,
    }
}

pub fn valid(role: Surface, actual: Shadow) -> bool {
    match role {
        Surface::Joined => actual == Shadow::NONE,
        _ => actual.color.a() > 0 && actual.blur > 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn roles_distinguish_joined_and_floating_surfaces() {
        for theme in [Theme::dark(), Theme::light()] {
            for role in [
                Surface::Joined,
                Surface::Island,
                Surface::Popup,
                Surface::Dialog,
            ] {
                assert!(valid(role, shadow(theme, role)));
            }
            assert!(!valid(Surface::Popup, Shadow::NONE));
            assert!(!valid(Surface::Joined, shadow(theme, Surface::Island)));
        }
    }
}
