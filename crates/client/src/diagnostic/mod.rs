mod collect;
mod model;
mod redact;
mod report;
#[cfg(test)]
mod tests;
mod time;

use anyhow::Result;
use collect::{build, home_dir};
use std::path::PathBuf;

/// Commande polygone diagnostic avec export JSON optionnel.
pub fn run(export: Option<&str>) -> Result<()> {
    let home = home_dir();
    let socket = polygoned::socket::socket_path();
    let report = build(&home, &socket);
    match export {
        Some(target) => report.export(Some(&PathBuf::from(target)))?,
        None => print!("{}", report.render()),
    }
    Ok(())
}
