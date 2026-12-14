//! Periodic self-update via GitHub releases.

use std::time::Duration;

use self_update::cargo_crate_version;

// The GitHub repository to check for releases.
//
// TODO: replace `REPO_OWNER` with your real GitHub username/org (and adjust
// `REPO_NAME` / `BIN_NAME` if they differ). Releases must contain a built
// binary asset for this target (e.g. `home-surface-x86_64-unknown-linux-gnu`
// in a tarball), tagged with a semver version newer than the running one.
const REPO_OWNER: &str = "sanchez";
const REPO_NAME: &str = "home-surface";
const BIN_NAME: &str = "home-surface";

/// Delay before the first check, so startup isn't blocked by the network.
const INITIAL_DELAY: Duration = Duration::from_secs(5);

/// How long to wait between update checks.
const CHECK_INTERVAL: Duration = Duration::from_secs(6 * 60 * 60);

/// Checks for, downloads, and installs a newer release if one is available.
///
/// Returns [`self_update::VersionStatus::UpToDate`] when already current, or
/// [`self_update::VersionStatus::Updated`] when a newer version was installed.
fn check_for_updates() -> Result<self_update::VersionStatus, self_update::Error> {
    self_update::backends::github::Update::configure()
        .repo_owner(REPO_OWNER)
        .repo_name(REPO_NAME)
        .bin_name(BIN_NAME)
        .current_version(cargo_crate_version!())
        .no_confirm(true)
        .show_output(false)
        .auth_token_from_env()
        .build()?
        .update()
}

/// Spawns a background thread that periodically checks for and installs
/// updates, relaunching into the new binary once one has been applied.
pub fn spawn_update_checker() {
    std::thread::spawn(|| {
        std::thread::sleep(INITIAL_DELAY);

        loop {
            match check_for_updates() {
                Ok(status) if status.is_updated() => {
                    println!("updated to version {}", status.version());
                    // Relaunch so the newly installed binary takes effect.
                    // `restart()` never returns `Ok` (success replaces the
                    // process), so a return here is always an error.
                    if let Some(error) = self_update::restart::restart().err() {
                        eprintln!("update installed, but restart failed: {error}");
                    }
                }
                Ok(status) => {
                    println!("no update available (running {})", status.version());
                }
                Err(error) => {
                    eprintln!("update check failed: {error}");
                }
            }

            std::thread::sleep(CHECK_INTERVAL);
        }
    });
}
