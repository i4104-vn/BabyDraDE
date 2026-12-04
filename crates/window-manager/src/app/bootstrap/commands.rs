pub(crate) fn dispatch() -> bool {
    let args: Vec<String> = std::env::args().collect();

    if crate::modules::shell::filedialog::dispatch(&args) {
        return true;
    }

    if args.get(1).is_some_and(|arg| arg == "--lock-screen") {
        crate::modules::shell::lock::open();
        return true;
    }

    if args.len() >= 2 && args[1] == "--settings" {
        crate::modules::shell::settings::open();
        return true;
    }

    if args.len() >= 3 && args[1] == "--screenshot-editor" {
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
