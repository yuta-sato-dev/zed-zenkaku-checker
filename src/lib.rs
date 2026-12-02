use std::fs;
use zed_extension_api::{self as zed, LanguageServerId, Result};

const REPOSITORY: &str = "yuta-sato-dev/zed-zenkaku-checker";
const BINARY_NAME: &str = "zenkaku-checker-server";

struct ZenkakuChecker {
    cached_binary_path: Option<String>,
}

impl ZenkakuChecker {
    /// リリース資産名に使うターゲット名。release ワークフローの matrix と一致させる。
    fn target_triple() -> Result<&'static str> {
        let (os, arch) = zed::current_platform();
        match (os, arch) {
            (zed::Os::Windows, zed::Architecture::X8664) => Ok("x86_64-pc-windows-msvc"),
            (zed::Os::Linux, zed::Architecture::X8664) => Ok("x86_64-unknown-linux-gnu"),
            (zed::Os::Linux, zed::Architecture::Aarch64) => Ok("aarch64-unknown-linux-gnu"),
            (zed::Os::Mac, zed::Architecture::X8664) => Ok("x86_64-apple-darwin"),
            (zed::Os::Mac, zed::Architecture::Aarch64) => Ok("aarch64-apple-darwin"),
            _ => Err("unsupported platform".to_string()),
        }
    }

    fn binary_file_name() -> String {
        match zed::current_platform().0 {
            zed::Os::Windows => format!("{BINARY_NAME}.exe"),
            _ => BINARY_NAME.to_string(),
        }
    }

    /// PATH 上のバイナリ → キャッシュ → GitHub Release の順で解決する。
    fn server_binary_path(
        &mut self,
        id: &LanguageServerId,
        worktree: &zed::Worktree,
    ) -> Result<String> {
        // 開発時などに、ユーザーが自前でビルドしたものを優先できる
        if let Some(path) = worktree.which(BINARY_NAME) {
            return Ok(path);
        }

        if let Some(path) = &self.cached_binary_path {
            if fs::metadata(path).is_ok_and(|m| m.is_file()) {
                return Ok(path.clone());
            }
        }

        zed::set_language_server_installation_status(
            id,
            &zed::LanguageServerInstallationStatus::CheckingForUpdate,
        );
        let release = zed::latest_github_release(
            REPOSITORY,
            zed::GithubReleaseOptions {
                require_assets: true,
                pre_release: false,
            },
        )?;

        let target = Self::target_triple()?;
        let asset_name = format!("{BINARY_NAME}-{target}.zip");
        let asset = release
            .assets
            .iter()
            .find(|a| a.name == asset_name)
            .ok_or_else(|| format!("no release asset found matching {asset_name}"))?;

        let version_dir = format!("{BINARY_NAME}-{}", release.version);
        let binary_path = format!("{version_dir}/{}", Self::binary_file_name());

        if !fs::metadata(&binary_path).is_ok_and(|m| m.is_file()) {
            zed::set_language_server_installation_status(
                id,
                &zed::LanguageServerInstallationStatus::Downloading,
            );
            zed::download_file(
                &asset.download_url,
                &version_dir,
                zed::DownloadedFileType::Zip,
            )
            .map_err(|e| format!("failed to download {asset_name}: {e}"))?;
            zed::make_file_executable(&binary_path)?;

            // 古いバージョンを掃除する(失敗しても動作には影響しない)
            if let Ok(entries) = fs::read_dir(".") {
                for entry in entries.flatten() {
                    let name = entry.file_name();
                    let name = name.to_string_lossy();
                    if name.starts_with(BINARY_NAME) && name != version_dir {
                        let _ = fs::remove_dir_all(entry.path());
                    }
                }
            }
        }

        zed::set_language_server_installation_status(
            id,
            &zed::LanguageServerInstallationStatus::None,
        );
        self.cached_binary_path = Some(binary_path.clone());
        Ok(binary_path)
    }
}

impl zed::Extension for ZenkakuChecker {
    fn new() -> Self {
        ZenkakuChecker {
            cached_binary_path: None,
        }
    }

    fn language_server_command(
        &mut self,
        id: &LanguageServerId,
        worktree: &zed::Worktree,
    ) -> Result<zed::Command> {
        Ok(zed::Command {
            command: self.server_binary_path(id, worktree)?,
            args: Vec::new(),
            env: Vec::new(),
        })
    }
}

zed::register_extension!(ZenkakuChecker);
