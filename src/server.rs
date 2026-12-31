use std::path::PathBuf;
use zed_extension_api::{self as zed, LanguageServerInstallationStatus as Status, Result};

const PACKAGE_NAME: &str = "@likec4/lsp";

/// What installing the server needs from Zed. A trait, so that the tests can stand in for the editor.
pub trait Host {
    fn os(&self) -> zed::Os;
    fn is_file(&self, path: &str) -> bool;
    /// The extension's own directory, where npm packages are installed.
    fn directory(&self) -> Result<PathBuf>;
    fn node(&self) -> Result<String>;
    fn latest_version(&self, package: &str) -> Result<String>;
    fn installed_version(&self, package: &str) -> Result<Option<String>>;
    fn install(&self, package: &str, version: &str) -> Result<()>;
    fn set_status(&self, status: Status);
}

/// The language server that the extension downloads and starts.
#[derive(Default)]
pub struct Server {
    checked: bool,
}

impl Server {
    pub fn command(&mut self, host: &impl Host) -> Result<zed::Command> {
        let script = host.directory()?.join(self.script(host)?);
        Ok(zed::Command {
            command: host.node()?,
            args: vec![script.to_string_lossy().into_owned(), "--stdio".to_string()],
            env: Default::default(),
        })
    }

    /// Installs or updates the server and returns its script, relative to the extension's directory.
    /// A server that is already installed keeps working when npm cannot be reached.
    fn script(&mut self, host: &impl Host) -> Result<&'static str> {
        let server_path = match host.os() {
            zed::Os::Mac | zed::Os::Linux => "node_modules/.bin/likec4-lsp",
            zed::Os::Windows => "node_modules/@likec4/lsp/bin/likec4-lsp.mjs",
        };

        if self.checked && host.is_file(server_path) {
            return Ok(server_path);
        }

        host.set_status(Status::CheckingForUpdate);

        let latest_version = match host.latest_version(PACKAGE_NAME) {
            Ok(version) => Some(version),
            Err(_) if host.is_file(server_path) => None,
            Err(err) => return Err(err),
        };

        if let Some(latest) = latest_version {
            let up_to_date = host.is_file(server_path)
                && host.installed_version(PACKAGE_NAME).ok().flatten().as_ref() == Some(&latest);
            if !up_to_date {
                host.set_status(Status::Downloading);
                let result = host.install(PACKAGE_NAME, &latest);
                if !host.is_file(server_path) {
                    result?;
                    return Err(format!(
                        "installed package '{PACKAGE_NAME}' did not contain expected path '{server_path}'",
                    ));
                }
            }
        }

        self.checked = true;
        Ok(server_path)
    }
}
