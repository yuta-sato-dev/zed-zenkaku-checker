use std::env;
use zed_extension_api::{self as zed, LanguageServerId, Result};

/// npm に公開した言語サーバーのパッケージ名。
const PACKAGE_NAME: &str = "zenkaku-checker-server";
/// npm_install_package が展開した後の、拡張作業ディレクトリからの相対パス。
const SERVER_PATH: &str = "node_modules/zenkaku-checker-server/dist/src/server.js";

struct ZenkakuChecker;

impl ZenkakuChecker {
    /// サーバーが未導入、または最新版でなければ npm からインストールする。
    fn ensure_server_installed(&self, id: &LanguageServerId) -> Result<()> {
        zed::set_language_server_installation_status(
            id,
            &zed::LanguageServerInstallationStatus::CheckingForUpdate,
        );

        let installed = zed::npm_package_installed_version(PACKAGE_NAME)?;
        let latest = zed::npm_package_latest_version(PACKAGE_NAME);

        match latest {
            Ok(latest) if installed.as_ref() != Some(&latest) => {
                zed::set_language_server_installation_status(
                    id,
                    &zed::LanguageServerInstallationStatus::Downloading,
                );
                if let Err(err) = zed::npm_install_package(PACKAGE_NAME, &latest) {
                    // 更新に失敗しても、導入済みならそれを使い続ける
                    if installed.is_none() {
                        return Err(err);
                    }
                }
            }
            Ok(_) => {}
            // オフライン等で最新版を取得できない場合も、導入済みなら続行する
            Err(err) => {
                if installed.is_none() {
                    return Err(err);
                }
            }
        }

        zed::set_language_server_installation_status(
            id,
            &zed::LanguageServerInstallationStatus::None,
        );
        Ok(())
    }
}

impl zed::Extension for ZenkakuChecker {
    fn new() -> Self {
        ZenkakuChecker
    }

    fn language_server_command(
        &mut self,
        id: &LanguageServerId,
        _worktree: &zed::Worktree,
    ) -> Result<zed::Command> {
        self.ensure_server_installed(id)?;

        let server_path = env::current_dir()
            .map_err(|e| format!("failed to get the extension directory: {e}"))?
            .join(SERVER_PATH);

        Ok(zed::Command {
            // Zed 同梱の Node を使うため、ユーザー環境に Node は不要
            command: zed::node_binary_path()?,
            args: vec![
                server_path.to_string_lossy().to_string(),
                "--stdio".to_string(),
            ],
            env: Vec::new(),
        })
    }
}

zed::register_extension!(ZenkakuChecker);
