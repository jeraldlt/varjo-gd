use godot::classes::{INode, Node};
use godot::prelude::*;

use varjo_rs::varjo::Varjo as VarjoBindings;
use varjo_rs::varjo_types::{VarjoGaze, VarjoRay};

struct VarjoGdExtension;

#[gdextension]
unsafe impl ExtensionLibrary for VarjoGdExtension {}

#[derive(GodotClass)]
#[class(base=Node)]
struct Varjo {
    bindings: Option<VarjoBindings>,
    valid: bool,

    #[export]
    varjo_dll_path: GString,

    #[export]
    init_gaze: bool,

    base: Base<Node>,
}

#[godot_api]
impl INode for Varjo {
    fn init(base: Base<Node>) -> Self {
        Self {
            bindings: None,
            valid: false,
            varjo_dll_path: GString::from("varjo-sdk/bin/LibVarjo.dll"),
            init_gaze: false,
            base,
        }
    }

    fn ready(&mut self) {
        let mut bindings = match VarjoBindings::new_from_path(self.varjo_dll_path.clone().into()) {
            Ok(b) => b,
            Err(e) => {
                godot_error!("Error [Varjo _ready]: {}", e);
                return;
            }
        };

        if !bindings.is_available().unwrap() {
            godot_error!("Varjo system is not available!");
            return;
        }

        self.valid = true;

        bindings.session_init().unwrap();

        if self.init_gaze {
            bindings.gaze_init().unwrap();
        }

        self.bindings = Some(bindings);
    }
}

#[godot_api]
impl Varjo {
    fn get_gaze(&mut self) -> VarjoGazeData {
        if !self.valid || !self.init_gaze {
            return VarjoGazeData::default();
        }

        match self.bindings.as_mut().unwrap().get_gaze() {
            Ok(gaze) => return VarjoGazeData::from(gaze),
            Err(e) => {
                godot_error!("Error [Varjo get_gaze]: {}", e);
                return VarjoGazeData::default();
            }
        }
    }
}

#[derive(GodotClass)]
#[class(init)]
struct VarjoGazeData {
    valid: bool,
    left_eye_origin: Vector3,
    left_eye_forward: Vector3,
    right_eye_origin: Vector3,
    right_eye_forward: Vector3,
    gaze_origin: Vector3,
    gaze_forward: Vector3,
    focus_distance: f64,
    stability: f64,
    capture_time: i64,
    left_status: i64,
    right_status: i64,
    status: i64,
    frame_number: i64,
    left_pupil_size: f64,
    right_pupil_size: f64,
}

impl Default for VarjoGazeData {
    fn default() -> Self {
        Self {
            valid: false,
            left_eye_origin: Vector3::ZERO,
            left_eye_forward: Vector3::ZERO,
            right_eye_origin: Vector3::ZERO,
            right_eye_forward: Vector3::ZERO,
            gaze_origin: Vector3::ZERO,
            gaze_forward: Vector3::ZERO,
            focus_distance: 0.0,
            stability: 0.0,
            capture_time: 0,
            left_status: 0,
            right_status: 0,
            status: 0,
            frame_number: 0,
            left_pupil_size: 0.0,
            right_pupil_size: 0.0,
        }
    }
}

impl From<VarjoGaze> for VarjoGazeData {
    fn from(gaze: VarjoGaze) -> Self {
        Self {
            valid: true,
            left_eye_origin: Vector3 {
                x: gaze.left_eye.origin[0] as f32,
                y: gaze.left_eye.origin[1] as f32,
                z: gaze.left_eye.origin[2] as f32,
            },
            left_eye_forward: Vector3 {
                x: gaze.left_eye.forward[0] as f32,
                y: gaze.left_eye.forward[1] as f32,
                z: gaze.left_eye.forward[2] as f32,
            },
            right_eye_origin: Vector3 {
                x: gaze.right_eye.origin[0] as f32,
                y: gaze.right_eye.origin[1] as f32,
                z: gaze.right_eye.origin[2] as f32,
            },
            right_eye_forward: Vector3 {
                x: gaze.right_eye.forward[0] as f32,
                y: gaze.right_eye.forward[1] as f32,
                z: gaze.right_eye.forward[2] as f32,
            },
            gaze_origin: Vector3 {
                x: gaze.gaze.origin[0] as f32,
                y: gaze.gaze.origin[1] as f32,
                z: gaze.gaze.origin[2] as f32,
            },
            gaze_forward: Vector3 {
                x: gaze.gaze.forward[0] as f32,
                y: gaze.gaze.forward[1] as f32,
                z: gaze.gaze.forward[2] as f32,
            },
            focus_distance: gaze.focus_distance,
            stability: gaze.stability,
            capture_time: gaze.capture_time,
            left_status: gaze.left_status,
            right_status: gaze.right_status,
            status: gaze.status,
            frame_number: gaze.frame_number,
            left_pupil_size: gaze.left_pupil_size,
            right_pupil_size: gaze.right_pupil_size,
        }
    }
}
