use std::env;
use std::fs;
use std::path::PathBuf;

fn main() {
    if let Err(error) = run() {
        eprintln!("browser delivery sanitizer failed: {error}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), String> {
    let arguments = env::args().collect::<Vec<_>>();
    if arguments.len() < 4 {
        return Err(
            "usage: browser-delivery-sanitize <bundle-root> <repository-root> <home>".into(),
        );
    }
    let root = PathBuf::from(&arguments[1]);
    let mut files = Vec::new();
    collect_files(&root, &mut files)?;
    let replacements = [
        (arguments[2].as_bytes(), "rats-repository"),
        (arguments[3].as_bytes(), "rats-home"),
        (b"/nix/store".as_slice(), "nix-store"),
        (b"/rustc/".as_slice(), "rustc"),
        (b"/rust/".as_slice(), "rust"),
        (b"/tmp/".as_slice(), "tmp"),
    ];
    for path in files {
        let mut bytes = fs::read(&path).map_err(|error| format!("{}: {error}", path.display()))?;
        let mut changed = false;
        for (needle, label) in replacements {
            changed |= replace_same_length(&mut bytes, needle, label.as_bytes());
        }
        if changed {
            fs::write(&path, bytes).map_err(|error| format!("{}: {error}", path.display()))?;
        }
    }
    Ok(())
}

fn collect_files(root: &PathBuf, files: &mut Vec<PathBuf>) -> Result<(), String> {
    let entries = fs::read_dir(root).map_err(|error| format!("{}: {error}", root.display()))?;
    for entry in entries {
        let path = entry.map_err(|error| error.to_string())?.path();
        if path.is_dir() {
            collect_files(&path, files)?;
        } else if path.is_file() {
            files.push(path);
        }
    }
    Ok(())
}

fn replace_same_length(bytes: &mut [u8], needle: &[u8], label: &[u8]) -> bool {
    if needle.is_empty() || label.is_empty() || needle.len() > bytes.len() {
        return false;
    }
    let mut changed = false;
    let mut offset = 0;
    while offset + needle.len() <= bytes.len() {
        if &bytes[offset..offset + needle.len()] == needle {
            for index in 0..needle.len() {
                bytes[offset + index] = if index < label.len() {
                    label[index]
                } else {
                    b'_'
                };
            }
            changed = true;
            offset += needle.len();
        } else {
            offset += 1;
        }
    }
    changed
}

#[cfg(test)]
mod tests {
    use super::replace_same_length;

    #[test]
    fn replacement_preserves_size_and_removes_private_prefix() {
        let mut input = b"x/home/example/project/y".to_vec();
        let original_len = input.len();
        assert!(replace_same_length(
            &mut input,
            b"/home/example",
            b"rats-home"
        ));
        assert_eq!(input.len(), original_len);
        assert!(!input.windows(6).any(|window| window == b"/home/"));
    }
}
