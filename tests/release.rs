use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const FORMULA: &str = r#"class Qrsmith < Formula
  version "0.0.0"
  on_macos do
    on_arm do
      url "https://example.com/v#{version}/arm.tar.gz"
      sha256 "PLACEHOLDER_ARM"
    end
    on_intel do
      url "https://example.com/v#{version}/intel.tar.gz"
      sha256 "PLACEHOLDER_INTEL"
    end
  end
end
"#;

fn setup(name: &str, arm: &str, intel: &str) -> (PathBuf, PathBuf) {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    for (target, sum) in [("aarch64", arm), ("x86_64", intel)] {
        let file = format!("qrsmith-{target}-apple-darwin.tar.gz");
        std::fs::write(
            dir.join(format!("{file}.sha256")),
            format!("{sum}  {file}\n"),
        )
        .unwrap();
    }
    let formula = dir.join("qrsmith.rb");
    std::fs::write(&formula, FORMULA).unwrap();
    (dir, formula)
}

fn bump(formula: &Path, assets: &Path) -> Output {
    Command::new("sh")
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join(".github/scripts/bump-formula.sh"))
        .arg(formula)
        .arg("1.2.3")
        .arg(assets)
        .output()
        .unwrap()
}

#[test]
fn writes_the_version_and_both_checksums_into_the_formula() {
    let (arm, intel) = ("a".repeat(64), "b".repeat(64));
    let (assets, formula) = setup("bump", &arm, &intel);
    assert!(bump(&formula, &assets).status.success());
    let expected = FORMULA
        .replace("\"0.0.0\"", "\"1.2.3\"")
        .replace("PLACEHOLDER_ARM", &arm)
        .replace("PLACEHOLDER_INTEL", &intel);
    assert_eq!(std::fs::read_to_string(&formula).unwrap(), expected);
}

#[test]
fn leaves_the_formula_untouched_when_a_checksum_is_malformed() {
    let (assets, formula) = setup("bump-bad", &"a".repeat(64), "Not Found");
    assert!(!bump(&formula, &assets).status.success());
    assert_eq!(std::fs::read_to_string(&formula).unwrap(), FORMULA);
}

#[test]
fn fails_when_the_formula_has_no_line_to_update() {
    let (assets, formula) = setup("bump-drift", &"a".repeat(64), &"b".repeat(64));
    let drifted = FORMULA.replace("on_intel do", "on_x86 do");
    std::fs::write(&formula, &drifted).unwrap();
    assert!(!bump(&formula, &assets).status.success());
    assert_eq!(std::fs::read_to_string(&formula).unwrap(), drifted);
}
