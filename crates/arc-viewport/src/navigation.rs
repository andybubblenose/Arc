//! Input-to-action mapping is separate from camera math and egui event handling.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum NavigationTool {
    #[default]
    None,
    Orbit,
    Pan,
    Zoom,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CameraAction {
    Orbit,
    Pan,
    Zoom,
    FocalLength,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct Buttons {
    pub primary: bool,
    pub middle: bool,
    pub shift: bool,
}
#[derive(Default)]
pub struct SketchUpProfile;
impl SketchUpProfile {
    pub fn drag_action(&self, buttons: Buttons, tool: NavigationTool) -> Option<CameraAction> {
        if buttons.middle {
            return Some(if buttons.shift || buttons.primary {
                CameraAction::Pan
            } else {
                CameraAction::Orbit
            });
        }
        if !buttons.primary {
            return None;
        }
        match tool {
            NavigationTool::None => None,
            NavigationTool::Orbit => Some(if buttons.shift {
                CameraAction::Pan
            } else {
                CameraAction::Orbit
            }),
            NavigationTool::Pan => Some(CameraAction::Pan),
            NavigationTool::Zoom => Some(if buttons.shift {
                CameraAction::FocalLength
            } else {
                CameraAction::Zoom
            }),
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn temporary_navigation_and_modifiers_have_priority() {
        let p = SketchUpProfile;
        let active_tool = NavigationTool::Zoom;
        assert_eq!(
            p.drag_action(
                Buttons {
                    middle: true,
                    ..Default::default()
                },
                active_tool
            ),
            Some(CameraAction::Orbit)
        );
        assert_eq!(
            p.drag_action(
                Buttons {
                    primary: true,
                    ..Default::default()
                },
                active_tool
            ),
            Some(CameraAction::Zoom),
            "temporary middle-button navigation must not replace the active tool"
        );
        assert_eq!(
            p.drag_action(
                Buttons {
                    middle: true,
                    shift: true,
                    ..Default::default()
                },
                NavigationTool::None
            ),
            Some(CameraAction::Pan)
        );
        assert_eq!(
            p.drag_action(
                Buttons {
                    primary: true,
                    shift: true,
                    ..Default::default()
                },
                NavigationTool::Zoom
            ),
            Some(CameraAction::FocalLength)
        );
        assert_eq!(
            p.drag_action(
                Buttons {
                    primary: true,
                    ..Default::default()
                },
                NavigationTool::None
            ),
            None
        );
    }
}
