"""Prints each refused plan of a group with its line, each group with its length and each frame analysed alone."""
import re
p = "crates/seizurecheck-core/src/analysis/batch_all6.rs"; L = open(p).read().split("\n")
i = next(k for k, l in enumerate(L) if "fn plan_all6_batch_at(" in l); j = next(k for k in range(i, len(L)) if L[k] == "    }")
n = 0
for k in range(i, j):
    if "return None;" in L[k]: L[k] = L[k].replace("return None;", f'{{ eprintln!("ZZ refused {k + 1} {{frames}}"); return None; }}'); n += 1
c = next(k for k, l in enumerate(L) if "fn commit_all6_p2(" in l); e = next(k for k in range(c, len(L)) if L[k].endswith(") {"))
L.insert(e + 1, '        eprintln!("ZZ group {}", prep.plan.frames.len());')
open(p, "w").write("\n".join(L)); print("refusals marked", n)
p = "crates/seizurecheck-core/src/analysis.rs"; t = open(p).read()
a = "    fn analyse(&mut self, frame: &Frame) -> Result<(), AnalysisError> {\n"; assert t.count(a) == 1
open(p, "w").write(t.replace(a, a + '        eprintln!("ZZ alone {}", self.frames);\n'))
