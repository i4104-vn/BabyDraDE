//! Subcommand dispatch for the screenshot editor and the `xdg-open` shim.

/// Handles helper invocations. Returns `true` when one was handled.
pub(crate) fn dispatch() -> bool {
    let args: Vec<String> = std::env::args().collect();

    if crate::modules::shell::filedialog::dispatch(&args) {
        return true;
    }

    if args.len() >= 3 && args[1] == "--screenshot-editor" {
        // Raw RGBA preview arguments let the editor skip decoding the PNG.
        let raw = if args.len() >= 6 {
            match (args[4].parse::<i32>(), args[5].parse::<i32>()) {
                (Ok(width), Ok(height)) if width > 0 && height > 0 => {
                    Some((args[3].clone(), width, height))
                }
                _ => None,
            }
        } else {
            None
        };
        crate::modules::shell::screenshot::open_editor(args[2].clone(), raw);
        return true;
    }
    false
}
