use crate::settings::AppSettings;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;
use windows::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;

fn down(vk: i32) -> bool {
    unsafe { GetAsyncKeyState(vk) < 0 }
}

pub fn start(settings: Arc<Mutex<AppSettings>>) {
    let _ = thread::Builder::new().name("gamefilter-hotkeys".into()).spawn(move || {
        let keys = [0x41, 0x26, 0x28, 0x27, 0x25, 0x52, 0x30];
        let mut was = [false; 7];
        loop {
            let ctrl_alt = down(0x11) && down(0x12);
            let now: Vec<bool> = keys.iter().map(|k| ctrl_alt && down(*k)).collect();
            let edge: Vec<bool> = (0..7).map(|i| now[i] && !was[i]).collect();
            if edge.iter().any(|e| *e) {
                let mut s = settings.lock().unwrap();
                if edge[0] {
                    s.enabled = !s.enabled;
                }
                if edge[1] {
                    s.strength = (s.strength + 10).min(150);
                }
                if edge[2] {
                    s.strength = s.strength.saturating_sub(10);
                }
                if edge[3] || edge[4] {
                    let list = crate::presets::cycle_list(&s);
                    if !list.is_empty() {
                        let cur = s
                            .quick_look
                            .as_ref()
                            .and_then(|q| list.iter().position(|p| p.name == q.name));
                        let n = list.len();
                        let next = match (cur, edge[3]) {
                            (Some(i), true) => (i + 1) % n,
                            (Some(i), false) => (i + n - 1) % n,
                            (None, true) => 0,
                            (None, false) => n - 1,
                        };
                        s.quick_look = Some(list[next].clone());
                    }
                }
                if edge[5] {
                    s.quick_look = Some(crate::presets::random_look());
                }
                if edge[6] {
                    s.quick_look = None;
                }
                s.save();
            }
            for i in 0..7 {
                was[i] = now[i];
            }
            thread::sleep(Duration::from_millis(30));
        }
    });
}
