//! `layur` — batch render CLI.
//!
//! Phase 0 surface:
//!
//! ```text
//! layur version
//! layur license-status
//! layur compile <template.json> <data.csv> [--limit N]
//! layur render  <template.json> <data.csv> --out ./out/   # Phase 1
//! ```
//!
//! All non-trivial commands gate on a verified license. Verification is
//! offline (PASETO v4.public); no network access is required to start the
//! CLI.

use std::path::PathBuf;

use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use layur_data::data_source_for_path;
use layur_engine::compose_only;
use layur_license::Lifecycle;
use layur_model::Template;
use tracing::info;

#[derive(Parser, Debug)]
#[command(name = "layur", version, about = "layur batch render CLI")]
struct Cli {
    #[command(subcommand)]
    command: Command,

    /// Path to the license file. Overrides `LAYUR_LICENSE_FILE`.
    #[arg(long, env = "LAYUR_LICENSE_FILE", global = true)]
    license_file: Option<PathBuf>,
}

#[derive(Subcommand, Debug)]
enum Command {
    /// Print the engine version.
    Version,

    /// Print license status (Active/Warning/Grace/Expired) and key claims.
    LicenseStatus,

    /// Compose a template against records and dump the resolved IR as JSON.
    /// Useful for smoke-testing data bindings without rendering.
    Compile {
        template: PathBuf,
        data: PathBuf,
        /// Stop after N records.
        #[arg(long)]
        limit: Option<usize>,
    },

    /// Render a template against records to PDFs (Phase 1).
    Render {
        template: PathBuf,
        data: PathBuf,
        #[arg(long, default_value = "./out")]
        out: PathBuf,
    },
}

#[tokio::main]
async fn main() -> Result<()> {
    init_tracing();
    let cli = Cli::parse();

    match cli.command {
        Command::Version => {
            println!("layur {}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
        Command::LicenseStatus => cmd_license_status(cli.license_file.as_deref()),
        Command::Compile {
            template,
            data,
            limit,
        } => cmd_compile(&template, &data, limit, cli.license_file.as_deref()).await,
        Command::Render {
            template,
            data,
            out,
        } => cmd_render(&template, &data, &out, cli.license_file.as_deref()).await,
    }
}

fn load_license(path: Option<&std::path::Path>) -> Result<Lifecycle, layur_license::LicenseError> {
    if let Some(p) = path {
        Lifecycle::load_from_path(p)
    } else {
        Lifecycle::load_from_env()
    }
}

fn cmd_license_status(license_path: Option<&std::path::Path>) -> Result<()> {
    match load_license(license_path) {
        Ok(lc) => {
            let claims = lc.claims();
            println!("state:       {:?}", lc.state());
            println!("license_id:  {}", claims.license_id);
            println!(
                "customer:    {} ({})",
                claims.customer.name, claims.customer.id
            );
            println!("issued_at:   {}", claims.issued_at);
            println!("not_before:  {}", claims.not_before);
            println!("expires_at:  {}", claims.expires_at);
            println!("grace_days:  {}", claims.grace_period_days);
            println!("features:    {}", claims.features.join(", "));
            Ok(())
        }
        Err(e) => {
            eprintln!("layur: license error: {e}");
            std::process::exit(2);
        }
    }
}

async fn cmd_compile(
    template_path: &std::path::Path,
    data_path: &std::path::Path,
    limit: Option<usize>,
    license_path: Option<&std::path::Path>,
) -> Result<()> {
    let license = load_license(license_path)
        .context("load license")?
        .require_active_or_grace()
        .context("license not active")?;

    let template_bytes = tokio::fs::read(template_path)
        .await
        .with_context(|| format!("read template {}", template_path.display()))?;
    let template: Template =
        serde_json::from_slice(&template_bytes).context("parse template JSON")?;
    template.validate()?;

    let source = data_source_for_path(data_path)
        .with_context(|| format!("dispatch data source for {}", data_path.display()))?;
    let mut records = source.read_all().await?;

    if let Some(n) = limit {
        records.truncate(n);
    }

    info!(count = records.len(), "composing records");

    for (idx, record) in records.iter().enumerate() {
        let doc = compose_only(&license, &template, record)
            .with_context(|| format!("compose record {idx}"))?;
        let json = serde_json::to_string(&doc)?;
        println!("{json}");
    }

    Ok(())
}

async fn cmd_render(
    _template: &PathBuf,
    _data: &PathBuf,
    _out: &PathBuf,
    license_path: Option<&std::path::Path>,
) -> Result<()> {
    let _license = load_license(license_path)?.require_active()?;
    eprintln!("layur render: not yet implemented — coming in Phase 1");
    std::process::exit(64);
}

fn init_tracing() {
    let filter = tracing_subscriber::EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| "info,layur=debug".into());
    tracing_subscriber::fmt().with_env_filter(filter).init();
}
