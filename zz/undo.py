"""Takes one or both parts of the repair out again, and leaves the tests."""
import sys
p = "crates/seizurecheck-core/src/analysis.rs"
s = open(p).read()
parts = {
    "again": ("                    ledger.exact_dropped[s] = Some(dropped);\n", ""),
    "repeat": ("ledger.last_unverified_mask = hidden;", "ledger.last_unverified_mask = hidden & 0;"),
    "stage": ("|| result.as_deref().is_some_and(over_a_limit))", "|| (false && result.as_deref().is_some_and(over_a_limit)))"),
}
for name in sys.argv[1:]:
    old, new = parts[name]
    assert s.count(old) == 1, name
    s = s.replace(old, new)
open(p, "w").write(s)
