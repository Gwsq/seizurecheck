//! Throwaway: switches each memory change of the joint film program on or off by a variable. Never
//! part of a release.
#![allow(clippy::pedantic, clippy::restriction, clippy::nursery)]

use std::sync::OnceLock;

/// What the variables `SC_TRIAL_...` say.
#[allow(missing_docs)]
#[derive(Clone, Copy, Debug)]
pub struct Settings {
    pub e4: bool,
    pub replay_at_once: bool,
    pub shared_pool: bool,
    pub map_cap: usize,
    pub no_spare: bool,
    pub use_full_75: bool,
    pub flush_flash: bool,
    pub short_queues: bool,
    pub strengths_once: bool,
    pub edge_lists: bool,
    /// After how many frames a waiting pattern worker loses large lists of edges. 0, which no variable
    /// can say, is as soon as it runs out of work.
    pub edge_wait: usize,
    /// How many of the pattern workers that wait keep their lists of edges, those that waited
    /// least. 0, which no variable can say, is none.
    pub edge_keep: usize,
    /// The room for edges, in MiB, that always stays with a worker.
    pub edge_kept_mib: usize,
    pub undo_lists: bool,
    pub idle_chains: bool,
    pub second_chains: bool,
    pub batch: usize,
    pub ahead: usize,
    pub planes_mib: usize,
    pub helpers: usize,
    /// The idle working sets the replay keeps. 0, which no variable can say, is what it keeps today.
    pub sets: usize,
    /// The batches a replay worker has at work at once. 0, which no variable can say, is as today: one
    /// is measured while the one before is taken over, and both wait for each other.
    pub at_once: usize,
}

const PREFIX: &str = "SC_TRIAL_";

fn read(set: impl Iterator<Item = (String, String)>) -> Result<Settings, String> {
    let mut vars: Vec<(String, String)> =
        set.filter(|(name, _)| name.starts_with(PREFIX)).collect();
    let on_off = |name: &str, value: &str| match value {
        "on" | "1" => Ok(true),
        "off" | "0" => Ok(false),
        _ => Err(format!("{PREFIX}{name}={value}: neither on nor off")),
    };
    let mut take = |name: &str| {
        let at = vars.iter().position(|(var, _)| var[PREFIX.len()..] == *name);
        at.map(|at| vars.swap_remove(at).1)
    };
    let all = take("ALL").map_or(Ok(true), |value| on_off("ALL", &value))?;
    let mut switch = |name: &str, default: bool| {
        take(name).map_or(Ok(default), |value| on_off(name, &value))
    };
    let mut settings = Settings {
        e4: switch("E4", false)?,
        replay_at_once: switch("REPLAY_AT_ONCE", true)?,
        shared_pool: switch("SHARED_POOL", all)?,
        no_spare: switch("NO_SPARE", false)?,
        use_full_75: switch("USE_FULL_75", false)?,
        flush_flash: switch("FLUSH_FLASH", all)?,
        short_queues: switch("SHORT_QUEUES", all)?,
        strengths_once: switch("STRENGTHS_ONCE", all)?,
        edge_lists: switch("EDGE_LISTS", all)?,
        undo_lists: switch("UNDO_LISTS", all)?,
        idle_chains: switch("IDLE_CHAINS", all)?,
        second_chains: switch("SECOND_CHAINS", false)?,
        map_cap: 6,
        batch: 2,
        ahead: 8,
        planes_mib: 512,
        helpers: 8,
        sets: 0,
        at_once: 0,
        edge_wait: 0,
        edge_keep: 0,
        edge_kept_mib: 2,
    };
    let mut number = |name: &str, most: usize, into: &mut usize| match take(name) {
        None => Ok(()),
        Some(value) => match value.parse() {
            Ok(number) if (1..=most).contains(&number) => {
                *into = number;
                Ok(())
            }
            _ => Err(format!("{PREFIX}{name}={value}: not 1 to {most}")),
        },
    };
    number("MAP_CAP", 64, &mut settings.map_cap)?;
    number("BATCH", 8, &mut settings.batch)?;
    number("AHEAD", 32, &mut settings.ahead)?;
    number("PLANES_MIB", 4096, &mut settings.planes_mib)?;
    number("HELPERS", 8, &mut settings.helpers)?;
    number("SETS", 64, &mut settings.sets)?;
    number("AT_ONCE", 16, &mut settings.at_once)?;
    number("EDGE_WAIT", 64, &mut settings.edge_wait)?;
    number("EDGE_KEEP", 8, &mut settings.edge_keep)?;
    number("EDGE_KEPT_MIB", 64, &mut settings.edge_kept_mib)?;
    match vars.first() {
        Some((name, _)) => Err(format!("{name}: no such switch")),
        None => Ok(settings),
    }
}

/// The settings of this process.
///
/// # Panics
///
/// When a variable is wrong, which [`check`] says first.
pub fn get() -> &'static Settings {
    static SETTINGS: OnceLock<Settings> = OnceLock::new();
    SETTINGS.get_or_init(|| check().expect("the variables of the trial"))
}

/// The settings, or which variable is wrong.
///
/// # Errors
///
/// When a variable has no such name or value.
pub fn check() -> Result<Settings, String> {
    let text = |value: std::ffi::OsString| value.to_string_lossy().into_owned();
    read(std::env::vars_os().map(|(name, value)| (text(name), text(value))))
}

/// Whether any variable of the trial is set.
pub fn asked() -> bool {
    std::env::vars_os().any(|(name, _)| name.to_string_lossy().starts_with(PREFIX))
}

#[cfg(test)]
mod tests {
    use super::{Settings, read};

    fn of(set: &[(&str, &str)]) -> Result<Settings, String> {
        read(set.iter().map(|(name, value)| ((*name).to_owned(), (*value).to_owned())))
    }

    #[test]
    fn a_wrong_variable_is_refused_and_all_can_be_switched_off_but_one() {
        let one = of(&[("SC_TRIAL_ALL", "off"), ("SC_TRIAL_E4", "on"), ("PATH", "x")]).unwrap();
        assert!(one.e4 && !one.shared_pool && !one.short_queues && !one.strengths_once);
        assert!(of(&[]).unwrap().short_queues);
        assert_eq!(of(&[("SC_TRIAL_BATCH", "3")]).unwrap().batch, 3);
        for wrong in [("SC_TRIAL_E5", "on"), ("SC_TRIAL_E4", "yes"), ("SC_TRIAL_BATCH", "0")] {
            assert!(of(&[wrong]).is_err(), "{wrong:?}");
        }
    }
}
