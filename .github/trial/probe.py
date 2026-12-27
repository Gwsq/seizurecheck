"""Adds clocks to the steps of offer_stream and counters to the buffers of the block ranges."""
import re
def edit(p, pairs):
    s = open(p).read()
    for a, b, n in pairs:
        assert s.count(a) == n, (p, a, s.count(a)); s = s.replace(a, b)
    open(p, 'w').write(s)
C = 'crates/seizurecheck-core/src/'
edit(C + 'analysis/batch.rs', [
    ('                    let mut prep = self.prepare_all6_p1b(raw);\n', '                    let t = std::time::Instant::now();\n                    let mut prep = self.prepare_all6_p1b(raw);\n                    super::stages::probe(0, t);\n                    let t = std::time::Instant::now();\n', 1),
    ('                    if let Some(next_plan) = next_overlap {\n', '                    super::stages::probe(1, t);\n                    if let Some(next_plan) = next_overlap {\n                        let t = std::time::Instant::now();\n', 1),
    ('                            window.as_deref(),\n                        );\n                        for (frame_idx, pic) in win_caps {\n', '                            window.as_deref(),\n                        );\n                        super::stages::probe(2, t);\n                        for (frame_idx, pic) in win_caps {\n', 1),
    ('                        self.commit_all6_p2(prep, p1b_out, 0, &mut |_, analyzer| {', '                        let t = std::time::Instant::now();\n                        self.commit_all6_p2(prep, p1b_out, 0, &mut |_, analyzer| {', 2),
    ('                        self.step_async_window(window.as_deref());\n', '                        super::stages::probe(3, t);\n                        self.step_async_window(window.as_deref());\n', 2),
])
edit(C + 'analysis/stages.rs', [
    ('/// The luminance and the saturated-red flag of the newest frames under one\n/// photometric model.\n', '''pub(super) static CLOCKS: [std::sync::atomic::AtomicU64; 12] = [const { std::sync::atomic::AtomicU64::new(0) }; 12];
pub(super) fn count(at: usize, by: u64) -> u64 {
    CLOCKS[at].fetch_add(by, std::sync::atomic::Ordering::Relaxed)
}
/// Steps: 0 prepare, 1 refill and plan, 2 work on shares, 3 commit; 4 batches; 5 to 10 buffers.
pub(super) fn probe(at: usize, since: std::time::Instant) {
    count(at, u64::try_from(since.elapsed().as_nanos()).unwrap_or(0));
    if at == 3 {
        count(4, 1);
        let all: Vec<u64> = CLOCKS.iter().map(|c| c.load(std::sync::atomic::Ordering::Relaxed)).collect();
        eprintln!("PROBE {all:?}");
    }
}

/// The luminance and the saturated-red flag of the newest frames under one
/// photometric model.
''', 1),
    ('        vec![(u32::MAX, 0_u32); len]\n    }\n', '        count(6, 1);\n        vec![(u32::MAX, 0_u32); len]\n    }\n', 1),
    ('pub(super) fn take_block_range_buffer(&mut self, len: usize) -> Vec<(u32, u32)> {\n', 'pub(super) fn take_block_range_buffer(&mut self, len: usize) -> Vec<(u32, u32)> {\n        count(5, 1);\n', 1),
])
edit(C + 'analysis/batch_all6.rs', [
    ('    let mut block_outs: [Vec<Vec<(u32, u32)>>; 2] = [\n', '    let t = std::time::Instant::now();\n    let mut block_outs: [Vec<Vec<(u32, u32)>>; 2] = [\n', 1),
    ('            .map(|_| photometries[1].take_block_range_buffer(block_len))\n            .collect(),\n    ];\n', '            .map(|_| photometries[1].take_block_range_buffer(block_len))\n            .collect(),\n    ];\n    super::stages::probe(7, t);\n', 1),
])
