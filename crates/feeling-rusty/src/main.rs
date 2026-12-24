//! Feeling Rusty?: a local practice app for learning Rust on the real toolchain.

mod access;
mod api;
mod app;
mod checks;
mod content;
mod history;
mod progress;
mod tutor;
mod verify;
mod workspace;

use anyhow::{Context, Result};
use app::{App, Config, ToolInfo};
use clap::{Parser, Subcommand};
use std::path::{Path, PathBuf};
use std::sync::Arc;

#[derive(rust_embed::RustEmbed)]
#[folder = "$CARGO_MANIFEST_DIR/../../content"]
struct EmbeddedContent;

#[derive(Parser)]
#[command(
    name = "rusty",
    version,
    about = "Practise Rust, one challenge at a time."
)]
struct Cli {
    /// Load challenges from this directory instead of the built-in set (for authors).
    #[arg(long, global = true, env = "RUSTY_CONTENT")]
    content: Option<PathBuf>,
    /// Where your challenge workspaces live.
    #[arg(long, global = true, env = "RUSTY_HOME")]
    home: Option<PathBuf>,
    /// Where progress and build caches are kept.
    #[arg(long, global = true, env = "RUSTY_DATA")]
    data: Option<PathBuf>,
    #[command(subcommand)]
    command: Option<Cmd>,
}

#[derive(Subcommand)]
enum Cmd {
    /// Start the app and open it in your browser (the default).
    Serve {
        #[arg(long, default_value_t = 7878)]
        port: u16,
        /// Address to listen on. Use 0.0.0.0 to reach the app from other
        /// machines; there is no login, so only do that on a network you trust.
        #[arg(long, env = "RUSTY_HOST", default_value = "127.0.0.1")]
        host: std::net::IpAddr,
        /// Another host name the app answers to, e.g. the name a container or an
        /// ingress is reached by (repeatable). Loopback names always work.
        #[arg(
            long = "allowed-host",
            value_name = "NAME",
            env = "RUSTY_ALLOWED_HOSTS",
            value_delimiter = ','
        )]
        allowed_hosts: Vec<String>,
        /// Don't open the browser.
        #[arg(long)]
        no_open: bool,
        /// Open every level, including ones whose content isn't finished (for authors).
        #[arg(
            long,
            env = "RUSTY_ALL_LEVELS",
            action = clap::ArgAction::SetTrue,
            value_parser = clap::builder::BoolishValueParser::new()
        )]
        all_levels: bool,
        /// Model the tutor uses (a Claude Code model alias or full name).
        #[arg(long, env = "RUSTY_TUTOR_MODEL", default_value = "sonnet")]
        tutor_model: String,
    },
    /// Check every challenge: files present, starter fails, solution passes, lint-clean.
    Verify {
        /// Only this challenge id.
        #[arg(long)]
        only: Option<String>,
        /// Skip the cargo runs; check structure only.
        #[arg(long = "static")]
        static_only: bool,
        /// Treat uncovered topics as failures.
        #[arg(long)]
        strict: bool,
    },
    /// List the challenges.
    List,
}

/// Unpack the built-in challenges so everything else can work with plain files.
fn unpack_embedded(dest: &Path) -> Result<()> {
    if dest.exists() {
        std::fs::remove_dir_all(dest)?;
    }
    for name in EmbeddedContent::iter() {
        let file = EmbeddedContent::get(&name).unwrap();
        let path = dest.join(name.as_ref());
        std::fs::create_dir_all(path.parent().unwrap())?;
        std::fs::write(&path, file.data)?;
    }
    Ok(())
}

fn cargo_info() -> ToolInfo {
    match std::process::Command::new("cargo")
        .arg("--version")
        .output()
    {
        Ok(o) if o.status.success() => ToolInfo {
            available: true,
            detail: Some(String::from_utf8_lossy(&o.stdout).trim().to_string()),
        },
        _ => ToolInfo {
            available: false,
            detail: None,
        },
    }
}

#[expect(
    clippy::too_many_lines,
    reason = "one arm per subcommand; splitting main would only spread the startup sequence out"
)]
#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();
    let home = dirs::home_dir().context("no home directory")?;
    let data_dir = cli
        .data
        .clone()
        .or_else(|| dirs::data_dir().map(|d| d.join("feeling-rusty")))
        .unwrap_or_else(|| home.join(".feeling-rusty"));
    std::fs::create_dir_all(&data_dir)?;

    let content_dir = if let Some(dir) = &cli.content {
        dir.clone()
    } else {
        let dir = data_dir.join("content");
        unpack_embedded(&dir).context("unpacking built-in challenges")?;
        dir
    };
    let content = content::Content::load(&content_dir)
        .with_context(|| format!("loading challenges from {}", content_dir.display()))?;

    match cli.command.unwrap_or(Cmd::Serve {
        port: 7878,
        host: std::env::var("RUSTY_HOST")
            .ok()
            .and_then(|h| h.parse().ok())
            .unwrap_or(std::net::IpAddr::V4(std::net::Ipv4Addr::LOCALHOST)),
        allowed_hosts: std::env::var("RUSTY_ALLOWED_HOSTS").map_or_else(
            |_| Vec::new(),
            |v| v.split(',').map(str::to_owned).collect(),
        ),
        no_open: false,
        all_levels: std::env::var("RUSTY_ALL_LEVELS")
            .is_ok_and(|v| matches!(v.to_ascii_lowercase().as_str(), "1" | "true" | "yes" | "on")),
        tutor_model: std::env::var("RUSTY_TUTOR_MODEL").unwrap_or_else(|_| "sonnet".into()),
    }) {
        Cmd::List => {
            for c in &content.challenges {
                // The kind as challenge.toml and the API spell it, e.g. "fix-compile".
                let kind = serde_json::to_value(c.kind)
                    .ok()
                    .and_then(|v| v.as_str().map(str::to_owned))
                    .unwrap_or_default();
                println!("L{}  {:<28} {:<12} {}", c.level, c.id, kind, c.title);
            }
            Ok(())
        }
        Cmd::Verify {
            only,
            static_only,
            strict,
        } => {
            // cargo runs in a process group of its own, out of reach of the terminal's signals,
            // so on any of these the engine stops every running check itself before it exits.
            #[cfg(unix)]
            {
                use tokio::signal::unix::SignalKind;
                checks::exit_on(&[
                    SignalKind::interrupt(),
                    SignalKind::terminate(),
                    SignalKind::hangup(),
                ])?;
            }
            let ok = verify::run(
                &content,
                &data_dir,
                verify::Options {
                    only,
                    static_only,
                    strict,
                },
            )
            .await;
            if !ok {
                std::process::exit(1);
            }
            Ok(())
        }
        Cmd::Serve {
            port,
            host,
            allowed_hosts,
            no_open,
            all_levels,
            tutor_model,
        } => {
            for e in &content.load_errors {
                eprintln!("warning: skipped a challenge: {e}");
            }
            let workspace_root = cli
                .home
                .clone()
                .unwrap_or_else(|| home.join("feeling-rusty"));
            std::fs::create_dir_all(&workspace_root)?;
            let workspace_root = workspace_root.canonicalize()?;
            let tutor = match tutor::detect() {
                Ok(version) => ToolInfo {
                    available: true,
                    detail: Some(version),
                },
                Err(reason) => ToolInfo {
                    available: false,
                    detail: Some(reason),
                },
            };
            // An empty entry (e.g. RUSTY_ALLOWED_HOSTS="") is no entry.
            let allowed_hosts: Vec<String> = allowed_hosts
                .into_iter()
                .filter(|h| !h.trim().is_empty())
                .collect();
            let hosts = access::HostPolicy::new(host, &allowed_hosts)
                .map_err(|e| anyhow::anyhow!("--allowed-host: {e}"))?;
            let cfg = Config {
                workspace_root,
                data_dir,
                tutor_model,
                all_levels,
                hosts,
            };
            let app = Arc::new(App::new(content, cfg, tutor, cargo_info())?);
            if let Err(e) = app::spawn_watcher(app.clone()) {
                eprintln!(
                    "warning: file watching is off ({e:#}); use the Run button after saving."
                );
            }
            let listener = tokio::net::TcpListener::bind((host, port))
                .await
                .with_context(|| format!("can't listen on {host}:{port}; try --port"))?;
            // The address to browse to from this machine.
            let local = if host.is_unspecified() {
                std::net::IpAddr::V4(std::net::Ipv4Addr::LOCALHOST)
            } else {
                host
            };
            let url = format!("http://{}", std::net::SocketAddr::new(local, port));
            println!("Feeling Rusty? is running at {url}");
            if !host.is_loopback() {
                println!(
                    "  listening on {host}: other machines can reach it on port {port}, with no login."
                );
            }
            if !app.cfg.hosts.enforced() {
                println!(
                    "  hosts:      any Host is answered; use --allowed-host <name> (or RUSTY_ALLOWED_HOSTS) to answer only the names you browse to."
                );
            }
            println!("  workspaces: {}", app.cfg.workspace_root.display());
            println!("  challenges: {}", app.content.challenges.len());
            if app.tutor.available {
                println!("  tutor:      ready");
            } else {
                println!(
                    "  tutor:      off. {}",
                    app.tutor
                        .detail
                        .as_deref()
                        .unwrap_or("Claude Code isn't available.")
                );
            }
            println!("Press Ctrl+C to stop.");
            if !no_open {
                let _ = open::that(&url);
            }
            // cargo runs in a process group of its own, out of reach of the terminal's signals,
            // so the engine stops every running check itself: before it exits on a hang-up or a
            // SIGTERM, and when Ctrl+C starts the graceful shutdown.
            #[cfg(unix)]
            {
                use tokio::signal::unix::SignalKind;
                checks::exit_on(&[SignalKind::terminate(), SignalKind::hangup()])?;
            }
            axum::serve(listener, api::router(app))
                .with_graceful_shutdown(async {
                    let _ = tokio::signal::ctrl_c().await;
                    checks::kill_running();
                })
                .await?;
            Ok(())
        }
    }
}
