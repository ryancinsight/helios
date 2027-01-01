//! Helios workspace automation tasks.
//!
//! `xtask` is the committed home for repository chores that would otherwise be
//! ad hoc scripts: book figure provenance (`prebook`), figure/doc SSOT drift
//! (`check-figures`), dependency migration audits, and the local replicated
//! benchmark instrument (`bench-replicated`, the sole producer of timing
//! evidence per ADR 0003).

#![expect(
    clippy::print_stdout,
    reason = "xtask is the repository CLI surface; its report output is the deliverable"
)]

use anyhow::Result;
use clap::{Parser, Subcommand};
use std::path::PathBuf;

// Helios runs on the Atlas memory subsystem -- the workspace allocation package.
// The `bench-replicated` instrument measures Helios inside this process, so the
// process allocator *is* the allocator under measurement; installing it here is
// what makes that instrument report the production configuration.
helios_allocator::install_global_allocator!();

mod bench_replicated;
mod figures;
#[cfg(test)]
mod fixture;
mod migration_audit;
mod prebook;
mod tensor_graph;

#[derive(Parser)]
#[command(name = "xtask")]
#[command(about = "Helios automation tasks")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Audit legacy nalgebra/ndarray/burn/tokio/rayon migration surface.
    LegacyMigrationAudit,
    /// Refresh the legacy migration allowlist baseline file.
    RefreshLegacyAllowlist,
    /// Audit direct Burn migration surface during the Coeus cleanup.
    BurnMigrationAudit,
    /// Refresh the Burn migration allowlist baseline file.
    RefreshBurnAllowlist,
    /// Verify the deterministic figure set committed at `docs/book/figures/`
    /// and write a `MANIFEST.json` next to it. The manifest hash is the
    /// byte fingerprint each file currently has on disk; re-running on
    /// unchanged inputs produces byte-identical output (CI evidence chain).
    Prebook {
        /// Compare against the committed manifest without writing it.
        #[arg(long)]
        check: bool,
    },
    /// Verify the SVG inventory, committed manifest and book index links.
    /// Returns exit code 1 on drift so the CI gate fails loudly when the
    /// SSOT contract between figures and book source breaks.
    CheckFigures,
    /// Run the local replicated benchmark instrument: the paired `A B B A` /
    /// `B A A B` schedule on this host with the candidate bench sources held
    /// constant, classified through the Atlas criterion-regression gate.
    /// The sole producer of timing evidence (ADR 0003); CI only smokes benches.
    BenchReplicated(Box<bench_replicated::BenchReplicatedArgs>),
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let root = workspace_root();

    match cli.command {
        Command::LegacyMigrationAudit => migration_audit::print_legacy_migration_audit(&root),
        Command::RefreshLegacyAllowlist => migration_audit::refresh_legacy_allowlist(&root),
        Command::BurnMigrationAudit => migration_audit::print_burn_migration_audit(&root),
        Command::RefreshBurnAllowlist => migration_audit::refresh_burn_allowlist(&root),
        Command::Prebook { check } => figures::prebook(&root, check),
        Command::CheckFigures => figures::check(&root),
        Command::BenchReplicated(args) => bench_replicated::run_bench_replicated(&args, &root),
    }
}

fn workspace_root() -> PathBuf {
    let xtask_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    xtask_dir
        .parent()
        .map_or_else(|| xtask_dir.clone(), PathBuf::from)
}
