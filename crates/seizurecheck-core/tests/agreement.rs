//! Every way of analysing a video gives each rule set the same result.

#[path = "agreement/first_batch.rs"]
mod first_batch;
#[path = "agreement/scenes.rs"]
mod scenes;
#[path = "agreement/stripes.rs"]
mod stripes;
#[path = "agreement/varied.rs"]
mod varied;
#[path = "agreement/ways.rs"]
mod ways;

use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;

use scenes::Clip;
use seizurecheck_core::rule_set::{NHK_JBA_2020, RULE_SETS, TRACE_2024};
use stripes::{Rest, Rested};

/// Compares the clips `clip` gives for `seeds` on `workers` threads and prints how many each rule
/// set fails.
fn check(seeds: std::ops::Range<u64>, workers: usize, clip: impl Fn(u64) -> Clip + Sync) {
    let next = AtomicU64::new(seeds.start);
    let fails = Mutex::new([0_u32; RULE_SETS.len()]);
    let wrong = Mutex::new(Vec::new());
    thread::scope(|scope| {
        for _ in 0..workers {
            scope.spawn(|| {
                loop {
                    let seed = next.fetch_add(1, Ordering::Relaxed);
                    if seed >= seeds.end {
                        break;
                    }
                    let clip = clip(seed);
                    let compared = ways::compare(&clip.frames, &clip.ranges);
                    for (sum, &fail) in fails.lock().expect("fails").iter_mut().zip(&compared.fails)
                    {
                        *sum += u32::from(fail);
                    }
                    if !compared.differences.is_empty() {
                        let list = compared.differences.join("\n    ");
                        println!("DIFFERS {}\n    {list}", clip.name);
                        wrong.lock().expect("clips").push(clip.name);
                    }
                }
            });
        }
    });
    let clips = seeds.end - seeds.start;
    for (rule_set, fails) in RULE_SETS.iter().zip(fails.into_inner().expect("fails")) {
        println!("{}: {fails} of {clips} clips fail", rule_set.short_name);
    }
    let wrong = wrong.into_inner().expect("clips");
    assert!(
        wrong.is_empty(),
        "{} of {clips} clips differ: {wrong:#?}",
        wrong.len()
    );
}

/// One known fault never showed here: balanced transitions that a batch counts from an
/// out-of-date copy of shared runs. `each_rule_set_gets_its_own_result_on_random_clips` in
/// `src/analysis/batch_all6.rs` has clips that show it.
#[test]
fn every_way_gives_the_same_results_on_random_scenes() {
    check(1..61, 4, |seed| scenes::clip(seed, 200));
}

/// Bright still stripes are a pattern for NHK/JBA only. Its detector once took over the note
/// "this frame has no pattern" when it separated from ITU-R's, so NHK/JBA passed what it fails
/// alone.
#[test]
fn every_way_fails_bright_stripes_under_nhk_jba_only() {
    for (rate, shown) in [(24, 13), (25, 13), (30, 16)] {
        let clip = stripes::bright(rate, shown);
        let compared = ways::compare(&clip.frames, &clip.ranges);
        let fails = RULE_SETS.map(|rule_set| rule_set.id == NHK_JBA_2020.id);
        assert_eq!(compared.fails, fails, "{}", clip.name);
        assert!(
            compared.differences.is_empty(),
            "{}: {:#?}",
            clip.name,
            compared.differences
        );
    }
}

/// The turning points with the limit of 160 cd/m² and those without it share one state where the two are
/// the same. Bright changes in grey part them. A first batch that takes them for the same where the
/// picture rests in its first frame passes this clip under both rule sets (issue 1175).
#[test]
fn every_way_fails_bright_changes_in_grey_under_nhk_jba_and_trace() {
    let clip = first_batch::bright_grey_that_rests();
    let compared = ways::compare(&clip.frames, &clip.ranges);
    let failing = [NHK_JBA_2020.id, TRACE_2024.id];
    let fails = RULE_SETS.map(|rule_set| failing.contains(&rule_set.id));
    assert_eq!(compared.fails, fails, "{}", clip.name);
    assert_eq!(compared.differences, [""; 0], "{}", clip.name);
}

#[test]
fn every_way_gives_the_same_results_when_the_first_batch_starts_late() {
    check(1..101, 4, first_batch::clip);
}

#[test]
fn every_way_gives_the_same_results_on_varied_scenes() {
    check(1..41, 4, |seed| varied::clip(seed, 120));
}

#[test]
fn every_way_gives_the_same_results_on_moving_flashes() {
    check(1..31, 4, |seed| varied::moving(seed, 80));
}

#[test]
fn every_way_gives_the_same_results_on_quick_flashes() {
    check(1..61, 4, |seed| varied::quick(seed, 100));
}

#[test]
fn every_way_gives_the_same_results_on_flashes_around_a_limit() {
    check(1..101, 4, varied::around_a_limit);
}

#[test]
fn every_way_gives_the_same_results_on_cycles_of_colours() {
    check(1..61, 4, |seed| varied::turning(seed, 150));
}

/// The red counts where the flash is and within the second, also where only the unbroken reading of the
/// red share dates it that late. The first second in which the flash is over the limit begins between
/// the date of that reading and those of the others. The column stays red, so the count per pixel has
/// no flash there and the one over the whole frame decides.
#[test]
fn a_red_that_turns_through_four_colours_refuses_a_moving_flash_the_relaxed_tier_in_every_way() {
    for (turns_at, column, refused) in [(14, 80, true), (14, 304, false), (8, 80, false)] {
        let clip = varied::gentle_over_a_turning_red(turns_at, column);
        let compared = ways::compare(&clip.frames, &clip.ranges);
        assert_eq!(compared.differences, [""; 0], "{}", clip.name);
        for (rule_set, fails) in RULE_SETS.iter().zip(compared.fails) {
            if rule_set.id == NHK_JBA_2020.id {
                assert_eq!(fails, refused, "{}", clip.name);
            }
        }
    }
}

#[test]
fn every_way_gives_the_same_results_on_stripes() {
    check(1..61, 4, stripes::random);
}

#[test]
fn every_way_gives_the_same_results_on_stripes_that_pulse_while_they_move() {
    check(1..31, 4, stripes::pulsing);
}

/// In clip 12 a second reading that starts late is accepted and decides the frames that fail, so a
/// wrong result of that reading shows there.
#[test]
fn every_way_gives_the_same_results_on_stripes_that_move_again_after_a_rest() {
    check(1..13, 4, stripes::rested);
}

/// Stripes that move back after a rest change direction, and the lower area limit applies. A second
/// reading that started too late for the first move passed this clip.
#[test]
fn stripes_that_move_back_after_a_rest_fail_in_every_way() {
    check_rested(true, Rest::Swap(60));
}

/// The same without a change of light and dark. A second reading that started too late failed frames
/// that keep the rule too.
#[test]
fn stripes_that_move_back_after_a_plain_rest_fail_in_every_way() {
    check_rested(true, Rest::Plain);
}

/// Stripes that move on the same way after a rest never change direction. A second reading that
/// started too late took them for pulsing ones and failed this clip.
#[test]
fn stripes_that_move_on_after_a_rest_pass_in_every_way() {
    check_rested(false, Rest::Plain);
}

/// Every way of analysis: each rule set alone and all six, on one thread and on several.
fn check_rested(returns: bool, how: Rest) {
    let clip = Rested {
        size: (480, 45),
        rate: 25,
        lumas: [40, 120],
        bar: 8,
        slow: 2,
        alone: 300,
        shares: [22, 12],
        moving: 30,
        rest: 420,
        how,
        returns,
        last: 30,
        later: 1,
    }
    .clip();
    let compared = ways::compare(&clip.frames, &clip.ranges);
    assert_eq!(compared.differences, [""; 0], "{}", clip.name);
    for (rule_set, fails) in RULE_SETS.iter().zip(compared.fails) {
        if rule_set.pattern.is_some() {
            assert_eq!(fails, returns, "{}: {}", rule_set.short_name, clip.name);
        }
    }
}

/// Reads `SEIZURECHECK_SEEDS`, such as `5000..15000`.
#[test]
#[ignore = "the random scenes on many more clips, for a change to how frames are counted"]
fn every_way_gives_the_same_results_on_many_random_scenes() {
    check(many_seeds(), 6, |seed| scenes::clip(seed, 400));
}

/// Reads `SEIZURECHECK_SEEDS` too.
#[test]
#[ignore = "late first batches on many more clips, for a change to what a batch takes over"]
fn every_way_gives_the_same_results_on_many_late_first_batches() {
    check(many_seeds(), 6, first_batch::clip);
}

/// Reads `SEIZURECHECK_SEEDS` too.
#[test]
#[ignore = "the varied scenes on many more clips, for a change to how frames are measured"]
fn every_way_gives_the_same_results_on_many_varied_scenes() {
    check(many_seeds(), 6, |seed| varied::clip(seed, 300));
}

/// Reads `SEIZURECHECK_SEEDS` too.
#[test]
#[ignore = "the moving flashes on many more clips, for a change to how flashes are followed"]
fn every_way_gives_the_same_results_on_many_moving_flashes() {
    check(many_seeds(), 6, |seed| varied::moving(seed, 200));
}

/// Reads `SEIZURECHECK_SEEDS` too.
#[test]
#[ignore = "the quick flashes on many more clips, for a change to how batches are counted"]
fn every_way_gives_the_same_results_on_many_quick_flashes() {
    check(many_seeds(), 6, |seed| varied::quick(seed, 300));
}

/// Reads `SEIZURECHECK_SEEDS` too.
#[test]
#[ignore = "flashes around a limit on many more clips, for a change to how a limit is compared"]
fn every_way_gives_the_same_results_on_many_flashes_around_a_limit() {
    check(many_seeds(), 6, varied::around_a_limit);
}

/// Reads `SEIZURECHECK_SEEDS` too.
#[test]
#[ignore = "cycles of colours on many more clips, for a change to how the red share is followed"]
fn every_way_gives_the_same_results_on_many_cycles_of_colours() {
    check(many_seeds(), 6, |seed| varied::turning(seed, 360));
}

/// Reads `SEIZURECHECK_SEEDS` too.
#[test]
#[ignore = "the pulsing stripes on many more clips, for a change to how patterns are measured"]
fn every_way_gives_the_same_results_on_many_pulsing_stripes() {
    check(many_seeds(), 6, stripes::pulsing);
}

/// Reads `SEIZURECHECK_SEEDS` too.
#[test]
#[ignore = "the stripes on many more clips, for a change to how patterns are measured"]
fn every_way_gives_the_same_results_on_many_stripes() {
    check(many_seeds(), 6, stripes::random);
}

/// Reads `SEIZURECHECK_SEEDS` too.
#[test]
#[ignore = "the rested stripes on many more clips, for a change to where patterns are read again"]
fn every_way_gives_the_same_results_on_many_rested_stripes() {
    check(many_seeds(), 6, stripes::rested);
}

fn many_seeds() -> std::ops::Range<u64> {
    scenes::seeds(1_000..3_000)
}

/// Throwaway.
#[test]
#[ignore = "throwaway"]
fn exp_choices() {
    let seeds = many_seeds();
    let next = AtomicU64::new(seeds.start);
    let wrong = AtomicU64::new(0);
    thread::scope(|scope| {
        for _ in 0..4 {
            scope.spawn(|| {
                loop {
                    let seed = next.fetch_add(1, Ordering::Relaxed);
                    if seed >= seeds.end {
                        break;
                    }
                    let clip = first_batch::clip(seed);
                    let differences = ways::compare_choices(&clip, seed);
                    if !differences.is_empty() {
                        wrong.fetch_add(1, Ordering::Relaxed);
                        println!("DIFFERS {}\n    {}", clip.name, differences.join("\n    "));
                    }
                }
            });
        }
    });
    let wrong = wrong.into_inner();
    println!("{wrong} of {} clips differ", seeds.end - seeds.start);
    assert_eq!(wrong, 0);
}

/// Throwaway.
#[test]
#[ignore = "throwaway"]
fn exp_orders() {
    let one = first_batch::clip(205_470);
    println!("ONE {}\n    {}", one.name, ways::compare_orders(&one).join("\n    "));
    let seeds = many_seeds();
    let next = AtomicU64::new(seeds.start);
    let wrong = AtomicU64::new(0);
    thread::scope(|scope| {
        for _ in 0..4 {
            scope.spawn(|| {
                loop {
                    let seed = next.fetch_add(1, Ordering::Relaxed);
                    if seed >= seeds.end {
                        break;
                    }
                    for clip in [stripes::random(seed), stripes::pulsing(seed), first_batch::clip(seed)] {
                        let differences = ways::compare_orders(&clip);
                        if !differences.is_empty() {
                            wrong.fetch_add(1, Ordering::Relaxed);
                            println!("DIFFERS {}\n    {}", clip.name, differences.join("\n    "));
                        }
                    }
                }
            });
        }
    });
    println!("{} of {} clips differ", wrong.into_inner(), 3 * (seeds.end - seeds.start));
}

type Raw = first_batch::Raw;

/// Which case is looked for: ITU-R first and NHK/JBA different, as in the command, or the other way.
static COMMAND: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// 0: any difference, 1: another verdict.
static VERDICT: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

fn order() -> [seizurecheck_core::rule_set::RuleSet; 2] {
    let itu = seizurecheck_core::rule_set::ITU_R_BT1702_3;
    if COMMAND.load(Ordering::Relaxed) { [itu, NHK_JBA_2020] } else { [NHK_JBA_2020, itu] }
}

fn wrong_itu(raw: &Raw) -> bool {
    let pairs = ways::pair(&raw.frames(), order());
    if VERDICT.load(Ordering::Relaxed) { pairs[1].0.verdict != pairs[1].1.verdict } else { pairs[1].0 != pairs[1].1 }
}

/// Fewer frames, a smaller picture, no colour and fewer greys, as long as the result differs.
fn smallest(mut raw: Raw) -> Raw {
    loop {
        let before = (raw.pictures.len(), raw.size, greys(&raw).len());
        let mut chunk = raw.pictures.len() / 2;
        while chunk > 0 {
            let mut at = 0;
            while at + chunk <= raw.pictures.len() && raw.pictures.len() > chunk {
                let mut less = raw.clone();
                less.pictures.drain(at..at + chunk);
                if wrong_itu(&less) { raw = less; } else { at += chunk; }
            }
            chunk /= 2;
        }
        for (width, height) in [(64, 48), (64, 64), (128, 48), (128, 64), (128, 96), (192, 48), (192, 96), (256, 48), (256, 64)] {
            if width > raw.size.0 || height > raw.size.1 || (width, height) == raw.size { continue; }
            let columns = raw.size.0 / 2;
            let less = Raw {
                size: (width, height),
                rate: raw.rate,
                pictures: raw.pictures.iter().map(|blocks| (0..width * height / 4).map(|index| blocks[index / (width / 2) * columns + index % (width / 2)]).collect()).collect(),
            };
            if wrong_itu(&less) { raw = less; break; }
        }
        let mut less = raw.clone();
        less.pictures.iter_mut().flatten().for_each(|block| { block[1] = 128; block[2] = 128; });
        if less.pictures != raw.pictures && wrong_itu(&less) { raw = less; }
        let all = greys(&raw);
        for &from in &all {
            for &to in &all {
                if from == to { continue; }
                let mut less = raw.clone();
                less.pictures.iter_mut().flatten().filter(|block| **block == from).for_each(|block| *block = to);
                if less.pictures != raw.pictures && wrong_itu(&less) { raw = less; }
            }
        }
        if before == (raw.pictures.len(), raw.size, greys(&raw).len()) { return raw; }
    }
}

fn greys(raw: &Raw) -> Vec<[u8; 3]> {
    raw.pictures.iter().flatten().copied().collect::<std::collections::BTreeSet<_>>().into_iter().collect()
}

fn show(raw: &Raw) {
    println!("SHOW {:?} {} fps {} frames, colours {:?}", raw.size, raw.rate, raw.pictures.len(), greys(raw));
    let columns = raw.size.0 / 2;
    let all = greys(raw);
    let mut last = None;
    for (at, blocks) in raw.pictures.iter().enumerate() {
        if last == Some(blocks) { println!("SHOW {at}: same"); continue; }
        last = Some(blocks);
        let mut rows: Vec<(String, usize)> = Vec::new();
        for row in blocks.chunks(columns) {
            let text: String = row.iter().map(|block| char::from(b'a' + u8::try_from(all.iter().position(|c| c == block).unwrap().min(25)).unwrap())).collect();
            match rows.last_mut() { Some((same, count)) if *same == text => *count += 1, _ => rows.push((text, 1)) }
        }
        for (text, count) in rows.iter().take(14) { println!("SHOW {at}: {count} x {text}"); }
        if rows.len() > 14 { println!("SHOW {at}: {} kinds of rows", rows.len()); }
    }
    for (got, wanted) in ways::pair(&raw.frames(), order()) {
        println!("SHOW {} together {:?} {:?}", wanted.rule_set.short_name, got.verdict, got.pattern);
        println!("SHOW {} alone    {:?} {:?}", wanted.rule_set.short_name, wanted.verdict, wanted.pattern);
    }
}

/// Throwaway.
#[test]
#[ignore = "throwaway"]
fn exp_smallest() {
    let raw = first_batch::raw(205_470);
    println!("SHOW differs before: {}", wrong_itu(&raw));
    if wrong_itu(&raw) { show(&smallest(raw)); }
}

/// Throwaway: how often each rule set differs in each order, and where a verdict changes.
#[test]
#[ignore = "throwaway"]
fn exp_verdicts() {
    let seeds = many_seeds();
    let next = AtomicU64::new(seeds.start);
    let until = std::time::Instant::now() + std::time::Duration::from_secs(2400);
    let counts = std::sync::Mutex::new(std::collections::BTreeMap::<String, (usize, Option<(usize, u64)>)>::new());
    let itu = seizurecheck_core::rule_set::ITU_R_BT1702_3;
    thread::scope(|scope| {
        for _ in 0..4 {
            scope.spawn(|| {
                while std::time::Instant::now() < until {
                    let seed = next.fetch_add(1, Ordering::Relaxed);
                    if seeds.end - seeds.start > 1 && seed >= seeds.end { break; }
                    let mut random = scenes::Random(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
                    for _ in 0..4 { random.below(2); }
                    let raw = Raw::stripes(&mut random);
                    let frames = raw.frames();
                    for order in [[NHK_JBA_2020, itu], [itu, NHK_JBA_2020]] {
                        for (got, wanted) in ways::pair(&frames, order) {
                            let kind = if got == wanted { "same".to_owned() } else { format!("DIFFERENT together {:?} alone {:?}", got.verdict, wanted.verdict) };
                            let key = format!("{} first, {}: {kind}", order[0].short_name, wanted.rule_set.short_name);
                            if got != wanted { println!("SEED {seed} {} frames: {key}", frames.len()); }
                            let mut counts = counts.lock().unwrap();
                            let entry = counts.entry(key).or_default();
                            entry.0 += 1;
                            let size = (frames.len(), seed);
                            if entry.1.is_none_or(|least| size < least) { entry.1 = Some(size); }
                        }
                    }
                }
            });
        }
    });
    let counts = counts.into_inner().unwrap();
    for (key, (count, least)) in &counts { println!("COUNT {count} {key}, shortest (frames, seed) {least:?}"); }
    for (key, (_, least)) in &counts {
        if key.contains("DIFFERENT") && key.starts_with(NHK_JBA_2020.short_name) && key.contains(itu.short_name) {
            let mut random = scenes::Random(least.unwrap().1.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
            for _ in 0..4 { random.below(2); }
            println!("SHOW ---- {key}");
            show(&Raw::stripes(&mut random));
        }
    }
}

/// Throwaway: the order of the command only, on many clips, then the smallest clip of each kind.
#[test]
#[ignore = "throwaway"]
fn exp_command_order() {
    COMMAND.store(true, Ordering::Relaxed);
    let clip_of = |seed: u64| {
        let mut random = scenes::Random(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
        for _ in 0..4 { random.below(2); }
        Raw::stripes(&mut random)
    };
    let known = clip_of(1_008_723);
    if wrong_itu(&known) { println!("SHOW ---- seed 1008723"); show(&smallest(known)); }
    let seeds = many_seeds();
    let next = AtomicU64::new(seeds.start);
    let until = std::time::Instant::now() + std::time::Duration::from_secs(1500);
    let found = std::sync::Mutex::new(std::collections::BTreeMap::<String, (usize, usize, u64)>::new());
    let all = AtomicU64::new(0);
    thread::scope(|scope| {
        for _ in 0..4 {
            scope.spawn(|| {
                while std::time::Instant::now() < until {
                    let seed = next.fetch_add(1, Ordering::Relaxed);
                    let frames = clip_of(seed).frames();
                    all.fetch_add(1, Ordering::Relaxed);
                    let (got, wanted) = ways::pair(&frames, order()).pop().unwrap();
                    if got == wanted { continue; }
                    let key = format!("together {:?} alone {:?}", got.verdict, wanted.verdict);
                    println!("SEED {seed} {} frames: {key}", frames.len());
                    let mut found = found.lock().unwrap();
                    let entry = found.entry(key).or_insert((0, usize::MAX, 0));
                    entry.0 += 1;
                    if frames.len() < entry.1 { entry.1 = frames.len(); entry.2 = seed; }
                }
            });
        }
    });
    println!("COUNT {} clips", all.into_inner());
    for (key, (count, _, seed)) in found.into_inner().unwrap() {
        println!("COUNT {count} {key}");
        let words: Vec<&str> = key.split(' ').collect();
        VERDICT.store(words[1] != words[3], Ordering::Relaxed);
        println!("SHOW ---- {key}, seed {seed}");
        show(&smallest(clip_of(seed)));
    }
}

/// Throwaway: the known clips in both orders.
#[test]
#[ignore = "throwaway"]
fn exp_known() {
    let itu = seizurecheck_core::rule_set::ITU_R_BT1702_3;
    let first = [("first batch 205470", first_batch::raw(205_470))];
    let stripes = [1_741, 1_009_973, 1_013_464, 1_008_723, 5_001_503, 6_022_482].map(|seed: u64| {
        let mut random = scenes::Random(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
        for _ in 0..4 { random.below(2); }
        (match seed { 1_741 => "1741", 1_009_973 => "1009973", 1_013_464 => "1013464", 1_008_723 => "1008723", 5_001_503 => "5001503", _ => "6022482" }, Raw::stripes(&mut random))
    });
    for (name, raw) in first.iter().chain(&stripes) {
        for order in [[NHK_JBA_2020, itu], [itu, NHK_JBA_2020]] {
            for (got, wanted) in ways::pair(&raw.frames(), order) {
                println!("KNOWN {name}: {} first, {}: {} together {:?} alone {:?} areas {:?} / {:?}", order[0].short_name, wanted.rule_set.short_name,
                    if got == wanted { "same" } else { "DIFFERENT" }, got.verdict, wanted.verdict,
                    got.pattern.iter().flat_map(|p| &p.failures).map(|f| (f.kind, f.area_pixels)).collect::<Vec<_>>(), wanted.pattern.iter().flat_map(|p| &p.failures).map(|f| (f.kind, f.area_pixels)).collect::<Vec<_>>());
            }
        }
    }
}
