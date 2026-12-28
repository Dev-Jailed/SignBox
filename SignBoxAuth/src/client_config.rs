//! SignBox default Apple client identity. Kept minimal: no SideInstaller settings UI.
use isideload::anisette::ClientConfig;
pub(crate) fn current() -> ClientConfig { ClientConfig::default() }
