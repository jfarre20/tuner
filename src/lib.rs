//! Shared between the tuner and its setup tool: settings, channel lineup, WebView2 host.
pub mod settings;
#[cfg(windows)]
pub mod web;
/// No WebView2 off Windows: the weather channel and the setup tool's page are unavailable there.
#[cfg(not(windows))]
pub mod web {
    pub struct Web;
    impl Web {
        pub fn new(_window: &winit::window::Window) -> Result<Web, String> {
            Err("web view not available on this platform".into())
        }
        pub fn navigate(&self, _url: &str) {}
        pub fn map_folder(&self, _host: &str, _folder: &std::path::Path) -> Result<(), String> {
            Ok(())
        }
        pub fn navigate_html(&self, _html: &str) {}
        pub fn on_message(&self, _f: impl Fn(String) + 'static) {}
        pub fn post(&self, _json: &str) {}
        pub fn set(&self, _size: Option<(u32, u32)>) {}
    }
}

/// Modal error box (GUI exes have no console to complain in).
#[cfg(not(windows))]
pub fn message_box(title: &str, text: &str, _question: bool) -> bool {
    eprintln!("{title}: {text}");
    false
}

#[cfg(windows)]
pub fn message_box(title: &str, text: &str, question: bool) -> bool {
    use windows::core::HSTRING;
    use windows::Win32::UI::WindowsAndMessaging::{MessageBoxW, IDYES, MB_ICONERROR, MB_ICONQUESTION, MB_OK, MB_YESNO};
    unsafe {
        let style = if question { MB_YESNO | MB_ICONQUESTION } else { MB_OK | MB_ICONERROR };
        MessageBoxW(None, &HSTRING::from(text), &HSTRING::from(title), style) == IDYES
    }
}

/// Panics in a windowed exe would otherwise vanish: log them next to the exe and show them.
pub fn install_panic_hook(app: &'static str) {
    std::panic::set_hook(Box::new(move |info| {
        let msg = match info.payload().downcast_ref::<&str>() {
            Some(s) => s.to_string(),
            None => info.payload().downcast_ref::<String>().cloned().unwrap_or_else(|| "unknown error".into()),
        };
        let where_ = info.location().map(|l| format!("{}:{}", l.file(), l.line())).unwrap_or_default();
        let text = format!("{app} stopped: {msg}\n\n({where_})");
        eprintln!("{text}");
        if let Some(dir) = std::env::current_exe().ok().and_then(|p| p.parent().map(|d| d.to_path_buf())) {
            let _ = std::fs::write(dir.join(format!("{app}_crash.log")), format!("{}\n{text}\n", chrono::Local::now()));
        }
        message_box(app, &text, false);
    }));
}

/// One tuner at a time: a second double-click while it's running just exits.
#[cfg(not(windows))]
pub fn single_instance(_name: &str) -> bool {
    true
}

#[cfg(windows)]
pub fn single_instance(name: &str) -> bool {
    use windows::core::HSTRING;
    use windows::Win32::Foundation::{GetLastError, ERROR_ALREADY_EXISTS};
    use windows::Win32::System::Threading::CreateMutexW;
    unsafe {
        // Leaked on purpose: the handle must live as long as the process.
        match CreateMutexW(None, false, &HSTRING::from(format!("Local\\{name}"))) {
            Ok(h) => {
                let _ = h; // HANDLE is Copy here; never closed, by design
                GetLastError() != ERROR_ALREADY_EXISTS
            }
            Err(_) => true,
        }
    }
}

/// Start the sibling exe (tuner-setup.exe / tuner.exe) from the same folder.
pub fn launch_sibling(exe_name: &str) -> std::io::Result<()> {
    launch_sibling_with(exe_name, &[])
}

pub fn launch_sibling_with(exe_name: &str, args: &[&str]) -> std::io::Result<()> {
    let exe_name = if cfg!(windows) { exe_name.to_string() } else { exe_name.trim_end_matches(".exe").to_string() };
    let exe = std::env::current_exe().ok().map(|p| p.with_file_name(&exe_name)).unwrap_or_else(|| exe_name.clone().into());
    std::process::Command::new(&exe).args(args).spawn().map(|_| ())
}

#[cfg(not(windows))]
pub fn use_parent_console() {}

/// GUI-subsystem exes get no console. When started from a terminal (stdout not redirected to a
/// pipe/file), attach to the parent's console so println!/eprintln! land there; when
/// double-clicked there is no parent console and nothing happens. Redirected handles are kept.
#[cfg(windows)]
pub fn use_parent_console() {
    use windows::Win32::System::Console::{AttachConsole, GetStdHandle, ATTACH_PARENT_PROCESS, STD_OUTPUT_HANDLE};
    unsafe {
        let redirected = GetStdHandle(STD_OUTPUT_HANDLE).is_ok_and(|h| !h.is_invalid() && !h.0.is_null());
        if !redirected {
            let _ = AttachConsole(ATTACH_PARENT_PROCESS);
        }
    }
}

/// The app icon (assets/icon_64.png) as a winit window icon.
pub fn window_icon() -> Option<winit::window::Icon> {
    let bytes: &[u8] = include_bytes!("../assets/icon_64.png");
    let mut dec = png::Decoder::new(std::io::Cursor::new(bytes));
    dec.set_transformations(png::Transformations::normalize_to_color8());
    let mut reader = dec.read_info().ok()?;
    let mut buf = vec![0; reader.output_buffer_size()?];
    let info = reader.next_frame(&mut buf).ok()?;
    let n = (info.width * info.height) as usize;
    let rgba: Vec<u8> = match info.color_type {
        png::ColorType::Rgba => buf[..n * 4].to_vec(),
        png::ColorType::Rgb => buf[..n * 3].chunks_exact(3).flat_map(|p| [p[0], p[1], p[2], 255]).collect(),
        _ => return None,
    };
    winit::window::Icon::from_rgba(rgba, info.width, info.height).ok()
}

use winit::keyboard::KeyCode;

/// Media and remote-style keys mapped onto the tuner's own keys. Volume and mute keys are left
/// alone: the OS already changes the system volume on those, and doing it twice would double up.
pub fn remote_key(code: KeyCode) -> KeyCode {
    match code {
        KeyCode::MediaTrackNext | KeyCode::PageUp => KeyCode::ArrowUp,
        KeyCode::MediaTrackPrevious | KeyCode::PageDown => KeyCode::ArrowDown,
        KeyCode::MediaPlayPause => KeyCode::KeyI,
        KeyCode::BrowserBack => KeyCode::Backspace,
        c => c,
    }
}

/// What the gamepad's Back (B / Circle) button should mean right now.
#[derive(Clone, Copy, Default)]
pub struct PadCtx {
    pub menu: bool,  // set up menu open
    pub help: bool,  // remote legend open
    pub guide: bool, // interactive guide open
}

/// Gamepad button -> remote key. D-pad changes channel (or moves the cursor), A selects, B backs
/// out of whatever is open (else Recall), Y guide, X info, Start set up menu, Select legend,
/// bumpers volume, stick clicks CRT / mute.
pub fn pad_key(b: gilrs::Button, ctx: PadCtx) -> Option<KeyCode> {
    use gilrs::Button::*;
    Some(match b {
        DPadUp => KeyCode::ArrowUp,
        DPadDown => KeyCode::ArrowDown,
        DPadLeft => KeyCode::ArrowLeft,
        DPadRight => KeyCode::ArrowRight,
        South => KeyCode::Enter,
        East if ctx.menu => KeyCode::KeyS,
        East if ctx.help => KeyCode::KeyH,
        East if ctx.guide => KeyCode::KeyG,
        East => KeyCode::Backspace,
        North => KeyCode::KeyG,
        West => KeyCode::KeyI,
        Start => KeyCode::KeyS,
        Select => KeyCode::KeyH,
        LeftTrigger => KeyCode::Minus,
        RightTrigger => KeyCode::Equal,
        LeftThumb => KeyCode::KeyC,
        RightThumb => KeyCode::KeyM,
        _ => return None,
    })
}

/// Held buttons that auto-repeat (channel surfing, volume).
pub fn pad_repeats(b: gilrs::Button) -> bool {
    use gilrs::Button::*;
    matches!(b, DPadUp | DPadDown | DPadLeft | DPadRight | LeftTrigger | RightTrigger)
}

/// Turn a file stem into something that reads like a program title: separators become spaces,
/// release junk (resolution, codecs, rip source, bracketed group tags) and machine noise (long
/// digit runs, hashes) are dropped. None when nothing wordy is left, so the caller can fall back.
pub fn clean_title(stem: &str) -> Option<String> {
    const JUNK: &[&str] = &[
        "480p", "576p", "720p", "1080p", "1080i", "2160p", "4k", "uhd", "hd", "sd", "x264", "x265", "h264", "h265", "hevc", "avc", "xvid", "divx",
        "aac", "ac3", "dts", "mp3", "webrip", "web-dl", "webdl", "web", "bluray", "blu-ray", "brrip", "bdrip", "dvdrip", "hdtv", "hdrip", "10bit",
        "8bit", "hdr", "remux", "proper", "repack", "raw", "final", "copy",
    ];
    // Bracketed tags ([Group], {hash}) go entirely; parentheses keep their contents (years).
    let mut s = String::new();
    let mut depth = 0;
    for c in stem.chars() {
        match c {
            '[' | '{' => depth += 1,
            ']' | '}' => depth = (depth - 1).max(0),
            _ if depth == 0 => s.push(c),
            _ => {}
        }
    }
    let s = s.replace(['_', '.', '(', ')'], " ");
    let keep: Vec<&str> = s
        .split_whitespace()
        .filter(|t| {
            let l = t.to_ascii_lowercase();
            let digits = t.chars().all(|c| c.is_ascii_digit());
            let hexish = t.len() >= 12 && t.chars().all(|c| c.is_ascii_hexdigit());
            !(JUNK.contains(&l.as_str()) || (digits && t.len() >= 6) || hexish)
        })
        .collect();
    let out = keep.join(" ");
    let out = out.trim_matches(|c: char| c == '-' || c.is_whitespace()).to_string();
    out.chars().any(|c| c.is_alphabetic()).then_some(out)
}

#[cfg(test)]
mod tests {
    use super::{clean_title, pad_key, remote_key, PadCtx};
    use gilrs::Button;
    use winit::keyboard::KeyCode;

    #[test]
    fn keys() {
        assert_eq!(remote_key(KeyCode::MediaTrackNext), KeyCode::ArrowUp);
        assert_eq!(remote_key(KeyCode::PageDown), KeyCode::ArrowDown);
        assert_eq!(remote_key(KeyCode::AudioVolumeUp), KeyCode::AudioVolumeUp); // left to the OS
        assert_eq!(remote_key(KeyCode::KeyG), KeyCode::KeyG);
        let none = PadCtx::default();
        assert_eq!(pad_key(Button::DPadUp, none), Some(KeyCode::ArrowUp));
        assert_eq!(pad_key(Button::South, none), Some(KeyCode::Enter));
        assert_eq!(pad_key(Button::East, none), Some(KeyCode::Backspace));
        assert_eq!(pad_key(Button::East, PadCtx { menu: true, ..none }), Some(KeyCode::KeyS));
        assert_eq!(pad_key(Button::East, PadCtx { help: true, ..none }), Some(KeyCode::KeyH));
        assert_eq!(pad_key(Button::East, PadCtx { guide: true, ..none }), Some(KeyCode::KeyG));
        assert_eq!(pad_key(Button::Mode, none), None); // never mapped to power off
    }

    #[test]
    fn titles() {
        assert_eq!(clean_title("19700121_0346_68e16f13e7108191811dd572270b2d66"), None);
        assert_eq!(clean_title("The.Simpsons.S04E12.720p.WEB-DL.x264").as_deref(), Some("The Simpsons S04E12"));
        assert_eq!(clean_title("[SubsGroup] Cowboy Bebop - 05 [1080p][ABCD1234]").as_deref(), Some("Cowboy Bebop - 05"));
        assert_eq!(clean_title("Back to the Future (1985) BluRay").as_deref(), Some("Back to the Future 1985"));
        assert_eq!(clean_title("weather_report_raw").as_deref(), Some("weather report"));
        assert_eq!(clean_title("ch003").as_deref(), Some("ch003"));
        assert_eq!(clean_title("VID_20231105_203344").as_deref(), Some("VID"));
    }
}

// ---------------------------------------------------------------- commercial breaks

/// A break is due once `elapsed` seconds of program time have piled up since the last one.
pub fn break_due(elapsed: f64, min_gap: f64) -> bool {
    elapsed >= min_gap.max(1.0)
}

/// Seed for the ad pick of channel `ch`'s `n`th break: stable across restarts.
pub fn break_seed(ch: usize, n: u64) -> u64 {
    (ch as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ n.wrapping_mul(0xD1B5_4A32_D192_ED03) ^ 0xAD5_0F_F1CE
}

/// `count` indices into a pool of `pool` ads, deterministic in `seed`. Distinct while the pool is
/// big enough; otherwise the shuffled pool repeats.
pub fn pick_ads(pool: usize, count: usize, seed: u64) -> Vec<usize> {
    if pool == 0 {
        return Vec::new();
    }
    let mut idx: Vec<usize> = (0..pool).collect();
    let mut r = seed | 1;
    for i in (1..pool).rev() {
        r = r.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        idx.swap(i, ((r >> 33) % (i as u64 + 1)) as usize);
    }
    (0..count).map(|k| idx[k % pool]).collect()
}

#[cfg(test)]
mod commercial_tests {
    use super::*;

    #[test]
    fn break_due_threshold() {
        assert!(!break_due(299.0, 300.0));
        assert!(break_due(300.0, 300.0));
        assert!(break_due(1.0, 0.0)); // zero gap still needs some program time
        assert!(!break_due(0.0, 0.0));
    }

    #[test]
    fn pick_is_deterministic_and_distinct() {
        let a = pick_ads(10, 3, break_seed(4, 2));
        assert_eq!(a, pick_ads(10, 3, break_seed(4, 2)));
        assert_eq!(a.len(), 3);
        assert!(a[0] != a[1] && a[1] != a[2] && a[0] != a[2]);
        assert!(a.iter().all(|&i| i < 10));
        assert_ne!(break_seed(4, 2), break_seed(5, 2));
        assert_ne!(break_seed(4, 2), break_seed(4, 3));
    }

    #[test]
    fn pick_small_pool_repeats() {
        let a = pick_ads(2, 5, 7);
        assert_eq!(a.len(), 5);
        assert!(a.iter().all(|&i| i < 2));
        assert!(pick_ads(0, 3, 1).is_empty());
    }
}
