#![allow(clippy::module_name_repetitions)]

use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[derive(Parser)]
#[command(author, version, about, long_about = None)]
pub struct Cli {
    /// Path to the vfs to use.
    #[arg(long, default_value = None)]
    pub vfs: Option<PathBuf>,

    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    #[clap(hide = true)]
    Postinstall(PostinstallArgs),

    /// Build the project, run it in emulator, and export the ROM.
    Run(BuildArgs),

    /// Build the project and install it locally (into VFS).
    Build(BuildArgs),

    /// Export an installed app as a zip archive.
    Export(ExportArgs),

    /// Install locally an app from a zip archive.
    #[clap(alias("install"))]
    Import(ImportArgs),

    /// Bootstrap a new app.
    #[clap(alias("create"), alias("bootstrap"))]
    New(NewArgs),

    /// Launch firefly-emulator.
    Emulator(EmulatorArgs),

    /// Run tests.
    #[clap(alias("tests"), alias("pytest"))]
    Test(TestArgs),

    /// List all badges (aka achievements) defined in the given app.
    #[clap(alias("badge"), alias("achievements"), alias("achievement"))]
    Badges(BadgesArgs),

    /// List all boards (aka scoreboards or leaderboards) defined in the given app.
    #[clap(
        alias("board"),
        alias("scoreboard"),
        alias("leaderboard"),
        alias("scoreboards"),
        alias("leaderboards"),
        alias("scores")
    )]
    Boards(BoardsArgs),

    /// Show the full path to the virtual filesystem.
    Vfs,

    /// Access device config.
    #[command(subcommand)]
    #[clap(alias("conf"), alias("settings"))]
    Config(ConfigCommands),

    /// Control a running device or emulator.
    Runtime(RuntimeArgs),

    /// Inspect contents of the ROM: files, metadata, wasm binary.
    Inspect(InspectArgs),

    /// Run interactive session.
    Repl(ReplArgs),

    /// Manage screenshots.
    #[command(subcommand)]
    #[clap(alias("shot"), alias("screenshot"), alias("screenshots"))]
    Shots(ShotsCommands),

    /// Interact with catalog.fireflyzero.com.
    #[command(subcommand)]
    Catalog(CatalogCommands),
}

#[derive(Subcommand, Debug)]
pub enum CatalogCommands {
    /// Log in into an existing Firefly Zero web account.
    #[clap(alias("login"))]
    SignIn(CatalogAuthArgs),

    /// Create a new Firefly Zero web account.
    #[clap(alias("register"))]
    SignUp(CatalogAuthArgs),

    /// Create a new dev account.
    DevAccount(CatalogDevAccountArgs),

    /// Send the latest app metadata to the catalog.
    #[clap(alias("add"), alias("create"), alias("new"), alias("update"))]
    Push(CatalogPushArgs),

    /// List all games available in the catalog.
    #[clap(alias("ls"), alias("apps"))]
    List(CatalogListArgs),

    /// Show info about an app or author.
    #[clap(alias("info"), alias("app"), alias("author"))]
    Show(CatalogShowArgs),
}

#[derive(Subcommand, Debug)]
pub enum ShotsCommands {
    /// Download screenshot from vfs.
    #[clap(
        alias("get"),
        alias("fetch"),
        alias("cp"),
        alias("copy"),
        alias("import")
    )]
    Download(ShotsDownloadArgs),
}

#[derive(Debug, Parser)]
pub struct NameSetArgs {
    pub name: String,
}

#[derive(Debug, Parser)]
pub struct TestArgs {}

#[derive(Debug, Parser, Default)]
pub struct PostinstallArgs {
    /// Directory where to save the binary.
    #[arg(short, long, default_value = None)]
    pub path: Option<PathBuf>,

    /// Don't update emulator.
    #[arg(long, default_value_t = false)]
    pub keep_emulator: bool,

    /// Don't create "ff" alias.
    #[arg(long, default_value_t = false)]
    pub no_alias: bool,
}

#[derive(Debug, Parser, Default)]
pub struct BuildArgs {
    /// Path to the project root.
    #[arg(default_value = ".")]
    pub root: PathBuf,

    /// Don't optimize the binary.
    #[arg(long, default_value_t = false)]
    pub no_opt: bool,

    /// Don't strip debug info and custom sections.
    #[arg(long, default_value_t = false)]
    pub no_strip: bool,

    /// Don't show a random tip.
    #[arg(long, default_value_t = false)]
    pub no_tip: bool,
}

#[derive(Debug, Parser)]
pub struct ExportArgs {
    /// Path to the project root.
    #[arg(long, default_value = ".")]
    pub root: PathBuf,

    /// Full app ID.
    #[arg(long, default_value = None)]
    pub id: Option<String>,

    /// Path to the archive.
    #[arg(short, long, default_value = None)]
    pub output: Option<PathBuf>,
}

#[derive(Debug, Parser)]
pub struct FlashArgs {
    /// Hardware version.
    #[arg(long)]
    pub revision: u8,

    /// Path to the firmware source code or firmware binary archive.
    #[arg(long)]
    pub input: Option<PathBuf>,

    /// Path to a file where to write a firmware dump.
    #[arg(long)]
    pub output: Option<PathBuf>,

    /// Serial number to write on the device.
    #[arg(long)]
    pub serial: Option<u32>,
}

#[derive(Debug, Parser)]
pub struct BadgesArgs {
    /// Full app ID.
    pub id: String,

    /// Show hidden badges.
    #[arg(long, default_value_t = false)]
    pub hidden: bool,
}

#[derive(Debug, Parser)]
pub struct BoardsArgs {
    /// Full app ID.
    pub id: String,
}

#[derive(Debug, Parser)]
pub struct ImportArgs {
    /// The ROM to install.
    ///
    /// The ROM can be one of:
    ///
    /// 1. Local path to a zip file (for example, `sys.launcher.zip`)
    ///
    /// 2. URL of a zip file (for example, `https://example.com/sys.launcher.zip`)
    ///
    /// 3. App ID in the catalog (for example, `sys.launcher`).
    ///
    /// 4. Author ID starting with "@".
    pub path: String,

    /// Any additional apps to install.
    pub paths: Option<Vec<String>>,
}

#[derive(Debug, Parser)]
pub struct NewArgs {
    /// The directory name to create, the new project root and name.
    pub name: String,

    /// The programming language to use for the project.
    #[arg(long, alias("language"))]
    pub lang: String,
}

#[derive(Debug, Parser, Default)]
#[expect(clippy::struct_excessive_bools)]
pub struct EmulatorArgs {
    /// Download the latest emulator release.
    #[arg(long, default_value_t = false)]
    pub update: bool,

    /// The scale for the window and each pixel.
    ///
    /// Must be a power of 2: 1, 2, 4, 8, 16, or 32.
    #[arg(long, default_value = None)]
    pub scale: Option<String>,

    /// Run the emulator in borderless mode and scale to fit the screen.
    ///
    /// If specified, "--scale" has no effect.
    #[arg(long, default_value_t = false)]
    pub fullscreen: bool,

    /// The full ID of the app to run.
    ///
    /// If not specified, will start launcher (if installed) or the latest installed app.
    #[arg(long, default_value = None)]
    pub id: Option<String>,

    /// The TCP IP address where to listen for serial events.
    #[arg(long, default_value = None)]
    pub tcp_ip: Option<String>,

    /// The UDP IP address where to listen for netplay events.
    #[arg(long, default_value = None)]
    pub udp_ip: Option<String>,

    /// The UDP IP addresses where to send netplay advertisements.
    #[arg(long, default_value = None)]
    pub peers: Option<String>,

    /// Path to the virtual FS to use.
    ///
    /// By default, the global one (~/.local/share/firefly) is used.
    #[arg(long, default_value = None)]
    pub vfs: Option<String>,

    /// If provided, the path where to save the audio output (as a WAV file).
    #[arg(long, default_value = None)]
    pub wav: Option<String>,

    /// Disable reading input from keyboard.
    ///
    /// Useful if you have troubles with keyboard (like a stuck key)
    /// and just want to use gamepad as input.
    #[arg(long, default_value_t = false)]
    pub no_keyboard: bool,

    /// Don't play any audio.
    #[arg(long, default_value_t = false)]
    pub mute: bool,
}

#[derive(Debug, Parser)]
pub struct ShotsDownloadArgs {
    /// Screenshot(s) to download: author ID, app ID, or screenshot path.
    pub source: String,

    /// Directory where to save the screenshots.
    #[arg(short, long, default_value = None)]
    pub output: Option<PathBuf>,
}

#[derive(Debug, Parser)]
pub struct InspectArgs {
    /// ID of the ROM to inspect.
    ///
    /// If not specified, the ID of the current project is used.
    #[arg(default_value = None)]
    pub id: Option<String>,

    /// Path to the project root.
    #[arg(long, default_value = ".")]
    pub root: PathBuf,
}

#[derive(Debug, Parser)]
pub struct CheatArgs {
    /// The command to pass into the app.
    ///
    /// Either an integer or a command listed in firefly.toml.
    pub command: String,

    /// The value to pass into the app.
    ///
    /// Either an integer, boolean, or a character.
    pub value: String,

    /// Path to the project root.
    #[arg(default_value = ".")]
    pub root: PathBuf,
}

#[derive(Debug, Parser)]
pub struct RuntimeArgs {
    /// Path to serial port to connect to a running device.
    #[arg(long, default_value = None)]
    pub port: Option<String>,

    #[arg(long, default_value_t = 115_200)]
    pub baud_rate: u32,

    #[command(subcommand)]
    pub command: RuntimeCommands,
}

#[derive(Debug, Parser)]
pub enum ConfigCommands {
    /// Get config as JSON.
    #[clap(alias("list"), alias("dump"), alias("export"), alias("json"))]
    Get(ConfigGetArgs),
    /// Remove config and generate a new one with default values.
    Reset(ConfigGetArgs),
}

#[derive(Debug, Parser)]
pub struct ConfigGetArgs {
    /// Option name to get.
    #[arg(default_value = None)]
    pub key: Option<String>,
}

#[derive(Debug, Parser)]
pub enum RuntimeCommands {
    /// Send a cheat code.
    Cheat(CheatArgs),

    /// Show runtime stats.
    Monitor,

    /// Show live runtime logs.
    Logs,

    /// Take a screenshot.
    #[clap(alias("shot"), alias("snap"), alias("photo"))]
    Screenshot,

    /// Launch the given app.
    #[clap(alias("start"), alias("execute"), alias("open"))]
    Launch(LaunchArgs),

    /// Restart the running app.
    #[clap(alias("reload"))]
    Restart,

    /// Close the running app and go back to launcher.
    #[clap(alias("close"), alias("stop"), alias("terminate"), alias("launcher"))]
    Exit,

    /// Fetch and print the ID of the running app.
    Id,

    /// Write firmware on the device.
    Flash(FlashArgs),
}

#[derive(Debug, Parser)]
pub struct LaunchArgs {
    /// The app ID to launch. For example, "lux.snek".
    pub id: String,
}

#[derive(Debug, Parser)]
pub struct ReplArgs {
    /// Path to the project root.
    #[arg(default_value = ".")]
    pub root: PathBuf,
}

#[derive(Debug, Parser, Default)]
pub struct CatalogAuthArgs {
    #[arg(long)]
    pub email: Option<String>,
    #[arg(long)]
    pub password: Option<String>,
}

#[derive(Debug, Parser)]
pub struct CatalogDevAccountArgs {}

#[derive(Debug, Parser)]
pub struct CatalogPushArgs {
    /// Path to the project root.
    #[arg(default_value = ".")]
    pub root: PathBuf,
}

#[derive(Debug, Parser)]
pub struct CatalogListArgs {
    // TODO(@orsinium): support JSON
}

#[derive(Debug, Parser)]
pub struct CatalogShowArgs {
    /// The app/author ID to get info for. For example, "lux.snek".
    pub id: String,
}
