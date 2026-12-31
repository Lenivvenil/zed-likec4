//! The connection to Zed. Everything here calls into the editor, so it runs only as WebAssembly:
//! tests/e2e covers it. What the extension decides is in the modules, which have unit tests.

mod labels;
mod server;

use server::{Host, Server};
use std::{env, fs, path::PathBuf};
use zed_extension_api::{
    self as zed,
    lsp::{Completion, Symbol},
    serde_json,
    settings::LspSettings,
    CodeLabel, LanguageServerInstallationStatus, Result,
};

const LANGUAGE_SERVER_ID: &str = "likec4-language-server";

struct Zed<'a> {
    language_server_id: &'a zed::LanguageServerId,
}

impl Host for Zed<'_> {
    fn os(&self) -> zed::Os {
        zed::current_platform().0
    }
    fn is_file(&self, path: &str) -> bool {
        fs::metadata(path).is_ok_and(|stat| stat.is_file())
    }
    fn directory(&self) -> Result<PathBuf> {
        env::current_dir().map_err(|e| format!("failed to get current directory: {e}"))
    }
    fn node(&self) -> Result<String> {
        zed::node_binary_path()
    }
    fn latest_version(&self, package: &str) -> Result<String> {
        zed::npm_package_latest_version(package)
    }
    fn installed_version(&self, package: &str) -> Result<Option<String>> {
        zed::npm_package_installed_version(package)
    }
    fn install(&self, package: &str, version: &str) -> Result<()> {
        zed::npm_install_package(package, version)
    }
    fn set_status(&self, status: LanguageServerInstallationStatus) {
        zed::set_language_server_installation_status(self.language_server_id, &status);
    }
}

struct LikeC4Extension {
    server: Server,
}

impl zed::Extension for LikeC4Extension {
    fn new() -> Self {
        Self {
            server: Server::default(),
        }
    }

    fn language_server_command(
        &mut self,
        language_server_id: &zed::LanguageServerId,
        _worktree: &zed::Worktree,
    ) -> Result<zed::Command> {
        self.server.command(&Zed { language_server_id })
    }

    fn language_server_initialization_options(
        &mut self,
        _language_server_id: &zed::LanguageServerId,
        worktree: &zed::Worktree,
    ) -> Result<Option<serde_json::Value>> {
        LspSettings::for_worktree(LANGUAGE_SERVER_ID, worktree)
            .map(|s| s.initialization_options.clone())
    }

    fn language_server_workspace_configuration(
        &mut self,
        _language_server_id: &zed::LanguageServerId,
        worktree: &zed::Worktree,
    ) -> Result<Option<serde_json::Value>> {
        LspSettings::for_worktree(LANGUAGE_SERVER_ID, worktree).map(|s| s.settings.clone())
    }

    fn label_for_completion(
        &self,
        _language_server_id: &zed::LanguageServerId,
        completion: Completion,
    ) -> Option<CodeLabel> {
        labels::completion_label(completion)
    }

    fn label_for_symbol(
        &self,
        _language_server_id: &zed::LanguageServerId,
        symbol: Symbol,
    ) -> Option<CodeLabel> {
        Some(labels::symbol_label(symbol))
    }
}

zed::register_extension!(LikeC4Extension);

#[cfg(test)]
mod tests;
