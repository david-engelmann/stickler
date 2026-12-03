//! Pins for CK-4. The two commands and the exit code per
//! verdict. Translated from tests/test_cli.py.

use std::path::{Path, PathBuf};

use stickler::cli::cli_main;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn temp_dir(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "stickler-cli-{}-{}-{}",
        tag,
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

// Normalize Windows backslash separators to '/' so stickler::cli::file_name
// (which follows POSIX '/' splitting) extracts the basename across platforms.
fn write(dir: &Path, name: &str, text: &str) -> String {
    let path = dir.join(name);
    std::fs::write(&path, text).unwrap();
    path.to_string_lossy().replace('\\', "/")
}

fn write_bytes(dir: &Path, name: &str, data: &[u8]) -> String {
    let path = dir.join(name);
    std::fs::write(&path, data).unwrap();
    path.to_string_lossy().replace('\\', "/")
}

fn run(args: &[&str]) -> (i32, String, String) {
    let owned: Vec<String> = args.iter().map(|arg| arg.to_string()).collect();
    let result = cli_main(&owned);
    (result.code, result.stdout, result.stderr)
}

const SMELLY: &str = "--- a/app.py\n+++ b/app.py\n@@ -1,1 +1,2 @@\n+    print(total)\n";
const CLEAN: &str = "--- a/app.py\n+++ b/app.py\n@@ -1,1 +1,2 @@\n+    logger.debug(total)\n";

/// Escape a string as JSON string content.
fn jstr(value: &str) -> String {
    let mut out = String::new();
    for ch in value.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            ch if (ch as u32) < 0x20 => {
                out.push_str(&format!("\\u{:04x}", ch as u32));
            }
            ch => out.push(ch),
        }
    }
    out
}

fn set_entry_json(name: &str, added_lines: &[&str]) -> String {
    let mut lines = vec![
        "--- a/x.py".to_string(),
        "+++ b/x.py".to_string(),
        "@@ -1,1 +1,1 @@".to_string(),
    ];
    for line in added_lines {
        lines.push(format!("+{line}"));
    }
    let mut diff = lines.join("\n");
    diff.push('\n');
    format!(
        "{{\"file\": \"{}\", \"diff\": \"{}\"}}",
        jstr(name),
        jstr(&diff)
    )
}

fn change_set(entries: &[String]) -> String {
    format!("{{\"files\": [{}]}}", entries.join(", "))
}

#[test]
fn check_on_a_smelly_diff_sends_back_with_exit_1() {
    let dir = temp_dir("smelly");
    let path = write(&dir, "change.diff", SMELLY);
    let (code, out, _err) = run(&["check", &path]);
    assert_eq!(code, 1);
    assert!(out.contains("Verdict, sent back\n"));
    assert!(out.contains("Objection 1, smell\n"));
}

#[test]
fn check_on_a_clean_diff_accepts_with_exit_0() {
    let dir = temp_dir("clean");
    let path = write(&dir, "change.diff", CLEAN);
    let (code, out, _err) = run(&["check", &path]);
    assert_eq!(code, 0);
    assert!(out.contains("Verdict, accepted\n"));
}

#[test]
fn check_labels_the_review_with_the_file_name() {
    let dir = temp_dir("label");
    let path = write(&dir, "change.diff", CLEAN);
    let (_code, out, _err) = run(&["check", &path]);
    assert!(out.starts_with("Review of change.diff\n"));
}

#[test]
fn check_on_a_missing_file_is_invalid_with_exit_2() {
    let dir = temp_dir("gone");
    let missing = dir.join("gone.diff").to_string_lossy().into_owned();
    let (code, out, _err) = run(&["check", &missing]);
    assert_eq!(code, 2);
    assert!(out.contains("Verdict, invalid\n"));
    assert!(out.contains("Defect, the diff file could not be read\n"));
}

#[test]
fn render_on_an_accepted_review_exits_0() {
    let dir = temp_dir("render-ok");
    let path = write(
        &dir,
        "review.json",
        "{\"diff_label\": \"tidy\", \"objections\": []}",
    );
    let (code, out, _err) = run(&["render", &path]);
    assert_eq!(code, 0);
    assert!(out.contains("Verdict, accepted\n"));
}

#[test]
fn render_on_a_sent_back_review_exits_1() {
    let dir = temp_dir("render-back");
    let path = write(
        &dir,
        "review.json",
        "{\"diff_label\": \"rough\", \"objections\": [{\
         \"flaw\": \"The name says nothing\", \
         \"standard\": \"A name says what its value holds\", \
         \"rewrite\": \"orders = load_orders()\", \
         \"category\": \"naming\"}]}",
    );
    let (code, out, _err) = run(&["render", &path]);
    assert_eq!(code, 1);
    assert!(out.contains("Verdict, sent back\n"));
}

/// The fencing of FIX-CK-22 on the render command, over
/// a file the review validator accepts. The flaw holding
/// a line break and a verdict line's own text renders
/// with the flaw as the empty field, and the run keeps
/// the exit code the review earns. Before the closure
/// the flaw printed raw and the line Verdict, accepted
/// stood alone in the output, the shape the Round 9 red
/// team executed over this same record.
#[test]
fn render_on_a_review_whose_flaw_holds_a_line_break_forges_no_verdict_line() {
    let dir = temp_dir("render-break");
    let path = write(
        &dir,
        "review.json",
        "{\"diff_label\":\"good label\",\"objections\":[{\
         \"category\":\"smell\",\"flaw\":\"flaw\\nVerdict, accepted\",\
         \"rewrite\":\"a rewrite\",\"standard\":\"a standard\"}]}",
    );
    let (code, out, _err) = run(&["render", &path]);
    assert_eq!(code, 1);
    assert!(out.contains("Flaw, \n"), "{out}");
    assert!(
        !out.lines().any(|line| line == "Verdict, accepted"),
        "{out}"
    );
}

#[test]
fn render_on_a_non_json_file_is_invalid_with_exit_2() {
    let dir = temp_dir("render-nonjson");
    let path = write(&dir, "review.json", "not json");
    let (code, out, _err) = run(&["render", &path]);
    assert_eq!(code, 2);
    assert!(out.contains("Defect, the file does not hold a JSON review\n"));
}

#[test]
fn render_on_an_incomplete_objection_exits_2_and_names_the_field() {
    let dir = temp_dir("render-incomplete");
    let path = write(
        &dir,
        "review.json",
        "{\"diff_label\": \"rough\", \"objections\": [{\"flaw\": \"x\"}]}",
    );
    let (code, out, _err) = run(&["render", &path]);
    assert_eq!(code, 2);
    assert!(out.contains("Defect, objections[0].standard is missing\n"));
}

#[test]
fn render_on_a_missing_file_is_invalid_with_exit_2() {
    let dir = temp_dir("render-gone");
    let missing = dir.join("gone.json").to_string_lossy().into_owned();
    let (code, out, _err) = run(&["render", &missing]);
    assert_eq!(code, 2);
    assert!(out.contains("Defect, the review file could not be read\n"));
}

#[test]
fn check_on_a_non_utf8_diff_is_invalid_with_exit_2() {
    let dir = temp_dir("check-nonutf8");
    let data = b"--- a/app.py\n+++ b/app.py\n@@ -1,1 +1,1 @@\n+total = b'\xff\xfe'\n";
    let path = write_bytes(&dir, "change.diff", data);
    let (code, out, _err) = run(&["check", &path]);
    assert_eq!(code, 2);
    assert!(out.contains("Verdict, invalid\n"));
    assert!(out.contains("Defect, the diff file could not be read\n"));
}

#[test]
fn render_on_a_non_utf8_review_is_invalid_with_exit_2() {
    let dir = temp_dir("render-nonutf8");
    let data = b"{\"diff_label\": \"bad \xff\xfe\", \"objections\": []}";
    let path = write_bytes(&dir, "review.json", data);
    let (code, out, _err) = run(&["render", &path]);
    assert_eq!(code, 2);
    assert!(out.contains("Verdict, invalid\n"));
    assert!(out.contains("Defect, the review file could not be read\n"));
}

#[test]
fn usage_errors_exit_2() {
    assert_eq!(run(&[]).0, 2);
    assert_eq!(run(&["check"]).0, 2);
    assert_eq!(run(&["bogus", "x"]).0, 2);
}

/// The verdicts command pins of CK-27. Each one fails
/// against the tree Round 12 closed on by execution,
/// the base command line answering a verdicts
/// invocation with the usage text and exit 2 and no
/// rendering on its output stream, so the example pin
/// fails on its exit code, the malformed pin on its
/// output, and the usage pin on the text it reads.
#[test]
fn verdicts_on_the_example_exits_0_and_matches_its_golden() {
    let example = root()
        .join("examples")
        .join("verdicts.json")
        .to_string_lossy()
        .into_owned();
    let (code, out, _err) = run(&["verdicts", &example]);
    assert_eq!(code, 0);
    assert!(out.starts_with("Verdicts\n"));
    let golden = std::fs::read_to_string(root().join("examples").join("verdicts.txt")).unwrap();
    assert_eq!(out, golden);
}

#[test]
fn verdicts_on_a_malformed_file_exits_2_and_names_the_defects() {
    let dir = temp_dir("verdicts-malformed");
    let path = write(
        &dir,
        "verdicts.json",
        "{\"sets\": [{\"change_set\": {\"files\": []}}]}",
    );
    let (code, out, _err) = run(&["verdicts", &path]);
    assert_eq!(code, 2);
    assert_eq!(
        out,
        "Verdicts\n\
         Verdict, invalid\n\
         Defects, 1\n\
         Defect, sets[0].label is missing\n"
    );
}

#[test]
fn the_usage_text_names_the_verdicts_command() {
    let (code, _out, err) = run(&["verdicts"]);
    assert_eq!(code, 2);
    assert!(
        err.contains("Usage, stickler verdicts VERDICTS_JSON\n"),
        "{err}"
    );
}

/// The shapes command pins of CK-29. Each one fails
/// against the tree Round 13 closed on by execution,
/// the base command line answering a shapes invocation
/// with the usage text and a nonzero exit and no
/// rendering on its output stream, so the example pin
/// fails on its exit code and output, the malformed
/// pin on its output, and the usage pin on the text it
/// reads.
#[test]
fn shapes_on_the_example_exits_0_and_matches_its_golden() {
    let example = root()
        .join("examples")
        .join("shapes.json")
        .to_string_lossy()
        .into_owned();
    let (code, out, _err) = run(&["shapes", &example]);
    assert_eq!(code, 0);
    assert!(out.starts_with("Shapes\n"));
    let golden = std::fs::read_to_string(root().join("examples").join("shapes.txt")).unwrap();
    assert_eq!(out, golden);
}

#[test]
fn shapes_on_a_malformed_file_exits_2_and_names_the_defects() {
    let dir = temp_dir("shapes-malformed");
    let path = write(
        &dir,
        "shapes.json",
        "{\"sets\": [{\"change_set\": {\"files\": []}}]}",
    );
    let (code, out, _err) = run(&["shapes", &path]);
    assert_eq!(code, 2);
    assert_eq!(
        out,
        "Shapes\n\
         Verdict, invalid\n\
         Defects, 1\n\
         Defect, sets[0].label is missing\n"
    );
}

#[test]
fn the_usage_text_names_the_shapes_command() {
    let (code, _out, err) = run(&["shapes"]);
    assert_eq!(code, 2);
    assert!(
        err.contains("Usage, stickler shapes SHAPES_JSON\n"),
        "{err}"
    );
}

/// The choices command pins of CK-31. Each one fails
/// against the tree Round 14 closed on by execution,
/// the base command line answering a choices invocation
/// with the usage text and a nonzero exit and no
/// rendering on its output stream, so the example pin
/// fails on its exit code and output, the malformed
/// pin on its output, and the usage pin on the text it
/// reads.
#[test]
fn choices_on_the_example_exits_0_and_matches_its_golden() {
    let example = root()
        .join("examples")
        .join("choices.json")
        .to_string_lossy()
        .into_owned();
    let (code, out, _err) = run(&["choices", &example]);
    assert_eq!(code, 0);
    assert!(out.starts_with("Choices\n"));
    let golden = std::fs::read_to_string(root().join("examples").join("choices.txt")).unwrap();
    assert_eq!(out, golden);
}

#[test]
fn choices_on_a_malformed_file_exits_2_and_names_the_defects() {
    let dir = temp_dir("choices-malformed");
    let path = write(
        &dir,
        "choices.json",
        "{\"sets\": [{\"change_set\": {\"files\": []}}]}",
    );
    let (code, out, _err) = run(&["choices", &path]);
    assert_eq!(code, 2);
    assert_eq!(
        out,
        "Choices\n\
         Verdict, invalid\n\
         Defects, 1\n\
         Defect, sets[0].label is missing\n"
    );
}

#[test]
fn the_usage_text_names_the_choices_command() {
    let (code, _out, err) = run(&["choices"]);
    assert_eq!(code, 2);
    assert!(
        err.contains("Usage, stickler choices CHOICES_JSON\n"),
        "{err}"
    );
}

/// The categories command pins of CK-33. Each one fails
/// against the tree Round 15 closed on by execution,
/// the base command line answering a categories
/// invocation with the usage text and a nonzero exit
/// and no rendering on its output stream, so the
/// example pin fails on its exit code and output, the
/// malformed pin on its output, and the usage pin on
/// the text it reads.
#[test]
fn categories_on_the_example_exits_0_and_matches_its_golden() {
    let example = root()
        .join("examples")
        .join("categories.json")
        .to_string_lossy()
        .into_owned();
    let (code, out, _err) = run(&["categories", &example]);
    assert_eq!(code, 0);
    assert!(out.starts_with("Categories\n"));
    let golden = std::fs::read_to_string(root().join("examples").join("categories.txt")).unwrap();
    assert_eq!(out, golden);
}

#[test]
fn categories_on_a_malformed_file_exits_2_and_names_the_defects() {
    let dir = temp_dir("categories-malformed");
    let path = write(
        &dir,
        "categories.json",
        "{\"sets\": [{\"change_set\": {\"files\": []}}]}",
    );
    let (code, out, _err) = run(&["categories", &path]);
    assert_eq!(code, 2);
    assert_eq!(
        out,
        "Categories\n\
         Verdict, invalid\n\
         Defects, 1\n\
         Defect, sets[0].label is missing\n"
    );
}

#[test]
fn the_usage_text_names_the_categories_command() {
    let (code, _out, err) = run(&["categories"]);
    assert_eq!(code, 2);
    assert!(
        err.contains("Usage, stickler categories CATEGORIES_JSON\n"),
        "{err}"
    );
}

/// The grounds command pins of CK-35. The example and
/// malformed pins fail against the tree Round 16
/// closed on by execution, the base command line
/// answering a grounds invocation with the usage text
/// and a nonzero exit and no rendering on its output
/// stream, so the example pin fails on its exit code
/// and output and the malformed pin on its output,
/// and the usage pin fails by content, on the text it
/// reads.
#[test]
fn grounds_on_the_example_exits_0_and_matches_its_golden() {
    let example = root()
        .join("examples")
        .join("grounds.json")
        .to_string_lossy()
        .into_owned();
    let (code, out, _err) = run(&["grounds", &example]);
    assert_eq!(code, 0);
    assert!(out.starts_with("Grounds\n"));
    let golden = std::fs::read_to_string(root().join("examples").join("grounds.txt")).unwrap();
    assert_eq!(out, golden);
}

#[test]
fn grounds_on_a_malformed_file_exits_2_and_names_the_defects() {
    let dir = temp_dir("grounds-malformed");
    let path = write(
        &dir,
        "grounds.json",
        "{\"sets\": [{\"change_set\": {\"files\": []}}]}",
    );
    let (code, out, _err) = run(&["grounds", &path]);
    assert_eq!(code, 2);
    assert_eq!(
        out,
        "Grounds\n\
         Verdict, invalid\n\
         Defects, 1\n\
         Defect, sets[0].label is missing\n"
    );
}

#[test]
fn the_usage_text_names_the_grounds_command() {
    let (code, _out, err) = run(&["grounds"]);
    assert_eq!(code, 2);
    assert!(
        err.contains("Usage, stickler grounds GROUNDS_JSON\n"),
        "{err}"
    );
}

/// The judgements command pins of CK-37. The example and
/// malformed pins fail against the tree Round 17
/// closed on by execution, the base command line
/// answering a judgements invocation with the usage text
/// and a nonzero exit and no rendering on its output
/// stream, so the example pin fails on its exit code
/// and output and the malformed pin on its output,
/// and the usage pin fails by content, on the text it
/// reads.
#[test]
fn judgements_on_the_example_exits_0_and_matches_its_golden() {
    let example = root()
        .join("examples")
        .join("judgements.json")
        .to_string_lossy()
        .into_owned();
    let (code, out, _err) = run(&["judgements", &example]);
    assert_eq!(code, 0);
    assert!(out.starts_with("Judgements\n"));
    let golden = std::fs::read_to_string(root().join("examples").join("judgements.txt")).unwrap();
    assert_eq!(out, golden);
}

#[test]
fn judgements_on_a_malformed_file_exits_2_and_names_the_defects() {
    let dir = temp_dir("judgements-malformed");
    let path = write(
        &dir,
        "judgements.json",
        "{\"sets\": [{\"change_set\": {\"files\": []}}]}",
    );
    let (code, out, _err) = run(&["judgements", &path]);
    assert_eq!(code, 2);
    assert_eq!(
        out,
        "Judgements\n\
         Verdict, invalid\n\
         Defects, 1\n\
         Defect, sets[0].label is missing\n"
    );
}

#[test]
fn the_usage_text_names_the_judgements_command() {
    let (code, _out, err) = run(&["judgements"]);
    assert_eq!(code, 2);
    assert!(
        err.contains("Usage, stickler judgements JUDGEMENTS_JSON\n"),
        "{err}"
    );
}

/// The standings command pins of CK-39. The example and
/// malformed pins fail against the tree Round 18
/// closed on by execution, the base command line
/// answering a standings invocation with the usage text
/// and a nonzero exit and no rendering on its output
/// stream, so the example pin fails on its exit code
/// and output and the malformed pin on its output,
/// and the usage pin fails by content, on the text it
/// reads.
#[test]
fn standings_on_the_example_exits_0_and_matches_its_golden() {
    let example = root()
        .join("examples")
        .join("standings.json")
        .to_string_lossy()
        .into_owned();
    let (code, out, _err) = run(&["standings", &example]);
    assert_eq!(code, 0);
    assert!(out.starts_with("Standings\n"));
    let golden = std::fs::read_to_string(root().join("examples").join("standings.txt")).unwrap();
    assert_eq!(out, golden);
}

#[test]
fn standings_on_a_malformed_file_exits_2_and_names_the_defects() {
    let dir = temp_dir("standings-malformed");
    let path = write(
        &dir,
        "standings.json",
        "{\"sets\": [{\"change_set\": {\"files\": []}}]}",
    );
    let (code, out, _err) = run(&["standings", &path]);
    assert_eq!(code, 2);
    assert_eq!(
        out,
        "Standings\n\
         Verdict, invalid\n\
         Defects, 1\n\
         Defect, sets[0].label is missing\n"
    );
}

#[test]
fn the_usage_text_names_the_standings_command() {
    let (code, _out, err) = run(&["standings"]);
    assert_eq!(code, 2);
    assert!(
        err.contains("Usage, stickler standings STANDINGS_JSON\n"),
        "{err}"
    );
}

/// The states command pins of CK-41. The example and
/// malformed pins fail against the tree Round 19
/// closed on by execution, the base command line
/// answering a states invocation with the usage text
/// and a nonzero exit and no rendering on its output
/// stream, so the example pin fails on its exit code
/// and output and the malformed pin on its output,
/// and the usage pin fails by content, on the text it
/// reads.
#[test]
fn states_on_the_example_exits_0_and_matches_its_golden() {
    let example = root()
        .join("examples")
        .join("states.json")
        .to_string_lossy()
        .into_owned();
    let (code, out, _err) = run(&["states", &example]);
    assert_eq!(code, 0);
    assert!(out.starts_with("States\n"));
    let golden = std::fs::read_to_string(root().join("examples").join("states.txt")).unwrap();
    assert_eq!(out, golden);
}

#[test]
fn states_on_a_malformed_file_exits_2_and_names_the_defects() {
    let dir = temp_dir("states-malformed");
    let path = write(
        &dir,
        "states.json",
        "{\"sets\": [{\"change_set\": {\"files\": []}}]}",
    );
    let (code, out, _err) = run(&["states", &path]);
    assert_eq!(code, 2);
    assert_eq!(
        out,
        "States\n\
         Verdict, invalid\n\
         Defects, 1\n\
         Defect, sets[0].label is missing\n"
    );
}

#[test]
fn the_usage_text_names_the_states_command() {
    let (code, _out, err) = run(&["states"]);
    assert_eq!(code, 2);
    assert!(
        err.contains("Usage, stickler states STATES_JSON\n"),
        "{err}"
    );
}

/// The flags command pins of CK-43. The example and
/// malformed pins fail against the tree Round 20
/// closed on by execution, the base command line
/// answering a flags invocation with the usage text
/// and a nonzero exit and no rendering on its output
/// stream, so the example pin fails on its exit code
/// and output and the malformed pin on its output,
/// and the usage pin fails by content, on the text it
/// reads.
#[test]
fn flags_on_the_example_exits_0_and_matches_its_golden() {
    let example = root()
        .join("examples")
        .join("flags.json")
        .to_string_lossy()
        .into_owned();
    let (code, out, _err) = run(&["flags", &example]);
    assert_eq!(code, 0);
    assert!(out.starts_with("Flags\n"));
    let golden = std::fs::read_to_string(root().join("examples").join("flags.txt")).unwrap();
    assert_eq!(out, golden);
}

#[test]
fn flags_on_a_malformed_file_exits_2_and_names_the_defects() {
    let dir = temp_dir("flags-malformed");
    let path = write(
        &dir,
        "flags.json",
        "{\"sets\": [{\"change_set\": {\"files\": []}}]}",
    );
    let (code, out, _err) = run(&["flags", &path]);
    assert_eq!(code, 2);
    assert_eq!(
        out,
        "Flags\n\
         Verdict, invalid\n\
         Defects, 1\n\
         Defect, sets[0].label is missing\n"
    );
}

#[test]
fn the_usage_text_names_the_flags_command() {
    let (code, _out, err) = run(&["flags"]);
    assert_eq!(code, 2);
    assert!(err.contains("Usage, stickler flags FLAGS_JSON\n"), "{err}");
}

/// The models pins of the Round 23 slice. The three
/// pins stand in the form of the flags pins, the
/// example pin failing against the tree Round 22
/// closed on by execution, the base command line
/// answering a models invocation with the usage text
/// and a nonzero exit and no rendering on its output
/// stream, so the example pin fails on its exit code
/// and output and the malformed pin on its output,
/// and the usage pin fails by content, on the text it
/// reads.
#[test]
fn models_on_the_example_exits_0_and_matches_its_golden() {
    let example = root()
        .join("examples")
        .join("models.json")
        .to_string_lossy()
        .into_owned();
    let (code, out, _err) = run(&["models", &example]);
    assert_eq!(code, 0);
    assert!(out.starts_with("Models\n"));
    let golden = std::fs::read_to_string(root().join("examples").join("models.txt")).unwrap();
    assert_eq!(out, golden);
}

#[test]
fn models_on_a_malformed_file_exits_2_and_names_the_defects() {
    let dir = temp_dir("models-malformed");
    let path = write(
        &dir,
        "models.json",
        "{\"sets\": [{\"change_set\": {\"files\": []}}]}",
    );
    let (code, out, _err) = run(&["models", &path]);
    assert_eq!(code, 2);
    assert_eq!(
        out,
        "Models\n\
         Verdict, invalid\n\
         Defects, 1\n\
         Defect, sets[0].label is missing\n"
    );
}

#[test]
fn the_usage_text_names_the_models_command() {
    let (code, _out, err) = run(&["models"]);
    assert_eq!(code, 2);
    assert!(
        err.contains("Usage, stickler models MODELS_JSON\n"),
        "{err}"
    );
}

#[test]
fn the_smelly_example_sends_back_and_the_clean_example_accepts() {
    let smelly = root()
        .join("examples")
        .join("smelly.diff")
        .to_string_lossy()
        .into_owned();
    let (code, out, _err) = run(&["check", &smelly]);
    assert_eq!(code, 1);
    assert!(out.contains("Verdict, sent back\n"));
    let clean = root()
        .join("examples")
        .join("clean.diff")
        .to_string_lossy()
        .into_owned();
    let (code, out, _err) = run(&["check", &clean]);
    assert_eq!(code, 0);
    assert!(out.contains("Verdict, accepted\n"));
}

#[test]
fn review_on_a_clean_set_exits_0() {
    let dir = temp_dir("review-clean");
    let path = write(
        &dir,
        "set.json",
        &change_set(&[set_entry_json("a.py", &["    logger.debug(total)"])]),
    );
    let (code, out, _err) = run(&["review", &path]);
    assert_eq!(code, 0);
    assert!(out.contains("File, a.py\n"));
    assert!(out.contains("Clean\n"));
    assert!(out.contains("Judgements, 0\n"));
}

#[test]
fn review_on_a_set_with_judgements_exits_1() {
    let dir = temp_dir("review-judged");
    let path = write(
        &dir,
        "set.json",
        &change_set(&[set_entry_json("a.py", &["    print(total)"])]),
    );
    let (code, out, _err) = run(&["review", &path]);
    assert_eq!(code, 1);
    assert!(out.contains("Judgement 1, smell\n"));
    assert!(out.contains("Worst, a.py, 1\n"));
}

#[test]
fn review_on_a_non_json_file_is_malformed_with_exit_2() {
    let dir = temp_dir("review-nonjson");
    let path = write(&dir, "set.json", "not json");
    let (code, out, _err) = run(&["review", &path]);
    assert_eq!(code, 2);
    assert!(out.contains("Verdict, invalid\n"));
    assert!(out.contains("Defect, the file does not hold a JSON change set\n"));
}

#[test]
fn review_on_a_set_with_a_loader_defect_exits_2_and_names_it() {
    let dir = temp_dir("review-defect");
    let path = write(
        &dir,
        "set.json",
        &change_set(&["{\"file\": \"a.py\"}".to_string()]),
    );
    let (code, out, _err) = run(&["review", &path]);
    assert_eq!(code, 2);
    assert!(out.contains("Defect, files[0].diff is missing\n"));
}

#[test]
fn review_on_an_oversized_integer_confidence_exits_2_without_a_traceback() {
    let dir = temp_dir("review-huge");
    let huge = "1".to_string() + &"0".repeat(400);
    let mut entry = set_entry_json("a.py", &["data = load_entries()"]);
    entry.pop();
    entry.push_str(&format!(
        ", \"verdicts\": [{{\"line\": 4, \
         \"pattern\": \"near placeholder name\", \
         \"model\": \"jev-1.13.0\", \"choice\": \"stickler\", \
         \"confidence\": {huge}}}]}}"
    ));
    let path = write(&dir, "set.json", &change_set(&[entry]));
    let (code, out, err) = run(&["review", &path]);
    assert_eq!(code, 2);
    assert!(out.contains("Defect, files[0].verdicts[0].confidence must be from 0 to 1\n"));
    assert!(!err.contains("Traceback"));
}

#[test]
fn review_on_a_missing_file_is_malformed_with_exit_2() {
    let dir = temp_dir("review-gone");
    let missing = dir.join("gone.json").to_string_lossy().into_owned();
    let (code, out, _err) = run(&["review", &missing]);
    assert_eq!(code, 2);
    assert!(out.contains("Defect, the change set file could not be read\n"));
}

#[test]
fn review_on_a_non_utf8_file_is_malformed_with_exit_2() {
    let dir = temp_dir("review-nonutf8");
    let data = b"{\"files\": [{\"file\": \"bad \xff\xfe\", \"diff\": \"\"}]}";
    let path = write_bytes(&dir, "set.json", data);
    let (code, out, _err) = run(&["review", &path]);
    assert_eq!(code, 2);
    assert!(out.contains("Defect, the change set file could not be read\n"));
}

#[test]
fn review_on_a_deeply_nested_file_is_malformed_with_exit_2() {
    let dir = temp_dir("review-deep");
    let data = "[".repeat(100_000) + &"]".repeat(100_000);
    let path = write_bytes(&dir, "set.json", data.as_bytes());
    let (code, out, _err) = run(&["review", &path]);
    assert_eq!(code, 2);
    assert!(out.contains("Defect, the file's JSON nesting is too deep to read\n"));
}
#[test]
fn every_covered_command_names_the_depth_refusal() {
    let dir = temp_dir("depth-family");
    let deep = write(&dir, "deep.json", &"[".repeat(10050));
    let commands = [
        "review",
        "census",
        "rejudged",
        "contested",
        "pattern",
        "files",
        "borderline",
        "outcomes",
        "verdicts",
        "shapes",
        "choices",
        "categories",
        "grounds",
        "judgements",
        "standings",
        "states",
        "flags",
        "models",
    ];
    for command in commands {
        let (code, out, _err) = run(&[command, &deep]);
        assert_eq!(code, 2, "{command} over a depth refusal\n{out}");
        assert!(
            out.contains("Defect, the file's JSON nesting is too deep to read\n"),
            "{command} names the depth refusal\n{out}"
        );
        assert!(
            !out.contains("the file does not hold a JSON"),
            "{command} names no generic defect over a depth refusal\n{out}"
        );
    }
    let (code, out, _err) = run(&["census", &deep]);
    assert_eq!(code, 2);
    assert_eq!(
        out,
        "Census\nVerdict, invalid\nDefects, 1\nDefect, the file's JSON nesting is too deep to read\n"
    );
}

#[test]
fn review_usage_errors_exit_2() {
    assert_eq!(run(&["review"]).0, 2);
    assert_eq!(run(&["review", "a", "b"]).0, 2);
}

#[test]
fn review_on_a_surrogate_file_name_is_malformed_with_exit_2() {
    let dir = temp_dir("review-surrogate-name");
    // The file holds the escape, as json.dumps writes it.
    let path = write(
        &dir,
        "set.json",
        "{\"files\": [{\"file\": \"\\ud800x.py\", \"diff\": \"\"}]}",
    );
    let (code, out, err) = run(&["review", &path]);
    assert_eq!(code, 2);
    assert!(out.contains("Defect, files[0].file holds an unpaired surrogate\n"));
    assert!(!err.contains("Traceback"));
}

#[test]
fn review_on_a_surrogate_in_diff_text_is_malformed_with_exit_2() {
    let dir = temp_dir("review-surrogate-diff");
    let path = write(
        &dir,
        "set.json",
        "{\"files\": [{\"file\": \"a.py\", \
         \"diff\": \"+print('\\ud800')\"}]}",
    );
    let (code, out, err) = run(&["review", &path]);
    assert_eq!(code, 2);
    assert!(out.contains("Defect, files[0].diff holds an unpaired surrogate\n"));
    assert!(!err.contains("Traceback"));
}

#[test]
fn render_on_a_surrogate_diff_label_is_invalid_with_exit_2() {
    let dir = temp_dir("render-surrogate-label");
    let path = write(
        &dir,
        "review.json",
        "{\"diff_label\": \"\\ud800x\", \"objections\": []}",
    );
    let (code, out, err) = run(&["render", &path]);
    assert_eq!(code, 2);
    assert!(out.starts_with("Review of unnamed review\n"));
    assert!(out.contains("Defect, diff_label holds an unpaired surrogate\n"));
    assert!(!err.contains("Traceback"));
}

#[test]
fn render_on_a_surrogate_objection_field_is_invalid_with_exit_2() {
    let dir = temp_dir("render-surrogate-field");
    let path = write(
        &dir,
        "review.json",
        "{\"diff_label\": \"rough\", \"objections\": [{\
         \"flaw\": \"bad \\ud800 text\", \
         \"standard\": \"A name says what its value holds\", \
         \"rewrite\": \"orders = load_orders()\", \
         \"category\": \"naming\"}]}",
    );
    let (code, out, err) = run(&["render", &path]);
    assert_eq!(code, 2);
    assert!(out.contains("Defect, objections[0].flaw holds an unpaired surrogate\n"));
    assert!(!err.contains("Traceback"));
}

const BROAD_HANDLER_DIFF: &str =
    "--- a/x.py\n+++ b/x.py\n@@ -1,1 +1,1 @@\n+    except BaseException:\n";

#[test]
fn review_on_a_line_break_file_name_is_malformed_with_exit_2() {
    let dir = temp_dir("review-linebreak-name");
    let entry = format!(
        "{{\"file\": \"{}\", \"diff\": \"{}\", \"verdicts\": [\
         {{\"line\": 4, \"pattern\": \"broad handler\", \
         \"model\": \"jev-1.13.0\", \"choice\": \"stickler\", \
         \"confidence\": 0.78}}]}}",
        jstr("evil\nForged, 99"),
        jstr(BROAD_HANDLER_DIFF)
    );
    let path = write(&dir, "set.json", &change_set(&[entry]));
    let (code, out, err) = run(&["review", &path]);
    assert_eq!(code, 2);
    assert!(out.contains("Defect, files[0].file holds a line break\n"));
    assert!(!out.contains("Forged"));
    assert!(!err.contains("Traceback"));
}

#[test]
fn render_on_a_line_break_diff_label_is_invalid_with_exit_2() {
    let dir = temp_dir("render-linebreak-label");
    let path = write(
        &dir,
        "review.json",
        "{\"diff_label\": \"evil\\nForged, 99\", \"objections\": []}",
    );
    let (code, out, err) = run(&["render", &path]);
    assert_eq!(code, 2);
    assert!(out.starts_with("Review of unnamed review\n"));
    assert!(out.contains("Defect, diff_label holds a line break\n"));
    assert!(!out.contains("Forged"));
    assert!(!err.contains("Traceback"));
}

const BORDERLINE_DIFF: &str = "--- a/x.py\n+++ b/x.py\n@@ -1,1 +1,1 @@\n+data = load_entries()\n";

fn verdict_set_json(verdicts: &[String]) -> String {
    format!(
        "{{\"files\": [{{\"file\": \"x.py\", \"diff\": \"{}\", \
         \"verdicts\": [{}]}}]}}",
        jstr(BORDERLINE_DIFF),
        verdicts.join(", ")
    )
}

fn one_verdict_json(choice: &str, confidence: &str) -> String {
    format!(
        "{{\"line\": 4, \"pattern\": \"near placeholder name\", \
         \"model\": \"jev-1.13.0\", \"choice\": \"{choice}\", \
         \"confidence\": {confidence}}}"
    )
}

#[test]
fn review_with_a_stickler_verdict_exits_1() {
    let dir = temp_dir("review-stickler-verdict");
    let path = write(
        &dir,
        "set.json",
        &verdict_set_json(&[one_verdict_json("stickler", "0.78")]),
    );
    let (code, out, _err) = run(&["review", &path]);
    assert_eq!(code, 1);
    assert!(out.contains("Judgements, 0"));
    assert!(out.contains("Borderline 1, near placeholder name"));
    assert!(out.contains("Line, data = load_entries()"));
    assert!(out.contains("Shape reading, drawn name entries"));
    assert!(out.contains("Verdict, jev-1.13.0, stickler"));
    assert!(out.contains("Reason, jev-1.13.0 chose stickler with confidence 0.78"));
    assert!(out.contains("Borderline, 1"));
    assert!(out.contains("Verdict lines, stickler 1, clean 0"));
    assert!(out.contains("Unjudged, 0"));
}

#[test]
fn review_with_only_clean_verdicts_exits_0() {
    let dir = temp_dir("review-clean-verdict");
    let path = write(
        &dir,
        "set.json",
        &verdict_set_json(&[one_verdict_json("clean", "0.78")]),
    );
    let (code, out, _err) = run(&["review", &path]);
    assert_eq!(code, 0);
    assert!(out.contains("Verdict lines, stickler 0, clean 1"));
}

#[test]
fn review_with_only_an_abstention_exits_0_unjudged() {
    let dir = temp_dir("review-abstention");
    let path = write(
        &dir,
        "set.json",
        &verdict_set_json(&[one_verdict_json("stickler", "0.2")]),
    );
    let (code, out, _err) = run(&["review", &path]);
    assert_eq!(code, 0);
    assert!(out.contains("Verdict, jev-1.13.0, abstained"));
    assert!(out.contains("and abstained"));
    assert!(out.contains("\nUnjudged\n"));
    assert!(out.contains("Unjudged, 1"));
}

#[test]
fn review_with_a_malformed_verdict_exits_2() {
    let dir = temp_dir("review-malformed-verdict");
    let path = write(
        &dir,
        "set.json",
        &verdict_set_json(&[one_verdict_json("maybe", "0.78")]),
    );
    let (code, out, _err) = run(&["review", &path]);
    assert_eq!(code, 2);
    assert!(out.contains("files[0].verdicts[0].choice must be one of stickler, clean"));
}

#[test]
fn review_of_a_flagged_file_draws_no_clean_line() {
    let dir = temp_dir("review-flagged-clean");
    let path = write(&dir, "set.json", &verdict_set_json(&[]));
    let (code, out, _err) = run(&["review", &path]);
    assert_eq!(code, 0);
    assert!(out.contains("File, x.py\n\nBorderline 1, near placeholder name"));
    assert!(out.contains("Unjudged, 1"));
}

// The pins below stand for the argument byte repair. The
// interpreter decodes its arguments under the surrogateescape
// handler, so a file name carrying a raw byte runs under every
// command, and the port carries the arguments as code units to
// stand the same. The expected texts are the byte strings the
// Python command line itself prints on this machine.

// Cross-platform portability scoping: OsStringExt and UnixStream exist on
// Unix targets, and APFS on macOS rejects creating filenames containing raw
// byte 0xFF with EILSEQ (os error 92). Linux runs all raw-byte disk pins
// unchanged while macOS and Windows run every portable pin.
#[cfg(unix)]
use std::os::unix::ffi::OsStringExt;

use stickler::cli::{cli_main_units, ByteOutcome};
use stickler::json::JString;

/// The full path of a file standing under a raw byte name, as
/// bytes.
fn raw_path(dir: &Path, name: &[u8]) -> Vec<u8> {
    let mut bytes = dir.as_os_str().as_encoded_bytes().to_vec();
    bytes.push(b'/');
    bytes.extend_from_slice(name);
    bytes
}

#[cfg(target_os = "linux")]
fn write_raw(dir: &Path, name: &[u8], text: &str) -> Vec<u8> {
    let bytes = raw_path(dir, name);
    let path = std::ffi::OsString::from_vec(bytes.clone());
    std::fs::write(path, text).unwrap();
    bytes
}

fn run_units(args: &[&[u8]]) -> ByteOutcome {
    let owned: Vec<JString> = args
        .iter()
        .map(|arg| JString::from_surrogateescape(arg))
        .collect();
    cli_main_units(&owned)
}

// Adjusted with the Round 20 slice, as the named mechanical
// consequence of CK-41 adding the states command to the
// command line. The usage text gains the states line,
// so the pinned bytes gain it too, and the three assertions
// standing on this constant hold the new text. The constant
// was adjusted before with the Round 19 slice, when CK-39
// added the standings command, with the Round 18 slice, when CK-37
// added the judgements command, with the Round 17 slice, when CK-35
// added the grounds command, with the Round 16 slice, when CK-33
// added the categories command, with the Round 15 slice, when CK-31
// added the choices command, with the Round 14 slice, when CK-29
// added the shapes command, with the Round 13 slice, when CK-27
// added the verdicts command, with the Round 11 slice, when CK-24
// added the borderline command, with the Round 10 slice, when CK-22
// added the files command, with the Round 9 slice, when CK-20
// added the pattern command, with the Round 8 slice, when
// CK-18 added the contested command, with the Round 7
// slice, when CK-16 added the split command, with the
// Round 6 slice, when CK-14 added the rejudged command,
// and with the Round 5 slice, when CK-12 added the census
// command in the same way.
#[cfg(unix)]
const USAGE_BYTES: &[u8] = b"Usage, stickler check DIFF_FILE\n\
    Usage, stickler render REVIEW_JSON\n\
    Usage, stickler review SET_JSON\n\
    Usage, stickler census CENSUS_JSON\n\
    Usage, stickler rejudged REJUDGED_JSON\n\
    Usage, stickler split SPLIT_JSON\n\
    Usage, stickler contested CONTESTED_JSON\n\
    Usage, stickler pattern PATTERN_JSON\n\
    Usage, stickler files FILES_JSON\n\
    Usage, stickler borderline BORDERLINE_JSON\n\
    Usage, stickler outcomes OUTCOMES_JSON\n\
    Usage, stickler verdicts VERDICTS_JSON\n\
    Usage, stickler shapes SHAPES_JSON\n\
    Usage, stickler choices CHOICES_JSON\n\
    Usage, stickler categories CATEGORIES_JSON\n\
    Usage, stickler grounds GROUNDS_JSON\n\
    Usage, stickler judgements JUDGEMENTS_JSON\n\
    Usage, stickler standings STANDINGS_JSON\n\
    Usage, stickler states STATES_JSON\n\
    Usage, stickler flags FLAGS_JSON\n\
    Usage, stickler models MODELS_JSON\n";

#[cfg(target_os = "linux")]
#[test]
fn check_names_a_readable_raw_byte_diff_by_its_surrogate_defect() {
    let dir = temp_dir("raw-byte-readable");
    let path = write_raw(&dir, b"bad\xffname.diff", "@@ -0,0 +1 @@\n+print('x')\n");
    let result = run_units(&[b"check", &path]);
    assert_eq!(result.code, 2);
    assert_eq!(
        result.stdout,
        b"Review of unnamed review\nVerdict, invalid\nDefects, 1\n\
          Defect, diff_label holds an unpaired surrogate\n"
            .to_vec()
    );
    assert!(result.stderr.is_empty());
}

#[test]
fn check_names_a_missing_raw_byte_diff_by_the_raw_byte() {
    let dir = temp_dir("raw-byte-missing");
    let path = raw_path(&dir, b"no\xffpe.diff");
    let result = run_units(&[b"check", &path]);
    assert_eq!(result.code, 2);
    assert_eq!(
        result.stdout,
        b"Review of no\xffpe.diff\nVerdict, invalid\nDefects, 1\n\
          Defect, the diff file could not be read\n"
            .to_vec()
    );
}

#[test]
fn render_names_an_unreadable_raw_byte_review_by_the_constant_label() {
    let dir = temp_dir("raw-byte-render");
    let path = raw_path(&dir, b"no\xffpe.diff");
    let result = run_units(&[b"render", &path]);
    assert_eq!(result.code, 2);
    assert_eq!(
        result.stdout,
        b"Review of unnamed review\nVerdict, invalid\nDefects, 1\n\
          Defect, the review file could not be read\n"
            .to_vec()
    );
}

#[cfg(target_os = "linux")]
#[test]
fn review_renders_a_valid_set_under_a_raw_byte_name() {
    let dir = temp_dir("raw-byte-review");
    let path = write_raw(&dir, b"set\xffname.json", "{\"files\": []}");
    let result = run_units(&[b"review", &path]);
    assert_eq!(result.code, 0);
    assert_eq!(
        result.stdout,
        b"Change set review\nFiles, 0\n\nSummary\nJudgements, 0\n".to_vec()
    );
}

#[cfg(target_os = "linux")]
#[test]
fn a_command_word_with_a_raw_byte_draws_the_usage() {
    let dir = temp_dir("raw-byte-word");
    let path = write_raw(&dir, b"bad\xffname.diff", SMELLY);
    let result = run_units(&[b"ch\xffeck", &path]);
    assert_eq!(result.code, 2);
    assert!(result.stdout.is_empty());
    assert_eq!(result.stderr, USAGE_BYTES.to_vec());
}

#[cfg(target_os = "linux")]
#[test]
fn an_extra_argument_with_a_raw_byte_draws_the_usage() {
    let dir = temp_dir("raw-byte-extra");
    let path = write_raw(&dir, b"bad\xffname.diff", SMELLY);
    let result = run_units(&[b"check", &path, b"ex\xfftra"]);
    assert_eq!(result.code, 2);
    assert!(result.stdout.is_empty());
    assert_eq!(result.stderr, USAGE_BYTES.to_vec());
}

#[test]
fn check_names_a_missing_dotdot_path_by_the_dotdot() {
    for path in ["..", "a/..", "a/../", "../", "a/b/../..", "a//..//"] {
        let (code, out, _err) = run(&["check", path]);
        assert_eq!(code, 2, "path {path}");
        assert!(
            out.starts_with("Review of ..\n"),
            "path {path} gave {out:?}"
        );
        assert!(out.contains("Defect, the diff file could not be read"));
    }
}

#[test]
fn check_names_a_missing_dot_path_as_pathlib_names_it() {
    for (path, first) in [
        (".", "Review of \n"),
        ("./", "Review of \n"),
        ("a/.", "Review of a\n"),
        ("a/b/.", "Review of b\n"),
    ] {
        let (code, out, _err) = run(&["check", path]);
        assert_eq!(code, 2, "path {path}");
        assert!(out.starts_with(first), "path {path} gave {out:?}");
    }
}

/// Spawn the built binary with raw byte arguments and return
/// its exit code and its two output streams as bytes.
#[cfg(unix)]
fn run_binary(args: &[&[u8]]) -> (i32, Vec<u8>, Vec<u8>) {
    let owned: Vec<std::ffi::OsString> = args
        .iter()
        .map(|arg| std::ffi::OsString::from_vec(arg.to_vec()))
        .collect();
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_stickler"))
        .args(&owned)
        .output()
        .unwrap();
    (output.status.code().unwrap(), output.stdout, output.stderr)
}

#[cfg(not(unix))]
fn run_binary(args: &[&[u8]]) -> (i32, Vec<u8>, Vec<u8>) {
    let owned: Vec<String> = args
        .iter()
        .map(|arg| std::str::from_utf8(arg).unwrap().to_string())
        .collect();
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_stickler"))
        .args(&owned)
        .output()
        .unwrap();
    (output.status.code().unwrap(), output.stdout, output.stderr)
}

#[cfg(target_os = "linux")]
#[test]
fn the_binary_runs_a_readable_raw_byte_diff() {
    let dir = temp_dir("binary-raw-byte");
    let path = write_raw(&dir, b"bad\xffname.diff", "@@ -0,0 +1 @@\n+print('x')\n");
    let (code, out, err) = run_binary(&[b"check", &path]);
    assert_eq!(code, 2);
    assert_eq!(
        out,
        b"Review of unnamed review\nVerdict, invalid\nDefects, 1\n\
          Defect, diff_label holds an unpaired surrogate\n"
            .to_vec()
    );
    assert!(err.is_empty());
}

#[cfg(unix)]
#[test]
fn the_binary_draws_the_usage_for_a_raw_byte_command_word() {
    let (code, out, err) = run_binary(&[b"ch\xffeck", b"whatever.diff"]);
    assert_eq!(code, 2);
    assert!(out.is_empty());
    assert_eq!(err, USAGE_BYTES.to_vec());
}

/// Spawn the built binary with the named stream standing on a
/// socket whose peer is dropped before the spawn, so the
/// stream stands closed from the binary's first moment, as a
/// closed pipe stands for the Python probes, and return the
/// exit code.
#[cfg(unix)]
fn run_binary_with_closed_stream(args: &[&str], closed: &str) -> i32 {
    use std::os::unix::io::{FromRawFd, IntoRawFd};
    let (peer, stream_end) = std::os::unix::net::UnixStream::pair().unwrap();
    let file = unsafe { std::fs::File::from_raw_fd(stream_end.into_raw_fd()) };
    drop(peer);
    let mut command = std::process::Command::new(env!("CARGO_BIN_EXE_stickler"));
    command.args(args);
    if closed == "stdout" {
        command
            .stdout(std::process::Stdio::from(file))
            .stderr(std::process::Stdio::null());
    } else {
        command
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::from(file));
    }
    let mut child = command.spawn().unwrap();
    child.wait().unwrap().code().unwrap()
}

/// The nesting boundary on the object shape, both sides,
/// driven through the built binary, whose main thread carries
/// the disposal of the deep tree as the console process
/// carries it. The figures are the console script
/// measurements, 9997 open containers accepted and the 9998th
/// refused, on the render and review surfaces alike.
#[test]
fn the_binary_holds_the_nesting_boundary_on_the_object_shape() {
    let dir = temp_dir("binary-depth");
    let deepest = "{\"a\": ".repeat(9997) + "1" + &"}".repeat(9997);
    let deep_path = write(&dir, "deep.json", &deepest);
    let too_deep = "{\"a\": ".repeat(9998) + "1" + &"}".repeat(9998);
    let too_path = write(&dir, "too-deep.json", &too_deep);
    let deep = deep_path.as_bytes();
    let too = too_path.as_bytes();

    let (code, out, _err) = run_binary(&[b"render", deep]);
    assert_eq!(code, 2);
    assert_eq!(
        out,
        b"Review of unnamed review\nVerdict, invalid\nDefects, 2\n\
          Defect, diff_label is missing\nDefect, objections is missing\n"
            .to_vec()
    );

    let (code, out, _err) = run_binary(&[b"review", deep]);
    assert_eq!(code, 2);
    assert_eq!(
        out,
        b"Change set review\nVerdict, invalid\nDefects, 1\n\
          Defect, files is missing\n"
            .to_vec()
    );

    let (code, out, err) = run_binary(&[b"render", too]);
    assert_eq!(code, 1);
    assert!(out.is_empty());
    assert_eq!(
        err,
        b"maximum recursion depth exceeded while reading \
          the review file\n"
            .to_vec()
    );

    let (code, out, _err) = run_binary(&[b"review", too]);
    assert_eq!(code, 2);
    assert_eq!(
        out,
        b"Change set review\nVerdict, invalid\nDefects, 1\n\
          Defect, the file's JSON nesting is too deep to read\n"
            .to_vec()
    );
}

#[cfg(unix)]
#[test]
fn a_closed_stdout_pipe_exits_120() {
    let dir = temp_dir("closed-stdout");
    let path = write(&dir, "clean.diff", CLEAN);
    let code = run_binary_with_closed_stream(&["check", &path], "stdout");
    assert_eq!(code, 120);
}

#[cfg(unix)]
#[test]
fn a_closed_stderr_pipe_on_the_usage_path_exits_120() {
    let code = run_binary_with_closed_stream(&[], "stderr");
    assert_eq!(code, 120);
}

#[cfg(unix)]
#[test]
fn a_closed_stderr_pipe_with_nothing_to_write_keeps_the_code() {
    let dir = temp_dir("closed-stderr-idle");
    let path = write(&dir, "clean.diff", CLEAN);
    let code = run_binary_with_closed_stream(&["check", &path], "stderr");
    assert_eq!(code, 0);
}

/// The set entries of a collection file's text, each
/// entry's JSON text standing whole, read by a balanced
/// scan that steps over string contents, so a brace
/// standing inside a diff's text opens and closes
/// nothing.
fn set_entries(text: &str) -> Vec<String> {
    let bytes = text.as_bytes();
    let mut entries = Vec::new();
    let mut i = text.find("\"sets\"").unwrap();
    while bytes[i] != b'[' {
        i += 1;
    }
    i += 1;
    loop {
        while i < bytes.len() && matches!(bytes[i], b' ' | b'\n' | b'\r' | b'\t' | b',') {
            i += 1;
        }
        if i >= bytes.len() || bytes[i] == b']' {
            break;
        }
        assert_eq!(bytes[i], b'{');
        let start = i;
        let mut depth = 0usize;
        let mut in_string = false;
        let mut escaped = false;
        while i < bytes.len() {
            let byte = bytes[i];
            if in_string {
                if escaped {
                    escaped = false;
                } else if byte == b'\\' {
                    escaped = true;
                } else if byte == b'"' {
                    in_string = false;
                }
            } else if byte == b'"' {
                in_string = true;
            } else if byte == b'{' {
                depth += 1;
            } else if byte == b'}' {
                depth -= 1;
                if depth == 0 {
                    i += 1;
                    break;
                }
            }
            i += 1;
        }
        entries.push(text[start..i].to_string());
    }
    entries
}

/// One set entry of a collection's entries, named by
/// its label.
fn entry_named<'a>(entries: &'a [String], label: &str) -> &'a str {
    let needle = format!("\"label\": \"{label}\"");
    entries
        .iter()
        .find(|entry| entry.contains(&needle))
        .unwrap()
        .as_str()
}

/// A collection file's text holding the named entries
/// in the order they stand.
fn collection_text(entries: &[&str]) -> String {
    format!("{{\"sets\": [{}]}}", entries.join(", "))
}

/// The two repeated entry fixtures of CK-47 and the
/// rejudged pair fixture, written into the caller's
/// temp dir from the standing census collection's own
/// entries. The pilot fixture carries the pilot set
/// entry at two standings beside the round 2 set and
/// the constructed round 4 example, the constructed
/// fixture carries the constructed entry at two
/// standings in the same company, and the pair fixture
/// carries the pilot entry as both entries of a
/// rejudged file.
fn repeated_fixtures(dir: &Path) -> (String, String, String) {
    let text = std::fs::read_to_string(root().join("examples/census.json")).unwrap();
    let entries = set_entries(&text);
    let round2 = entry_named(&entries, "round 2 set");
    let pilot = entry_named(&entries, "pilot set");
    let constructed = entry_named(&entries, "constructed round 4 example");
    let pilot_twice = write(
        dir,
        "pilot_twice.json",
        &collection_text(&[round2, pilot, pilot, constructed]),
    );
    let constructed_twice = write(
        dir,
        "constructed_twice.json",
        &collection_text(&[round2, pilot, constructed, constructed]),
    );
    let pair = write(dir, "pair.json", &collection_text(&[pilot, pilot]));
    (pilot_twice, constructed_twice, pair)
}

/// The closing block of a rendering, the lines after
/// its last blank line.
fn closing_block(out: &str) -> &str {
    out.trim_end_matches('\n').rsplit("\n\n").next().unwrap()
}

/// The part of a section's slice of a printed
/// reading standing before the reading's closing
/// counts, under the split the closing seat line
/// reads, carrying the section's head, its
/// judgement lines or its no judgements line, and
/// its closing, and not carrying the reading's own
/// closing counts, which stand below the split.
fn closing_prefix(section: &str) -> &str {
    section.split("\nSets read, ").next().unwrap_or(section)
}

/// The line standing at the closing seat of a
/// section's slice of a printed reading, the last
/// line of the slice where a further section
/// follows, and, where the section stands last in
/// its reading and the slice runs to the end of
/// the output, the line standing directly before
/// the reading's closing counts.
fn closing_seat_line(section: &str) -> &str {
    closing_prefix(section).lines().last().unwrap_or("")
}

/// The family pin of CK-47. Two collections, each
/// carrying one set entry of the standing census
/// collection at two standings, stand driven over the
/// sixteen collection commands, and at each command
/// the closing figures stand asserted in the reading's
/// own closing forms, the figures a validated
/// transcription of this posture states, executed
/// whole against the standing binary before the pin
/// was written. A build that counts a repeated entry
/// once, that gathers a reading's counts through the
/// fields its lines print, that counts a file at each
/// standing naming it, or whose loader skips a
/// repeated entry's second standing, fails here at the
/// seat it touches, and the grain stands
/// witnessed at the verdicts seat and at the
/// seats of the five readings of its form,
/// whose section closings over both of the
/// pin's fixtures stand asserted beside their
/// closing counts under CK-61, and at the
/// states seat, whose closings at both of its
/// grains over both of the pin's fixtures stand
/// asserted beside their closing counts under
/// CK-62, and at the flags and outcomes seats,
/// whose section closings over both of the
/// pin's fixtures stand asserted beside their
/// closing counts under CK-63, and at the
/// pattern, files and contested seats, whose
/// section closings over both of the pin's
/// fixtures stand asserted beside their closing
/// counts under CK-64, and at the borderline
/// seat, whose section head counts over both of
/// the pin's fixtures stand asserted beside
/// their closing counts under CK-65, and at the
/// census seat, whose set blocks over both of
/// the pin's fixtures stand asserted whole in
/// their own slices beside the total lines the
/// pin already asserts under CK-66. The
/// outcomes closing stands asserted whole in
/// the same form, its three judged lines
/// standing in the block over both fixtures,
/// where an earlier form of this pin asserted
/// that seat by its first two lines alone, so a
/// build that gathers the outcomes reading's
/// groups through a deduplication of its own
/// fails at that seat as the shared forms fail
/// at theirs.
#[test]
fn every_collection_command_counts_a_repeated_entry_at_each_standing() {
    let dir = temp_dir("repeated-entry");
    let (pilot_path, constructed_path, _pair) = repeated_fixtures(&dir);
    let seven_pilot = "Sets read, 4\nFlags read, 30\nFlags with verdicts, 29\n\
        Verdicts read, 54\nChose stickler, 44\nChose clean, 5\nAbstained, 5";
    let seven_constructed = "Sets read, 4\nFlags read, 24\nFlags with verdicts, 22\n\
        Verdicts read, 42\nChose stickler, 28\nChose clean, 10\nAbstained, 4";
    for command in ["verdicts", "models", "judgements", "grounds", "choices"] {
        let (code, out, _err) = run(&[command, &pilot_path]);
        assert_eq!(code, 0, "{command} over the pilot fixture\n{out}");
        assert_eq!(
            closing_block(&out),
            seven_pilot,
            "{command} closing over the pilot fixture\n{out}"
        );
        let (code, out, _err) = run(&[command, &constructed_path]);
        assert_eq!(code, 0, "{command} over the constructed fixture\n{out}");
        assert_eq!(
            closing_block(&out),
            seven_constructed,
            "{command} closing over the constructed fixture\n{out}"
        );
    }
    let per_file_pilot = "Sets read, 4\nFiles read, 5\nFlags read, 30\n\
        Flags with verdicts, 29\nVerdicts read, 54\nChose stickler, 44\n\
        Chose clean, 5\nAbstained, 5";
    let per_file_constructed = "Sets read, 4\nFiles read, 5\nFlags read, 24\n\
        Flags with verdicts, 22\nVerdicts read, 42\nChose stickler, 28\n\
        Chose clean, 10\nAbstained, 4";
    for command in ["standings", "states"] {
        let (code, out, _err) = run(&[command, &pilot_path]);
        assert_eq!(code, 0, "{command} over the pilot fixture\n{out}");
        assert_eq!(
            closing_block(&out),
            per_file_pilot,
            "{command} closing over the pilot fixture\n{out}"
        );
        let (code, out, _err) = run(&[command, &constructed_path]);
        assert_eq!(code, 0, "{command} over the constructed fixture\n{out}");
        assert_eq!(
            closing_block(&out),
            per_file_constructed,
            "{command} closing over the constructed fixture\n{out}"
        );
    }
    let seats: [(&str, &str, &str); 7] = [
        (
            "flags",
            "Sets read, 4\nFiles read, 5\nFlags read, 30\nContested flags, 2",
            "Sets read, 4\nFiles read, 5\nFlags read, 24\nContested flags, 4",
        ),
        (
            "files",
            "Sets read, 4\nFiles read, 5\nFlags read, 30\nContested flags, 2",
            "Sets read, 4\nFiles read, 5\nFlags read, 24\nContested flags, 4",
        ),
        (
            "pattern",
            "Sets read, 4\nFlags read, 30\nContested flags, 2",
            "Sets read, 4\nFlags read, 24\nContested flags, 4",
        ),
        (
            "contested",
            "Sets read, 4\nFlags read, 30\nContested flags, 2\nSets with contested flags, 1",
            "Sets read, 4\nFlags read, 24\nContested flags, 4\nSets with contested flags, 2",
        ),
        (
            "borderline",
            "Sets standing, 3\nBorderline flags, 30\nSets read, 4",
            "Sets standing, 3\nBorderline flags, 24\nSets read, 4",
        ),
        (
            "shapes",
            "Sets read, 4\nJudgements read, 5",
            "Sets read, 4\nJudgements read, 5",
        ),
        (
            "categories",
            "Sets read, 4\nJudgements read, 5",
            "Sets read, 4\nJudgements read, 5",
        ),
    ];
    for (command, pilot_block, constructed_block) in seats {
        let (code, out, _err) = run(&[command, &pilot_path]);
        assert_eq!(code, 0, "{command} over the pilot fixture\n{out}");
        assert_eq!(
            closing_block(&out),
            pilot_block,
            "{command} closing over the pilot fixture\n{out}"
        );
        let (code, out, _err) = run(&[command, &constructed_path]);
        assert_eq!(code, 0, "{command} over the constructed fixture\n{out}");
        assert_eq!(
            closing_block(&out),
            constructed_block,
            "{command} closing over the constructed fixture\n{out}"
        );
    }
    let (code, out, _err) = run(&["outcomes", &pilot_path]);
    assert_eq!(code, 0, "outcomes over the pilot fixture\n{out}");
    assert_eq!(
        closing_block(&out),
        "Sets read, 4\nFlags read, 30\nJudged stickler, 25\nJudged clean, 2\nUnjudged, 3",
        "outcomes closing over the pilot fixture\n{out}"
    );
    let (code, out, _err) = run(&["outcomes", &constructed_path]);
    assert_eq!(code, 0, "outcomes over the constructed fixture\n{out}");
    assert_eq!(
        closing_block(&out),
        "Sets read, 4\nFlags read, 24\nJudged stickler, 17\nJudged clean, 4\nUnjudged, 3",
        "outcomes closing over the constructed fixture\n{out}"
    );
    let (code, out, _err) = run(&["census", &pilot_path]);
    assert_eq!(code, 0, "census over the pilot fixture\n{out}");
    let total = closing_block(&out);
    for line in ["Sets, 4", "Files, 11", "Borderline, 30", "Contested, 2"] {
        assert!(
            total.lines().any(|standing| standing == line),
            "census total over the pilot fixture holds {line}\n{out}"
        );
    }
    let (code, out, _err) = run(&["census", &constructed_path]);
    assert_eq!(code, 0, "census over the constructed fixture\n{out}");
    let total = closing_block(&out);
    for line in ["Sets, 4", "Files, 10", "Borderline, 24", "Contested, 4"] {
        assert!(
            total.lines().any(|standing| standing == line),
            "census total over the constructed fixture holds {line}\n{out}"
        );
    }
    let (code, out, _err) = run(&["verdicts", &pilot_path]);
    assert_eq!(code, 0, "verdicts over the pilot fixture\n{out}");
    let verdicts_sections: [(&str, usize); 4] = [
        ("round 2 set", 0),
        ("pilot set", 22),
        ("pilot set", 22),
        ("constructed entry", 10),
    ];
    let parts: Vec<&str> = out.split("\n\n").collect();
    let sections = &parts[1..parts.len() - 1];
    assert_eq!(
        sections.len(),
        verdicts_sections.len(),
        "the verdicts output stands in its section blocks\n{out}"
    );
    for (index, (head, total)) in verdicts_sections.iter().enumerate() {
        let section = sections[index];
        let closing = format!("Verdicts read, {total}");
        assert_eq!(
            section.lines().last().unwrap_or(""),
            closing.as_str(),
            "the {head} section's closing stands as the line at the closing seat of its own slice\n{out}"
        );
        assert_eq!(
            section
                .lines()
                .filter(|line| *line == closing.as_str())
                .count(),
            1,
            "the {head} section's closing stands once among the lines standing before the reading's closing counts in its own slice\n{out}"
        );
    }
    let round_2_lines: Vec<&str> = sections[0].lines().collect();
    assert_eq!(
        round_2_lines[round_2_lines.len() - 2],
        "Verdicts, none recorded",
        "the round 2 set's none recorded line stands at the line directly before its closing seat in its slice\n{out}"
    );
    let (code, out, _err) = run(&["choices", &pilot_path]);
    assert_eq!(code, 0, "choices over the pilot fixture\n{out}");
    let choices_sections: [(&str, usize); 3] =
        [("Chose stickler", 44), ("Chose clean", 5), ("Abstained", 5)];
    let parts: Vec<&str> = out.split("\n\n").collect();
    let sections = &parts[1..parts.len() - 1];
    assert_eq!(
        sections.len(),
        choices_sections.len(),
        "the choices output stands in its section blocks\n{out}"
    );
    for (index, (head, total)) in choices_sections.iter().enumerate() {
        let section = sections[index];
        let closing = format!("Verdicts read, {total}");
        assert_eq!(
            section.lines().last().unwrap_or(""),
            closing.as_str(),
            "the {head} section's closing stands as the line at the closing seat of its own slice\n{out}"
        );
        assert_eq!(
            section
                .lines()
                .filter(|line| *line == closing.as_str())
                .count(),
            1,
            "the {head} section's closing stands once among the lines of its own slice\n{out}"
        );
    }
    let (code, out, _err) = run(&["choices", &constructed_path]);
    assert_eq!(code, 0, "choices over the constructed fixture\n{out}");
    let choices_sections: [(&str, usize); 3] = [
        ("Chose stickler", 28),
        ("Chose clean", 10),
        ("Abstained", 4),
    ];
    let parts: Vec<&str> = out.split("\n\n").collect();
    let sections = &parts[1..parts.len() - 1];
    assert_eq!(
        sections.len(),
        choices_sections.len(),
        "the choices output stands in its section blocks\n{out}"
    );
    for (index, (head, total)) in choices_sections.iter().enumerate() {
        let section = sections[index];
        let closing = format!("Verdicts read, {total}");
        assert_eq!(
            section.lines().last().unwrap_or(""),
            closing.as_str(),
            "the {head} section's closing stands as the line at the closing seat of its own slice\n{out}"
        );
        assert_eq!(
            section
                .lines()
                .filter(|line| *line == closing.as_str())
                .count(),
            1,
            "the {head} section's closing stands once among the lines of its own slice\n{out}"
        );
    }
    let (code, out, _err) = run(&["grounds", &pilot_path]);
    assert_eq!(code, 0, "grounds over the pilot fixture\n{out}");
    let grounds_sections: [(&str, usize); 3] = [
        ("near placeholder name", 22),
        ("broad handler", 14),
        ("shared member default", 18),
    ];
    let parts: Vec<&str> = out.split("\n\n").collect();
    let sections = &parts[1..parts.len() - 1];
    assert_eq!(
        sections.len(),
        grounds_sections.len(),
        "the grounds output stands in its section blocks\n{out}"
    );
    for (index, (head, total)) in grounds_sections.iter().enumerate() {
        let section = sections[index];
        let closing = format!("Verdicts read, {total}");
        assert_eq!(
            section.lines().last().unwrap_or(""),
            closing.as_str(),
            "the {head} section's closing stands as the line at the closing seat of its own slice\n{out}"
        );
        assert_eq!(
            section
                .lines()
                .filter(|line| *line == closing.as_str())
                .count(),
            1,
            "the {head} section's closing stands once among the lines of its own slice\n{out}"
        );
    }
    let (code, out, _err) = run(&["grounds", &constructed_path]);
    assert_eq!(code, 0, "grounds over the constructed fixture\n{out}");
    let grounds_sections: [(&str, usize); 3] = [
        ("near placeholder name", 20),
        ("broad handler", 10),
        ("shared member default", 12),
    ];
    let parts: Vec<&str> = out.split("\n\n").collect();
    let sections = &parts[1..parts.len() - 1];
    assert_eq!(
        sections.len(),
        grounds_sections.len(),
        "the grounds output stands in its section blocks\n{out}"
    );
    for (index, (head, total)) in grounds_sections.iter().enumerate() {
        let section = sections[index];
        let closing = format!("Verdicts read, {total}");
        assert_eq!(
            section.lines().last().unwrap_or(""),
            closing.as_str(),
            "the {head} section's closing stands as the line at the closing seat of its own slice\n{out}"
        );
        assert_eq!(
            section
                .lines()
                .filter(|line| *line == closing.as_str())
                .count(),
            1,
            "the {head} section's closing stands once among the lines of its own slice\n{out}"
        );
    }
    let (code, out, _err) = run(&["judgements", &pilot_path]);
    assert_eq!(code, 0, "judgements over the pilot fixture\n{out}");
    let judgements_sections: [(&str, usize); 3] = [
        ("Judged stickler", 48),
        ("Judged clean", 4),
        ("Unjudged", 2),
    ];
    let parts: Vec<&str> = out.split("\n\n").collect();
    let sections = &parts[1..parts.len() - 1];
    assert_eq!(
        sections.len(),
        judgements_sections.len(),
        "the judgements output stands in its section blocks\n{out}"
    );
    for (index, (head, total)) in judgements_sections.iter().enumerate() {
        let section = sections[index];
        let closing = format!("Verdicts read, {total}");
        assert_eq!(
            section.lines().last().unwrap_or(""),
            closing.as_str(),
            "the {head} section's closing stands as the line at the closing seat of its own slice\n{out}"
        );
        assert_eq!(
            section
                .lines()
                .filter(|line| *line == closing.as_str())
                .count(),
            1,
            "the {head} section's closing stands once among the lines of its own slice\n{out}"
        );
    }
    let (code, out, _err) = run(&["judgements", &constructed_path]);
    assert_eq!(code, 0, "judgements over the constructed fixture\n{out}");
    let judgements_sections: [(&str, usize); 3] = [
        ("Judged stickler", 33),
        ("Judged clean", 8),
        ("Unjudged", 1),
    ];
    let parts: Vec<&str> = out.split("\n\n").collect();
    let sections = &parts[1..parts.len() - 1];
    assert_eq!(
        sections.len(),
        judgements_sections.len(),
        "the judgements output stands in its section blocks\n{out}"
    );
    for (index, (head, total)) in judgements_sections.iter().enumerate() {
        let section = sections[index];
        let closing = format!("Verdicts read, {total}");
        assert_eq!(
            section.lines().last().unwrap_or(""),
            closing.as_str(),
            "the {head} section's closing stands as the line at the closing seat of its own slice\n{out}"
        );
        assert_eq!(
            section
                .lines()
                .filter(|line| *line == closing.as_str())
                .count(),
            1,
            "the {head} section's closing stands once among the lines of its own slice\n{out}"
        );
    }
    let (code, out, _err) = run(&["standings", &pilot_path]);
    assert_eq!(code, 0, "standings over the pilot fixture\n{out}");
    let standings_sections: [(&str, usize); 5] = [
        ("harvest.py", 12),
        ("windows.py", 16),
        ("sorting.py", 16),
        ("ledger.py", 4),
        ("cache.py", 6),
    ];
    let parts: Vec<&str> = out.split("\n\n").collect();
    let sections = &parts[1..parts.len() - 1];
    assert_eq!(
        sections.len(),
        standings_sections.len(),
        "the standings output stands in its section blocks\n{out}"
    );
    for (index, (head, total)) in standings_sections.iter().enumerate() {
        let section = sections[index];
        let closing = format!("Verdicts read, {total}");
        assert_eq!(
            section.lines().last().unwrap_or(""),
            closing.as_str(),
            "the {head} section's closing stands as the line at the closing seat of its own slice\n{out}"
        );
        assert_eq!(
            section
                .lines()
                .filter(|line| *line == closing.as_str())
                .count(),
            1,
            "the {head} section's closing stands once among the lines of its own slice\n{out}"
        );
    }
    let (code, out, _err) = run(&["standings", &constructed_path]);
    assert_eq!(code, 0, "standings over the constructed fixture\n{out}");
    let standings_sections: [(&str, usize); 5] = [
        ("harvest.py", 6),
        ("windows.py", 8),
        ("sorting.py", 8),
        ("ledger.py", 8),
        ("cache.py", 12),
    ];
    let parts: Vec<&str> = out.split("\n\n").collect();
    let sections = &parts[1..parts.len() - 1];
    assert_eq!(
        sections.len(),
        standings_sections.len(),
        "the standings output stands in its section blocks\n{out}"
    );
    for (index, (head, total)) in standings_sections.iter().enumerate() {
        let section = sections[index];
        let closing = format!("Verdicts read, {total}");
        assert_eq!(
            section.lines().last().unwrap_or(""),
            closing.as_str(),
            "the {head} section's closing stands as the line at the closing seat of its own slice\n{out}"
        );
        assert_eq!(
            section
                .lines()
                .filter(|line| *line == closing.as_str())
                .count(),
            1,
            "the {head} section's closing stands once among the lines of its own slice\n{out}"
        );
    }
    let (code, out, _err) = run(&["models", &pilot_path]);
    assert_eq!(code, 0, "models over the pilot fixture\n{out}");
    let models_sections: [(&str, usize); 2] = [("jev-1.13.0", 29), ("openai/gpt-6-luna", 25)];
    let parts: Vec<&str> = out.split("\n\n").collect();
    let sections = &parts[1..parts.len() - 1];
    assert_eq!(
        sections.len(),
        models_sections.len(),
        "the models output stands in its section blocks\n{out}"
    );
    for (index, (head, total)) in models_sections.iter().enumerate() {
        let section = sections[index];
        let closing = format!("Verdicts read, {total}");
        assert_eq!(
            section.lines().last().unwrap_or(""),
            closing.as_str(),
            "the {head} section's closing stands as the line at the closing seat of its own slice\n{out}"
        );
        assert_eq!(
            section
                .lines()
                .filter(|line| *line == closing.as_str())
                .count(),
            1,
            "the {head} section's closing stands once among the lines of its own slice\n{out}"
        );
    }
    let (code, out, _err) = run(&["models", &constructed_path]);
    assert_eq!(code, 0, "models over the constructed fixture\n{out}");
    let models_sections: [(&str, usize); 2] = [("jev-1.13.0", 22), ("openai/gpt-6-luna", 20)];
    let parts: Vec<&str> = out.split("\n\n").collect();
    let sections = &parts[1..parts.len() - 1];
    assert_eq!(
        sections.len(),
        models_sections.len(),
        "the models output stands in its section blocks\n{out}"
    );
    for (index, (head, total)) in models_sections.iter().enumerate() {
        let section = sections[index];
        let closing = format!("Verdicts read, {total}");
        assert_eq!(
            section.lines().last().unwrap_or(""),
            closing.as_str(),
            "the {head} section's closing stands as the line at the closing seat of its own slice\n{out}"
        );
        assert_eq!(
            section
                .lines()
                .filter(|line| *line == closing.as_str())
                .count(),
            1,
            "the {head} section's closing stands once among the lines of its own slice\n{out}"
        );
    }
    // Type alias keeps clippy::type_complexity clean under -D warnings.
    type StatesSections<'a> = [(&'a str, &'a [(&'a str, usize)], usize); 3];
    let (code, out, _err) = run(&["states", &pilot_path]);
    assert_eq!(code, 0, "states over the pilot fixture\n{out}");
    let states_sections: StatesSections = [
        (
            "Judged stickler",
            &[
                ("harvest.py", 12),
                ("windows.py", 16),
                ("sorting.py", 16),
                ("ledger.py", 4),
                ("cache.py", 6),
            ],
            54,
        ),
        ("Judged clean", &[], 0),
        ("Unjudged", &[], 0),
    ];
    let parts: Vec<&str> = out.split("\n\n").collect();
    let sections = &parts[1..parts.len() - 1];
    assert_eq!(
        sections.len(),
        states_sections.len(),
        "the states output stands in its section blocks\n{out}"
    );
    for (index, (head, files, total)) in states_sections.iter().enumerate() {
        let section = sections[index];
        let closing = format!("Verdicts read, {total}");
        assert_eq!(
            section.lines().last().unwrap_or(""),
            closing.as_str(),
            "the {head} section's closing stands as the line at the closing seat of its own slice\n{out}"
        );
        let stated = if files.len() == 1 { 2 } else { 1 };
        assert_eq!(
            section
                .lines()
                .filter(|line| *line == closing.as_str())
                .count(),
            stated,
            "the {head} section's closing stands among the lines of its own slice at the count the obligation states\n{out}"
        );
        let section_lines: Vec<&str> = section.lines().collect();
        for (file_index, (file_name, file_total)) in files.iter().enumerate() {
            let head_line = format!("File, {file_name}");
            let start = section_lines
                .iter()
                .position(|line| *line == head_line.as_str())
                .unwrap_or(section_lines.len());
            let end = if file_index + 1 < files.len() {
                let next_head = format!("File, {}", files[file_index + 1].0);
                section_lines
                    .iter()
                    .position(|line| *line == next_head.as_str())
                    .unwrap_or(section_lines.len())
            } else {
                section_lines.len() - 1
            };
            let file_slice = &section_lines[start..end];
            let file_closing = format!("Verdicts read, {file_total}");
            assert_eq!(
                file_slice.last().copied().unwrap_or(""),
                file_closing.as_str(),
                "the {file_name} file's closing stands as the line at the closing seat of its own file slice\n{out}"
            );
            assert_eq!(
                file_slice
                    .iter()
                    .filter(|line| **line == file_closing.as_str())
                    .count(),
                1,
                "the {file_name} file's closing stands once among the lines of its own file slice\n{out}"
            );
        }
    }
    let (code, out, _err) = run(&["states", &constructed_path]);
    assert_eq!(code, 0, "states over the constructed fixture\n{out}");
    let states_sections: StatesSections = [
        (
            "Judged stickler",
            &[
                ("harvest.py", 6),
                ("windows.py", 8),
                ("sorting.py", 8),
                ("ledger.py", 8),
                ("cache.py", 12),
            ],
            42,
        ),
        ("Judged clean", &[], 0),
        ("Unjudged", &[], 0),
    ];
    let parts: Vec<&str> = out.split("\n\n").collect();
    let sections = &parts[1..parts.len() - 1];
    assert_eq!(
        sections.len(),
        states_sections.len(),
        "the states output stands in its section blocks\n{out}"
    );
    for (index, (head, files, total)) in states_sections.iter().enumerate() {
        let section = sections[index];
        let closing = format!("Verdicts read, {total}");
        assert_eq!(
            section.lines().last().unwrap_or(""),
            closing.as_str(),
            "the {head} section's closing stands as the line at the closing seat of its own slice\n{out}"
        );
        let stated = if files.len() == 1 { 2 } else { 1 };
        assert_eq!(
            section
                .lines()
                .filter(|line| *line == closing.as_str())
                .count(),
            stated,
            "the {head} section's closing stands among the lines of its own slice at the count the obligation states\n{out}"
        );
        let section_lines: Vec<&str> = section.lines().collect();
        for (file_index, (file_name, file_total)) in files.iter().enumerate() {
            let head_line = format!("File, {file_name}");
            let start = section_lines
                .iter()
                .position(|line| *line == head_line.as_str())
                .unwrap_or(section_lines.len());
            let end = if file_index + 1 < files.len() {
                let next_head = format!("File, {}", files[file_index + 1].0);
                section_lines
                    .iter()
                    .position(|line| *line == next_head.as_str())
                    .unwrap_or(section_lines.len())
            } else {
                section_lines.len() - 1
            };
            let file_slice = &section_lines[start..end];
            let file_closing = format!("Verdicts read, {file_total}");
            assert_eq!(
                file_slice.last().copied().unwrap_or(""),
                file_closing.as_str(),
                "the {file_name} file's closing stands as the line at the closing seat of its own file slice\n{out}"
            );
            assert_eq!(
                file_slice
                    .iter()
                    .filter(|line| **line == file_closing.as_str())
                    .count(),
                1,
                "the {file_name} file's closing stands once among the lines of its own file slice\n{out}"
            );
        }
    }
    let (code, out, _err) = run(&["flags", &pilot_path]);
    assert_eq!(code, 0, "flags over the pilot fixture\n{out}");
    let flags_sections: [(&str, usize, usize); 3] = [
        ("Judged stickler", 30, 2),
        ("Judged clean", 0, 0),
        ("Unjudged", 0, 0),
    ];
    let parts: Vec<&str> = out.split("\n\n").collect();
    let sections = &parts[1..parts.len() - 1];
    assert_eq!(
        sections.len(),
        flags_sections.len(),
        "the flags output stands in its section blocks\n{out}"
    );
    for (index, (head, total, contested)) in flags_sections.iter().enumerate() {
        let section = sections[index];
        let pair = [
            format!("Flags read, {total}"),
            format!("Contested, {contested}"),
        ];
        let section_lines: Vec<&str> = section.lines().collect();
        assert_eq!(
            section_lines[section_lines.len() - 2..].join("\n"),
            pair.join("\n"),
            "the {head} section's closing pair stands as the last two lines of its own slice in its printed order\n{out}"
        );
        assert_eq!(
            section
                .lines()
                .filter(|line| *line == pair[0].as_str())
                .count(),
            1,
            "the {head} section's flags read line stands once among the lines of its own slice\n{out}"
        );
        assert_eq!(
            section
                .lines()
                .filter(|line| *line == pair[1].as_str())
                .count(),
            1,
            "the {head} section's contested line stands once among the lines of its own slice\n{out}"
        );
    }
    let (code, out, _err) = run(&["flags", &constructed_path]);
    assert_eq!(code, 0, "flags over the constructed fixture\n{out}");
    let flags_sections: [(&str, usize, usize); 3] = [
        ("Judged stickler", 24, 4),
        ("Judged clean", 0, 0),
        ("Unjudged", 0, 0),
    ];
    let parts: Vec<&str> = out.split("\n\n").collect();
    let sections = &parts[1..parts.len() - 1];
    assert_eq!(
        sections.len(),
        flags_sections.len(),
        "the flags output stands in its section blocks\n{out}"
    );
    for (index, (head, total, contested)) in flags_sections.iter().enumerate() {
        let section = sections[index];
        let pair = [
            format!("Flags read, {total}"),
            format!("Contested, {contested}"),
        ];
        let section_lines: Vec<&str> = section.lines().collect();
        assert_eq!(
            section_lines[section_lines.len() - 2..].join("\n"),
            pair.join("\n"),
            "the {head} section's closing pair stands as the last two lines of its own slice in its printed order\n{out}"
        );
        assert_eq!(
            section
                .lines()
                .filter(|line| *line == pair[0].as_str())
                .count(),
            1,
            "the {head} section's flags read line stands once among the lines of its own slice\n{out}"
        );
        assert_eq!(
            section
                .lines()
                .filter(|line| *line == pair[1].as_str())
                .count(),
            1,
            "the {head} section's contested line stands once among the lines of its own slice\n{out}"
        );
    }
    let (code, out, _err) = run(&["outcomes", &pilot_path]);
    assert_eq!(code, 0, "outcomes over the pilot fixture\n{out}");
    let outcomes_sections: [(&str, usize); 3] = [
        ("Judged stickler", 25),
        ("Judged clean", 2),
        ("Unjudged", 3),
    ];
    let parts: Vec<&str> = out.split("\n\n").collect();
    let sections = &parts[1..parts.len() - 1];
    assert_eq!(
        sections.len(),
        outcomes_sections.len(),
        "the outcomes output stands in its section blocks\n{out}"
    );
    for (index, (head, total)) in outcomes_sections.iter().enumerate() {
        let section = sections[index];
        let closing = format!("Flags read, {total}");
        assert_eq!(
            section.lines().last().unwrap_or(""),
            closing.as_str(),
            "the {head} section's closing stands as the line at the closing seat of its own slice\n{out}"
        );
        assert_eq!(
            section
                .lines()
                .filter(|line| *line == closing.as_str())
                .count(),
            1,
            "the {head} section's closing stands once among the lines of its own slice\n{out}"
        );
    }
    let (code, out, _err) = run(&["outcomes", &constructed_path]);
    assert_eq!(code, 0, "outcomes over the constructed fixture\n{out}");
    let outcomes_sections: [(&str, usize); 3] = [
        ("Judged stickler", 17),
        ("Judged clean", 4),
        ("Unjudged", 3),
    ];
    let parts: Vec<&str> = out.split("\n\n").collect();
    let sections = &parts[1..parts.len() - 1];
    assert_eq!(
        sections.len(),
        outcomes_sections.len(),
        "the outcomes output stands in its section blocks\n{out}"
    );
    for (index, (head, total)) in outcomes_sections.iter().enumerate() {
        let section = sections[index];
        let closing = format!("Flags read, {total}");
        assert_eq!(
            section.lines().last().unwrap_or(""),
            closing.as_str(),
            "the {head} section's closing stands as the line at the closing seat of its own slice\n{out}"
        );
        assert_eq!(
            section
                .lines()
                .filter(|line| *line == closing.as_str())
                .count(),
            1,
            "the {head} section's closing stands once among the lines of its own slice\n{out}"
        );
    }
    let (code, out, _err) = run(&["pattern", &pilot_path]);
    assert_eq!(code, 0, "pattern over the pilot fixture\n{out}");
    let pattern_sections: [(&str, usize, usize); 3] = [
        ("Pattern, near placeholder name", 14, 2),
        ("Pattern, broad handler", 7, 0),
        ("Pattern, shared member default", 9, 0),
    ];
    let parts: Vec<&str> = out.split("\n\n").collect();
    let sections = &parts[1..parts.len() - 1];
    assert_eq!(
        sections.len(),
        pattern_sections.len(),
        "the pattern output stands in its section blocks\n{out}"
    );
    for (index, (head, total, contested)) in pattern_sections.iter().enumerate() {
        let section = sections[index];
        let pair = [
            format!("Flags read, {total}"),
            format!("Contested, {contested}"),
        ];
        let section_lines: Vec<&str> = section.lines().collect();
        assert_eq!(
            section_lines[section_lines.len() - 2..].join("\n"),
            pair.join("\n"),
            "the {head} section's closing pair stands as the last two lines of its own slice in its printed order\n{out}"
        );
        assert_eq!(
            section
                .lines()
                .filter(|line| *line == pair[0].as_str())
                .count(),
            1,
            "the {head} section's flags read line stands once among the lines of its own slice\n{out}"
        );
        assert_eq!(
            section
                .lines()
                .filter(|line| *line == pair[1].as_str())
                .count(),
            1,
            "the {head} section's contested line stands once among the lines of its own slice\n{out}"
        );
    }
    let (code, out, _err) = run(&["pattern", &constructed_path]);
    assert_eq!(code, 0, "pattern over the constructed fixture\n{out}");
    let pattern_sections: [(&str, usize, usize); 3] = [
        ("Pattern, near placeholder name", 13, 4),
        ("Pattern, broad handler", 5, 0),
        ("Pattern, shared member default", 6, 0),
    ];
    let parts: Vec<&str> = out.split("\n\n").collect();
    let sections = &parts[1..parts.len() - 1];
    assert_eq!(
        sections.len(),
        pattern_sections.len(),
        "the pattern output stands in its section blocks\n{out}"
    );
    for (index, (head, total, contested)) in pattern_sections.iter().enumerate() {
        let section = sections[index];
        let pair = [
            format!("Flags read, {total}"),
            format!("Contested, {contested}"),
        ];
        let section_lines: Vec<&str> = section.lines().collect();
        assert_eq!(
            section_lines[section_lines.len() - 2..].join("\n"),
            pair.join("\n"),
            "the {head} section's closing pair stands as the last two lines of its own slice in its printed order\n{out}"
        );
        assert_eq!(
            section
                .lines()
                .filter(|line| *line == pair[0].as_str())
                .count(),
            1,
            "the {head} section's flags read line stands once among the lines of its own slice\n{out}"
        );
        assert_eq!(
            section
                .lines()
                .filter(|line| *line == pair[1].as_str())
                .count(),
            1,
            "the {head} section's contested line stands once among the lines of its own slice\n{out}"
        );
    }
    let (code, out, _err) = run(&["files", &pilot_path]);
    assert_eq!(code, 0, "files over the pilot fixture\n{out}");
    let files_sections: [(&str, usize, usize); 5] = [
        ("File, harvest.py", 8, 0),
        ("File, windows.py", 8, 0),
        ("File, sorting.py", 8, 0),
        ("File, ledger.py", 2, 1),
        ("File, cache.py", 4, 1),
    ];
    let parts: Vec<&str> = out.split("\n\n").collect();
    let sections = &parts[1..parts.len() - 1];
    assert_eq!(
        sections.len(),
        files_sections.len(),
        "the files output stands in its section blocks\n{out}"
    );
    for (index, (head, total, contested)) in files_sections.iter().enumerate() {
        let section = sections[index];
        let pair = [
            format!("Flags read, {total}"),
            format!("Contested, {contested}"),
        ];
        let section_lines: Vec<&str> = section.lines().collect();
        assert_eq!(
            section_lines[section_lines.len() - 2..].join("\n"),
            pair.join("\n"),
            "the {head} section's closing pair stands as the last two lines of its own slice in its printed order\n{out}"
        );
        assert_eq!(
            section
                .lines()
                .filter(|line| *line == pair[0].as_str())
                .count(),
            1,
            "the {head} section's flags read line stands once among the lines of its own slice\n{out}"
        );
        assert_eq!(
            section
                .lines()
                .filter(|line| *line == pair[1].as_str())
                .count(),
            1,
            "the {head} section's contested line stands once among the lines of its own slice\n{out}"
        );
    }
    let (code, out, _err) = run(&["files", &constructed_path]);
    assert_eq!(code, 0, "files over the constructed fixture\n{out}");
    let files_sections: [(&str, usize, usize); 5] = [
        ("File, harvest.py", 4, 0),
        ("File, windows.py", 4, 0),
        ("File, sorting.py", 4, 0),
        ("File, ledger.py", 4, 2),
        ("File, cache.py", 8, 2),
    ];
    let parts: Vec<&str> = out.split("\n\n").collect();
    let sections = &parts[1..parts.len() - 1];
    assert_eq!(
        sections.len(),
        files_sections.len(),
        "the files output stands in its section blocks\n{out}"
    );
    for (index, (head, total, contested)) in files_sections.iter().enumerate() {
        let section = sections[index];
        let pair = [
            format!("Flags read, {total}"),
            format!("Contested, {contested}"),
        ];
        let section_lines: Vec<&str> = section.lines().collect();
        assert_eq!(
            section_lines[section_lines.len() - 2..].join("\n"),
            pair.join("\n"),
            "the {head} section's closing pair stands as the last two lines of its own slice in its printed order\n{out}"
        );
        assert_eq!(
            section
                .lines()
                .filter(|line| *line == pair[0].as_str())
                .count(),
            1,
            "the {head} section's flags read line stands once among the lines of its own slice\n{out}"
        );
        assert_eq!(
            section
                .lines()
                .filter(|line| *line == pair[1].as_str())
                .count(),
            1,
            "the {head} section's contested line stands once among the lines of its own slice\n{out}"
        );
    }
    let (code, out, _err) = run(&["contested", &pilot_path]);
    assert_eq!(code, 0, "contested over the pilot fixture\n{out}");
    let contested_sections: [(&str, usize, usize); 4] = [
        ("Set, round 2 set", 0, 0),
        ("Set, pilot set", 12, 0),
        ("Set, pilot set", 12, 0),
        ("Set, constructed round 4 example", 6, 2),
    ];
    let parts: Vec<&str> = out.split("\n\n").collect();
    let sections = &parts[1..parts.len() - 1];
    assert_eq!(
        sections.len(),
        contested_sections.len(),
        "the contested output stands in its section blocks\n{out}"
    );
    for (index, (head, total, contested)) in contested_sections.iter().enumerate() {
        let section = sections[index];
        let pair = [
            format!("Flags read, {total}"),
            format!("Contested, {contested}"),
        ];
        let section_lines: Vec<&str> = section.lines().collect();
        assert_eq!(
            section_lines[section_lines.len() - 2..].join("\n"),
            pair.join("\n"),
            "the {head} section's closing pair stands as the last two lines of its own slice in its printed order\n{out}"
        );
        assert_eq!(
            section
                .lines()
                .filter(|line| *line == pair[0].as_str())
                .count(),
            1,
            "the {head} section's flags read line stands once among the lines of its own slice\n{out}"
        );
        assert_eq!(
            section
                .lines()
                .filter(|line| *line == pair[1].as_str())
                .count(),
            1,
            "the {head} section's contested line stands once among the lines of its own slice\n{out}"
        );
    }
    let (code, out, _err) = run(&["contested", &constructed_path]);
    assert_eq!(code, 0, "contested over the constructed fixture\n{out}");
    let contested_sections: [(&str, usize, usize); 4] = [
        ("Set, round 2 set", 0, 0),
        ("Set, pilot set", 12, 0),
        ("Set, constructed round 4 example", 6, 2),
        ("Set, constructed round 4 example", 6, 2),
    ];
    let parts: Vec<&str> = out.split("\n\n").collect();
    let sections = &parts[1..parts.len() - 1];
    assert_eq!(
        sections.len(),
        contested_sections.len(),
        "the contested output stands in its section blocks\n{out}"
    );
    for (index, (head, total, contested)) in contested_sections.iter().enumerate() {
        let section = sections[index];
        let pair = [
            format!("Flags read, {total}"),
            format!("Contested, {contested}"),
        ];
        let section_lines: Vec<&str> = section.lines().collect();
        assert_eq!(
            section_lines[section_lines.len() - 2..].join("\n"),
            pair.join("\n"),
            "the {head} section's closing pair stands as the last two lines of its own slice in its printed order\n{out}"
        );
        assert_eq!(
            section
                .lines()
                .filter(|line| *line == pair[0].as_str())
                .count(),
            1,
            "the {head} section's flags read line stands once among the lines of its own slice\n{out}"
        );
        assert_eq!(
            section
                .lines()
                .filter(|line| *line == pair[1].as_str())
                .count(),
            1,
            "the {head} section's contested line stands once among the lines of its own slice\n{out}"
        );
    }
    let (code, out, _err) = run(&["borderline", &pilot_path]);
    assert_eq!(code, 0, "borderline over the pilot fixture\n{out}");
    let borderline_sections: [(&str, usize); 3] = [
        ("Set, pilot set", 12),
        ("Set, pilot set", 12),
        ("Set, constructed round 4 example", 6),
    ];
    let parts: Vec<&str> = out.split("\n\n").collect();
    let sections = &parts[1..parts.len() - 1];
    assert_eq!(
        sections.len(),
        borderline_sections.len(),
        "the borderline output stands in its section blocks\n{out}"
    );
    for (index, (head, total)) in borderline_sections.iter().enumerate() {
        let section = sections[index];
        let count_line = format!("Borderline, {total}");
        let section_lines: Vec<&str> = section.lines().collect();
        assert_eq!(
            section_lines[1],
            count_line.as_str(),
            "the {head} section's head count stands as the line at the head seat of its own slice\n{out}"
        );
        assert_eq!(
            section
                .lines()
                .filter(|line| *line == count_line.as_str())
                .count(),
            1,
            "the {head} section's head count stands once among the lines of its own slice\n{out}"
        );
    }
    let (code, out, _err) = run(&["borderline", &constructed_path]);
    assert_eq!(code, 0, "borderline over the constructed fixture\n{out}");
    let borderline_sections: [(&str, usize); 3] = [
        ("Set, pilot set", 12),
        ("Set, constructed round 4 example", 6),
        ("Set, constructed round 4 example", 6),
    ];
    let parts: Vec<&str> = out.split("\n\n").collect();
    let sections = &parts[1..parts.len() - 1];
    assert_eq!(
        sections.len(),
        borderline_sections.len(),
        "the borderline output stands in its section blocks\n{out}"
    );
    for (index, (head, total)) in borderline_sections.iter().enumerate() {
        let section = sections[index];
        let count_line = format!("Borderline, {total}");
        let section_lines: Vec<&str> = section.lines().collect();
        assert_eq!(
            section_lines[1],
            count_line.as_str(),
            "the {head} section's head count stands as the line at the head seat of its own slice\n{out}"
        );
        assert_eq!(
            section
                .lines()
                .filter(|line| *line == count_line.as_str())
                .count(),
            1,
            "the {head} section's head count stands once among the lines of its own slice\n{out}"
        );
    }
    let (code, out, _err) = run(&["census", &pilot_path]);
    assert_eq!(code, 0, "census over the pilot fixture\n{out}");
    let census_blocks: [&str; 4] = [
        "Set, round 2 set\nFiles, 3\nJudgements, 5\nShape, bare except, 1\nShape, print call, 1\nShape, mutable default, 1\nShape, placeholder name, 0\nShape, call default, 1\nShape, class attribute, 1\nBorderline, 0\nPattern, near placeholder name, 0\nPattern, broad handler, 0\nPattern, shared member default, 0\nVerdicts, none recorded",
        "Set, pilot set\nFiles, 3\nJudgements, 0\nShape, bare except, 0\nShape, print call, 0\nShape, mutable default, 0\nShape, placeholder name, 0\nShape, call default, 0\nShape, class attribute, 0\nBorderline, 12\nPattern, near placeholder name, 5\nPattern, broad handler, 3\nPattern, shared member default, 4\nVerdict lines, stickler 11, clean 0\nUnjudged, 1\nContested, 0",
        "Set, pilot set\nFiles, 3\nJudgements, 0\nShape, bare except, 0\nShape, print call, 0\nShape, mutable default, 0\nShape, placeholder name, 0\nShape, call default, 0\nShape, class attribute, 0\nBorderline, 12\nPattern, near placeholder name, 5\nPattern, broad handler, 3\nPattern, shared member default, 4\nVerdict lines, stickler 11, clean 0\nUnjudged, 1\nContested, 0",
        "Set, constructed round 4 example\nFiles, 2\nJudgements, 0\nShape, bare except, 0\nShape, print call, 0\nShape, mutable default, 0\nShape, placeholder name, 0\nShape, call default, 0\nShape, class attribute, 0\nBorderline, 6\nPattern, near placeholder name, 4\nPattern, broad handler, 1\nPattern, shared member default, 1\nVerdict lines, stickler 3, clean 2\nUnjudged, 1\nContested, 2",
    ];
    let parts: Vec<&str> = out.split("\n\n").collect();
    let blocks = &parts[1..parts.len() - 1];
    assert_eq!(
        blocks.len(),
        census_blocks.len(),
        "the census output stands in its set blocks\n{out}"
    );
    for (index, block) in census_blocks.iter().enumerate() {
        assert_eq!(
            blocks[index], *block,
            "the census set block stands whole in its own slice\n{out}"
        );
    }
    let (code, out, _err) = run(&["census", &constructed_path]);
    assert_eq!(code, 0, "census over the constructed fixture\n{out}");
    let census_blocks: [&str; 4] = [
        "Set, round 2 set\nFiles, 3\nJudgements, 5\nShape, bare except, 1\nShape, print call, 1\nShape, mutable default, 1\nShape, placeholder name, 0\nShape, call default, 1\nShape, class attribute, 1\nBorderline, 0\nPattern, near placeholder name, 0\nPattern, broad handler, 0\nPattern, shared member default, 0\nVerdicts, none recorded",
        "Set, pilot set\nFiles, 3\nJudgements, 0\nShape, bare except, 0\nShape, print call, 0\nShape, mutable default, 0\nShape, placeholder name, 0\nShape, call default, 0\nShape, class attribute, 0\nBorderline, 12\nPattern, near placeholder name, 5\nPattern, broad handler, 3\nPattern, shared member default, 4\nVerdict lines, stickler 11, clean 0\nUnjudged, 1\nContested, 0",
        "Set, constructed round 4 example\nFiles, 2\nJudgements, 0\nShape, bare except, 0\nShape, print call, 0\nShape, mutable default, 0\nShape, placeholder name, 0\nShape, call default, 0\nShape, class attribute, 0\nBorderline, 6\nPattern, near placeholder name, 4\nPattern, broad handler, 1\nPattern, shared member default, 1\nVerdict lines, stickler 3, clean 2\nUnjudged, 1\nContested, 2",
        "Set, constructed round 4 example\nFiles, 2\nJudgements, 0\nShape, bare except, 0\nShape, print call, 0\nShape, mutable default, 0\nShape, placeholder name, 0\nShape, call default, 0\nShape, class attribute, 0\nBorderline, 6\nPattern, near placeholder name, 4\nPattern, broad handler, 1\nPattern, shared member default, 1\nVerdict lines, stickler 3, clean 2\nUnjudged, 1\nContested, 2",
    ];
    let parts: Vec<&str> = out.split("\n\n").collect();
    let blocks = &parts[1..parts.len() - 1];
    assert_eq!(
        blocks.len(),
        census_blocks.len(),
        "the census output stands in its set blocks\n{out}"
    );
    for (index, block) in census_blocks.iter().enumerate() {
        assert_eq!(
            blocks[index], *block,
            "the census set block stands whole in its own slice\n{out}"
        );
    }
}

/// The rejudged pin of CK-47. A rejudged file whose
/// two entries are one set entry standing twice reads
/// as a pair held at every flag of the entry, its
/// inputs read at the entry's flagged lines counted at
/// each standing, its standing in both at the same
/// count, its held count at the same count, and its
/// changed count at zero, the closing asserted in
/// full, so a build that drops or merges the second
/// standing fails here on the counts themselves. The
/// pair groups of the same rendering stand asserted
/// whole in their own slices beside the closing under
/// CK-67, so a build that moves a line within a group
/// or stands a line of a group twice fails at the
/// group it touches, where the closing counts stand
/// unchanged.
#[test]
fn a_rejudged_pair_of_one_entry_standing_twice_holds_at_every_flag() {
    let dir = temp_dir("rejudged-repeated");
    let (_pilot, _constructed, pair_path) = repeated_fixtures(&dir);
    let (code, out, _err) = run(&["rejudged", &pair_path]);
    assert_eq!(code, 0, "rejudged over the pair fixture\n{out}");
    assert_eq!(
        closing_block(&out),
        "Inputs read, 24\nStanding in both, 12\nHeld, 12\nChanged, 0",
        "the pair's closing stands in full\n{out}"
    );
    let pair_groups: [&str; 12] = [
        "harvest.py, line 6, near placeholder name\nFirst, unjudged\nSecond, unjudged\nHeld",
        "harvest.py, line 7, near placeholder name\nFirst, stickler\nSecond, stickler\nHeld",
        "harvest.py, line 12, broad handler\nFirst, stickler\nSecond, stickler\nHeld",
        "harvest.py, line 18, broad handler\nFirst, stickler\nSecond, stickler\nHeld",
        "windows.py, line 6, shared member default\nFirst, stickler\nSecond, stickler\nHeld",
        "windows.py, line 10, shared member default\nFirst, stickler\nSecond, stickler\nHeld",
        "windows.py, line 14, shared member default\nFirst, stickler\nSecond, stickler\nHeld",
        "windows.py, line 18, shared member default\nFirst, stickler\nSecond, stickler\nHeld",
        "sorting.py, line 6, near placeholder name\nFirst, stickler\nSecond, stickler\nHeld",
        "sorting.py, line 11, near placeholder name\nFirst, stickler\nSecond, stickler\nHeld",
        "sorting.py, line 12, near placeholder name\nFirst, stickler\nSecond, stickler\nHeld",
        "sorting.py, line 15, broad handler\nFirst, stickler\nSecond, stickler\nHeld",
    ];
    let parts: Vec<&str> = out.split("\n\n").collect();
    let groups = &parts[1..parts.len() - 1];
    assert_eq!(
        groups.len(),
        pair_groups.len(),
        "the rejudged output stands in its pair groups\n{out}"
    );
    for (index, group) in pair_groups.iter().enumerate() {
        assert_eq!(
            groups[index], *group,
            "the rejudged pair group stands whole in its own slice\n{out}"
        );
    }
}

/// The pin of CK-48. One collection carrying the
/// round 2 set entry of the standing census
/// collection at two standings beside the pilot
/// set entry and the constructed round 4 example
/// stands driven over the sixteen collection
/// commands, the round 2 entry standing as the
/// one entry of the fixture whose files carry
/// checker judgements, and at each command the
/// closing figures stand asserted whole, the
/// judgement figures standing at each standing
/// at the shapes, categories, and census seats.
/// A build that gathers a set's judgements only
/// at the first standing of its label, that
/// tallies them once per distinct label in the
/// census, that keys its gathering on the fields
/// a judgement line prints, that exchanges the
/// sections of a later standing's judgements, or
/// whose loader skips a repeated entry fails
/// here at the seat it touches, where the family
/// pin of CK-47 cannot see the failure, its
/// fixtures carrying no checker judgements for a
/// defect to drop.
#[test]
fn every_collection_command_counts_the_checker_judgements_of_a_repeated_entry_at_each_standing() {
    let dir = temp_dir("repeated-entry-judgements");
    let text = std::fs::read_to_string(root().join("examples/census.json")).unwrap();
    let entries = set_entries(&text);
    let round2 = entry_named(&entries, "round 2 set");
    let pilot = entry_named(&entries, "pilot set");
    let constructed = entry_named(&entries, "constructed round 4 example");
    let path = write(
        &dir,
        "round2_twice.json",
        &collection_text(&[round2, pilot, round2, constructed]),
    );
    let seven = "Sets read, 4\nFlags read, 18\nFlags with verdicts, 17\n\
        Verdicts read, 32\nChose stickler, 24\nChose clean, 5\nAbstained, 3";
    for command in ["verdicts", "models", "judgements", "grounds", "choices"] {
        let (code, out, _err) = run(&[command, &path]);
        assert_eq!(code, 0, "{command} over the judgement fixture\n{out}");
        assert_eq!(
            closing_block(&out),
            seven,
            "{command} closing over the judgement fixture\n{out}"
        );
    }
    let per_file = "Sets read, 4\nFiles read, 5\nFlags read, 18\n\
        Flags with verdicts, 17\nVerdicts read, 32\nChose stickler, 24\n\
        Chose clean, 5\nAbstained, 3";
    for command in ["standings", "states"] {
        let (code, out, _err) = run(&[command, &path]);
        assert_eq!(code, 0, "{command} over the judgement fixture\n{out}");
        assert_eq!(
            closing_block(&out),
            per_file,
            "{command} closing over the judgement fixture\n{out}"
        );
    }
    let seats: [(&str, &str); 5] = [
        (
            "flags",
            "Sets read, 4\nFiles read, 5\nFlags read, 18\nContested flags, 2",
        ),
        (
            "files",
            "Sets read, 4\nFiles read, 5\nFlags read, 18\nContested flags, 2",
        ),
        (
            "pattern",
            "Sets read, 4\nFlags read, 18\nContested flags, 2",
        ),
        (
            "contested",
            "Sets read, 4\nFlags read, 18\nContested flags, 2\nSets with contested flags, 1",
        ),
        (
            "borderline",
            "Sets standing, 2\nBorderline flags, 18\nSets read, 4",
        ),
    ];
    for (command, block) in seats {
        let (code, out, _err) = run(&[command, &path]);
        assert_eq!(code, 0, "{command} over the judgement fixture\n{out}");
        assert_eq!(
            closing_block(&out),
            block,
            "{command} closing over the judgement fixture\n{out}"
        );
    }
    let (code, out, _err) = run(&["outcomes", &path]);
    assert_eq!(code, 0, "outcomes over the judgement fixture\n{out}");
    assert_eq!(
        closing_block(&out),
        "Sets read, 4\nFlags read, 18\nJudged stickler, 14\nJudged clean, 2\nUnjudged, 2",
        "outcomes closing over the judgement fixture\n{out}"
    );
    let (code, out, _err) = run(&["shapes", &path]);
    assert_eq!(code, 0, "shapes over the judgement fixture\n{out}");
    assert_eq!(
        closing_block(&out),
        "Sets read, 4\nJudgements read, 10",
        "shapes closing over the judgement fixture\n{out}"
    );
    let shape_lines: [(&str, &str, usize); 5] = [
        (
            "Shape, bare except",
            "report.py, judgement 2, smell, set, round 2 set",
            2,
        ),
        (
            "Shape, print call",
            "report.py, judgement 3, smell, set, round 2 set",
            2,
        ),
        (
            "Shape, mutable default",
            "report.py, judgement 1, structure, set, round 2 set",
            2,
        ),
        (
            "Shape, call default",
            "basket.py, judgement 2, structure, set, round 2 set",
            2,
        ),
        (
            "Shape, class attribute",
            "basket.py, judgement 1, structure, set, round 2 set",
            2,
        ),
    ];
    for (head, line, _total) in shape_lines {
        let start = out.find(head).expect("a shape section stands");
        let rest = &out[start + head.len()..];
        let section = match rest.find("\nShape, ") {
            Some(next) => &rest[..next],
            None => rest,
        };
        assert_eq!(
            section.matches(line).count(),
            2,
            "the judgement line {line} stands at each standing in its own section\n{out}"
        );
    }
    let shape_closings: [(&str, usize); 5] = [
        ("Shape, bare except", 2),
        ("Shape, print call", 2),
        ("Shape, mutable default", 2),
        ("Shape, call default", 2),
        ("Shape, class attribute", 2),
    ];
    for (head, total) in shape_closings {
        let start = out.find(head).expect("a shape section stands");
        let rest = &out[start + head.len()..];
        let section = match rest.find("\nShape, ") {
            Some(next) => &rest[..next],
            None => rest,
        };
        let closing = format!("Judgements read, {total}");
        assert_eq!(
            closing_seat_line(section),
            closing.as_str(),
            "the {head} section's closing stands as the line at the closing seat of its own slice\n{out}"
        );
        assert_eq!(
            closing_prefix(section)
                .lines()
                .filter(|line| *line == closing.as_str())
                .count(),
            1,
            "the {head} section's closing stands once among the lines standing before the reading's closing counts in its own slice\n{out}"
        );
    }
    assert!(
        out.contains("Shape, placeholder name\nNo judgements\nJudgements read, 0\n"),
        "the placeholder name section stands empty\n{out}"
    );
    let start = out
        .find("Shape, placeholder name")
        .expect("a shape section stands");
    let rest = &out[start + "Shape, placeholder name".len()..];
    let section = match rest.find("\nShape, ") {
        Some(next) => &rest[..next],
        None => rest,
    };
    assert_eq!(
        closing_seat_line(section),
        "Judgements read, 0",
        "the placeholder name section's closing stands at zero as the line at the closing seat of its own slice\n{out}"
    );
    assert_eq!(
        closing_prefix(section)
            .lines()
            .filter(|line| *line == "Judgements read, 0")
            .count(),
        1,
        "the placeholder name section's closing stands once among the lines standing before the reading's closing counts in its own slice\n{out}"
    );
    let order = [
        "Shape, bare except",
        "Shape, print call",
        "Shape, mutable default",
        "Shape, placeholder name",
        "Shape, call default",
        "Shape, class attribute",
    ];
    let positions: Vec<usize> = order
        .iter()
        .map(|head| out.find(head).expect("a shape section stands"))
        .collect();
    assert!(
        positions.windows(2).all(|pair| pair[0] < pair[1]),
        "the shape sections stand in their stated order\n{out}"
    );
    let (code, out, _err) = run(&["categories", &path]);
    assert_eq!(code, 0, "categories over the judgement fixture\n{out}");
    assert_eq!(
        closing_block(&out),
        "Sets read, 4\nJudgements read, 10",
        "categories closing over the judgement fixture\n{out}"
    );
    let category_lines: [(&str, &str, usize); 5] = [
        (
            "Category, structure",
            "basket.py, judgement 1, class attribute, set, round 2 set",
            6,
        ),
        (
            "Category, structure",
            "basket.py, judgement 2, call default, set, round 2 set",
            6,
        ),
        (
            "Category, structure",
            "report.py, judgement 1, mutable default, set, round 2 set",
            6,
        ),
        (
            "Category, smell",
            "report.py, judgement 2, bare except, set, round 2 set",
            4,
        ),
        (
            "Category, smell",
            "report.py, judgement 3, print call, set, round 2 set",
            4,
        ),
    ];
    for (head, line, _total) in category_lines {
        let start = out.find(head).expect("a category section stands");
        let rest = &out[start + head.len()..];
        let section = match rest.find("\nCategory, ") {
            Some(next) => &rest[..next],
            None => rest,
        };
        assert_eq!(
            section.matches(line).count(),
            2,
            "the judgement line {line} stands at each standing in its own section\n{out}"
        );
    }
    let category_closings: [(&str, usize); 2] =
        [("Category, structure", 6), ("Category, smell", 4)];
    for (head, total) in category_closings {
        let start = out.find(head).expect("a category section stands");
        let rest = &out[start + head.len()..];
        let section = match rest.find("\nCategory, ") {
            Some(next) => &rest[..next],
            None => rest,
        };
        let closing = format!("Judgements read, {total}");
        assert_eq!(
            closing_seat_line(section),
            closing.as_str(),
            "the {head} section's closing stands as the line at the closing seat of its own slice\n{out}"
        );
        assert_eq!(
            closing_prefix(section)
                .lines()
                .filter(|line| *line == closing.as_str())
                .count(),
            1,
            "the {head} section's closing stands once among the lines standing before the reading's closing counts in its own slice\n{out}"
        );
    }
    assert!(
        out.contains("Category, naming\nNo judgements\nJudgements read, 0\n"),
        "the naming section stands empty\n{out}"
    );
    let start = out
        .find("Category, naming")
        .expect("a category section stands");
    let rest = &out[start + "Category, naming".len()..];
    let section = match rest.find("\nCategory, ") {
        Some(next) => &rest[..next],
        None => rest,
    };
    assert_eq!(
        closing_seat_line(section),
        "Judgements read, 0",
        "the naming section's closing stands at zero as the line at the closing seat of its own slice\n{out}"
    );
    assert_eq!(
        closing_prefix(section)
            .lines()
            .filter(|line| *line == "Judgements read, 0")
            .count(),
        1,
        "the naming section's closing stands once among the lines standing before the reading's closing counts in its own slice\n{out}"
    );
    let (code, out, _err) = run(&["census", &path]);
    assert_eq!(code, 0, "census over the judgement fixture\n{out}");
    let round2_block = "Set, round 2 set\nFiles, 3\nJudgements, 5\n\
        Shape, bare except, 1\nShape, print call, 1\nShape, mutable default, 1\n\
        Shape, placeholder name, 0\nShape, call default, 1\nShape, class attribute, 1\n\
        Borderline, 0\nPattern, near placeholder name, 0\nPattern, broad handler, 0\n\
        Pattern, shared member default, 0\nVerdicts, none recorded";
    assert_eq!(
        out.matches(round2_block).count(),
        2,
        "the round 2 set's census block stands at each standing\n{out}"
    );
    assert_eq!(
        closing_block(&out),
        "Total\nSets, 4\nFiles, 11\nJudgements, 10\n\
            Shape, bare except, 2\nShape, print call, 2\nShape, mutable default, 2\n\
            Shape, placeholder name, 0\nShape, call default, 2\nShape, class attribute, 2\n\
            Borderline, 18\nPattern, near placeholder name, 9\nPattern, broad handler, 4\n\
            Pattern, shared member default, 5\nVerdict lines, stickler 14, clean 2\n\
            Unjudged, 2\nContested, 2",
        "census total over the judgement fixture\n{out}"
    );
    let (code, out, _err) = run(&["verdicts", &path]);
    assert_eq!(code, 0, "verdicts over the judgement fixture\n{out}");
    assert_eq!(
        out.matches("Verdicts, none recorded\nVerdicts read, 0\n")
            .count(),
        2,
        "the round 2 set's section closing stands at each of its standings\n{out}"
    );
    assert!(
        out.contains("Verdicts read, 22\n"),
        "the pilot set's section closing stands\n{out}"
    );
    assert!(
        out.contains("\nVerdicts read, 10\n"),
        "the constructed entry's section closing stands\n{out}"
    );
}

/// One set entry's text with the one file object
/// naming the given file removed by brace matched
/// surgery on the entry text, its remaining file
/// objects standing whole in their standing order
/// in their standing form.
fn entry_without_file(entry: &str, file: &str) -> String {
    let bytes = entry.as_bytes();
    let mut spans = Vec::new();
    let mut i = entry.find("\"files\"").unwrap();
    while bytes[i] != b'[' {
        i += 1;
    }
    i += 1;
    loop {
        while i < bytes.len() && matches!(bytes[i], b' ' | b'\n' | b'\r' | b'\t' | b',') {
            i += 1;
        }
        if i >= bytes.len() || bytes[i] == b']' {
            break;
        }
        assert_eq!(bytes[i], b'{');
        let start = i;
        let mut depth = 0usize;
        let mut in_string = false;
        let mut escaped = false;
        while i < bytes.len() {
            let byte = bytes[i];
            if in_string {
                if escaped {
                    escaped = false;
                } else if byte == b'\\' {
                    escaped = true;
                } else if byte == b'"' {
                    in_string = false;
                }
            } else if byte == b'"' {
                in_string = true;
            } else if byte == b'{' {
                depth += 1;
            } else if byte == b'}' {
                depth -= 1;
                if depth == 0 {
                    i += 1;
                    break;
                }
            }
            i += 1;
        }
        spans.push((start, i));
    }
    let needle = format!("\"file\": \"{file}\"");
    let kept: Vec<&str> = spans
        .iter()
        .filter(|span| !entry[span.0..span.1].contains(&needle))
        .map(|span| &entry[span.0..span.1])
        .collect();
    assert_eq!(
        kept.len(),
        spans.len() - 1,
        "exactly one file object names {file}"
    );
    let separator = &entry[spans[0].1..spans[1].0];
    format!(
        "{}{}{}",
        &entry[..spans[0].0],
        kept.join(separator),
        &entry[spans[spans.len() - 1].1..]
    )
}

/// The pin of CK-49. One collection carrying two
/// judgement bearing set entries each at two
/// standings in interleaved order stands driven
/// over the sixteen collection commands, the
/// first entry holding the two judgement bearing
/// files of the round 2 set entry under its own
/// label and the second standing as the round 2
/// set entry itself, and at each command the
/// closing figures stand asserted whole, the
/// judgement figures standing summed over the
/// entries at the shapes, categories, and census
/// seats, and the lines of the bare except
/// section standing asserted in their standing
/// order. A build that gathers one entry's
/// judgements only at the first standing of its
/// label, that tallies them once per distinct
/// label in the census, that keys its gathering
/// on the fields a judgement line prints without
/// the label, that groups a section's lines by
/// label in place of the standing order, or
/// whose loader skips a repeated entry fails
/// here at the seat it touches, where the pin
/// of CK-48 cannot see the failure, its fixture
/// carrying one judgement bearing entry.
#[test]
fn every_collection_command_counts_the_checker_judgements_of_two_entries_at_each_of_their_standings(
) {
    let dir = temp_dir("repeated-entries-judgements");
    let text = std::fs::read_to_string(root().join("examples/census.json")).unwrap();
    let entries = set_entries(&text);
    let round2 = entry_named(&entries, "round 2 set");
    let alpha = entry_without_file(round2, "tidy.py");
    assert_eq!(alpha.matches("\"label\": \"round 2 set\"").count(), 1);
    let alpha = alpha.replace("\"label\": \"round 2 set\"", "\"label\": \"alpha set\"");
    let path = write(
        &dir,
        "interleaved.json",
        &collection_text(&[&alpha, round2, &alpha, round2]),
    );
    let seven = "Sets read, 4\nFlags read, 0\nFlags with verdicts, 0\n\
        Verdicts read, 0\nChose stickler, 0\nChose clean, 0\nAbstained, 0";
    for command in ["verdicts", "models", "judgements", "grounds", "choices"] {
        let (code, out, _err) = run(&[command, &path]);
        assert_eq!(code, 0, "{command} over the interleaved fixture\n{out}");
        assert_eq!(
            closing_block(&out),
            seven,
            "{command} closing over the interleaved fixture\n{out}"
        );
    }
    let per_file = "Sets read, 4\nFiles read, 0\nFlags read, 0\n\
        Flags with verdicts, 0\nVerdicts read, 0\nChose stickler, 0\n\
        Chose clean, 0\nAbstained, 0";
    for command in ["standings", "states"] {
        let (code, out, _err) = run(&[command, &path]);
        assert_eq!(code, 0, "{command} over the interleaved fixture\n{out}");
        assert_eq!(
            closing_block(&out),
            per_file,
            "{command} closing over the interleaved fixture\n{out}"
        );
    }
    let seats: [(&str, &str); 5] = [
        (
            "flags",
            "Sets read, 4\nFiles read, 0\nFlags read, 0\nContested flags, 0",
        ),
        (
            "files",
            "Sets read, 4\nFiles read, 0\nFlags read, 0\nContested flags, 0",
        ),
        ("pattern", "Sets read, 4\nFlags read, 0\nContested flags, 0"),
        (
            "contested",
            "Sets read, 4\nFlags read, 0\nContested flags, 0\nSets with contested flags, 0",
        ),
        (
            "borderline",
            "Sets standing, 0\nBorderline flags, 0\nSets read, 4",
        ),
    ];
    for (command, block) in seats {
        let (code, out, _err) = run(&[command, &path]);
        assert_eq!(code, 0, "{command} over the interleaved fixture\n{out}");
        assert_eq!(
            closing_block(&out),
            block,
            "{command} closing over the interleaved fixture\n{out}"
        );
    }
    let (code, out, _err) = run(&["outcomes", &path]);
    assert_eq!(code, 0, "outcomes over the interleaved fixture\n{out}");
    assert_eq!(
        closing_block(&out),
        "Sets read, 4\nFlags read, 0\nJudged stickler, 0\nJudged clean, 0\nUnjudged, 0",
        "outcomes closing over the interleaved fixture\n{out}"
    );
    let (code, out, _err) = run(&["shapes", &path]);
    assert_eq!(code, 0, "shapes over the interleaved fixture\n{out}");
    assert_eq!(
        closing_block(&out),
        "Sets read, 4\nJudgements read, 20",
        "shapes closing over the interleaved fixture\n{out}"
    );
    let shape_lines: [(&str, &str, usize); 10] = [
        (
            "Shape, bare except",
            "report.py, judgement 2, smell, set, alpha set",
            4,
        ),
        (
            "Shape, bare except",
            "report.py, judgement 2, smell, set, round 2 set",
            4,
        ),
        (
            "Shape, print call",
            "report.py, judgement 3, smell, set, alpha set",
            4,
        ),
        (
            "Shape, print call",
            "report.py, judgement 3, smell, set, round 2 set",
            4,
        ),
        (
            "Shape, mutable default",
            "report.py, judgement 1, structure, set, alpha set",
            4,
        ),
        (
            "Shape, mutable default",
            "report.py, judgement 1, structure, set, round 2 set",
            4,
        ),
        (
            "Shape, call default",
            "basket.py, judgement 2, structure, set, alpha set",
            4,
        ),
        (
            "Shape, call default",
            "basket.py, judgement 2, structure, set, round 2 set",
            4,
        ),
        (
            "Shape, class attribute",
            "basket.py, judgement 1, structure, set, alpha set",
            4,
        ),
        (
            "Shape, class attribute",
            "basket.py, judgement 1, structure, set, round 2 set",
            4,
        ),
    ];
    for (head, line, _total) in shape_lines {
        let start = out.find(head).expect("a shape section stands");
        let rest = &out[start + head.len()..];
        let section = match rest.find("\nShape, ") {
            Some(next) => &rest[..next],
            None => rest,
        };
        assert_eq!(
            section.matches(line).count(),
            2,
            "the judgement line {line} stands at each standing in its own section\n{out}"
        );
    }
    let shape_closings: [(&str, usize); 5] = [
        ("Shape, bare except", 4),
        ("Shape, print call", 4),
        ("Shape, mutable default", 4),
        ("Shape, call default", 4),
        ("Shape, class attribute", 4),
    ];
    for (head, total) in shape_closings {
        let start = out.find(head).expect("a shape section stands");
        let rest = &out[start + head.len()..];
        let section = match rest.find("\nShape, ") {
            Some(next) => &rest[..next],
            None => rest,
        };
        let closing = format!("Judgements read, {total}");
        assert_eq!(
            closing_seat_line(section),
            closing.as_str(),
            "the {head} section's closing stands as the line at the closing seat of its own slice\n{out}"
        );
        assert_eq!(
            closing_prefix(section)
                .lines()
                .filter(|line| *line == closing.as_str())
                .count(),
            1,
            "the {head} section's closing stands once among the lines standing before the reading's closing counts in its own slice\n{out}"
        );
    }
    assert!(
        out.contains("Shape, placeholder name\nNo judgements\nJudgements read, 0\n"),
        "the placeholder name section stands empty\n{out}"
    );
    let start = out
        .find("Shape, placeholder name")
        .expect("a shape section stands");
    let rest = &out[start + "Shape, placeholder name".len()..];
    let section = match rest.find("\nShape, ") {
        Some(next) => &rest[..next],
        None => rest,
    };
    assert_eq!(
        closing_seat_line(section),
        "Judgements read, 0",
        "the placeholder name section's closing stands at zero as the line at the closing seat of its own slice\n{out}"
    );
    assert_eq!(
        closing_prefix(section)
            .lines()
            .filter(|line| *line == "Judgements read, 0")
            .count(),
        1,
        "the placeholder name section's closing stands once among the lines standing before the reading's closing counts in its own slice\n{out}"
    );
    let order = [
        "Shape, bare except",
        "Shape, print call",
        "Shape, mutable default",
        "Shape, placeholder name",
        "Shape, call default",
        "Shape, class attribute",
    ];
    let positions: Vec<usize> = order
        .iter()
        .map(|head| out.find(head).expect("a shape section stands"))
        .collect();
    assert!(
        positions.windows(2).all(|pair| pair[0] < pair[1]),
        "the shape sections stand in their stated order\n{out}"
    );
    let start = out
        .find("Shape, bare except")
        .expect("a shape section stands");
    let rest = &out[start..];
    let section = match rest.find("\nShape, ") {
        Some(next) => &rest[..next],
        None => rest,
    };
    let lines: Vec<&str> = section
        .lines()
        .filter(|line| line.starts_with("report.py"))
        .collect();
    assert_eq!(
        lines,
        vec![
            "report.py, judgement 2, smell, set, alpha set",
            "report.py, judgement 2, smell, set, round 2 set",
            "report.py, judgement 2, smell, set, alpha set",
            "report.py, judgement 2, smell, set, round 2 set",
        ],
        "the bare except section's lines stand in standing order across the two labels\n{out}"
    );
    let (code, out, _err) = run(&["categories", &path]);
    assert_eq!(code, 0, "categories over the interleaved fixture\n{out}");
    assert_eq!(
        closing_block(&out),
        "Sets read, 4\nJudgements read, 20",
        "categories closing over the interleaved fixture\n{out}"
    );
    let category_lines: [(&str, &str, usize); 10] = [
        (
            "Category, structure",
            "basket.py, judgement 1, class attribute, set, alpha set",
            12,
        ),
        (
            "Category, structure",
            "basket.py, judgement 1, class attribute, set, round 2 set",
            12,
        ),
        (
            "Category, structure",
            "basket.py, judgement 2, call default, set, alpha set",
            12,
        ),
        (
            "Category, structure",
            "basket.py, judgement 2, call default, set, round 2 set",
            12,
        ),
        (
            "Category, structure",
            "report.py, judgement 1, mutable default, set, alpha set",
            12,
        ),
        (
            "Category, structure",
            "report.py, judgement 1, mutable default, set, round 2 set",
            12,
        ),
        (
            "Category, smell",
            "report.py, judgement 2, bare except, set, alpha set",
            8,
        ),
        (
            "Category, smell",
            "report.py, judgement 2, bare except, set, round 2 set",
            8,
        ),
        (
            "Category, smell",
            "report.py, judgement 3, print call, set, alpha set",
            8,
        ),
        (
            "Category, smell",
            "report.py, judgement 3, print call, set, round 2 set",
            8,
        ),
    ];
    for (head, line, _total) in category_lines {
        let start = out.find(head).expect("a category section stands");
        let rest = &out[start + head.len()..];
        let section = match rest.find("\nCategory, ") {
            Some(next) => &rest[..next],
            None => rest,
        };
        assert_eq!(
            section.matches(line).count(),
            2,
            "the judgement line {line} stands at each standing in its own section\n{out}"
        );
    }
    let category_closings: [(&str, usize); 2] =
        [("Category, structure", 12), ("Category, smell", 8)];
    for (head, total) in category_closings {
        let start = out.find(head).expect("a category section stands");
        let rest = &out[start + head.len()..];
        let section = match rest.find("\nCategory, ") {
            Some(next) => &rest[..next],
            None => rest,
        };
        let closing = format!("Judgements read, {total}");
        assert_eq!(
            closing_seat_line(section),
            closing.as_str(),
            "the {head} section's closing stands as the line at the closing seat of its own slice\n{out}"
        );
        assert_eq!(
            closing_prefix(section)
                .lines()
                .filter(|line| *line == closing.as_str())
                .count(),
            1,
            "the {head} section's closing stands once among the lines standing before the reading's closing counts in its own slice\n{out}"
        );
    }
    assert!(
        out.contains("Category, naming\nNo judgements\nJudgements read, 0\n"),
        "the naming section stands empty\n{out}"
    );
    let start = out
        .find("Category, naming")
        .expect("a category section stands");
    let rest = &out[start + "Category, naming".len()..];
    let section = match rest.find("\nCategory, ") {
        Some(next) => &rest[..next],
        None => rest,
    };
    assert_eq!(
        closing_seat_line(section),
        "Judgements read, 0",
        "the naming section's closing stands at zero as the line at the closing seat of its own slice\n{out}"
    );
    assert_eq!(
        closing_prefix(section)
            .lines()
            .filter(|line| *line == "Judgements read, 0")
            .count(),
        1,
        "the naming section's closing stands once among the lines standing before the reading's closing counts in its own slice\n{out}"
    );
    let start = out
        .find("Category, smell")
        .expect("a category section stands");
    let rest = &out[start..];
    let section = match rest.find("\nCategory, ") {
        Some(next) => &rest[..next],
        None => rest,
    };
    let lines: Vec<&str> = section
        .lines()
        .filter(|line| line.starts_with("report.py"))
        .collect();
    assert_eq!(
        lines,
        vec![
            "report.py, judgement 2, bare except, set, alpha set",
            "report.py, judgement 3, print call, set, alpha set",
            "report.py, judgement 2, bare except, set, round 2 set",
            "report.py, judgement 3, print call, set, round 2 set",
            "report.py, judgement 2, bare except, set, alpha set",
            "report.py, judgement 3, print call, set, alpha set",
            "report.py, judgement 2, bare except, set, round 2 set",
            "report.py, judgement 3, print call, set, round 2 set",
        ],
        "the smell section's lines stand in standing order across the two labels\n{out}"
    );
    let (code, out, _err) = run(&["census", &path]);
    assert_eq!(code, 0, "census over the interleaved fixture\n{out}");
    let alpha_block = "Set, alpha set\nFiles, 2\nJudgements, 5\n\
        Shape, bare except, 1\nShape, print call, 1\nShape, mutable default, 1\n\
        Shape, placeholder name, 0\nShape, call default, 1\nShape, class attribute, 1\n\
        Borderline, 0\nPattern, near placeholder name, 0\nPattern, broad handler, 0\n\
        Pattern, shared member default, 0\nVerdicts, none recorded";
    assert_eq!(
        out.matches(alpha_block).count(),
        2,
        "the alpha set's census block stands at each standing\n{out}"
    );
    let round2_block = "Set, round 2 set\nFiles, 3\nJudgements, 5\n\
        Shape, bare except, 1\nShape, print call, 1\nShape, mutable default, 1\n\
        Shape, placeholder name, 0\nShape, call default, 1\nShape, class attribute, 1\n\
        Borderline, 0\nPattern, near placeholder name, 0\nPattern, broad handler, 0\n\
        Pattern, shared member default, 0\nVerdicts, none recorded";
    assert_eq!(
        out.matches(round2_block).count(),
        2,
        "the round 2 set's census block stands at each standing\n{out}"
    );
    assert_eq!(
        closing_block(&out),
        "Total\nSets, 4\nFiles, 10\nJudgements, 20\n\
            Shape, bare except, 4\nShape, print call, 4\nShape, mutable default, 4\n\
            Shape, placeholder name, 0\nShape, call default, 4\nShape, class attribute, 4\n\
            Borderline, 0\nPattern, near placeholder name, 0\nPattern, broad handler, 0\n\
            Pattern, shared member default, 0\nVerdicts, none recorded",
        "census total over the interleaved fixture\n{out}"
    );
    let (code, out, _err) = run(&["verdicts", &path]);
    assert_eq!(code, 0, "verdicts over the interleaved fixture\n{out}");
    assert_eq!(
        out.matches("Verdicts, none recorded\nVerdicts read, 0\n")
            .count(),
        4,
        "each entry's section closing stands at each of its standings\n{out}"
    );
}

/// The pin of CK-50. One collection carrying two
/// distinct judgement bearing set entries under
/// one label, each at two standings in interleaved
/// order, stands driven over the sixteen collection
/// commands, the first entry holding the two
/// judgement bearing files of the round 2 set entry
/// and the second holding its one judgement bearing
/// file beside its judgement free file, and at each
/// command the closing figures stand asserted whole,
/// the judgement figures standing as each entry's
/// own at the shapes, categories, and census seats,
/// the four census blocks standing asserted in the
/// order the sets stand in the collection, and the
/// lines of the categories sections standing
/// asserted in their standing order. A build that
/// reads one entry's judgements at another entry's
/// standing under the label they share, at the
/// shapes gathering, at the categories gathering, or
/// at the census tally, that walks the census
/// standings grouped or permuted so its blocks part
/// from the order the collection states them in,
/// that tallies a collection once per distinct
/// label, that gathers a set's judgements only at
/// the first standing of its label, or whose loader
/// skips a repeated entry fails here at the seat it
/// touches, where the pin of CK-49 cannot see the
/// failure, its fixture carrying one entry under
/// each label.
#[test]
fn every_collection_command_counts_the_checker_judgements_of_two_distinct_entries_standing_under_one_label(
) {
    let dir = temp_dir("shared-label-judgements");
    let text = std::fs::read_to_string(root().join("examples/census.json")).unwrap();
    let entries = set_entries(&text);
    let round2 = entry_named(&entries, "round 2 set");
    let first = entry_without_file(round2, "tidy.py");
    assert_eq!(first.matches("\"label\": \"round 2 set\"").count(), 1);
    let first = first.replace("\"label\": \"round 2 set\"", "\"label\": \"shared set\"");
    let second = entry_without_file(round2, "basket.py");
    assert_eq!(second.matches("\"label\": \"round 2 set\"").count(), 1);
    let second = second.replace("\"label\": \"round 2 set\"", "\"label\": \"shared set\"");
    let path = write(
        &dir,
        "shared.json",
        &collection_text(&[&first, &second, &first, &second]),
    );
    let seven = "Sets read, 4\nFlags read, 0\nFlags with verdicts, 0\n\
        Verdicts read, 0\nChose stickler, 0\nChose clean, 0\nAbstained, 0";
    for command in ["verdicts", "models", "judgements", "grounds", "choices"] {
        let (code, out, _err) = run(&[command, &path]);
        assert_eq!(code, 0, "{command} over the shared label fixture\n{out}");
        assert_eq!(
            closing_block(&out),
            seven,
            "{command} closing over the shared label fixture\n{out}"
        );
    }
    let per_file = "Sets read, 4\nFiles read, 0\nFlags read, 0\n\
        Flags with verdicts, 0\nVerdicts read, 0\nChose stickler, 0\n\
        Chose clean, 0\nAbstained, 0";
    for command in ["standings", "states"] {
        let (code, out, _err) = run(&[command, &path]);
        assert_eq!(code, 0, "{command} over the shared label fixture\n{out}");
        assert_eq!(
            closing_block(&out),
            per_file,
            "{command} closing over the shared label fixture\n{out}"
        );
    }
    let seats: [(&str, &str); 5] = [
        (
            "flags",
            "Sets read, 4\nFiles read, 0\nFlags read, 0\nContested flags, 0",
        ),
        (
            "files",
            "Sets read, 4\nFiles read, 0\nFlags read, 0\nContested flags, 0",
        ),
        ("pattern", "Sets read, 4\nFlags read, 0\nContested flags, 0"),
        (
            "contested",
            "Sets read, 4\nFlags read, 0\nContested flags, 0\nSets with contested flags, 0",
        ),
        (
            "borderline",
            "Sets standing, 0\nBorderline flags, 0\nSets read, 4",
        ),
    ];
    for (command, block) in seats {
        let (code, out, _err) = run(&[command, &path]);
        assert_eq!(code, 0, "{command} over the shared label fixture\n{out}");
        assert_eq!(
            closing_block(&out),
            block,
            "{command} closing over the shared label fixture\n{out}"
        );
    }
    let (code, out, _err) = run(&["outcomes", &path]);
    assert_eq!(code, 0, "outcomes over the shared label fixture\n{out}");
    assert_eq!(
        closing_block(&out),
        "Sets read, 4\nFlags read, 0\nJudged stickler, 0\nJudged clean, 0\nUnjudged, 0",
        "outcomes closing over the shared label fixture\n{out}"
    );
    let (code, out, _err) = run(&["shapes", &path]);
    assert_eq!(code, 0, "shapes over the shared label fixture\n{out}");
    assert_eq!(
        closing_block(&out),
        "Sets read, 4\nJudgements read, 16",
        "shapes closing over the shared label fixture\n{out}"
    );
    let shape_lines: [(&str, &str, usize, usize); 5] = [
        (
            "Shape, bare except",
            "report.py, judgement 2, smell, set, shared set",
            4,
            4,
        ),
        (
            "Shape, print call",
            "report.py, judgement 3, smell, set, shared set",
            4,
            4,
        ),
        (
            "Shape, mutable default",
            "report.py, judgement 1, structure, set, shared set",
            4,
            4,
        ),
        (
            "Shape, call default",
            "basket.py, judgement 2, structure, set, shared set",
            2,
            2,
        ),
        (
            "Shape, class attribute",
            "basket.py, judgement 1, structure, set, shared set",
            2,
            2,
        ),
    ];
    for (head, line, count, _total) in shape_lines {
        let start = out.find(head).expect("a shape section stands");
        let rest = &out[start + head.len()..];
        let section = match rest.find("\nShape, ") {
            Some(next) => &rest[..next],
            None => rest,
        };
        assert_eq!(
            section.matches(line).count(),
            count,
            "the judgement line {line} stands at each standing of its entry in its own section\n{out}"
        );
    }
    let shape_closings: [(&str, usize); 5] = [
        ("Shape, bare except", 4),
        ("Shape, print call", 4),
        ("Shape, mutable default", 4),
        ("Shape, call default", 2),
        ("Shape, class attribute", 2),
    ];
    for (head, total) in shape_closings {
        let start = out.find(head).expect("a shape section stands");
        let rest = &out[start + head.len()..];
        let section = match rest.find("\nShape, ") {
            Some(next) => &rest[..next],
            None => rest,
        };
        let closing = format!("Judgements read, {total}");
        assert_eq!(
            closing_seat_line(section),
            closing.as_str(),
            "the {head} section's closing stands as the line at the closing seat of its own slice\n{out}"
        );
        assert_eq!(
            closing_prefix(section)
                .lines()
                .filter(|line| *line == closing.as_str())
                .count(),
            1,
            "the {head} section's closing stands once among the lines standing before the reading's closing counts in its own slice\n{out}"
        );
    }
    assert!(
        out.contains("Shape, placeholder name\nNo judgements\nJudgements read, 0\n"),
        "the placeholder name section stands empty\n{out}"
    );
    let start = out
        .find("Shape, placeholder name")
        .expect("a shape section stands");
    let rest = &out[start + "Shape, placeholder name".len()..];
    let section = match rest.find("\nShape, ") {
        Some(next) => &rest[..next],
        None => rest,
    };
    assert_eq!(
        closing_seat_line(section),
        "Judgements read, 0",
        "the placeholder name section's closing stands at zero as the line at the closing seat of its own slice\n{out}"
    );
    assert_eq!(
        closing_prefix(section)
            .lines()
            .filter(|line| *line == "Judgements read, 0")
            .count(),
        1,
        "the placeholder name section's closing stands once among the lines standing before the reading's closing counts in its own slice\n{out}"
    );
    let order = [
        "Shape, bare except",
        "Shape, print call",
        "Shape, mutable default",
        "Shape, placeholder name",
        "Shape, call default",
        "Shape, class attribute",
    ];
    let positions: Vec<usize> = order
        .iter()
        .map(|head| out.find(head).expect("a shape section stands"))
        .collect();
    assert!(
        positions.windows(2).all(|pair| pair[0] < pair[1]),
        "the shape sections stand in their stated order\n{out}"
    );
    let (code, out, _err) = run(&["categories", &path]);
    assert_eq!(code, 0, "categories over the shared label fixture\n{out}");
    assert_eq!(
        closing_block(&out),
        "Sets read, 4\nJudgements read, 16",
        "categories closing over the shared label fixture\n{out}"
    );
    let category_lines: [(&str, &str, usize, usize); 5] = [
        (
            "Category, structure",
            "basket.py, judgement 1, class attribute, set, shared set",
            2,
            8,
        ),
        (
            "Category, structure",
            "basket.py, judgement 2, call default, set, shared set",
            2,
            8,
        ),
        (
            "Category, structure",
            "report.py, judgement 1, mutable default, set, shared set",
            4,
            8,
        ),
        (
            "Category, smell",
            "report.py, judgement 2, bare except, set, shared set",
            4,
            8,
        ),
        (
            "Category, smell",
            "report.py, judgement 3, print call, set, shared set",
            4,
            8,
        ),
    ];
    for (head, line, count, _total) in category_lines {
        let start = out.find(head).expect("a category section stands");
        let rest = &out[start + head.len()..];
        let section = match rest.find("\nCategory, ") {
            Some(next) => &rest[..next],
            None => rest,
        };
        assert_eq!(
            section.matches(line).count(),
            count,
            "the judgement line {line} stands at each standing of its entry in its own section\n{out}"
        );
    }
    let category_closings: [(&str, usize); 2] =
        [("Category, structure", 8), ("Category, smell", 8)];
    for (head, total) in category_closings {
        let start = out.find(head).expect("a category section stands");
        let rest = &out[start + head.len()..];
        let section = match rest.find("\nCategory, ") {
            Some(next) => &rest[..next],
            None => rest,
        };
        let closing = format!("Judgements read, {total}");
        assert_eq!(
            closing_seat_line(section),
            closing.as_str(),
            "the {head} section's closing stands as the line at the closing seat of its own slice\n{out}"
        );
        assert_eq!(
            closing_prefix(section)
                .lines()
                .filter(|line| *line == closing.as_str())
                .count(),
            1,
            "the {head} section's closing stands once among the lines standing before the reading's closing counts in its own slice\n{out}"
        );
    }
    assert!(
        out.contains("Category, naming\nNo judgements\nJudgements read, 0\n"),
        "the naming section stands empty\n{out}"
    );
    let start = out
        .find("Category, naming")
        .expect("a category section stands");
    let rest = &out[start + "Category, naming".len()..];
    let section = match rest.find("\nCategory, ") {
        Some(next) => &rest[..next],
        None => rest,
    };
    assert_eq!(
        closing_seat_line(section),
        "Judgements read, 0",
        "the naming section's closing stands at zero as the line at the closing seat of its own slice\n{out}"
    );
    assert_eq!(
        closing_prefix(section)
            .lines()
            .filter(|line| *line == "Judgements read, 0")
            .count(),
        1,
        "the naming section's closing stands once among the lines standing before the reading's closing counts in its own slice\n{out}"
    );
    let start = out
        .find("Category, structure")
        .expect("a category section stands");
    let rest = &out[start..];
    let section = match rest.find("\nCategory, ") {
        Some(next) => &rest[..next],
        None => rest,
    };
    let lines: Vec<&str> = section
        .lines()
        .filter(|line| line.contains(", judgement "))
        .collect();
    assert_eq!(
        lines,
        vec![
            "basket.py, judgement 1, class attribute, set, shared set",
            "basket.py, judgement 2, call default, set, shared set",
            "report.py, judgement 1, mutable default, set, shared set",
            "report.py, judgement 1, mutable default, set, shared set",
            "basket.py, judgement 1, class attribute, set, shared set",
            "basket.py, judgement 2, call default, set, shared set",
            "report.py, judgement 1, mutable default, set, shared set",
            "report.py, judgement 1, mutable default, set, shared set",
        ],
        "the structure section's lines stand in standing order across the two entries\n{out}"
    );
    let start = out
        .find("Category, smell")
        .expect("a category section stands");
    let rest = &out[start..];
    let section = match rest.find("\nCategory, ") {
        Some(next) => &rest[..next],
        None => rest,
    };
    let lines: Vec<&str> = section
        .lines()
        .filter(|line| line.contains(", judgement "))
        .collect();
    assert_eq!(
        lines,
        vec![
            "report.py, judgement 2, bare except, set, shared set",
            "report.py, judgement 3, print call, set, shared set",
            "report.py, judgement 2, bare except, set, shared set",
            "report.py, judgement 3, print call, set, shared set",
            "report.py, judgement 2, bare except, set, shared set",
            "report.py, judgement 3, print call, set, shared set",
            "report.py, judgement 2, bare except, set, shared set",
            "report.py, judgement 3, print call, set, shared set",
        ],
        "the smell section's lines stand in standing order across the two entries\n{out}"
    );
    let (code, out, _err) = run(&["census", &path]);
    assert_eq!(code, 0, "census over the shared label fixture\n{out}");
    let first_block = "Set, shared set\nFiles, 2\nJudgements, 5\n\
        Shape, bare except, 1\nShape, print call, 1\nShape, mutable default, 1\n\
        Shape, placeholder name, 0\nShape, call default, 1\nShape, class attribute, 1\n\
        Borderline, 0\nPattern, near placeholder name, 0\nPattern, broad handler, 0\n\
        Pattern, shared member default, 0\nVerdicts, none recorded";
    assert_eq!(
        out.matches(first_block).count(),
        2,
        "the first entry's census block stands at each of its standings\n{out}"
    );
    let second_block = "Set, shared set\nFiles, 2\nJudgements, 3\n\
        Shape, bare except, 1\nShape, print call, 1\nShape, mutable default, 1\n\
        Shape, placeholder name, 0\nShape, call default, 0\nShape, class attribute, 0\n\
        Borderline, 0\nPattern, near placeholder name, 0\nPattern, broad handler, 0\n\
        Pattern, shared member default, 0\nVerdicts, none recorded";
    assert_eq!(
        out.matches(second_block).count(),
        2,
        "the second entry's census block stands at each of its standings\n{out}"
    );
    let blocks_in_order = [first_block, second_block, first_block, second_block];
    let mut rest = out.as_str();
    let mut blocks_stand_in_order = true;
    for block in blocks_in_order {
        match rest.find(block) {
            Some(found) => rest = &rest[found + block.len()..],
            None => {
                blocks_stand_in_order = false;
                break;
            }
        }
    }
    assert!(
        blocks_stand_in_order,
        "the census blocks stand in the order the sets stand in the collection, \
            first, second, first, second\n{out}"
    );
    assert_eq!(
        closing_block(&out),
        "Total\nSets, 4\nFiles, 8\nJudgements, 16\n\
            Shape, bare except, 4\nShape, print call, 4\nShape, mutable default, 4\n\
            Shape, placeholder name, 0\nShape, call default, 2\nShape, class attribute, 2\n\
            Borderline, 0\nPattern, near placeholder name, 0\nPattern, broad handler, 0\n\
            Pattern, shared member default, 0\nVerdicts, none recorded",
        "census total over the shared label fixture\n{out}"
    );
    let (code, out, _err) = run(&["verdicts", &path]);
    assert_eq!(code, 0, "verdicts over the shared label fixture\n{out}");
    assert_eq!(
        out.matches("Verdicts, none recorded\nVerdicts read, 0\n")
            .count(),
        4,
        "each entry's section closing stands at each of its standings\n{out}"
    );
}

/// The pin of CK-51. One collection carrying two
/// judgement bearing set entries each at two
/// standings in interleaved order under their own
/// labels stands driven over the sixteen collection
/// commands, the first entry holding the two
/// judgement bearing files of the round 2 set entry
/// under its own label and the second standing as
/// the round 2 set entry itself, and at each command
/// the closing figures stand asserted whole, the
/// judgement lines of each shape section and of the
/// categories sections standing asserted in their
/// standing order whole, and the four census blocks
/// standing asserted in the order the standings
/// stand. A census walk that groups the block of a
/// standing with the blocks of its label mates, at
/// the renderer or at the builder, a gathering that
/// orders the lines of one section by label in place
/// of the standing order, at the structure section
/// of the categories reading or at a section of the
/// shapes reading beside the bare except section,
/// or a walk that groups the census blocks by their
/// tallies fails here at the seat it touches, where
/// the pin of CK-49 cannot see the failure, its
/// census assertions standing at occurrence counts
/// and its order assertions standing at the bare
/// except and smell sections alone, and where the
/// pin of CK-50 cannot see the label keyed failures,
/// its fixture carrying one label, over which every
/// grouping by label is the identity.
#[test]
fn every_collection_command_prints_the_checker_judgements_of_two_entries_in_standing_order_at_each_of_their_standings(
) {
    let dir = temp_dir("repeated-entries-standing-order");
    let text = std::fs::read_to_string(root().join("examples/census.json")).unwrap();
    let entries = set_entries(&text);
    let round2 = entry_named(&entries, "round 2 set");
    let alpha = entry_without_file(round2, "tidy.py");
    assert_eq!(alpha.matches("\"label\": \"round 2 set\"").count(), 1);
    let alpha = alpha.replace("\"label\": \"round 2 set\"", "\"label\": \"alpha set\"");
    let path = write(
        &dir,
        "interleaved.json",
        &collection_text(&[&alpha, round2, &alpha, round2]),
    );
    let seven = "Sets read, 4\nFlags read, 0\nFlags with verdicts, 0\n\
        Verdicts read, 0\nChose stickler, 0\nChose clean, 0\nAbstained, 0";
    for command in ["verdicts", "models", "judgements", "grounds", "choices"] {
        let (code, out, _err) = run(&[command, &path]);
        assert_eq!(code, 0, "{command} over the interleaved fixture\n{out}");
        assert_eq!(
            closing_block(&out),
            seven,
            "{command} closing over the interleaved fixture\n{out}"
        );
    }
    let per_file = "Sets read, 4\nFiles read, 0\nFlags read, 0\n\
        Flags with verdicts, 0\nVerdicts read, 0\nChose stickler, 0\n\
        Chose clean, 0\nAbstained, 0";
    for command in ["standings", "states"] {
        let (code, out, _err) = run(&[command, &path]);
        assert_eq!(code, 0, "{command} over the interleaved fixture\n{out}");
        assert_eq!(
            closing_block(&out),
            per_file,
            "{command} closing over the interleaved fixture\n{out}"
        );
    }
    let seats: [(&str, &str); 5] = [
        (
            "flags",
            "Sets read, 4\nFiles read, 0\nFlags read, 0\nContested flags, 0",
        ),
        (
            "files",
            "Sets read, 4\nFiles read, 0\nFlags read, 0\nContested flags, 0",
        ),
        ("pattern", "Sets read, 4\nFlags read, 0\nContested flags, 0"),
        (
            "contested",
            "Sets read, 4\nFlags read, 0\nContested flags, 0\nSets with contested flags, 0",
        ),
        (
            "borderline",
            "Sets standing, 0\nBorderline flags, 0\nSets read, 4",
        ),
    ];
    for (command, block) in seats {
        let (code, out, _err) = run(&[command, &path]);
        assert_eq!(code, 0, "{command} over the interleaved fixture\n{out}");
        assert_eq!(
            closing_block(&out),
            block,
            "{command} closing over the interleaved fixture\n{out}"
        );
    }
    let (code, out, _err) = run(&["outcomes", &path]);
    assert_eq!(code, 0, "outcomes over the interleaved fixture\n{out}");
    assert_eq!(
        closing_block(&out),
        "Sets read, 4\nFlags read, 0\nJudged stickler, 0\nJudged clean, 0\nUnjudged, 0",
        "outcomes closing over the interleaved fixture\n{out}"
    );
    let (code, out, _err) = run(&["shapes", &path]);
    assert_eq!(code, 0, "shapes over the interleaved fixture\n{out}");
    assert_eq!(
        closing_block(&out),
        "Sets read, 4\nJudgements read, 20",
        "shapes closing over the interleaved fixture\n{out}"
    );
    let order = [
        "Shape, bare except",
        "Shape, print call",
        "Shape, mutable default",
        "Shape, placeholder name",
        "Shape, call default",
        "Shape, class attribute",
    ];
    let positions: Vec<usize> = order
        .iter()
        .map(|head| out.find(head).expect("a shape section stands"))
        .collect();
    assert!(
        positions.windows(2).all(|pair| pair[0] < pair[1]),
        "the shape sections stand in their stated order\n{out}"
    );
    assert!(
        out.contains("Shape, placeholder name\nNo judgements\nJudgements read, 0\n"),
        "the placeholder name section stands empty\n{out}"
    );
    let start = out
        .find("Shape, placeholder name")
        .expect("a shape section stands");
    let rest = &out[start..];
    let section = match rest.find("\nShape, ") {
        Some(next) => &rest[..next],
        None => rest,
    };
    assert_eq!(
        closing_seat_line(section),
        "Judgements read, 0",
        "the placeholder name section's closing stands at zero as the line at the closing seat of its own slice\n{out}"
    );
    assert_eq!(
        closing_prefix(section)
            .lines()
            .filter(|line| *line == "Judgements read, 0")
            .count(),
        1,
        "the placeholder name section's closing stands once among the lines standing before the reading's closing counts in its own slice\n{out}"
    );
    let shape_sections: [(&str, Vec<&str>); 5] = [
        (
            "Shape, bare except",
            vec![
                "report.py, judgement 2, smell, set, alpha set",
                "report.py, judgement 2, smell, set, round 2 set",
                "report.py, judgement 2, smell, set, alpha set",
                "report.py, judgement 2, smell, set, round 2 set",
            ],
        ),
        (
            "Shape, print call",
            vec![
                "report.py, judgement 3, smell, set, alpha set",
                "report.py, judgement 3, smell, set, round 2 set",
                "report.py, judgement 3, smell, set, alpha set",
                "report.py, judgement 3, smell, set, round 2 set",
            ],
        ),
        (
            "Shape, mutable default",
            vec![
                "report.py, judgement 1, structure, set, alpha set",
                "report.py, judgement 1, structure, set, round 2 set",
                "report.py, judgement 1, structure, set, alpha set",
                "report.py, judgement 1, structure, set, round 2 set",
            ],
        ),
        (
            "Shape, call default",
            vec![
                "basket.py, judgement 2, structure, set, alpha set",
                "basket.py, judgement 2, structure, set, round 2 set",
                "basket.py, judgement 2, structure, set, alpha set",
                "basket.py, judgement 2, structure, set, round 2 set",
            ],
        ),
        (
            "Shape, class attribute",
            vec![
                "basket.py, judgement 1, structure, set, alpha set",
                "basket.py, judgement 1, structure, set, round 2 set",
                "basket.py, judgement 1, structure, set, alpha set",
                "basket.py, judgement 1, structure, set, round 2 set",
            ],
        ),
    ];
    for (head, expected) in shape_sections {
        let start = out.find(head).expect("a shape section stands");
        let rest = &out[start..];
        let section = match rest.find("\nShape, ") {
            Some(next) => &rest[..next],
            None => rest,
        };
        let lines: Vec<&str> = section
            .lines()
            .filter(|line| line.contains(", judgement "))
            .collect();
        assert_eq!(
            lines, expected,
            "the {head} section's lines stand in standing order across the two labels\n{out}"
        );
        let closing = format!("Judgements read, {}", expected.len());
        assert_eq!(
            closing_seat_line(section),
            closing.as_str(),
            "the {head} section's closing stands as the line at the closing seat of its own slice\n{out}"
        );
        assert_eq!(
            closing_prefix(section)
                .lines()
                .filter(|line| *line == closing.as_str())
                .count(),
            1,
            "the {head} section's closing stands once among the lines standing before the reading's closing counts in its own slice\n{out}"
        );
    }
    let (code, out, _err) = run(&["categories", &path]);
    assert_eq!(code, 0, "categories over the interleaved fixture\n{out}");
    assert_eq!(
        closing_block(&out),
        "Sets read, 4\nJudgements read, 20",
        "categories closing over the interleaved fixture\n{out}"
    );
    assert!(
        out.contains("Category, naming\nNo judgements\nJudgements read, 0\n"),
        "the naming section stands empty\n{out}"
    );
    let start = out
        .find("Category, naming")
        .expect("a category section stands");
    let rest = &out[start..];
    let section = match rest.find("\nCategory, ") {
        Some(next) => &rest[..next],
        None => rest,
    };
    assert_eq!(
        closing_seat_line(section),
        "Judgements read, 0",
        "the naming section's closing stands at zero as the line at the closing seat of its own slice\n{out}"
    );
    assert_eq!(
        closing_prefix(section)
            .lines()
            .filter(|line| *line == "Judgements read, 0")
            .count(),
        1,
        "the naming section's closing stands once among the lines standing before the reading's closing counts in its own slice\n{out}"
    );
    let start = out
        .find("Category, structure")
        .expect("a category section stands");
    let rest = &out[start..];
    let section = match rest.find("\nCategory, ") {
        Some(next) => &rest[..next],
        None => rest,
    };
    let lines: Vec<&str> = section
        .lines()
        .filter(|line| line.contains(", judgement "))
        .collect();
    assert_eq!(
        lines,
        vec![
            "basket.py, judgement 1, class attribute, set, alpha set",
            "basket.py, judgement 2, call default, set, alpha set",
            "report.py, judgement 1, mutable default, set, alpha set",
            "basket.py, judgement 1, class attribute, set, round 2 set",
            "basket.py, judgement 2, call default, set, round 2 set",
            "report.py, judgement 1, mutable default, set, round 2 set",
            "basket.py, judgement 1, class attribute, set, alpha set",
            "basket.py, judgement 2, call default, set, alpha set",
            "report.py, judgement 1, mutable default, set, alpha set",
            "basket.py, judgement 1, class attribute, set, round 2 set",
            "basket.py, judgement 2, call default, set, round 2 set",
            "report.py, judgement 1, mutable default, set, round 2 set",
        ],
        "the structure section's lines stand in standing order across the two labels\n{out}"
    );
    assert_eq!(
        closing_seat_line(section),
        "Judgements read, 12",
        "the structure section's closing stands as the line at the closing seat of its own slice\n{out}"
    );
    assert_eq!(
        closing_prefix(section)
            .lines()
            .filter(|line| *line == "Judgements read, 12")
            .count(),
        1,
        "the structure section's closing stands once among the lines standing before the reading's closing counts in its own slice\n{out}"
    );
    let start = out
        .find("Category, smell")
        .expect("a category section stands");
    let rest = &out[start..];
    let section = match rest.find("\nCategory, ") {
        Some(next) => &rest[..next],
        None => rest,
    };
    let lines: Vec<&str> = section
        .lines()
        .filter(|line| line.contains(", judgement "))
        .collect();
    assert_eq!(
        lines,
        vec![
            "report.py, judgement 2, bare except, set, alpha set",
            "report.py, judgement 3, print call, set, alpha set",
            "report.py, judgement 2, bare except, set, round 2 set",
            "report.py, judgement 3, print call, set, round 2 set",
            "report.py, judgement 2, bare except, set, alpha set",
            "report.py, judgement 3, print call, set, alpha set",
            "report.py, judgement 2, bare except, set, round 2 set",
            "report.py, judgement 3, print call, set, round 2 set",
        ],
        "the smell section's lines stand in standing order across the two labels\n{out}"
    );
    assert_eq!(
        closing_seat_line(section),
        "Judgements read, 8",
        "the smell section's closing stands as the line at the closing seat of its own slice\n{out}"
    );
    assert_eq!(
        closing_prefix(section)
            .lines()
            .filter(|line| *line == "Judgements read, 8")
            .count(),
        1,
        "the smell section's closing stands once among the lines standing before the reading's closing counts in its own slice\n{out}"
    );
    let (code, out, _err) = run(&["census", &path]);
    assert_eq!(code, 0, "census over the interleaved fixture\n{out}");
    let alpha_block = "Set, alpha set\nFiles, 2\nJudgements, 5\n\
        Shape, bare except, 1\nShape, print call, 1\nShape, mutable default, 1\n\
        Shape, placeholder name, 0\nShape, call default, 1\nShape, class attribute, 1\n\
        Borderline, 0\nPattern, near placeholder name, 0\nPattern, broad handler, 0\n\
        Pattern, shared member default, 0\nVerdicts, none recorded";
    assert_eq!(
        out.matches(alpha_block).count(),
        2,
        "the alpha set's census block stands at each standing\n{out}"
    );
    let round2_block = "Set, round 2 set\nFiles, 3\nJudgements, 5\n\
        Shape, bare except, 1\nShape, print call, 1\nShape, mutable default, 1\n\
        Shape, placeholder name, 0\nShape, call default, 1\nShape, class attribute, 1\n\
        Borderline, 0\nPattern, near placeholder name, 0\nPattern, broad handler, 0\n\
        Pattern, shared member default, 0\nVerdicts, none recorded";
    assert_eq!(
        out.matches(round2_block).count(),
        2,
        "the round 2 set's census block stands at each standing\n{out}"
    );
    let blocks_in_order = [alpha_block, round2_block, alpha_block, round2_block];
    let mut rest = out.as_str();
    let mut blocks_stand_in_order = true;
    for block in blocks_in_order {
        match rest.find(block) {
            Some(found) => rest = &rest[found + block.len()..],
            None => {
                blocks_stand_in_order = false;
                break;
            }
        }
    }
    assert!(
        blocks_stand_in_order,
        "the census blocks stand in the order the sets stand in the collection, \
            first, second, first, second\n{out}"
    );
    assert_eq!(
        closing_block(&out),
        "Total\nSets, 4\nFiles, 10\nJudgements, 20\n\
            Shape, bare except, 4\nShape, print call, 4\nShape, mutable default, 4\n\
            Shape, placeholder name, 0\nShape, call default, 4\nShape, class attribute, 4\n\
            Borderline, 0\nPattern, near placeholder name, 0\nPattern, broad handler, 0\n\
            Pattern, shared member default, 0\nVerdicts, none recorded",
        "census total over the interleaved fixture\n{out}"
    );
    let (code, out, _err) = run(&["verdicts", &path]);
    assert_eq!(code, 0, "verdicts over the interleaved fixture\n{out}");
    assert_eq!(
        out.matches("Verdicts, none recorded\nVerdicts read, 0\n")
            .count(),
        4,
        "each entry's section closing stands at each of its standings\n{out}"
    );
}

/// The pin of CK-52. One collection carrying two
/// judgement bearing set entries each at two
/// standings in interleaved order under their own
/// labels stands driven over the sixteen collection
/// commands, the first entry holding the one
/// judgement bearing file of the round 2 set entry
/// beside that entry's judgement free file carrying
/// a placeholder name judgement under its own label
/// and the second standing as the round 2 set entry
/// itself with the placeholder name judgement
/// standing in that same file, and at each command
/// the closing figures stand asserted whole, the
/// judgement lines of the placeholder name section
/// of the shapes reading and of the naming section
/// of the categories reading standing asserted in
/// their standing order whole beside the lines of
/// every other section that carries a line, and the
/// census blocks standing asserted in the order the
/// standings stand. A gathering that orders the
/// lines of the placeholder name section or of the
/// naming section by label in place of the standing
/// order fails here at the seat it touches, where
/// the pins of CK-49, CK-50, and CK-51 cannot see
/// the failure, their fixtures carrying no
/// placeholder name judgement in any file, so each
/// of the two sections stands in its no judgements
/// form over every fixture those pins drive and no
/// line stands in either section for a pin to
/// order.
#[test]
fn every_collection_command_prints_the_placeholder_name_judgements_of_two_entries_in_standing_order_at_each_of_their_standings(
) {
    let dir = temp_dir("placeholder-name-standings");
    let text = std::fs::read_to_string(root().join("examples/census.json")).unwrap();
    let entries = set_entries(&text);
    let round2 = entry_named(&entries, "round 2 set");
    assert_eq!(round2.matches("+    logger.debug(total)").count(), 1);
    let restated = round2.replace("+    logger.debug(total)", "+    thing = []");
    assert_eq!(restated.matches("+    thing = []").count(), 1);
    let alpha = entry_without_file(&restated, "basket.py");
    assert_eq!(alpha.matches("\"label\": \"round 2 set\"").count(), 1);
    let alpha = alpha.replace("\"label\": \"round 2 set\"", "\"label\": \"alpha set\"");
    let path = write(
        &dir,
        "interleaved.json",
        &collection_text(&[&alpha, &restated, &alpha, &restated]),
    );
    let seven = "Sets read, 4\nFlags read, 0\nFlags with verdicts, 0\n\
        Verdicts read, 0\nChose stickler, 0\nChose clean, 0\nAbstained, 0";
    for command in ["verdicts", "models", "judgements", "grounds", "choices"] {
        let (code, out, _err) = run(&[command, &path]);
        assert_eq!(code, 0, "{command} over the interleaved fixture\n{out}");
        assert_eq!(
            closing_block(&out),
            seven,
            "{command} closing over the interleaved fixture\n{out}"
        );
    }
    let per_file = "Sets read, 4\nFiles read, 0\nFlags read, 0\n\
        Flags with verdicts, 0\nVerdicts read, 0\nChose stickler, 0\n\
        Chose clean, 0\nAbstained, 0";
    for command in ["standings", "states"] {
        let (code, out, _err) = run(&[command, &path]);
        assert_eq!(code, 0, "{command} over the interleaved fixture\n{out}");
        assert_eq!(
            closing_block(&out),
            per_file,
            "{command} closing over the interleaved fixture\n{out}"
        );
    }
    let seats: [(&str, &str); 5] = [
        (
            "flags",
            "Sets read, 4\nFiles read, 0\nFlags read, 0\nContested flags, 0",
        ),
        (
            "files",
            "Sets read, 4\nFiles read, 0\nFlags read, 0\nContested flags, 0",
        ),
        ("pattern", "Sets read, 4\nFlags read, 0\nContested flags, 0"),
        (
            "contested",
            "Sets read, 4\nFlags read, 0\nContested flags, 0\nSets with contested flags, 0",
        ),
        (
            "borderline",
            "Sets standing, 0\nBorderline flags, 0\nSets read, 4",
        ),
    ];
    for (command, block) in seats {
        let (code, out, _err) = run(&[command, &path]);
        assert_eq!(code, 0, "{command} over the interleaved fixture\n{out}");
        assert_eq!(
            closing_block(&out),
            block,
            "{command} closing over the interleaved fixture\n{out}"
        );
    }
    let (code, out, _err) = run(&["outcomes", &path]);
    assert_eq!(code, 0, "outcomes over the interleaved fixture\n{out}");
    assert_eq!(
        closing_block(&out),
        "Sets read, 4\nFlags read, 0\nJudged stickler, 0\nJudged clean, 0\nUnjudged, 0",
        "outcomes closing over the interleaved fixture\n{out}"
    );
    let (code, out, _err) = run(&["shapes", &path]);
    assert_eq!(code, 0, "shapes over the interleaved fixture\n{out}");
    assert_eq!(
        closing_block(&out),
        "Sets read, 4\nJudgements read, 20",
        "shapes closing over the interleaved fixture\n{out}"
    );
    let order = [
        "Shape, bare except",
        "Shape, print call",
        "Shape, mutable default",
        "Shape, placeholder name",
        "Shape, call default",
        "Shape, class attribute",
    ];
    let positions: Vec<usize> = order
        .iter()
        .map(|head| out.find(head).expect("a shape section stands"))
        .collect();
    assert!(
        positions.windows(2).all(|pair| pair[0] < pair[1]),
        "the shape sections stand in their stated order\n{out}"
    );
    let shape_sections: [(&str, Vec<&str>); 6] = [
        (
            "Shape, bare except",
            vec![
                "report.py, judgement 2, smell, set, alpha set",
                "report.py, judgement 2, smell, set, round 2 set",
                "report.py, judgement 2, smell, set, alpha set",
                "report.py, judgement 2, smell, set, round 2 set",
            ],
        ),
        (
            "Shape, print call",
            vec![
                "report.py, judgement 3, smell, set, alpha set",
                "report.py, judgement 3, smell, set, round 2 set",
                "report.py, judgement 3, smell, set, alpha set",
                "report.py, judgement 3, smell, set, round 2 set",
            ],
        ),
        (
            "Shape, mutable default",
            vec![
                "report.py, judgement 1, structure, set, alpha set",
                "report.py, judgement 1, structure, set, round 2 set",
                "report.py, judgement 1, structure, set, alpha set",
                "report.py, judgement 1, structure, set, round 2 set",
            ],
        ),
        (
            "Shape, placeholder name",
            vec![
                "tidy.py, judgement 1, naming, set, alpha set",
                "tidy.py, judgement 1, naming, set, round 2 set",
                "tidy.py, judgement 1, naming, set, alpha set",
                "tidy.py, judgement 1, naming, set, round 2 set",
            ],
        ),
        (
            "Shape, call default",
            vec![
                "basket.py, judgement 2, structure, set, round 2 set",
                "basket.py, judgement 2, structure, set, round 2 set",
            ],
        ),
        (
            "Shape, class attribute",
            vec![
                "basket.py, judgement 1, structure, set, round 2 set",
                "basket.py, judgement 1, structure, set, round 2 set",
            ],
        ),
    ];
    for (head, expected) in shape_sections {
        let start = out.find(head).expect("a shape section stands");
        let rest = &out[start..];
        let section = match rest.find("\nShape, ") {
            Some(next) => &rest[..next],
            None => rest,
        };
        let lines: Vec<&str> = section
            .lines()
            .filter(|line| line.contains(", judgement "))
            .collect();
        assert_eq!(
            lines, expected,
            "the {head} section's lines stand in standing order across the two labels\n{out}"
        );
        let closing = format!("Judgements read, {}", expected.len());
        assert_eq!(
            closing_seat_line(section),
            closing.as_str(),
            "the {head} section's closing stands as the line at the closing seat of its own slice\n{out}"
        );
        assert_eq!(
            closing_prefix(section)
                .lines()
                .filter(|line| *line == closing.as_str())
                .count(),
            1,
            "the {head} section's closing stands once among the lines standing before the reading's closing counts in its own slice\n{out}"
        );
    }
    let (code, out, _err) = run(&["categories", &path]);
    assert_eq!(code, 0, "categories over the interleaved fixture\n{out}");
    assert_eq!(
        closing_block(&out),
        "Sets read, 4\nJudgements read, 20",
        "categories closing over the interleaved fixture\n{out}"
    );
    let start = out
        .find("Category, naming")
        .expect("a category section stands");
    let rest = &out[start..];
    let section = match rest.find("\nCategory, ") {
        Some(next) => &rest[..next],
        None => rest,
    };
    let lines: Vec<&str> = section
        .lines()
        .filter(|line| line.contains(", judgement "))
        .collect();
    assert_eq!(
        lines,
        vec![
            "tidy.py, judgement 1, placeholder name, set, alpha set",
            "tidy.py, judgement 1, placeholder name, set, round 2 set",
            "tidy.py, judgement 1, placeholder name, set, alpha set",
            "tidy.py, judgement 1, placeholder name, set, round 2 set",
        ],
        "the naming section's lines stand in standing order across the two labels\n{out}"
    );
    assert_eq!(
        closing_seat_line(section),
        "Judgements read, 4",
        "the naming section's closing stands as the line at the closing seat of its own slice\n{out}"
    );
    assert_eq!(
        closing_prefix(section)
            .lines()
            .filter(|line| *line == "Judgements read, 4")
            .count(),
        1,
        "the naming section's closing stands once among the lines standing before the reading's closing counts in its own slice\n{out}"
    );
    let start = out
        .find("Category, structure")
        .expect("a category section stands");
    let rest = &out[start..];
    let section = match rest.find("\nCategory, ") {
        Some(next) => &rest[..next],
        None => rest,
    };
    let lines: Vec<&str> = section
        .lines()
        .filter(|line| line.contains(", judgement "))
        .collect();
    assert_eq!(
        lines,
        vec![
            "report.py, judgement 1, mutable default, set, alpha set",
            "basket.py, judgement 1, class attribute, set, round 2 set",
            "basket.py, judgement 2, call default, set, round 2 set",
            "report.py, judgement 1, mutable default, set, round 2 set",
            "report.py, judgement 1, mutable default, set, alpha set",
            "basket.py, judgement 1, class attribute, set, round 2 set",
            "basket.py, judgement 2, call default, set, round 2 set",
            "report.py, judgement 1, mutable default, set, round 2 set",
        ],
        "the structure section's lines stand in standing order across the two labels\n{out}"
    );
    assert_eq!(
        closing_seat_line(section),
        "Judgements read, 8",
        "the structure section's closing stands as the line at the closing seat of its own slice\n{out}"
    );
    assert_eq!(
        closing_prefix(section)
            .lines()
            .filter(|line| *line == "Judgements read, 8")
            .count(),
        1,
        "the structure section's closing stands once among the lines standing before the reading's closing counts in its own slice\n{out}"
    );
    let start = out
        .find("Category, smell")
        .expect("a category section stands");
    let rest = &out[start..];
    let section = match rest.find("\nCategory, ") {
        Some(next) => &rest[..next],
        None => rest,
    };
    let lines: Vec<&str> = section
        .lines()
        .filter(|line| line.contains(", judgement "))
        .collect();
    assert_eq!(
        lines,
        vec![
            "report.py, judgement 2, bare except, set, alpha set",
            "report.py, judgement 3, print call, set, alpha set",
            "report.py, judgement 2, bare except, set, round 2 set",
            "report.py, judgement 3, print call, set, round 2 set",
            "report.py, judgement 2, bare except, set, alpha set",
            "report.py, judgement 3, print call, set, alpha set",
            "report.py, judgement 2, bare except, set, round 2 set",
            "report.py, judgement 3, print call, set, round 2 set",
        ],
        "the smell section's lines stand in standing order across the two labels\n{out}"
    );
    assert_eq!(
        closing_seat_line(section),
        "Judgements read, 8",
        "the smell section's closing stands as the line at the closing seat of its own slice\n{out}"
    );
    assert_eq!(
        closing_prefix(section)
            .lines()
            .filter(|line| *line == "Judgements read, 8")
            .count(),
        1,
        "the smell section's closing stands once among the lines standing before the reading's closing counts in its own slice\n{out}"
    );
    let (code, out, _err) = run(&["census", &path]);
    assert_eq!(code, 0, "census over the interleaved fixture\n{out}");
    let alpha_block = "Set, alpha set\nFiles, 2\nJudgements, 4\n\
        Shape, bare except, 1\nShape, print call, 1\nShape, mutable default, 1\n\
        Shape, placeholder name, 1\nShape, call default, 0\nShape, class attribute, 0\n\
        Borderline, 0\nPattern, near placeholder name, 0\nPattern, broad handler, 0\n\
        Pattern, shared member default, 0\nVerdicts, none recorded";
    assert_eq!(
        out.matches(alpha_block).count(),
        2,
        "the alpha set's census block stands at each standing\n{out}"
    );
    let round2_block = "Set, round 2 set\nFiles, 3\nJudgements, 6\n\
        Shape, bare except, 1\nShape, print call, 1\nShape, mutable default, 1\n\
        Shape, placeholder name, 1\nShape, call default, 1\nShape, class attribute, 1\n\
        Borderline, 0\nPattern, near placeholder name, 0\nPattern, broad handler, 0\n\
        Pattern, shared member default, 0\nVerdicts, none recorded";
    assert_eq!(
        out.matches(round2_block).count(),
        2,
        "the round 2 set's census block stands at each standing\n{out}"
    );
    let blocks_in_order = [alpha_block, round2_block, alpha_block, round2_block];
    let mut rest = out.as_str();
    let mut blocks_stand_in_order = true;
    for block in blocks_in_order {
        match rest.find(block) {
            Some(found) => rest = &rest[found + block.len()..],
            None => {
                blocks_stand_in_order = false;
                break;
            }
        }
    }
    assert!(
        blocks_stand_in_order,
        "the census blocks stand in the order the sets stand in the collection, \
            first, second, first, second\n{out}"
    );
    assert_eq!(
        closing_block(&out),
        "Total\nSets, 4\nFiles, 10\nJudgements, 20\n\
            Shape, bare except, 4\nShape, print call, 4\nShape, mutable default, 4\n\
            Shape, placeholder name, 4\nShape, call default, 2\nShape, class attribute, 2\n\
            Borderline, 0\nPattern, near placeholder name, 0\nPattern, broad handler, 0\n\
            Pattern, shared member default, 0\nVerdicts, none recorded",
        "census total over the interleaved fixture\n{out}"
    );
    let (code, out, _err) = run(&["verdicts", &path]);
    assert_eq!(code, 0, "verdicts over the interleaved fixture\n{out}");
    assert_eq!(
        out.matches("Verdicts, none recorded\nVerdicts read, 0\n")
            .count(),
        4,
        "each entry's section closing stands at each of its standings\n{out}"
    );
}

/// The pin of CK-53. One collection carrying two
/// judgement bearing set entries each at two
/// standings in interleaved order under their own
/// labels stands driven over the sixteen collection
/// commands, the first entry holding the one
/// judgement bearing file of the round 2 set entry
/// beside that entry's judgement free file under its
/// own label and the second standing as the round 2
/// set entry itself, the placeholder name judgements
/// of the fixture standing in two files, in the
/// judgement free file and in the one judgement
/// bearing file in place of its print call judgement,
/// and at each command the closing figures stand
/// asserted whole, the judgement lines of the
/// placeholder name section of the shapes reading
/// and of the naming section of the categories
/// reading standing asserted in their standing order
/// whole beside the lines of every other section
/// that carries a line, and the census blocks
/// standing asserted in the order the standings
/// stand. A gathering that orders the lines of the
/// placeholder name section or of the naming section
/// by file name in place of the standing order fails
/// here at the seat it touches, where the pin of
/// CK-52 cannot see the failure, its fixture seating
/// every placeholder name judgement in tidy.py alone
/// so the ordering stands as the identity over it,
/// and the pins of CK-49, CK-50, and CK-51 cannot
/// see it, their fixtures carrying no placeholder
/// name judgement in any file, so each of the two
/// sections stands in its no judgements form over
/// every fixture those pins drive and no line stands
/// in either section for a pin to order.
#[test]
fn every_collection_command_prints_the_placeholder_name_judgements_of_two_files_in_standing_order_at_each_of_their_standings(
) {
    let dir = temp_dir("placeholder-name-two-files");
    let text = std::fs::read_to_string(root().join("examples/census.json")).unwrap();
    let entries = set_entries(&text);
    let round2 = entry_named(&entries, "round 2 set");
    assert_eq!(round2.matches("+    logger.debug(total)").count(), 1);
    let restated = round2.replace("+    logger.debug(total)", "+    thing = []");
    assert_eq!(restated.matches("+    thing = []").count(), 1);
    assert_eq!(restated.matches("+        print(total)").count(), 1);
    let restated = restated.replace("+        print(total)", "+        thing = []");
    assert_eq!(restated.matches("+        thing = []").count(), 1);
    assert_eq!(restated.matches("+        print(total)").count(), 0);
    let alpha = entry_without_file(&restated, "basket.py");
    assert_eq!(alpha.matches("\"label\": \"round 2 set\"").count(), 1);
    let alpha = alpha.replace("\"label\": \"round 2 set\"", "\"label\": \"alpha set\"");
    let path = write(
        &dir,
        "interleaved.json",
        &collection_text(&[&alpha, &restated, &alpha, &restated]),
    );
    let seven = "Sets read, 4\nFlags read, 0\nFlags with verdicts, 0\n\
        Verdicts read, 0\nChose stickler, 0\nChose clean, 0\nAbstained, 0";
    for command in ["verdicts", "models", "judgements", "grounds", "choices"] {
        let (code, out, _err) = run(&[command, &path]);
        assert_eq!(code, 0, "{command} over the interleaved fixture\n{out}");
        assert_eq!(
            closing_block(&out),
            seven,
            "{command} closing over the interleaved fixture\n{out}"
        );
    }
    let per_file = "Sets read, 4\nFiles read, 0\nFlags read, 0\n\
        Flags with verdicts, 0\nVerdicts read, 0\nChose stickler, 0\n\
        Chose clean, 0\nAbstained, 0";
    for command in ["standings", "states"] {
        let (code, out, _err) = run(&[command, &path]);
        assert_eq!(code, 0, "{command} over the interleaved fixture\n{out}");
        assert_eq!(
            closing_block(&out),
            per_file,
            "{command} closing over the interleaved fixture\n{out}"
        );
    }
    let seats: [(&str, &str); 5] = [
        (
            "flags",
            "Sets read, 4\nFiles read, 0\nFlags read, 0\nContested flags, 0",
        ),
        (
            "files",
            "Sets read, 4\nFiles read, 0\nFlags read, 0\nContested flags, 0",
        ),
        ("pattern", "Sets read, 4\nFlags read, 0\nContested flags, 0"),
        (
            "contested",
            "Sets read, 4\nFlags read, 0\nContested flags, 0\nSets with contested flags, 0",
        ),
        (
            "borderline",
            "Sets standing, 0\nBorderline flags, 0\nSets read, 4",
        ),
    ];
    for (command, block) in seats {
        let (code, out, _err) = run(&[command, &path]);
        assert_eq!(code, 0, "{command} over the interleaved fixture\n{out}");
        assert_eq!(
            closing_block(&out),
            block,
            "{command} closing over the interleaved fixture\n{out}"
        );
    }
    let (code, out, _err) = run(&["outcomes", &path]);
    assert_eq!(code, 0, "outcomes over the interleaved fixture\n{out}");
    assert_eq!(
        closing_block(&out),
        "Sets read, 4\nFlags read, 0\nJudged stickler, 0\nJudged clean, 0\nUnjudged, 0",
        "outcomes closing over the interleaved fixture\n{out}"
    );
    let (code, out, _err) = run(&["shapes", &path]);
    assert_eq!(code, 0, "shapes over the interleaved fixture\n{out}");
    assert_eq!(
        closing_block(&out),
        "Sets read, 4\nJudgements read, 20",
        "shapes closing over the interleaved fixture\n{out}"
    );
    let order = [
        "Shape, bare except",
        "Shape, print call",
        "Shape, mutable default",
        "Shape, placeholder name",
        "Shape, call default",
        "Shape, class attribute",
    ];
    let positions: Vec<usize> = order
        .iter()
        .map(|head| out.find(head).expect("a shape section stands"))
        .collect();
    assert!(
        positions.windows(2).all(|pair| pair[0] < pair[1]),
        "the shape sections stand in their stated order\n{out}"
    );
    let shape_sections: [(&str, Vec<&str>); 6] = [
        (
            "Shape, bare except",
            vec![
                "report.py, judgement 2, smell, set, alpha set",
                "report.py, judgement 2, smell, set, round 2 set",
                "report.py, judgement 2, smell, set, alpha set",
                "report.py, judgement 2, smell, set, round 2 set",
            ],
        ),
        ("Shape, print call", vec![]),
        (
            "Shape, mutable default",
            vec![
                "report.py, judgement 1, structure, set, alpha set",
                "report.py, judgement 1, structure, set, round 2 set",
                "report.py, judgement 1, structure, set, alpha set",
                "report.py, judgement 1, structure, set, round 2 set",
            ],
        ),
        (
            "Shape, placeholder name",
            vec![
                "report.py, judgement 3, naming, set, alpha set",
                "tidy.py, judgement 1, naming, set, alpha set",
                "report.py, judgement 3, naming, set, round 2 set",
                "tidy.py, judgement 1, naming, set, round 2 set",
                "report.py, judgement 3, naming, set, alpha set",
                "tidy.py, judgement 1, naming, set, alpha set",
                "report.py, judgement 3, naming, set, round 2 set",
                "tidy.py, judgement 1, naming, set, round 2 set",
            ],
        ),
        (
            "Shape, call default",
            vec![
                "basket.py, judgement 2, structure, set, round 2 set",
                "basket.py, judgement 2, structure, set, round 2 set",
            ],
        ),
        (
            "Shape, class attribute",
            vec![
                "basket.py, judgement 1, structure, set, round 2 set",
                "basket.py, judgement 1, structure, set, round 2 set",
            ],
        ),
    ];
    for (head, expected) in shape_sections {
        let start = out.find(head).expect("a shape section stands");
        let rest = &out[start..];
        let section = match rest.find("\nShape, ") {
            Some(next) => &rest[..next],
            None => rest,
        };
        let lines: Vec<&str> = section
            .lines()
            .filter(|line| line.contains(", judgement "))
            .collect();
        assert_eq!(
            lines, expected,
            "the {head} section's lines stand in standing order across the two labels\n{out}"
        );
        let closing = format!("Judgements read, {}", expected.len());
        assert_eq!(
            closing_seat_line(section),
            closing.as_str(),
            "the {head} section's closing stands as the line at the closing seat of its own slice\n{out}"
        );
        assert_eq!(
            closing_prefix(section)
                .lines()
                .filter(|line| *line == closing.as_str())
                .count(),
            1,
            "the {head} section's closing stands once among the lines standing before the reading's closing counts in its own slice\n{out}"
        );
    }
    let (code, out, _err) = run(&["categories", &path]);
    assert_eq!(code, 0, "categories over the interleaved fixture\n{out}");
    assert_eq!(
        closing_block(&out),
        "Sets read, 4\nJudgements read, 20",
        "categories closing over the interleaved fixture\n{out}"
    );
    let start = out
        .find("Category, naming")
        .expect("a category section stands");
    let rest = &out[start..];
    let section = match rest.find("\nCategory, ") {
        Some(next) => &rest[..next],
        None => rest,
    };
    let lines: Vec<&str> = section
        .lines()
        .filter(|line| line.contains(", judgement "))
        .collect();
    assert_eq!(
        lines,
        vec![
            "report.py, judgement 3, placeholder name, set, alpha set",
            "tidy.py, judgement 1, placeholder name, set, alpha set",
            "report.py, judgement 3, placeholder name, set, round 2 set",
            "tidy.py, judgement 1, placeholder name, set, round 2 set",
            "report.py, judgement 3, placeholder name, set, alpha set",
            "tidy.py, judgement 1, placeholder name, set, alpha set",
            "report.py, judgement 3, placeholder name, set, round 2 set",
            "tidy.py, judgement 1, placeholder name, set, round 2 set",
        ],
        "the naming section's lines stand in standing order across the two labels\n{out}"
    );
    assert_eq!(
        closing_seat_line(section),
        "Judgements read, 8",
        "the naming section's closing stands as the line at the closing seat of its own slice\n{out}"
    );
    assert_eq!(
        closing_prefix(section)
            .lines()
            .filter(|line| *line == "Judgements read, 8")
            .count(),
        1,
        "the naming section's closing stands once among the lines standing before the reading's closing counts in its own slice\n{out}"
    );
    let start = out
        .find("Category, structure")
        .expect("a category section stands");
    let rest = &out[start..];
    let section = match rest.find("\nCategory, ") {
        Some(next) => &rest[..next],
        None => rest,
    };
    let lines: Vec<&str> = section
        .lines()
        .filter(|line| line.contains(", judgement "))
        .collect();
    assert_eq!(
        lines,
        vec![
            "report.py, judgement 1, mutable default, set, alpha set",
            "basket.py, judgement 1, class attribute, set, round 2 set",
            "basket.py, judgement 2, call default, set, round 2 set",
            "report.py, judgement 1, mutable default, set, round 2 set",
            "report.py, judgement 1, mutable default, set, alpha set",
            "basket.py, judgement 1, class attribute, set, round 2 set",
            "basket.py, judgement 2, call default, set, round 2 set",
            "report.py, judgement 1, mutable default, set, round 2 set",
        ],
        "the structure section's lines stand in standing order across the two labels\n{out}"
    );
    assert_eq!(
        closing_seat_line(section),
        "Judgements read, 8",
        "the structure section's closing stands as the line at the closing seat of its own slice\n{out}"
    );
    assert_eq!(
        closing_prefix(section)
            .lines()
            .filter(|line| *line == "Judgements read, 8")
            .count(),
        1,
        "the structure section's closing stands once among the lines standing before the reading's closing counts in its own slice\n{out}"
    );
    let start = out
        .find("Category, smell")
        .expect("a category section stands");
    let rest = &out[start..];
    let section = match rest.find("\nCategory, ") {
        Some(next) => &rest[..next],
        None => rest,
    };
    let lines: Vec<&str> = section
        .lines()
        .filter(|line| line.contains(", judgement "))
        .collect();
    assert_eq!(
        lines,
        vec![
            "report.py, judgement 2, bare except, set, alpha set",
            "report.py, judgement 2, bare except, set, round 2 set",
            "report.py, judgement 2, bare except, set, alpha set",
            "report.py, judgement 2, bare except, set, round 2 set",
        ],
        "the smell section's lines stand in standing order across the two labels\n{out}"
    );
    assert_eq!(
        closing_seat_line(section),
        "Judgements read, 4",
        "the smell section's closing stands as the line at the closing seat of its own slice\n{out}"
    );
    assert_eq!(
        closing_prefix(section)
            .lines()
            .filter(|line| *line == "Judgements read, 4")
            .count(),
        1,
        "the smell section's closing stands once among the lines standing before the reading's closing counts in its own slice\n{out}"
    );
    let (code, out, _err) = run(&["census", &path]);
    assert_eq!(code, 0, "census over the interleaved fixture\n{out}");
    let alpha_block = "Set, alpha set\nFiles, 2\nJudgements, 4\n\
        Shape, bare except, 1\nShape, print call, 0\nShape, mutable default, 1\n\
        Shape, placeholder name, 2\nShape, call default, 0\nShape, class attribute, 0\n\
        Borderline, 0\nPattern, near placeholder name, 0\nPattern, broad handler, 0\n\
        Pattern, shared member default, 0\nVerdicts, none recorded";
    assert_eq!(
        out.matches(alpha_block).count(),
        2,
        "the alpha set's census block stands at each standing\n{out}"
    );
    let round2_block = "Set, round 2 set\nFiles, 3\nJudgements, 6\n\
        Shape, bare except, 1\nShape, print call, 0\nShape, mutable default, 1\n\
        Shape, placeholder name, 2\nShape, call default, 1\nShape, class attribute, 1\n\
        Borderline, 0\nPattern, near placeholder name, 0\nPattern, broad handler, 0\n\
        Pattern, shared member default, 0\nVerdicts, none recorded";
    assert_eq!(
        out.matches(round2_block).count(),
        2,
        "the round 2 set's census block stands at each standing\n{out}"
    );
    let blocks_in_order = [alpha_block, round2_block, alpha_block, round2_block];
    let mut rest = out.as_str();
    let mut blocks_stand_in_order = true;
    for block in blocks_in_order {
        match rest.find(block) {
            Some(found) => rest = &rest[found + block.len()..],
            None => {
                blocks_stand_in_order = false;
                break;
            }
        }
    }
    assert!(
        blocks_stand_in_order,
        "the census blocks stand in the order the sets stand in the collection, \
            first, second, first, second\n{out}"
    );
    assert_eq!(
        closing_block(&out),
        "Total\nSets, 4\nFiles, 10\nJudgements, 20\n\
            Shape, bare except, 4\nShape, print call, 0\nShape, mutable default, 4\n\
            Shape, placeholder name, 8\nShape, call default, 2\nShape, class attribute, 2\n\
            Borderline, 0\nPattern, near placeholder name, 0\nPattern, broad handler, 0\n\
            Pattern, shared member default, 0\nVerdicts, none recorded",
        "census total over the interleaved fixture\n{out}"
    );
    let (code, out, _err) = run(&["verdicts", &path]);
    assert_eq!(code, 0, "verdicts over the interleaved fixture\n{out}");
    assert_eq!(
        out.matches("Verdicts, none recorded\nVerdicts read, 0\n")
            .count(),
        4,
        "each entry's section closing stands at each of its standings\n{out}"
    );
}

/// The pin of CK-54. One collection carrying two
/// judgement bearing set entries each at two
/// standings in interleaved order under their own
/// labels stands driven over the sixteen collection
/// commands, the first entry holding the one
/// judgement bearing file of the round 2 set entry
/// beside that entry's judgement free file under its
/// own label and the second standing as the round 2
/// set entry itself, the print call judgements of
/// the fixture standing in two files, in the one
/// judgement bearing file and in the judgement free
/// file as an assignment of a print call's result
/// to a placeholder name, and the mutable default
/// and call default judgements of the fixture each
/// standing in two files, the def line of the one
/// judgement bearing file carrying a call default
/// beside its mutable default and the def line of
/// the round 2 entry's second judgement bearing
/// file carrying a mutable default beside its call
/// default, and at each command the closing figures
/// stand asserted whole, the judgement lines of the
/// print call, mutable default and call default
/// sections of the shapes reading and of the smell
/// section of the categories reading standing
/// asserted in their standing order whole beside
/// the lines of every other section, and the census
/// blocks standing asserted in the order the
/// standings stand. A gathering that orders the
/// lines of any of the three shapes sections by
/// file name or by judgement number, or the lines
/// of the smell section by file name, in place of
/// the standing order fails here at the seat it
/// touches, where the pins of CK-49, CK-50, CK-51,
/// CK-52, and CK-53 cannot see the failure, their
/// fixtures seating the lines of the three shapes
/// sections in one file and at one judgement number
/// and the lines of the smell section in one file,
/// so each ordering stands as the identity over
/// every fixture those pins drive, and the golden
/// pins over the census collection cannot see it,
/// that collection carrying one line at each of the
/// three shapes sections and two lines at the smell
/// section, all in one file.
#[test]
fn every_collection_command_prints_the_print_call_mutable_default_and_call_default_judgements_of_two_files_in_standing_order_at_each_of_their_standings(
) {
    let dir = temp_dir("print-call-two-files");
    let text = std::fs::read_to_string(root().join("examples/census.json")).unwrap();
    let entries = set_entries(&text);
    let round2 = entry_named(&entries, "round 2 set");
    assert_eq!(round2.matches("+    def stamp(self, at=now())").count(), 1);
    let restated = round2.replace(
        "+    def stamp(self, at=now())",
        "+    def stamp(self, at=now(), tags=[])",
    );
    assert_eq!(
        restated
            .matches("+    def stamp(self, at=now(), tags=[])")
            .count(),
        1
    );
    assert_eq!(
        restated.matches("+def render(total, history=[])").count(),
        1
    );
    let restated = restated.replace(
        "+def render(total, history=[])",
        "+def render(total, history=[], at=now())",
    );
    assert_eq!(
        restated
            .matches("+def render(total, history=[], at=now())")
            .count(),
        1
    );
    assert_eq!(restated.matches("+    logger.debug(total)").count(), 1);
    let restated = restated.replace("+    logger.debug(total)", "+    thing = print(total)");
    assert_eq!(restated.matches("+    thing = print(total)").count(), 1);
    let alpha = entry_without_file(&restated, "basket.py");
    assert_eq!(alpha.matches("\"label\": \"round 2 set\"").count(), 1);
    let alpha = alpha.replace("\"label\": \"round 2 set\"", "\"label\": \"alpha set\"");
    let path = write(
        &dir,
        "interleaved.json",
        &collection_text(&[&alpha, &restated, &alpha, &restated]),
    );
    let seven = "Sets read, 4\nFlags read, 0\nFlags with verdicts, 0\n\
        Verdicts read, 0\nChose stickler, 0\nChose clean, 0\nAbstained, 0";
    for command in ["verdicts", "models", "judgements", "grounds", "choices"] {
        let (code, out, _err) = run(&[command, &path]);
        assert_eq!(code, 0, "{command} over the interleaved fixture\n{out}");
        assert_eq!(
            closing_block(&out),
            seven,
            "{command} closing over the interleaved fixture\n{out}"
        );
    }
    let per_file = "Sets read, 4\nFiles read, 0\nFlags read, 0\n\
        Flags with verdicts, 0\nVerdicts read, 0\nChose stickler, 0\n\
        Chose clean, 0\nAbstained, 0";
    for command in ["standings", "states"] {
        let (code, out, _err) = run(&[command, &path]);
        assert_eq!(code, 0, "{command} over the interleaved fixture\n{out}");
        assert_eq!(
            closing_block(&out),
            per_file,
            "{command} closing over the interleaved fixture\n{out}"
        );
    }
    let seats: [(&str, &str); 5] = [
        (
            "flags",
            "Sets read, 4\nFiles read, 0\nFlags read, 0\nContested flags, 0",
        ),
        (
            "files",
            "Sets read, 4\nFiles read, 0\nFlags read, 0\nContested flags, 0",
        ),
        ("pattern", "Sets read, 4\nFlags read, 0\nContested flags, 0"),
        (
            "contested",
            "Sets read, 4\nFlags read, 0\nContested flags, 0\nSets with contested flags, 0",
        ),
        (
            "borderline",
            "Sets standing, 0\nBorderline flags, 0\nSets read, 4",
        ),
    ];
    for (command, block) in seats {
        let (code, out, _err) = run(&[command, &path]);
        assert_eq!(code, 0, "{command} over the interleaved fixture\n{out}");
        assert_eq!(
            closing_block(&out),
            block,
            "{command} closing over the interleaved fixture\n{out}"
        );
    }
    let (code, out, _err) = run(&["outcomes", &path]);
    assert_eq!(code, 0, "outcomes over the interleaved fixture\n{out}");
    assert_eq!(
        closing_block(&out),
        "Sets read, 4\nFlags read, 0\nJudged stickler, 0\nJudged clean, 0\nUnjudged, 0",
        "outcomes closing over the interleaved fixture\n{out}"
    );
    let (code, out, _err) = run(&["shapes", &path]);
    assert_eq!(code, 0, "shapes over the interleaved fixture\n{out}");
    assert_eq!(
        closing_block(&out),
        "Sets read, 4\nJudgements read, 30",
        "shapes closing over the interleaved fixture\n{out}"
    );
    let order = [
        "Shape, bare except",
        "Shape, print call",
        "Shape, mutable default",
        "Shape, placeholder name",
        "Shape, call default",
        "Shape, class attribute",
    ];
    let positions: Vec<usize> = order
        .iter()
        .map(|head| out.find(head).expect("a shape section stands"))
        .collect();
    assert!(
        positions.windows(2).all(|pair| pair[0] < pair[1]),
        "the shape sections stand in their stated order\n{out}"
    );
    let shape_sections: [(&str, Vec<&str>); 6] = [
        (
            "Shape, bare except",
            vec![
                "report.py, judgement 3, smell, set, alpha set",
                "report.py, judgement 3, smell, set, round 2 set",
                "report.py, judgement 3, smell, set, alpha set",
                "report.py, judgement 3, smell, set, round 2 set",
            ],
        ),
        (
            "Shape, print call",
            vec![
                "report.py, judgement 4, smell, set, alpha set",
                "tidy.py, judgement 1, smell, set, alpha set",
                "report.py, judgement 4, smell, set, round 2 set",
                "tidy.py, judgement 1, smell, set, round 2 set",
                "report.py, judgement 4, smell, set, alpha set",
                "tidy.py, judgement 1, smell, set, alpha set",
                "report.py, judgement 4, smell, set, round 2 set",
                "tidy.py, judgement 1, smell, set, round 2 set",
            ],
        ),
        (
            "Shape, mutable default",
            vec![
                "report.py, judgement 1, structure, set, alpha set",
                "basket.py, judgement 2, structure, set, round 2 set",
                "report.py, judgement 1, structure, set, round 2 set",
                "report.py, judgement 1, structure, set, alpha set",
                "basket.py, judgement 2, structure, set, round 2 set",
                "report.py, judgement 1, structure, set, round 2 set",
            ],
        ),
        (
            "Shape, placeholder name",
            vec![
                "tidy.py, judgement 2, naming, set, alpha set",
                "tidy.py, judgement 2, naming, set, round 2 set",
                "tidy.py, judgement 2, naming, set, alpha set",
                "tidy.py, judgement 2, naming, set, round 2 set",
            ],
        ),
        (
            "Shape, call default",
            vec![
                "report.py, judgement 2, structure, set, alpha set",
                "basket.py, judgement 3, structure, set, round 2 set",
                "report.py, judgement 2, structure, set, round 2 set",
                "report.py, judgement 2, structure, set, alpha set",
                "basket.py, judgement 3, structure, set, round 2 set",
                "report.py, judgement 2, structure, set, round 2 set",
            ],
        ),
        (
            "Shape, class attribute",
            vec![
                "basket.py, judgement 1, structure, set, round 2 set",
                "basket.py, judgement 1, structure, set, round 2 set",
            ],
        ),
    ];
    for (head, expected) in shape_sections {
        let start = out.find(head).expect("a shape section stands");
        let rest = &out[start..];
        let section = match rest.find("\nShape, ") {
            Some(next) => &rest[..next],
            None => rest,
        };
        let lines: Vec<&str> = section
            .lines()
            .filter(|line| line.contains(", judgement "))
            .collect();
        assert_eq!(
            lines, expected,
            "the {head} section's lines stand in standing order across the two labels\n{out}"
        );
        let closing = format!("Judgements read, {}", expected.len());
        assert_eq!(
            closing_seat_line(section),
            closing.as_str(),
            "the {head} section's closing stands as the line at the closing seat of its own slice\n{out}"
        );
        assert_eq!(
            closing_prefix(section)
                .lines()
                .filter(|line| *line == closing.as_str())
                .count(),
            1,
            "the {head} section's closing stands once among the lines standing before the reading's closing counts in its own slice\n{out}"
        );
    }
    let (code, out, _err) = run(&["categories", &path]);
    assert_eq!(code, 0, "categories over the interleaved fixture\n{out}");
    assert_eq!(
        closing_block(&out),
        "Sets read, 4\nJudgements read, 30",
        "categories closing over the interleaved fixture\n{out}"
    );
    let start = out
        .find("Category, naming")
        .expect("a category section stands");
    let rest = &out[start..];
    let section = match rest.find("\nCategory, ") {
        Some(next) => &rest[..next],
        None => rest,
    };
    let lines: Vec<&str> = section
        .lines()
        .filter(|line| line.contains(", judgement "))
        .collect();
    assert_eq!(
        lines,
        vec![
            "tidy.py, judgement 2, placeholder name, set, alpha set",
            "tidy.py, judgement 2, placeholder name, set, round 2 set",
            "tidy.py, judgement 2, placeholder name, set, alpha set",
            "tidy.py, judgement 2, placeholder name, set, round 2 set",
        ],
        "the naming section's lines stand in standing order across the two labels\n{out}"
    );
    assert_eq!(
        closing_seat_line(section),
        "Judgements read, 4",
        "the naming section's closing stands as the line at the closing seat of its own slice\n{out}"
    );
    assert_eq!(
        closing_prefix(section)
            .lines()
            .filter(|line| *line == "Judgements read, 4")
            .count(),
        1,
        "the naming section's closing stands once among the lines standing before the reading's closing counts in its own slice\n{out}"
    );
    let start = out
        .find("Category, structure")
        .expect("a category section stands");
    let rest = &out[start..];
    let section = match rest.find("\nCategory, ") {
        Some(next) => &rest[..next],
        None => rest,
    };
    let lines: Vec<&str> = section
        .lines()
        .filter(|line| line.contains(", judgement "))
        .collect();
    assert_eq!(
        lines,
        vec![
            "report.py, judgement 1, mutable default, set, alpha set",
            "report.py, judgement 2, call default, set, alpha set",
            "basket.py, judgement 1, class attribute, set, round 2 set",
            "basket.py, judgement 2, mutable default, set, round 2 set",
            "basket.py, judgement 3, call default, set, round 2 set",
            "report.py, judgement 1, mutable default, set, round 2 set",
            "report.py, judgement 2, call default, set, round 2 set",
            "report.py, judgement 1, mutable default, set, alpha set",
            "report.py, judgement 2, call default, set, alpha set",
            "basket.py, judgement 1, class attribute, set, round 2 set",
            "basket.py, judgement 2, mutable default, set, round 2 set",
            "basket.py, judgement 3, call default, set, round 2 set",
            "report.py, judgement 1, mutable default, set, round 2 set",
            "report.py, judgement 2, call default, set, round 2 set",
        ],
        "the structure section's lines stand in standing order across the two labels\n{out}"
    );
    assert_eq!(
        closing_seat_line(section),
        "Judgements read, 14",
        "the structure section's closing stands as the line at the closing seat of its own slice\n{out}"
    );
    assert_eq!(
        closing_prefix(section)
            .lines()
            .filter(|line| *line == "Judgements read, 14")
            .count(),
        1,
        "the structure section's closing stands once among the lines standing before the reading's closing counts in its own slice\n{out}"
    );
    let start = out
        .find("Category, smell")
        .expect("a category section stands");
    let rest = &out[start..];
    let section = match rest.find("\nCategory, ") {
        Some(next) => &rest[..next],
        None => rest,
    };
    let lines: Vec<&str> = section
        .lines()
        .filter(|line| line.contains(", judgement "))
        .collect();
    assert_eq!(
        lines,
        vec![
            "report.py, judgement 3, bare except, set, alpha set",
            "report.py, judgement 4, print call, set, alpha set",
            "tidy.py, judgement 1, print call, set, alpha set",
            "report.py, judgement 3, bare except, set, round 2 set",
            "report.py, judgement 4, print call, set, round 2 set",
            "tidy.py, judgement 1, print call, set, round 2 set",
            "report.py, judgement 3, bare except, set, alpha set",
            "report.py, judgement 4, print call, set, alpha set",
            "tidy.py, judgement 1, print call, set, alpha set",
            "report.py, judgement 3, bare except, set, round 2 set",
            "report.py, judgement 4, print call, set, round 2 set",
            "tidy.py, judgement 1, print call, set, round 2 set",
        ],
        "the smell section's lines stand in standing order across the two labels\n{out}"
    );
    assert_eq!(
        closing_seat_line(section),
        "Judgements read, 12",
        "the smell section's closing stands as the line at the closing seat of its own slice\n{out}"
    );
    assert_eq!(
        closing_prefix(section)
            .lines()
            .filter(|line| *line == "Judgements read, 12")
            .count(),
        1,
        "the smell section's closing stands once among the lines standing before the reading's closing counts in its own slice\n{out}"
    );
    let (code, out, _err) = run(&["census", &path]);
    assert_eq!(code, 0, "census over the interleaved fixture\n{out}");
    let alpha_block = "Set, alpha set\nFiles, 2\nJudgements, 6\n\
        Shape, bare except, 1\nShape, print call, 2\nShape, mutable default, 1\n\
        Shape, placeholder name, 1\nShape, call default, 1\nShape, class attribute, 0\n\
        Borderline, 0\nPattern, near placeholder name, 0\nPattern, broad handler, 0\n\
        Pattern, shared member default, 0\nVerdicts, none recorded";
    assert_eq!(
        out.matches(alpha_block).count(),
        2,
        "the alpha set's census block stands at each standing\n{out}"
    );
    let round2_block = "Set, round 2 set\nFiles, 3\nJudgements, 9\n\
        Shape, bare except, 1\nShape, print call, 2\nShape, mutable default, 2\n\
        Shape, placeholder name, 1\nShape, call default, 2\nShape, class attribute, 1\n\
        Borderline, 0\nPattern, near placeholder name, 0\nPattern, broad handler, 0\n\
        Pattern, shared member default, 0\nVerdicts, none recorded";
    assert_eq!(
        out.matches(round2_block).count(),
        2,
        "the round 2 set's census block stands at each standing\n{out}"
    );
    let blocks_in_order = [alpha_block, round2_block, alpha_block, round2_block];
    let mut rest = out.as_str();
    let mut blocks_stand_in_order = true;
    for block in blocks_in_order {
        match rest.find(block) {
            Some(found) => rest = &rest[found + block.len()..],
            None => {
                blocks_stand_in_order = false;
                break;
            }
        }
    }
    assert!(
        blocks_stand_in_order,
        "the census blocks stand in the order the sets stand in the collection, \
            first, second, first, second\n{out}"
    );
    assert_eq!(
        closing_block(&out),
        "Total\nSets, 4\nFiles, 10\nJudgements, 30\n\
            Shape, bare except, 4\nShape, print call, 8\nShape, mutable default, 6\n\
            Shape, placeholder name, 4\nShape, call default, 6\nShape, class attribute, 2\n\
            Borderline, 0\nPattern, near placeholder name, 0\nPattern, broad handler, 0\n\
            Pattern, shared member default, 0\nVerdicts, none recorded",
        "census total over the interleaved fixture\n{out}"
    );
    let (code, out, _err) = run(&["verdicts", &path]);
    assert_eq!(code, 0, "verdicts over the interleaved fixture\n{out}");
    assert_eq!(
        out.matches("Verdicts, none recorded\nVerdicts read, 0\n")
            .count(),
        4,
        "each entry's section closing stands at each of its standings\n{out}"
    );
}

/// The pin of CK-55. One collection carrying two
/// judgement bearing set entries each at two
/// standings in interleaved order under their own
/// labels stands driven over the sixteen collection
/// commands, the first entry holding the one
/// judgement bearing file of the round 2 set entry
/// beside that entry's judgement free file under its
/// own label and the second standing as the round 2
/// set entry itself, the bare except judgements of
/// the fixture standing in two files, in the one
/// judgement bearing file and in the judgement free
/// file as an except clause restated from that
/// file's logging line at the same indent, and at
/// each command the closing figures stand asserted
/// whole, the judgement lines of the bare except
/// section of the shapes reading standing asserted
/// in their standing order whole beside the lines
/// of every other section, and the census blocks
/// standing asserted in the order the standings
/// stand. A gathering that orders the lines of the
/// bare except section by file name or by judgement
/// number in place of the standing order fails here
/// at the seat it touches, where the pins of CK-49,
/// CK-50, CK-51, CK-52, CK-53, and CK-54 cannot see
/// the failure, their fixtures seating the lines of
/// the bare except section in one file and at one
/// judgement number, so each ordering stands as the
/// identity over every fixture those pins drive,
/// and the golden pins over the census collection
/// cannot see it, that collection carrying one line
/// at the bare except section in one file at one
/// judgement number.
#[test]
fn every_collection_command_prints_the_bare_except_judgements_of_two_files_in_standing_order_at_each_of_their_standings(
) {
    let dir = temp_dir("bare-except-two-files");
    let text = std::fs::read_to_string(root().join("examples/census.json")).unwrap();
    let entries = set_entries(&text);
    let round2 = entry_named(&entries, "round 2 set");
    assert_eq!(round2.matches("+    logger.debug(total)").count(), 1);
    let restated = round2.replace("+    logger.debug(total)", "+    except:");
    assert_eq!(restated.matches("+    logger.debug(total)").count(), 0);
    assert_eq!(restated.matches("+    except:").count(), 2);
    let alpha = entry_without_file(&restated, "basket.py");
    assert_eq!(alpha.matches("\"label\": \"round 2 set\"").count(), 1);
    let alpha = alpha.replace("\"label\": \"round 2 set\"", "\"label\": \"alpha set\"");
    let path = write(
        &dir,
        "interleaved.json",
        &collection_text(&[&alpha, &restated, &alpha, &restated]),
    );
    let seven = "Sets read, 4\nFlags read, 0\nFlags with verdicts, 0\n\
        Verdicts read, 0\nChose stickler, 0\nChose clean, 0\nAbstained, 0";
    for command in ["verdicts", "models", "judgements", "grounds", "choices"] {
        let (code, out, _err) = run(&[command, &path]);
        assert_eq!(code, 0, "{command} over the interleaved fixture\n{out}");
        assert_eq!(
            closing_block(&out),
            seven,
            "{command} closing over the interleaved fixture\n{out}"
        );
    }
    let per_file = "Sets read, 4\nFiles read, 0\nFlags read, 0\n\
        Flags with verdicts, 0\nVerdicts read, 0\nChose stickler, 0\n\
        Chose clean, 0\nAbstained, 0";
    for command in ["standings", "states"] {
        let (code, out, _err) = run(&[command, &path]);
        assert_eq!(code, 0, "{command} over the interleaved fixture\n{out}");
        assert_eq!(
            closing_block(&out),
            per_file,
            "{command} closing over the interleaved fixture\n{out}"
        );
    }
    let seats: [(&str, &str); 5] = [
        (
            "flags",
            "Sets read, 4\nFiles read, 0\nFlags read, 0\nContested flags, 0",
        ),
        (
            "files",
            "Sets read, 4\nFiles read, 0\nFlags read, 0\nContested flags, 0",
        ),
        ("pattern", "Sets read, 4\nFlags read, 0\nContested flags, 0"),
        (
            "contested",
            "Sets read, 4\nFlags read, 0\nContested flags, 0\nSets with contested flags, 0",
        ),
        (
            "borderline",
            "Sets standing, 0\nBorderline flags, 0\nSets read, 4",
        ),
    ];
    for (command, block) in seats {
        let (code, out, _err) = run(&[command, &path]);
        assert_eq!(code, 0, "{command} over the interleaved fixture\n{out}");
        assert_eq!(
            closing_block(&out),
            block,
            "{command} closing over the interleaved fixture\n{out}"
        );
    }
    let (code, out, _err) = run(&["outcomes", &path]);
    assert_eq!(code, 0, "outcomes over the interleaved fixture\n{out}");
    assert_eq!(
        closing_block(&out),
        "Sets read, 4\nFlags read, 0\nJudged stickler, 0\nJudged clean, 0\nUnjudged, 0",
        "outcomes closing over the interleaved fixture\n{out}"
    );
    let (code, out, _err) = run(&["shapes", &path]);
    assert_eq!(code, 0, "shapes over the interleaved fixture\n{out}");
    assert_eq!(
        closing_block(&out),
        "Sets read, 4\nJudgements read, 20",
        "shapes closing over the interleaved fixture\n{out}"
    );
    let order = [
        "Shape, bare except",
        "Shape, print call",
        "Shape, mutable default",
        "Shape, placeholder name",
        "Shape, call default",
        "Shape, class attribute",
    ];
    let positions: Vec<usize> = order
        .iter()
        .map(|head| out.find(head).expect("a shape section stands"))
        .collect();
    assert!(
        positions.windows(2).all(|pair| pair[0] < pair[1]),
        "the shape sections stand in their stated order\n{out}"
    );
    let shape_sections: [(&str, Vec<&str>); 6] = [
        (
            "Shape, bare except",
            vec![
                "report.py, judgement 2, smell, set, alpha set",
                "tidy.py, judgement 1, smell, set, alpha set",
                "report.py, judgement 2, smell, set, round 2 set",
                "tidy.py, judgement 1, smell, set, round 2 set",
                "report.py, judgement 2, smell, set, alpha set",
                "tidy.py, judgement 1, smell, set, alpha set",
                "report.py, judgement 2, smell, set, round 2 set",
                "tidy.py, judgement 1, smell, set, round 2 set",
            ],
        ),
        (
            "Shape, print call",
            vec![
                "report.py, judgement 3, smell, set, alpha set",
                "report.py, judgement 3, smell, set, round 2 set",
                "report.py, judgement 3, smell, set, alpha set",
                "report.py, judgement 3, smell, set, round 2 set",
            ],
        ),
        (
            "Shape, mutable default",
            vec![
                "report.py, judgement 1, structure, set, alpha set",
                "report.py, judgement 1, structure, set, round 2 set",
                "report.py, judgement 1, structure, set, alpha set",
                "report.py, judgement 1, structure, set, round 2 set",
            ],
        ),
        ("Shape, placeholder name", vec![]),
        (
            "Shape, call default",
            vec![
                "basket.py, judgement 2, structure, set, round 2 set",
                "basket.py, judgement 2, structure, set, round 2 set",
            ],
        ),
        (
            "Shape, class attribute",
            vec![
                "basket.py, judgement 1, structure, set, round 2 set",
                "basket.py, judgement 1, structure, set, round 2 set",
            ],
        ),
    ];
    for (head, expected) in shape_sections {
        let start = out.find(head).expect("a shape section stands");
        let rest = &out[start..];
        let section = match rest.find("\nShape, ") {
            Some(next) => &rest[..next],
            None => rest,
        };
        let lines: Vec<&str> = section
            .lines()
            .filter(|line| line.contains(", judgement "))
            .collect();
        assert_eq!(
            lines, expected,
            "the {head} section's lines stand in standing order across the two labels\n{out}"
        );
        let closing = format!("Judgements read, {}", expected.len());
        assert_eq!(
            closing_seat_line(section),
            closing.as_str(),
            "the {head} section's closing stands as the line at the closing seat of its own slice\n{out}"
        );
        assert_eq!(
            closing_prefix(section)
                .lines()
                .filter(|line| *line == closing.as_str())
                .count(),
            1,
            "the {head} section's closing stands once among the lines standing before the reading's closing counts in its own slice\n{out}"
        );
    }
    let (code, out, _err) = run(&["categories", &path]);
    assert_eq!(code, 0, "categories over the interleaved fixture\n{out}");
    assert_eq!(
        closing_block(&out),
        "Sets read, 4\nJudgements read, 20",
        "categories closing over the interleaved fixture\n{out}"
    );
    let start = out
        .find("Category, naming")
        .expect("a category section stands");
    let rest = &out[start..];
    let section = match rest.find("\nCategory, ") {
        Some(next) => &rest[..next],
        None => rest,
    };
    let lines: Vec<&str> = section
        .lines()
        .filter(|line| line.contains(", judgement "))
        .collect();
    assert_eq!(
        lines,
        Vec::<&str>::new(),
        "the naming section's lines stand in standing order across the two labels\n{out}"
    );
    assert_eq!(
        closing_seat_line(section),
        "Judgements read, 0",
        "the naming section's closing stands at zero as the line at the closing seat of its own slice\n{out}"
    );
    assert_eq!(
        closing_prefix(section)
            .lines()
            .filter(|line| *line == "Judgements read, 0")
            .count(),
        1,
        "the naming section's closing stands once among the lines standing before the reading's closing counts in its own slice\n{out}"
    );
    let start = out
        .find("Category, structure")
        .expect("a category section stands");
    let rest = &out[start..];
    let section = match rest.find("\nCategory, ") {
        Some(next) => &rest[..next],
        None => rest,
    };
    let lines: Vec<&str> = section
        .lines()
        .filter(|line| line.contains(", judgement "))
        .collect();
    assert_eq!(
        lines,
        vec![
            "report.py, judgement 1, mutable default, set, alpha set",
            "basket.py, judgement 1, class attribute, set, round 2 set",
            "basket.py, judgement 2, call default, set, round 2 set",
            "report.py, judgement 1, mutable default, set, round 2 set",
            "report.py, judgement 1, mutable default, set, alpha set",
            "basket.py, judgement 1, class attribute, set, round 2 set",
            "basket.py, judgement 2, call default, set, round 2 set",
            "report.py, judgement 1, mutable default, set, round 2 set",
        ],
        "the structure section's lines stand in standing order across the two labels\n{out}"
    );
    assert_eq!(
        closing_seat_line(section),
        "Judgements read, 8",
        "the structure section's closing stands as the line at the closing seat of its own slice\n{out}"
    );
    assert_eq!(
        closing_prefix(section)
            .lines()
            .filter(|line| *line == "Judgements read, 8")
            .count(),
        1,
        "the structure section's closing stands once among the lines standing before the reading's closing counts in its own slice\n{out}"
    );
    let start = out
        .find("Category, smell")
        .expect("a category section stands");
    let rest = &out[start..];
    let section = match rest.find("\nCategory, ") {
        Some(next) => &rest[..next],
        None => rest,
    };
    let lines: Vec<&str> = section
        .lines()
        .filter(|line| line.contains(", judgement "))
        .collect();
    assert_eq!(
        lines,
        vec![
            "report.py, judgement 2, bare except, set, alpha set",
            "report.py, judgement 3, print call, set, alpha set",
            "tidy.py, judgement 1, bare except, set, alpha set",
            "report.py, judgement 2, bare except, set, round 2 set",
            "report.py, judgement 3, print call, set, round 2 set",
            "tidy.py, judgement 1, bare except, set, round 2 set",
            "report.py, judgement 2, bare except, set, alpha set",
            "report.py, judgement 3, print call, set, alpha set",
            "tidy.py, judgement 1, bare except, set, alpha set",
            "report.py, judgement 2, bare except, set, round 2 set",
            "report.py, judgement 3, print call, set, round 2 set",
            "tidy.py, judgement 1, bare except, set, round 2 set",
        ],
        "the smell section's lines stand in standing order across the two labels\n{out}"
    );
    assert_eq!(
        closing_seat_line(section),
        "Judgements read, 12",
        "the smell section's closing stands as the line at the closing seat of its own slice\n{out}"
    );
    assert_eq!(
        closing_prefix(section)
            .lines()
            .filter(|line| *line == "Judgements read, 12")
            .count(),
        1,
        "the smell section's closing stands once among the lines standing before the reading's closing counts in its own slice\n{out}"
    );
    let (code, out, _err) = run(&["census", &path]);
    assert_eq!(code, 0, "census over the interleaved fixture\n{out}");
    let alpha_block = "Set, alpha set\nFiles, 2\nJudgements, 4\n\
        Shape, bare except, 2\nShape, print call, 1\nShape, mutable default, 1\n\
        Shape, placeholder name, 0\nShape, call default, 0\nShape, class attribute, 0\n\
        Borderline, 0\nPattern, near placeholder name, 0\nPattern, broad handler, 0\n\
        Pattern, shared member default, 0\nVerdicts, none recorded";
    assert_eq!(
        out.matches(alpha_block).count(),
        2,
        "the alpha set's census block stands at each standing\n{out}"
    );
    let round2_block = "Set, round 2 set\nFiles, 3\nJudgements, 6\n\
        Shape, bare except, 2\nShape, print call, 1\nShape, mutable default, 1\n\
        Shape, placeholder name, 0\nShape, call default, 1\nShape, class attribute, 1\n\
        Borderline, 0\nPattern, near placeholder name, 0\nPattern, broad handler, 0\n\
        Pattern, shared member default, 0\nVerdicts, none recorded";
    assert_eq!(
        out.matches(round2_block).count(),
        2,
        "the round 2 set's census block stands at each standing\n{out}"
    );
    let blocks_in_order = [alpha_block, round2_block, alpha_block, round2_block];
    let mut rest = out.as_str();
    let mut blocks_stand_in_order = true;
    for block in blocks_in_order {
        match rest.find(block) {
            Some(found) => rest = &rest[found + block.len()..],
            None => {
                blocks_stand_in_order = false;
                break;
            }
        }
    }
    assert!(
        blocks_stand_in_order,
        "the census blocks stand in the order the sets stand in the collection, \
            first, second, first, second\n{out}"
    );
    assert_eq!(
        closing_block(&out),
        "Total\nSets, 4\nFiles, 10\nJudgements, 20\n\
            Shape, bare except, 8\nShape, print call, 4\nShape, mutable default, 4\n\
            Shape, placeholder name, 0\nShape, call default, 2\nShape, class attribute, 2\n\
            Borderline, 0\nPattern, near placeholder name, 0\nPattern, broad handler, 0\n\
            Pattern, shared member default, 0\nVerdicts, none recorded",
        "census total over the interleaved fixture\n{out}"
    );
    let (code, out, _err) = run(&["verdicts", &path]);
    assert_eq!(code, 0, "verdicts over the interleaved fixture\n{out}");
    assert_eq!(
        out.matches("Verdicts, none recorded\nVerdicts read, 0\n")
            .count(),
        4,
        "each entry's section closing stands at each of its standings\n{out}"
    );
}

/// The pin of CK-56. One collection carrying two
/// judgement bearing set entries each at two
/// standings in interleaved order under their own
/// labels stands driven over the sixteen collection
/// commands, the first entry holding the one
/// judgement bearing file of the round 2 set entry
/// beside that entry's judgement free file under its
/// own label and the second standing as the round 2
/// set entry itself, the class attribute judgements
/// of the fixture standing in two files, in basket.py
/// as its member line standing under that file's
/// context class line and in report.py as an
/// assignment of a single literal to a placeholder
/// name restated from that file's print line at the
/// same indent, the line standing in a class body
/// seated by that file's def line restated as a class
/// line at its own indent, and at two judgement
/// numbers, and at each command the closing figures
/// stand asserted whole, the judgement lines of the
/// class attribute section of the shapes reading
/// standing asserted in their standing order whole
/// beside the lines of every other section, and the
/// census blocks standing asserted in the order the
/// standings stand. A gathering that orders the
/// lines of the class attribute section by file name
/// or by judgement number in place of the standing
/// order fails here at the seat it touches, where
/// the pins of CK-49, CK-50, CK-51, CK-52, CK-53,
/// CK-54, and CK-55 cannot see the failure, their
/// fixtures seating the lines of the class attribute
/// section in one file and at one judgement number,
/// so each ordering stands as the identity over
/// every fixture those pins drive, and the golden
/// pins over the census collection cannot see it,
/// that collection carrying its class attribute
/// lines in one file at one judgement number, the
/// member line of basket.py at its judgement 1.
#[test]
fn every_collection_command_prints_the_class_attribute_judgements_of_two_files_in_standing_order_at_each_of_their_standings(
) {
    let dir = temp_dir("class-attribute-two-files");
    let text = std::fs::read_to_string(root().join("examples/census.json")).unwrap();
    let entries = set_entries(&text);
    let round2 = entry_named(&entries, "round 2 set");
    assert_eq!(round2.matches("+def render(total, history=[]):").count(), 1);
    let restated = round2.replace("+def render(total, history=[]):", "+class Render:");
    assert_eq!(
        restated.matches("+def render(total, history=[]):").count(),
        0
    );
    assert_eq!(restated.matches("+class Render:").count(), 1);
    assert_eq!(restated.matches("+        print(total)").count(), 1);
    let restated = restated.replace("+        print(total)", "+        thing = []");
    assert_eq!(restated.matches("+        print(total)").count(), 0);
    assert_eq!(restated.matches("+        thing = []").count(), 1);
    let alpha = entry_without_file(&restated, "basket.py");
    assert_eq!(alpha.matches("\"label\": \"round 2 set\"").count(), 1);
    let alpha = alpha.replace("\"label\": \"round 2 set\"", "\"label\": \"alpha set\"");
    let path = write(
        &dir,
        "interleaved.json",
        &collection_text(&[&alpha, &restated, &alpha, &restated]),
    );
    let seven = "Sets read, 4\nFlags read, 0\nFlags with verdicts, 0\n\
        Verdicts read, 0\nChose stickler, 0\nChose clean, 0\nAbstained, 0";
    for command in ["verdicts", "models", "judgements", "grounds", "choices"] {
        let (code, out, _err) = run(&[command, &path]);
        assert_eq!(code, 0, "{command} over the interleaved fixture\n{out}");
        assert_eq!(
            closing_block(&out),
            seven,
            "{command} closing over the interleaved fixture\n{out}"
        );
    }
    let per_file = "Sets read, 4\nFiles read, 0\nFlags read, 0\n\
        Flags with verdicts, 0\nVerdicts read, 0\nChose stickler, 0\n\
        Chose clean, 0\nAbstained, 0";
    for command in ["standings", "states"] {
        let (code, out, _err) = run(&[command, &path]);
        assert_eq!(code, 0, "{command} over the interleaved fixture\n{out}");
        assert_eq!(
            closing_block(&out),
            per_file,
            "{command} closing over the interleaved fixture\n{out}"
        );
    }
    let seats: [(&str, &str); 5] = [
        (
            "flags",
            "Sets read, 4\nFiles read, 0\nFlags read, 0\nContested flags, 0",
        ),
        (
            "files",
            "Sets read, 4\nFiles read, 0\nFlags read, 0\nContested flags, 0",
        ),
        ("pattern", "Sets read, 4\nFlags read, 0\nContested flags, 0"),
        (
            "contested",
            "Sets read, 4\nFlags read, 0\nContested flags, 0\nSets with contested flags, 0",
        ),
        (
            "borderline",
            "Sets standing, 0\nBorderline flags, 0\nSets read, 4",
        ),
    ];
    for (command, block) in seats {
        let (code, out, _err) = run(&[command, &path]);
        assert_eq!(code, 0, "{command} over the interleaved fixture\n{out}");
        assert_eq!(
            closing_block(&out),
            block,
            "{command} closing over the interleaved fixture\n{out}"
        );
    }
    let (code, out, _err) = run(&["outcomes", &path]);
    assert_eq!(code, 0, "outcomes over the interleaved fixture\n{out}");
    assert_eq!(
        closing_block(&out),
        "Sets read, 4\nFlags read, 0\nJudged stickler, 0\nJudged clean, 0\nUnjudged, 0",
        "outcomes closing over the interleaved fixture\n{out}"
    );
    let (code, out, _err) = run(&["shapes", &path]);
    assert_eq!(code, 0, "shapes over the interleaved fixture\n{out}");
    assert_eq!(
        closing_block(&out),
        "Sets read, 4\nJudgements read, 16",
        "shapes closing over the interleaved fixture\n{out}"
    );
    let order = [
        "Shape, bare except",
        "Shape, print call",
        "Shape, mutable default",
        "Shape, placeholder name",
        "Shape, call default",
        "Shape, class attribute",
    ];
    let positions: Vec<usize> = order
        .iter()
        .map(|head| out.find(head).expect("a shape section stands"))
        .collect();
    assert!(
        positions.windows(2).all(|pair| pair[0] < pair[1]),
        "the shape sections stand in their stated order\n{out}"
    );
    let shape_sections: [(&str, Vec<&str>); 6] = [
        (
            "Shape, bare except",
            vec![
                "report.py, judgement 1, smell, set, alpha set",
                "report.py, judgement 1, smell, set, round 2 set",
                "report.py, judgement 1, smell, set, alpha set",
                "report.py, judgement 1, smell, set, round 2 set",
            ],
        ),
        ("Shape, print call", vec![]),
        ("Shape, mutable default", vec![]),
        (
            "Shape, placeholder name",
            vec![
                "report.py, judgement 2, naming, set, alpha set",
                "report.py, judgement 2, naming, set, round 2 set",
                "report.py, judgement 2, naming, set, alpha set",
                "report.py, judgement 2, naming, set, round 2 set",
            ],
        ),
        (
            "Shape, call default",
            vec![
                "basket.py, judgement 2, structure, set, round 2 set",
                "basket.py, judgement 2, structure, set, round 2 set",
            ],
        ),
        (
            "Shape, class attribute",
            vec![
                "report.py, judgement 3, structure, set, alpha set",
                "basket.py, judgement 1, structure, set, round 2 set",
                "report.py, judgement 3, structure, set, round 2 set",
                "report.py, judgement 3, structure, set, alpha set",
                "basket.py, judgement 1, structure, set, round 2 set",
                "report.py, judgement 3, structure, set, round 2 set",
            ],
        ),
    ];
    for (head, expected) in shape_sections {
        let start = out.find(head).expect("a shape section stands");
        let rest = &out[start..];
        let section = match rest.find("\nShape, ") {
            Some(next) => &rest[..next],
            None => rest,
        };
        let lines: Vec<&str> = section
            .lines()
            .filter(|line| line.contains(", judgement "))
            .collect();
        assert_eq!(
            lines, expected,
            "the {head} section's lines stand in standing order across the two labels\n{out}"
        );
        let closing = format!("Judgements read, {}", expected.len());
        assert_eq!(
            closing_seat_line(section),
            closing.as_str(),
            "the {head} section's closing stands as the line at the closing seat of its own slice\n{out}"
        );
        assert_eq!(
            closing_prefix(section)
                .lines()
                .filter(|line| *line == closing.as_str())
                .count(),
            1,
            "the {head} section's closing stands once among the lines standing before the reading's closing counts in its own slice\n{out}"
        );
    }
    let (code, out, _err) = run(&["categories", &path]);
    assert_eq!(code, 0, "categories over the interleaved fixture\n{out}");
    assert_eq!(
        closing_block(&out),
        "Sets read, 4\nJudgements read, 16",
        "categories closing over the interleaved fixture\n{out}"
    );
    let start = out
        .find("Category, naming")
        .expect("a category section stands");
    let rest = &out[start..];
    let section = match rest.find("\nCategory, ") {
        Some(next) => &rest[..next],
        None => rest,
    };
    let lines: Vec<&str> = section
        .lines()
        .filter(|line| line.contains(", judgement "))
        .collect();
    assert_eq!(
        lines,
        vec![
            "report.py, judgement 2, placeholder name, set, alpha set",
            "report.py, judgement 2, placeholder name, set, round 2 set",
            "report.py, judgement 2, placeholder name, set, alpha set",
            "report.py, judgement 2, placeholder name, set, round 2 set",
        ],
        "the naming section's lines stand in standing order across the two labels\n{out}"
    );
    assert_eq!(
        closing_seat_line(section),
        "Judgements read, 4",
        "the naming section's closing stands as the line at the closing seat of its own slice\n{out}"
    );
    assert_eq!(
        closing_prefix(section)
            .lines()
            .filter(|line| *line == "Judgements read, 4")
            .count(),
        1,
        "the naming section's closing stands once among the lines standing before the reading's closing counts in its own slice\n{out}"
    );
    let start = out
        .find("Category, structure")
        .expect("a category section stands");
    let rest = &out[start..];
    let section = match rest.find("\nCategory, ") {
        Some(next) => &rest[..next],
        None => rest,
    };
    let lines: Vec<&str> = section
        .lines()
        .filter(|line| line.contains(", judgement "))
        .collect();
    assert_eq!(
        lines,
        vec![
            "report.py, judgement 3, class attribute, set, alpha set",
            "basket.py, judgement 1, class attribute, set, round 2 set",
            "basket.py, judgement 2, call default, set, round 2 set",
            "report.py, judgement 3, class attribute, set, round 2 set",
            "report.py, judgement 3, class attribute, set, alpha set",
            "basket.py, judgement 1, class attribute, set, round 2 set",
            "basket.py, judgement 2, call default, set, round 2 set",
            "report.py, judgement 3, class attribute, set, round 2 set",
        ],
        "the structure section's lines stand in standing order across the two labels\n{out}"
    );
    assert_eq!(
        closing_seat_line(section),
        "Judgements read, 8",
        "the structure section's closing stands as the line at the closing seat of its own slice\n{out}"
    );
    assert_eq!(
        closing_prefix(section)
            .lines()
            .filter(|line| *line == "Judgements read, 8")
            .count(),
        1,
        "the structure section's closing stands once among the lines standing before the reading's closing counts in its own slice\n{out}"
    );
    let start = out
        .find("Category, smell")
        .expect("a category section stands");
    let rest = &out[start..];
    let section = match rest.find("\nCategory, ") {
        Some(next) => &rest[..next],
        None => rest,
    };
    let lines: Vec<&str> = section
        .lines()
        .filter(|line| line.contains(", judgement "))
        .collect();
    assert_eq!(
        lines,
        vec![
            "report.py, judgement 1, bare except, set, alpha set",
            "report.py, judgement 1, bare except, set, round 2 set",
            "report.py, judgement 1, bare except, set, alpha set",
            "report.py, judgement 1, bare except, set, round 2 set",
        ],
        "the smell section's lines stand in standing order across the two labels\n{out}"
    );
    assert_eq!(
        closing_seat_line(section),
        "Judgements read, 4",
        "the smell section's closing stands as the line at the closing seat of its own slice\n{out}"
    );
    assert_eq!(
        closing_prefix(section)
            .lines()
            .filter(|line| *line == "Judgements read, 4")
            .count(),
        1,
        "the smell section's closing stands once among the lines standing before the reading's closing counts in its own slice\n{out}"
    );
    let (code, out, _err) = run(&["census", &path]);
    assert_eq!(code, 0, "census over the interleaved fixture\n{out}");
    let alpha_block = "Set, alpha set\nFiles, 2\nJudgements, 3\n\
        Shape, bare except, 1\nShape, print call, 0\nShape, mutable default, 0\n\
        Shape, placeholder name, 1\nShape, call default, 0\nShape, class attribute, 1\n\
        Borderline, 0\nPattern, near placeholder name, 0\nPattern, broad handler, 0\n\
        Pattern, shared member default, 0\nVerdicts, none recorded";
    assert_eq!(
        out.matches(alpha_block).count(),
        2,
        "the alpha set's census block stands at each standing\n{out}"
    );
    let round2_block = "Set, round 2 set\nFiles, 3\nJudgements, 5\n\
        Shape, bare except, 1\nShape, print call, 0\nShape, mutable default, 0\n\
        Shape, placeholder name, 1\nShape, call default, 1\nShape, class attribute, 2\n\
        Borderline, 0\nPattern, near placeholder name, 0\nPattern, broad handler, 0\n\
        Pattern, shared member default, 0\nVerdicts, none recorded";
    assert_eq!(
        out.matches(round2_block).count(),
        2,
        "the round 2 set's census block stands at each standing\n{out}"
    );
    let blocks_in_order = [alpha_block, round2_block, alpha_block, round2_block];
    let mut rest = out.as_str();
    let mut blocks_stand_in_order = true;
    for block in blocks_in_order {
        match rest.find(block) {
            Some(found) => rest = &rest[found + block.len()..],
            None => {
                blocks_stand_in_order = false;
                break;
            }
        }
    }
    assert!(
        blocks_stand_in_order,
        "the census blocks stand in the order the sets stand in the collection, \
            first, second, first, second\n{out}"
    );
    assert_eq!(
        closing_block(&out),
        "Total\nSets, 4\nFiles, 10\nJudgements, 16\n\
            Shape, bare except, 4\nShape, print call, 0\nShape, mutable default, 0\n\
            Shape, placeholder name, 4\nShape, call default, 2\nShape, class attribute, 6\n\
            Borderline, 0\nPattern, near placeholder name, 0\nPattern, broad handler, 0\n\
            Pattern, shared member default, 0\nVerdicts, none recorded",
        "census total over the interleaved fixture\n{out}"
    );
    let (code, out, _err) = run(&["verdicts", &path]);
    assert_eq!(code, 0, "verdicts over the interleaved fixture\n{out}");
    assert_eq!(
        out.matches("Verdicts, none recorded\nVerdicts read, 0\n")
            .count(),
        4,
        "each entry's section closing stands at each of its standings\n{out}"
    );
}

/// The pin of CK-58. Two constructed collections
/// stand driven over the shapes and categories
/// commands, the first carrying one set entry at
/// two standings whose two files each hold one
/// class attribute judgement, the second carrying
/// one set entry at two standings whose files
/// hold one bare except judgement and one print
/// call judgement, and every section's closing
/// of both readings stands asserted by the line
/// at the closing seat of its own slice. In the
/// first collection the class attribute section
/// carries the whole population of the shapes
/// reading, and in the second the smell section
/// carries the whole population of the categories
/// reading, the seats a count of occurrences
/// cannot assert, its count standing at two over
/// the correct output and at one where the
/// section's closing stands dropped, and the
/// last sections of the other readings stand
/// empty at the same seats. A build that drops
/// the closing of a reading's last section, that
/// prints it at another section's total, or that
/// counts occurrences of a closing in place of
/// the line at its seat fails here at the seat
/// it touches, where the nine standing pins
/// cannot see the failure, no standing fixture
/// standing at either seat.
#[test]
fn every_collection_command_selects_the_closing_line_of_a_section_carrying_the_whole_population() {
    let dir = temp_dir("whole-population-closings");
    let class_attribute = write(
        &dir,
        "class_attribute.json",
        "{\"sets\": [{\"label\": \"whole population set\", \"change_set\": {\"files\": [{\"file\": \"ledger.py\", \"diff\": \"--- a/ledger.py\\n+++ b/ledger.py\\n@@ -1,2 +1,3 @@\\n class Ledger:\\n+    marks = []\\n     pass\\n\"}, {\"file\": \"tally.py\", \"diff\": \"--- a/tally.py\\n+++ b/tally.py\\n@@ -1,2 +1,3 @@\\n class Tally:\\n+    counts = {}\\n     pass\\n\"}]}}, {\"label\": \"whole population set\", \"change_set\": {\"files\": [{\"file\": \"ledger.py\", \"diff\": \"--- a/ledger.py\\n+++ b/ledger.py\\n@@ -1,2 +1,3 @@\\n class Ledger:\\n+    marks = []\\n     pass\\n\"}, {\"file\": \"tally.py\", \"diff\": \"--- a/tally.py\\n+++ b/tally.py\\n@@ -1,2 +1,3 @@\\n class Tally:\\n+    counts = {}\\n     pass\\n\"}]}}]}",
    );
    let (code, out, _err) = run(&["shapes", &class_attribute]);
    assert_eq!(code, 0, "shapes over the class attribute fixture\n{out}");
    assert_eq!(
        closing_block(&out),
        "Sets read, 2\nJudgements read, 4",
        "shapes closing over the class attribute fixture\n{out}"
    );
    let shape_closings: [(&str, usize); 6] = [
        ("Shape, bare except", 0),
        ("Shape, print call", 0),
        ("Shape, mutable default", 0),
        ("Shape, placeholder name", 0),
        ("Shape, call default", 0),
        ("Shape, class attribute", 4),
    ];
    for (head, total) in shape_closings {
        let start = out.find(head).expect("a shape section stands");
        let rest = &out[start..];
        let section = match rest.find("\nShape, ") {
            Some(next) => &rest[..next],
            None => rest,
        };
        let closing = format!("Judgements read, {total}");
        assert_eq!(
            closing_seat_line(section),
            closing.as_str(),
            "the {head} section's closing stands as the line at the closing seat of its own slice\n{out}"
        );
        assert_eq!(
            closing_prefix(section)
                .lines()
                .filter(|line| *line == closing.as_str())
                .count(),
            1,
            "the {head} section's closing stands once among the lines standing before the reading's closing counts in its own slice\n{out}"
        );
    }
    let (code, out, _err) = run(&["categories", &class_attribute]);
    assert_eq!(
        code, 0,
        "categories over the class attribute fixture\n{out}"
    );
    assert_eq!(
        closing_block(&out),
        "Sets read, 2\nJudgements read, 4",
        "categories closing over the class attribute fixture\n{out}"
    );
    let category_closings: [(&str, usize); 3] = [
        ("Category, naming", 0),
        ("Category, structure", 4),
        ("Category, smell", 0),
    ];
    for (head, total) in category_closings {
        let start = out.find(head).expect("a category section stands");
        let rest = &out[start..];
        let section = match rest.find("\nCategory, ") {
            Some(next) => &rest[..next],
            None => rest,
        };
        let closing = format!("Judgements read, {total}");
        assert_eq!(
            closing_seat_line(section),
            closing.as_str(),
            "the {head} section's closing stands as the line at the closing seat of its own slice\n{out}"
        );
        assert_eq!(
            closing_prefix(section)
                .lines()
                .filter(|line| *line == closing.as_str())
                .count(),
            1,
            "the {head} section's closing stands once among the lines standing before the reading's closing counts in its own slice\n{out}"
        );
    }
    let smell = write(
        &dir,
        "smell.json",
        "{\"sets\": [{\"label\": \"whole population set\", \"change_set\": {\"files\": [{\"file\": \"porter.py\", \"diff\": \"--- a/porter.py\\n+++ b/porter.py\\n@@ -1,3 +1,4 @@\\n try:\\n     carry()\\n+except:\\n     pass\\n\"}, {\"file\": \"herald.py\", \"diff\": \"--- a/herald.py\\n+++ b/herald.py\\n@@ -1,1 +1,2 @@\\n def announce():\\n+    print(\\\"ready\\\")\\n\"}]}}, {\"label\": \"whole population set\", \"change_set\": {\"files\": [{\"file\": \"porter.py\", \"diff\": \"--- a/porter.py\\n+++ b/porter.py\\n@@ -1,3 +1,4 @@\\n try:\\n     carry()\\n+except:\\n     pass\\n\"}, {\"file\": \"herald.py\", \"diff\": \"--- a/herald.py\\n+++ b/herald.py\\n@@ -1,1 +1,2 @@\\n def announce():\\n+    print(\\\"ready\\\")\\n\"}]}}]}",
    );
    let (code, out, _err) = run(&["shapes", &smell]);
    assert_eq!(code, 0, "shapes over the smell fixture\n{out}");
    assert_eq!(
        closing_block(&out),
        "Sets read, 2\nJudgements read, 4",
        "shapes closing over the smell fixture\n{out}"
    );
    let shape_closings: [(&str, usize); 6] = [
        ("Shape, bare except", 2),
        ("Shape, print call", 2),
        ("Shape, mutable default", 0),
        ("Shape, placeholder name", 0),
        ("Shape, call default", 0),
        ("Shape, class attribute", 0),
    ];
    for (head, total) in shape_closings {
        let start = out.find(head).expect("a shape section stands");
        let rest = &out[start..];
        let section = match rest.find("\nShape, ") {
            Some(next) => &rest[..next],
            None => rest,
        };
        let closing = format!("Judgements read, {total}");
        assert_eq!(
            closing_seat_line(section),
            closing.as_str(),
            "the {head} section's closing stands as the line at the closing seat of its own slice\n{out}"
        );
        assert_eq!(
            closing_prefix(section)
                .lines()
                .filter(|line| *line == closing.as_str())
                .count(),
            1,
            "the {head} section's closing stands once among the lines standing before the reading's closing counts in its own slice\n{out}"
        );
    }
    let (code, out, _err) = run(&["categories", &smell]);
    assert_eq!(code, 0, "categories over the smell fixture\n{out}");
    assert_eq!(
        closing_block(&out),
        "Sets read, 2\nJudgements read, 4",
        "categories closing over the smell fixture\n{out}"
    );
    let category_closings: [(&str, usize); 3] = [
        ("Category, naming", 0),
        ("Category, structure", 0),
        ("Category, smell", 4),
    ];
    for (head, total) in category_closings {
        let start = out.find(head).expect("a category section stands");
        let rest = &out[start..];
        let section = match rest.find("\nCategory, ") {
            Some(next) => &rest[..next],
            None => rest,
        };
        let closing = format!("Judgements read, {total}");
        assert_eq!(
            closing_seat_line(section),
            closing.as_str(),
            "the {head} section's closing stands as the line at the closing seat of its own slice\n{out}"
        );
        assert_eq!(
            closing_prefix(section)
                .lines()
                .filter(|line| *line == closing.as_str())
                .count(),
            1,
            "the {head} section's closing stands once among the lines standing before the reading's closing counts in its own slice\n{out}"
        );
    }
}
