"""faults.py WHAT PART: plants each fault of the part and says whether the tests find it."""
import subprocess, sys
RED = "crates/seizurecheck-core/src/flash/red.rs"; ALL6 = "crates/seizurecheck-core/src/analysis/batch_all6.rs"; ST = "crates/seizurecheck-core/src/analysis/stages.rs"
F = {"if10": [
 ("the other channel", RED, "select_unpredictable(green_moved, now_b, now_g)", "select_unpredictable(green_moved, now_g, now_b)"),
 ("also pixels with a leg", RED, "& !(act_a | act_b | b_red_a", "& !(b_red_a"),
 ("also pixels with red", RED, "& !(act_a | act_b | b_red_a | n_red_a | b_red_b | n_red_b)", "& !(act_a | act_b)"),
 ("limit reached, red", RED, "let of_red = i16::from(now_b) > mor_a", "let of_red = i16::from(now_b) >= mor_a"),
 ("limit reached, others", RED, "let of_other = i16::from(other) > mog_a", "let of_other = i16::from(other) >= mog_a"),
 ("limit of the covered model", RED, "let of_other = i16::from(other) > mog_a", "let of_other = i16::from(other) > mog_b"),
 ("no clamp", RED, "let red_moved = before_r[i].max(clamp_low) != now_r.max(clamp_low)", "let red_moved = before_r[i] != now_r"),
], "fc1": [
 ("joined in the wrong order", ST, "*joined = [r, g, b];", "*joined = [r, b, g];"),
 ("split in the wrong order", ST, "(*red, *green, *blue) = (r, g, b);", "(*red, *green, *blue) = (r, b, g);"),
 ("kept in the wrong order", ALL6, "zip([&*now_r, now_g, now_b])", "zip([&*now_r, now_b, now_g])"),
 ("the two frames before the batch swapped", ALL6, "in [pre_older_code_ref, pre_prev_code_ref]", "in [pre_prev_code_ref, pre_older_code_ref]"),
 ("the frame before from the ring", ALL6, "let prev = match place.checked_sub(1)", "let prev = match place.checked_sub(3)"),
 ("two frames before from the ring", ALL6, "let older = match place.checked_sub(2)", "let older = match place.checked_sub(3)"),
]}
T = {"if10": ["single_channel_pair"], "fc1": ["joined_planes", "a_rewrite_keeps", "analysis::batch_all6", "analysis::plain"]}
what, part = sys.argv[1], int(sys.argv[2]); missed = 0
for name, path, old, new in F[what][part::3]:
    s = open(path).read(); assert s.count(old) == 1, (name, s.count(old))
    open(path, "w").write(s.replace(old, new))
    c = ["cargo", "test", "--locked", "-p", "seizurecheck-core", "--lib"]
    b = subprocess.run(c + ["--no-run"], capture_output=True, text=True)
    if b.returncode: print(b.stderr[-3000:]); sys.exit("does not build: " + name)
    r = subprocess.run(c + ["--"] + T[what], capture_output=True, text=True)
    found = [l for l in r.stdout.splitlines() if l.startswith("test ") and l.endswith("FAILED")]
    print("FOUND" if found else "MISSED", name, *(l.split()[1] for l in found[:6]), flush=True); missed += not found
    open(path, "w").write(s)
sys.exit(missed > 0)
