#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]

mod font;
mod loader;
mod scenes;

use std::sync::Mutex;

use crate::scenes::ScreenState;

static STATE: Mutex<Option<ScreenState>> = Mutex::new(None);

fn with_state<R>(f: impl FnOnce(&mut ScreenState) -> R) -> R {
    let mut guard = STATE
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let state = guard.get_or_insert_with(ScreenState::new);
    f(state)
}

#[cfg(target_arch = "wasm32")]
mod component {
    wit_bindgen::generate!({ path: "wit", world: "screen-plugin" });

    use craft::plugin::log::{self, Level};
    use craft::plugin::source::{self, FileInfo};
    use craft::plugin::types::{FieldFailure, PluginError};
    use exports::craft::plugin::screen_provider::{Frame, Guest, Input};

    use crate::font::{HEIGHT, WIDTH};
    use crate::loader;
    use crate::with_state;

    const MAX_FILE_BYTES: usize = 4 * 1024 * 1024;
    const CHUNK_BYTES: u32 = 65536;

    struct Plugin;

    impl Guest for Plugin {
        fn start(file: Option<FileInfo>) -> Result<(), PluginError> {
            with_state(|state| {
                *state = crate::scenes::ScreenState::new();
                if let Some(info) = file {
                    if info.size as usize > MAX_FILE_BYTES {
                        return Err(PluginError::InvalidInput(FieldFailure {
                            field: "file".into(),
                            reason: "file exceeds 4 MiB limit".into(),
                        }));
                    }
                    let mut bytes = Vec::with_capacity(info.size as usize);
                    let mut offset: u64 = 0;
                    while (offset as usize) < MAX_FILE_BYTES {
                        let chunk = source::read("", offset, CHUNK_BYTES)?;
                        if chunk.is_empty() {
                            break;
                        }
                        offset += chunk.len() as u64;
                        bytes.extend_from_slice(&chunk);
                    }
                    match loader::parse_file(&info.name, &bytes) {
                        Ok(content) => {
                            state.custom = Some(content);
                            state.scene = 4;
                            log::log(Level::Info, &format!("loaded OLED mockup '{}'", info.name));
                        }
                        Err(e) => {
                            state.load_error = Some(e.reason);
                        }
                    }
                }
                Ok(())
            })
        }

        fn tick(now_ms: u64, input: Vec<Input>) -> Result<Option<Frame>, PluginError> {
            let rgba = with_state(|state| {
                for ev in input {
                    match ev {
                        Input::KeyDown(code) => state.on_key_down(&code),
                        Input::PointerDown(btn) => state.on_pointer_down(btn),
                        _ => {}
                    }
                }
                state.render(now_ms)
            });
            Ok(Some(Frame {
                width: WIDTH as u32,
                height: HEIGHT as u32,
                rgba,
            }))
        }
    }

    export!(Plugin);
}

#[cfg(test)]
mod tests {
    use crate::font::{FRAME_BYTES, HEIGHT, WIDTH};
    use crate::loader;
    use crate::scenes::ScreenState;

    #[test]
    fn renders_all_four_builtin_scenes() {
        let mut s = ScreenState::new();
        for scene_idx in 0..4 {
            s.scene = scene_idx;
            let frame = s.render(1250);
            assert_eq!(frame.len(), FRAME_BYTES);
            let lit = frame.as_chunks::<4>().0.iter().filter(|p| p[0] == 255).count();
            assert!(lit > 20, "scene {scene_idx} rendered too few lit pixels: {lit}");
        }
    }

    #[test]
    fn keyboard_navigation_switches_scenes_and_toggles_menu() {
        let mut s = ScreenState::new();
        assert_eq!(s.scene, 0);
        s.on_key_down("ArrowRight");
        assert_eq!(s.scene, 1);
        s.on_key_down("ArrowRight");
        s.on_key_down("ArrowRight");
        assert_eq!(s.scene, 3);
        let before = s.menu_flags[0];
        s.on_key_down("Enter");
        assert_ne!(s.menu_flags[0], before);
        s.on_key_down("ArrowDown");
        assert_eq!(s.menu_index, 1);
    }

    #[test]
    fn parses_xbm_bitmap() {
        let xbm = b"#define icon_width 8\n#define icon_height 2\nstatic unsigned char icon_bits[] = { 0xFF, 0x0F };";
        let parsed = loader::parse_file("test.xbm", xbm).unwrap();
        assert_eq!(parsed.pixels.len(), WIDTH * HEIGHT);
        assert!(parsed.pixels.iter().filter(|&&b| b).count() == 12);
    }

    #[test]
    fn parses_json_layout() {
        let json = br#"{"title":"TEST OLED","lines":["LINE 1"],"bars":[{"label":"PWR","value":0.5}]}"#;
        let parsed = loader::parse_file("layout.json", json).unwrap();
        assert!(parsed.pixels.iter().any(|&b| b));
    }

    #[test]
    fn parses_24bit_bmp() {
        let mut bmp = vec![0u8; 54 + 16]; // 2x2 24-bit BMP (row stride = 8 bytes * 2 rows)
        bmp[0..2].copy_from_slice(b"BM");
        bmp[10..14].copy_from_slice(&54u32.to_le_bytes());
        bmp[14..18].copy_from_slice(&40u32.to_le_bytes());
        bmp[18..22].copy_from_slice(&2i32.to_le_bytes());
        bmp[22..26].copy_from_slice(&2i32.to_le_bytes());
        bmp[28..30].copy_from_slice(&24u16.to_le_bytes());
        // bottom row: white, black
        bmp[54..57].copy_from_slice(&[255, 255, 255]);
        let parsed = loader::parse_file("pic.bmp", &bmp).unwrap();
        assert!(parsed.pixels.iter().any(|&b| b));
        assert!(parsed.pixels.iter().any(|&b| !b));
    }

    #[test]
    fn dump_preview_frames_when_env_set() {
        if let Ok(dir) = std::env::var("OLED_DUMP_DIR") {
            let _ = std::fs::create_dir_all(&dir);
            let mut s = ScreenState::new();
            for idx in 0..4 {
                s.scene = idx;
                let frame = s.render(1250);
                std::fs::write(format!("{dir}/scene{idx}.rgba"), frame).unwrap();
            }
        }
    }
}
