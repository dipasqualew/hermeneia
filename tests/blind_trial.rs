//! The registered materials of the blind trial (E16-01): what both translators receive.

use std::fs;
use std::path::Path;

const DIR: &str = "fixtures/blind-trial";

fn read(path: &str) -> String {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    fs::read_to_string(root.join(DIR).join(path)).unwrap_or_else(|e| panic!("{path}: {e}"))
}

/// The passages, by the name of their directory.
fn passages() -> Vec<String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join(DIR);
    let entries = fs::read_dir(root).unwrap().map(Result::unwrap);
    let mut names: Vec<_> = entries
        .filter(|e| e.path().is_dir())
        .map(|e| e.file_name().into_string().unwrap())
        .collect();
    names.sort();
    names
}

#[test]
fn the_protocol_registers_every_passage() {
    let protocol = read("protocol.md");
    let sample = protocol.split_once("\n## 2. The sample\n").unwrap().1;
    let mut registered: Vec<_> = sample
        .lines()
        .skip_while(|line| !line.starts_with("| Passage |"))
        .skip(2)
        .map_while(|line| line.strip_prefix("| `"))
        .map(|line| {
            let cells: Vec<_> = line.split(" | ").collect();
            (
                cells[0].trim_end_matches('`').to_owned(),
                cells[2].to_owned(),
            )
        })
        .collect();
    registered.sort();
    let found: Vec<_> = passages()
        .into_iter()
        .map(|name| {
            let text = read(&format!("{name}/passage.txt"));
            let words = text.split_whitespace().count();
            assert!(words <= 200, "{name}");
            (name, words.to_string())
        })
        .collect();
    assert_eq!(registered, found);
}

#[test]
fn each_message_is_made_from_the_registered_parts() {
    let packet = read("packet.md");
    for name in passages() {
        let request = read(&format!("{name}/request.txt"));
        let passage = read(&format!("{name}/passage.txt"));
        let expected = format!("{packet}\n---\n\n{request}\n## Passage\n\n{passage}");
        assert!(read(&format!("{name}/message.md")) == expected, "{name}");
        // The packet gives nothing of the passage away.
        for sentence in passage.split(['.', '?', ';', ':']).map(str::trim) {
            let long = sentence.split_whitespace().count() > 3;
            assert!(!long || !packet.contains(sentence), "{name}: {sentence}");
        }
        assert!(read(&format!("{name}/source.md")).contains("- **Edition:**"));
    }
}
