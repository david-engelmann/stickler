//! Minimal library example for `stickler`.
//!
//! Run from a clone with `cargo run --quiet --example quickstart`.

use stickler::checker::check_diff_flagged;

fn main() {
    let diff = "\
--- a/pipeline.py
+++ b/pipeline.py
@@ -1,4 +1,7 @@
-def collect_items(rows):
-    return list(rows)
+def collect_items(rows=[]):
+    try:
+        return list(rows)
+    except BaseException:
+        return []
";

    let (objections, borderline_flags) = check_diff_flagged(diff);
    println!("deterministic objections, {}", objections.len());
    for (shape, obj) in &objections {
        println!("  shape {}, {}", shape, obj.flaw);
        println!("  rewrite, {}", obj.rewrite);
    }
    println!(
        "borderline flags escalated for model seats, {}",
        borderline_flags.len()
    );
    for flag in &borderline_flags {
        println!("  line {}, pattern {}", flag.line, flag.pattern);
    }
}
