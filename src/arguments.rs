use clap::{ArgAction, Args, Parser, Subcommand};

/// Secure file transfer via XOR‑based split and merge.
///
/// This command‑line utility splits files into multiple XOR‑encrypted
/// parts that must all be present to reconstruct the original file.
#[derive(Parser)]
#[command(
    author,
    version,
    about = "Secure file transfer via XOR‑based split and merge.",
    long_about = "This utility splits files into multiple XOR‑encrypted parts, \
                  ensuring that all parts are needed to recover the original \
                  content.  It uses XOR bit manipulation to guarantee the \
                  idempotence of the split/merge operation, and it can verify \
                  the integrity of the merged file using a checksum.  The \
                  XOR‑based approach ensures that, without all parts, the \
                  original file cannot be reconstructed."
)]
pub struct Cli {
    #[command(flatten)]
    pub(crate) common: CommonArgs,

    /// Sub‑commands for splitting and merging files.
    #[command(subcommand)]
    pub(crate) command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Split a file into multiple XOR‑encrypted parts.
    ///
    /// All parts must be present for a successful merge.
    Split(SplitArgs),

    /// Merge multiple XOR‑encrypted parts into a single file.
    ///
    /// The program verifies the checksum of the merged file unless the
    /// `--no-verify` flag is used.
    Merge(MergeArgs),
}

#[derive(Args)]
pub struct CommonArgs {
    /// Magic number used to identify XOR binary files.
    ///
    /// The same magic number must be used when splitting and when merging.
    /// Defaults to `XORBin`.
    #[arg(long, default_value = "XORBin")]
    pub(crate) magic_number: String,

    /// Skip verification operation on completion with a data checksum.
    ///
    /// By default, the program calculates a checksum after
    /// merging and verifies that it matches the expected value.
    /// Specifying `--no-verify` disables this check.
    #[arg(long, action)]
    pub(crate) no_verify: bool,

    /// Print additional information during processing.
    ///
    /// Use `-v`, `-vv`, or `-vvv` to increase verbosity.
    #[arg(short, long, action = ArgAction::Count)]
    pub(crate) verbose: u8,

    /// Show a progress bar during processing.
    ///
    /// Enabled by specifying `--progress-bar`.
    #[arg(long, action)]
    pub(crate) progress_bar: bool,

    /// Size of the I/O buffers used for split / merge operations.
    ///
    /// The program reads from and writes to files in chunks of this many
    /// bytes. A larger buffer typically improves throughput but consumes
    /// more memory, while a smaller buffer uses less memory but may
    /// incur more system calls.  The default value is `65536` (64 KiB),
    /// which is a good compromise for most systems.
    #[arg(long, value_name = "SIZE", default_value_t = 65_536)]
    pub(crate) buffer_size: usize,
}

#[derive(Args)]
pub struct SplitArgs {
    /// Number of parts to split the original file into.
    ///
    /// Defaults to 2.  All parts are required to reconstruct the file.
    #[arg(short, long, default_value_t = 2)]
    pub(crate) parts: u8,

    /// Path to the original file to split.
    pub(crate) file: String,
}

#[derive(Args)]
pub struct MergeArgs {
    /// Name of the merged output file.
    ///
    /// Defaults to `merge_output`.
    #[arg(short, long, default_value = "merge_output")]
    pub(crate) output: String,

    /// Paths to the parts to merge.
    ///
    /// All parts must be provided; missing any part will prevent
    /// successful reconstruction.
    pub(crate) files: Vec<String>,
}
