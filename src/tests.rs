use crate::{
    labels::{completion_label, symbol_label},
    server::{Host, Server},
};
use std::{cell::RefCell, path::PathBuf};
use zed_extension_api::{
    self as zed,
    lsp::{Completion, CompletionKind, Symbol, SymbolKind},
    CodeLabel, CodeLabelSpan, LanguageServerInstallationStatus as Status, Result,
};

const SCRIPT: &str = "/ext/node_modules/.bin/likec4-lsp";

/// Zed with a fake npm. `installed` is what is on disk.
struct FakeZed {
    os: zed::Os,
    latest: Result<String>,
    installed: RefCell<Option<String>>,
    install: Result<()>,
    package_has_script: bool,
    version_known: bool,
    log: RefCell<Vec<String>>,
}

fn fake(latest: &str, installed: Option<&str>) -> FakeZed {
    FakeZed {
        os: zed::Os::Linux,
        latest: Ok(latest.into()),
        installed: RefCell::new(installed.map(str::to_string)),
        install: Ok(()),
        package_has_script: true,
        version_known: true,
        log: RefCell::default(),
    }
}

impl FakeZed {
    fn log(&self) -> Vec<String> {
        self.log.take()
    }
}

impl Host for FakeZed {
    fn os(&self) -> zed::Os {
        self.os
    }
    fn is_file(&self, path: &str) -> bool {
        assert!(path.starts_with("node_modules/"));
        self.package_has_script && self.installed.borrow().is_some()
    }
    fn directory(&self) -> Result<PathBuf> {
        Ok("/ext".into())
    }
    fn node(&self) -> Result<String> {
        Ok("/zed/node".into())
    }
    fn latest_version(&self, package: &str) -> Result<String> {
        assert_eq!(package, "@likec4/lsp");
        self.latest.clone()
    }
    fn installed_version(&self, package: &str) -> Result<Option<String>> {
        assert_eq!(package, "@likec4/lsp");
        Ok(self
            .installed
            .borrow()
            .clone()
            .filter(|_| self.version_known))
    }
    fn install(&self, package: &str, version: &str) -> Result<()> {
        self.log
            .borrow_mut()
            .push(format!("install {package} {version}"));
        self.install.clone()?;
        self.installed.replace(Some(version.into()));
        Ok(())
    }
    fn set_status(&self, status: Status) {
        let status = match status {
            Status::CheckingForUpdate => "checking",
            Status::Downloading => "downloading",
            _ => "other",
        };
        self.log.borrow_mut().push(status.into());
    }
}

/// The script that a command starts with Node, with the check that the rest is right.
fn script(server: &mut Server, zed: &FakeZed) -> Result<String> {
    let zed::Command { command, args, env } = server.command(zed)?;
    assert_eq!((command.as_str(), env.len()), ("/zed/node", 0));
    let [script, stdio] = &args[..] else {
        panic!("expected two arguments, got {args:?}");
    };
    assert_eq!(stdio, "--stdio");
    Ok(script.clone())
}

#[test]
fn installs_the_server_on_first_use() {
    let zed = fake("1.2.0", None);
    assert_eq!(script(&mut Server::default(), &zed), Ok(SCRIPT.into()));
    assert_eq!(
        zed.log(),
        ["checking", "downloading", "install @likec4/lsp 1.2.0"]
    );
}

#[test]
fn windows_starts_the_module_because_bin_holds_a_cmd_file() {
    let zed = FakeZed {
        os: zed::Os::Windows,
        ..fake("1.2.0", None)
    };
    assert_eq!(
        script(&mut Server::default(), &zed),
        Ok("/ext/node_modules/@likec4/lsp/bin/likec4-lsp.mjs".into())
    );
}

#[test]
fn macos_starts_the_same_script_as_linux() {
    let zed = FakeZed {
        os: zed::Os::Mac,
        ..fake("1.2.0", None)
    };
    assert_eq!(script(&mut Server::default(), &zed), Ok(SCRIPT.into()));
}

#[test]
fn installs_again_when_the_installed_version_is_unknown() {
    let zed = FakeZed {
        version_known: false,
        ..fake("1.2.0", Some("1.2.0"))
    };
    assert_eq!(script(&mut Server::default(), &zed), Ok(SCRIPT.into()));
    assert!(zed.log().contains(&"install @likec4/lsp 1.2.0".to_string()));
}

#[test]
fn updates_an_old_server_and_keeps_a_current_one() {
    let zed = fake("1.2.0", Some("1.1.0"));
    assert_eq!(script(&mut Server::default(), &zed), Ok(SCRIPT.into()));
    assert!(zed.log().contains(&"install @likec4/lsp 1.2.0".to_string()));

    assert_eq!(script(&mut Server::default(), &zed), Ok(SCRIPT.into()));
    assert_eq!(zed.log(), ["checking"]);
}

#[test]
fn asks_npm_once_per_session() {
    let zed = fake("1.2.0", Some("1.2.0"));
    let mut server = Server::default();
    script(&mut server, &zed).unwrap();
    zed.log();
    assert_eq!(script(&mut server, &zed), Ok(SCRIPT.into()));
    assert!(zed.log().is_empty());

    // Unless the server has been deleted in the meantime.
    zed.installed.replace(None);
    assert_eq!(script(&mut server, &zed), Ok(SCRIPT.into()));
    assert!(zed.log().contains(&"install @likec4/lsp 1.2.0".to_string()));
}

#[test]
fn works_offline_when_a_server_is_installed() {
    let offline = |installed| FakeZed {
        latest: Err("offline".into()),
        ..fake("", installed)
    };
    assert_eq!(
        script(&mut Server::default(), &offline(Some("1.1.0"))),
        Ok(SCRIPT.into())
    );
    assert_eq!(
        script(&mut Server::default(), &offline(None)),
        Err("offline".into())
    );
}

#[test]
fn a_failed_update_keeps_the_old_server_but_a_failed_install_is_an_error() {
    let broken = |installed| FakeZed {
        install: Err("npm failed".into()),
        ..fake("1.2.0", installed)
    };
    assert_eq!(
        script(&mut Server::default(), &broken(Some("1.1.0"))),
        Ok(SCRIPT.into())
    );
    assert_eq!(
        script(&mut Server::default(), &broken(None)),
        Err("npm failed".into())
    );
}

#[test]
fn a_package_without_the_script_is_an_error() {
    let zed = FakeZed {
        package_has_script: false,
        ..fake("1.2.0", None)
    };
    let error = script(&mut Server::default(), &zed).unwrap_err();
    assert!(error.contains("node_modules/.bin/likec4-lsp"), "{error}");

    // Even if npm says that the latest version is there.
    let zed = FakeZed {
        package_has_script: false,
        ..fake("1.2.0", Some("1.2.0"))
    };
    script(&mut Server::default(), &zed).unwrap_err();
    assert!(zed.log().contains(&"install @likec4/lsp 1.2.0".to_string()));
}

/// The text and the highlight of a label, after a check that its ranges fit the text.
fn shown(label: CodeLabel) -> (String, Option<String>) {
    let range = (label.filter_range.start, label.filter_range.end);
    assert_eq!(range, (0, label.code.len() as u32));
    let [CodeLabelSpan::Literal(span)] = &label.spans[..] else {
        panic!("expected one literal span, got {:?}", label.spans);
    };
    assert_eq!(span.text, label.code);
    (label.code, span.highlight_name.clone())
}

#[test]
fn completions_are_highlighted_by_kind() {
    let highlight = |kind| {
        let label = completion_label(Completion {
            label: "système".into(), // ranges count bytes
            label_details: None,
            detail: None,
            kind,
            insert_text_format: None,
        })?;
        let (text, highlight) = shown(label);
        assert_eq!(text, "système");
        highlight
    };
    let some = |name: &str| Some(name.to_string());
    assert_eq!(highlight(Some(CompletionKind::Keyword)), some("keyword"));
    assert_eq!(highlight(Some(CompletionKind::Class)), some("type.class"));
    assert_eq!(highlight(Some(CompletionKind::Property)), some("property"));
    for kind in [
        CompletionKind::EnumMember,
        CompletionKind::Value,
        CompletionKind::Constant,
    ] {
        assert_eq!(highlight(Some(kind)), some("constant"));
    }
    assert_eq!(highlight(Some(CompletionKind::Snippet)), None);
    assert_eq!(highlight(None), None);
}

#[test]
fn symbols_are_highlighted_by_kind_and_never_dropped() {
    let highlight = |kind| {
        shown(symbol_label(Symbol {
            kind,
            name: "shop".into(),
        }))
        .1
    };
    assert_eq!(highlight(SymbolKind::Class).unwrap(), "type.class");
    assert_eq!(highlight(SymbolKind::Struct).unwrap(), "type.class");
    assert_eq!(highlight(SymbolKind::Module).unwrap(), "keyword");
    assert_eq!(highlight(SymbolKind::Namespace).unwrap(), "keyword");
    assert_eq!(highlight(SymbolKind::Property).unwrap(), "property");
    assert_eq!(highlight(SymbolKind::Field).unwrap(), "property");
    assert_eq!(highlight(SymbolKind::Event), None);
}
