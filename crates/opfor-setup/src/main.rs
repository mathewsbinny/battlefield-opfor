//! Battlefield OPFOR Setup Wizard (`Setup.exe`, `SETUP-UI1`).
//!
//! Guides the end user through staging their PC BFBC2 runtime (strictly read-only on the
//! original BFBC2 installation) and porting their Xbox 360 BFBC1 ISO and/or BF1943 XBLA
//! package by delegating to `utility/opfor-cli.exe install` (the `SETUP-G1` step-graph
//! runner & `xenolith-ledger` backend):
//! - Per-era toggles (BFBC2/Core, Vietnam, BFBC1 + mode, BF1943 + weapon shader mode)
//! - Dry-run plan / files-it-will-write preview (`opfor-cli install --dry-run`)
//! - Per-step progress parsed from `[N/M]` runner output
//! - Repair (`--repair`) and per-era Uninstall (`--uninstall --era ...`) buttons
//! - Squad command display per era (BFBC1, BF1943: Faithful or BFBC2-style; task BOT-14), written to
//!   `user/commands.ini` on Install and Repair
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![deny(unsafe_code)]

mod win_dialog;

use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::thread;

use eframe::egui;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Bfbc1Mode {
    Oasis,
    MpAll,
    SpAll,
    Full,
}

impl Bfbc1Mode {
    const fn as_arg(self) -> &'static str {
        match self {
            Self::Oasis => "oasis",
            Self::MpAll => "mp",
            Self::SpAll => "sp",
            Self::Full => "all",
        }
    }

    const fn label(self) -> &'static str {
        match self {
            Self::Oasis => "Vertical Slice (Oasis = MP_Ignition_Day1)",
            Self::MpAll => "All 8 Gold Rush MP Maps",
            Self::SpAll => "All 7 SP Campaign Missions",
            Self::Full => "Full Port (8 MP + 7 SP + Movies + Navmeshes)",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum WeaponShaders {
    Donor,
    Translated,
}

impl WeaponShaders {
    const fn as_arg(self) -> &'static str {
        match self {
            Self::Donor => "donor",
            Self::Translated => "translated",
        }
    }

    const fn label(self) -> &'static str {
        match self {
            Self::Donor => "Donor PC Shaders (default, ADS verified)",
            Self::Translated => "Translated BF1943 Shaders (Dx9/10/11)",
        }
    }
}

/// Whether BF1943+ (`bf1943plus`, BF43-ERA-02) is installed under `opfor`: its module's manifest is there and
/// enabled, so a repair keeps it.
fn bf1943plus_installed(opfor: &Path) -> bool {
    let dir = opfor.join("modules").join(opfor_vfs::EraId::Bf1943Plus.slug());
    std::fs::read_to_string(dir.join("manifest.toml"))
        .ok()
        .and_then(|t| opfor_vfs::ModuleManifest::parse_str(&t, dir).ok())
        .is_some_and(|m| m.enabled)
}

/// What BF1943+ needs that a fresh install does not build yet.
const BF1943PLUS_NOTE: &str = "An extra era on BF1943 Vanilla: the Pacific War's 4 BFBC2-style kits a side, BFBC2-style \
     weapon values and deploy screen, its own career. It stores only the bundles it changes (about 1 GB) and \
     shares the rest with Vanilla. Needs the Pacific War's soldiers and weapons in the BF1943 levels (the WW2 \
     rebuild's recipes, BF43-SETUP-01).";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum UninstallScope {
    All,
    Vietnam,
    Bfbc1,
    Bf1943,
    Bf1943Plus,
    Onslaught,
}

impl UninstallScope {
    const fn as_arg(self) -> &'static str {
        match self {
            Self::All => "all",
            Self::Vietnam => "vietnam",
            Self::Bfbc1 => "bfbc1",
            Self::Bf1943 => "bf1943",
            Self::Bf1943Plus => "bf1943plus",
            Self::Onslaught => "onslaught",
        }
    }

    const fn label(self) -> &'static str {
        match self {
            Self::All => "All Eras",
            Self::Vietnam => "Vietnam",
            Self::Bfbc1 => "BFBC1",
            Self::Bf1943 => "BF1943",
            Self::Bf1943Plus => "BF1943+",
            Self::Onslaught => "Onslaught",
        }
    }
}

#[derive(Default)]
struct SharedProgress {
    running: bool,
    done: bool,
    succeeded: bool,
    is_install_run: bool,
    fraction: f32,
    status: String,
    logs: Vec<String>,
}

struct SetupApp {
    opfor_dir: String,
    bfbc2_dir: String,
    bfbc1_iso: String,
    bf1943_xbla: String,
    onslaught_dir: String,
    /// The player's BFBC2 Xbox 360 copy (PAD-AIM-ERA-2, optional): a disc image, a Games on Demand copy (its header
    /// file or `.data` folder), an STFS package, an extracted folder or `mp_common`'s
    /// `level-00.fbrb`, read only for BFBC2's pad aimer (`--bfbc2-xbox`); empty: BFBC2's pads keep the PC aimer.
    bfbc2_xbox: String,
    enable_vietnam: bool,
    enable_bfbc1: bool,
    enable_bf1943: bool,
    enable_onslaught: bool,
    bfbc1_mode: Bfbc1Mode,
    weapon_shaders: WeaponShaders,
    /// BF1943+ (`bf1943plus`), an optional extra era on BF1943 Vanilla (BF43-ERA-02); off on a fresh install.
    enable_bf1943plus: bool,
    /// How squad commands are shown in BFBC1 and BF1943 (BOT-14).
    commands: opfor_vfs::CommandSettings,
    uninstall_scope: UninstallScope,
    /// Uninstall of All Eras keeps the player's settings and saves (`--keep-settings`, UNINSTALL-RESTORE); off: the
    /// folder goes back exactly to what it was before the install.
    keep_settings: bool,
    launch_after: bool,
    auto_launched: bool,
    progress: Arc<Mutex<SharedProgress>>,
}

impl Default for SetupApp {
    fn default() -> Self {
        let exe_dir = std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(Path::to_path_buf))
            .unwrap_or_else(|| PathBuf::from("."));

        let bfbc2_default = [
            r"C:\Games\Battlefield Bad Company 2",
            r"C:\Program Files (x86)\Steam\steamapps\common\Battlefield Bad Company 2",
            r"C:\Program Files\EA Games\Battlefield Bad Company 2",
        ]
        .iter()
        .find(|p| Path::new(p).join("BFBC2Game.exe").is_file())
        .map(|s| (*s).to_owned())
        .unwrap_or_default();

        let bf1943_default = r"C:\Games\Battlefield 1943\945CD965D6B2B2584A9C06CE16F38A075A6D390558";
        let bf1943_xbla = if Path::new(bf1943_default).is_file() {
            bf1943_default.to_owned()
        } else {
            String::new()
        };

        Self {
            opfor_dir: exe_dir.display().to_string(),
            bfbc2_dir: bfbc2_default,
            bfbc1_iso: String::new(),
            bf1943_xbla: bf1943_xbla.clone(),
            onslaught_dir: String::new(),
            bfbc2_xbox: String::new(),
            enable_vietnam: true,
            enable_bfbc1: false,
            enable_bf1943: !bf1943_xbla.is_empty(),
            enable_onslaught: false,
            bfbc1_mode: Bfbc1Mode::Full,
            weapon_shaders: WeaponShaders::Donor,
            enable_bf1943plus: bf1943plus_installed(&exe_dir),
            commands: opfor_vfs::CommandSettings::load(&exe_dir),
            uninstall_scope: UninstallScope::All,
            keep_settings: true,
            launch_after: true,
            auto_launched: false,
            progress: Arc::new(Mutex::new(SharedProgress {
                status: "Select your sources and click Preview Plan or Install & Port.".into(),
                ..Default::default()
            })),
        }
    }
}

fn pick_folder(title: &str) -> Option<String> {
    win_dialog::pick_folder(title)
}

fn pick_file(title: &str, filter: &str) -> Option<String> {
    win_dialog::pick_file(title, filter)
}

/// SETUP-09: whether the `opfor-cli version` run (`ran`: its exit success and its stdout) is this Setup's own CLI:
/// the same option table ([`opfor_vfs::cli_spec::fingerprint`]). `None` when it is; otherwise the refusal message.
/// A CLI built before SETUP-09 has no `version` command and fails it; one with other options names another
/// fingerprint. Either may ignore an option Setup passes (the Dec 3 build ignored the BF1943+ kit set), so Setup does
/// not run it.
fn cli_identity_problem(cli: &Path, ran: Result<(bool, String), String>) -> Option<String> {
    let want = opfor_vfs::cli_spec::fingerprint();
    let fix = format!(
        "Replace it with the opfor-cli.exe from the same release (or build) as this Setup.exe, then run Setup again \
         (from source: cargo build --release -p opfor-setup -p opfor-cli, and copy both). Setup expects cli-spec {want}."
    );
    match ran {
        Err(e) => Some(format!("{}: could not run `version` ({e}). {fix}", cli.display())),
        Ok((ok, stdout)) => match opfor_vfs::cli_spec::parse_identity(&stdout) {
            Some(got) if ok && got == want => None,
            Some(got) => Some(format!(
                "{} is from another build (cli-spec {got}): its options differ from the ones this Setup passes, so \
                 it could ignore or refuse them. {fix}",
                cli.display()
            )),
            None => Some(format!(
                "{} is stale: it predates `opfor-cli version` (SETUP-09) and silently ignores options it does not \
                 know, such as the BF1943+ kit set. {fix}",
                cli.display()
            )),
        },
    }
}

/// Runs `opfor-cli version` and checks it with [`cli_identity_problem`].
fn check_cli_identity(cli: &Path) -> Result<(), String> {
    let ran = Command::new(cli)
        .arg("version")
        .stdin(Stdio::null())
        .output()
        .map(|o| (o.status.success(), String::from_utf8_lossy(&o.stdout).into_owned()))
        .map_err(|e| e.to_string());
    cli_identity_problem(cli, ran).map_or(Ok(()), Err)
}

/// Parse `[k/n]` step progress prefix emitted by `opfor-cli install`.
fn parse_step_progress(line: &str) -> Option<(f32, String)> {
    let rest = line.strip_prefix('[')?;
    let (counts, tail) = rest.split_once(']')?;
    let (k_str, n_str) = counts.split_once('/')?;
    let k: u32 = k_str.trim().parse().ok()?;
    let n: u32 = n_str.trim().parse().ok()?;
    if n == 0 || k == 0 {
        return None;
    }
    let frac = ((k - 1) as f32 / n as f32).clamp(0.02, 0.99);
    Some((frac, format!("[{k}/{n}] {}", tail.trim())))
}

impl SetupApp {
    /// The Uninstall button's arguments: `install --uninstall --era <scope>`, with `--keep-settings` when All Eras is
    /// uninstalled and the box is ticked.
    fn uninstall_args(&self) -> Vec<String> {
        let mut args = vec![
            "install".to_owned(),
            "--uninstall".to_owned(),
            "--era".to_owned(),
            self.uninstall_scope.as_arg().to_owned(),
            "--opfor".to_owned(),
            self.opfor_dir.trim().to_owned(),
        ];
        if self.uninstall_scope == UninstallScope::All && self.keep_settings {
            args.push("--keep-settings".to_owned());
        }
        args
    }

    fn build_install_args(&self, repair: bool, dry_run: bool) -> Vec<String> {
        let mut args = vec![
            "install".to_owned(),
            "--bfbc2".to_owned(),
            self.bfbc2_dir.trim().to_owned(),
            "--opfor".to_owned(),
            self.opfor_dir.trim().to_owned(),
            "--bfbc1-mode".to_owned(),
            self.bfbc1_mode.as_arg().to_owned(),
            "--ww2-weapon-shaders".to_owned(),
            self.weapon_shaders.as_arg().to_owned(),
        ];
        if !self.enable_vietnam {
            args.push("--no-vietnam".to_owned());
        }
        if !self.enable_bfbc1 {
            args.push("--no-bfbc1".to_owned());
        } else if !self.bfbc1_iso.trim().is_empty() {
            args.push("--bfbc1-iso".to_owned());
            args.push(self.bfbc1_iso.trim().to_owned());
        }
        if !self.enable_bf1943 {
            args.push("--no-bf1943".to_owned());
        } else {
            if !self.bf1943_xbla.trim().is_empty() {
                args.push("--bf1943-xbla".to_owned());
                args.push(self.bf1943_xbla.trim().to_owned());
            }
            // BF1943+ is its own era on Vanilla, installed on request only (BF43-ERA-02)
            args.push(if self.enable_bf1943plus {
                "--bf1943plus".to_owned()
            } else {
                "--no-bf1943plus".to_owned()
            });
        }
        if !self.enable_onslaught {
            args.push("--no-onslaught".to_owned());
        } else if !self.onslaught_dir.trim().is_empty() {
            args.push("--onslaught-dir".to_owned());
            args.push(self.onslaught_dir.trim().to_owned());
        }
        // PAD-AIM-ERA-2: BFBC2's own pad aimer, read from the player's Xbox 360 copy (optional, never shipped)
        if !self.bfbc2_xbox.trim().is_empty() {
            args.push("--bfbc2-xbox".to_owned());
            args.push(self.bfbc2_xbox.trim().to_owned());
        }
        if repair {
            args.push("--repair".to_owned());
        }
        if dry_run {
            args.push("--dry-run".to_owned());
        }
        args
    }

    /// BOT-14: writes the squad command display choices to `<opfor>/user/commands.ini` (Install and Repair).
    fn save_command_settings(&self) -> Result<(), String> {
        let root = self.opfor_dir.trim();
        if root.is_empty() {
            return Err("no OPFOR folder".into());
        }
        self.commands
            .save(Path::new(root))
            .map_err(|e| format!("user/commands.ini: {e}"))
    }

    /// `SETUP-R1`: Validate required source paths before spawning `opfor-cli install` so missing
    /// ISO / XBLA / Onslaught paths are never silently skipped.
    fn validate_install_paths(&self) -> Result<(), String> {
        let bfbc2 = PathBuf::from(self.bfbc2_dir.trim());
        if self.bfbc2_dir.trim().is_empty() || !bfbc2.is_dir() {
            return Err(format!("Stock BFBC2 directory not found: {}", self.bfbc2_dir.trim()));
        }
        if self.enable_bfbc1 {
            let p = PathBuf::from(self.bfbc1_iso.trim());
            if self.bfbc1_iso.trim().is_empty() || !p.is_file() {
                return Err("BFBC1 is enabled but BFBC1 ISO path is empty or missing.".to_owned());
            }
        }
        if self.enable_bf1943 {
            let p = PathBuf::from(self.bf1943_xbla.trim());
            // the STFS package, or the folder it was extracted into (holding dist\xenon\): opfor-cli takes either
            let extracted = p.join("dist").join("xenon").is_dir();
            if self.bf1943_xbla.trim().is_empty() || !(p.is_file() || extracted) {
                return Err(
                    "BF1943 is enabled but the BF1943 XBLA package (or extracted folder with dist\\xenon\\) is empty or missing."
                        .to_owned(),
                );
            }
        }
        if self.enable_onslaught {
            let p = PathBuf::from(self.onslaught_dir.trim());
            if self.onslaught_dir.trim().is_empty() || !p.is_dir() {
                return Err("Onslaught is enabled but Xbox Onslaught levels directory is empty or missing.".to_owned());
            }
        }
        // optional: only a path that was typed must exist (an image or bundle file, or an extracted folder)
        let x = self.bfbc2_xbox.trim();
        if !x.is_empty() && !Path::new(x).exists() {
            return Err(format!("BFBC2 Xbox 360 copy not found: {x}"));
        }
        Ok(())
    }

    fn spawn_cli(&mut self, title: &str, args: Vec<String>, is_install_run: bool) {
        if is_install_run && let Err(msg) = self.validate_install_paths() {
            if let Ok(mut p) = self.progress.lock() {
                p.running = false;
                p.done = true;
                p.succeeded = false;
                p.status = format!("Path check failed: {msg}");
                p.logs.clear();
                p.logs.push(format!("ERROR: {msg}"));
            }
            return;
        }
        let opfor_dir = self.opfor_dir.trim().to_owned();
        let opfor_cli = PathBuf::from(&opfor_dir).join("utility").join("opfor-cli.exe");
        let progress = Arc::clone(&self.progress);
        let title_owned = title.to_owned();
        self.auto_launched = false;

        if let Ok(mut p) = progress.lock() {
            p.running = true;
            p.done = false;
            p.succeeded = false;
            p.is_install_run = is_install_run;
            p.fraction = 0.05;
            p.logs.clear();
            p.logs.push(format!("=== {title_owned} ==="));
            p.status = format!("Running {title_owned}...");
        }

        thread::spawn(move || {
            let result = (|| -> Result<(), String> {
                if !opfor_cli.is_file() {
                    return Err(format!("missing {}", opfor_cli.display()));
                }
                // never run a stale or foreign CLI: it could ignore an option and report success (SETUP-09)
                check_cli_identity(&opfor_cli)?;
                let mut child = Command::new(&opfor_cli)
                    .args(&args)
                    .stdout(Stdio::piped())
                    .stderr(Stdio::piped())
                    .spawn()
                    .map_err(|e| format!("failed to start {}: {e}", opfor_cli.display()))?;

                if let Some(stdout) = child.stdout.take() {
                    let reader = BufReader::new(stdout);
                    for line in reader.lines().map_while(Result::ok) {
                        if let Ok(mut p) = progress.lock() {
                            if let Some((frac, msg)) = parse_step_progress(&line) {
                                p.fraction = frac;
                                p.status = msg;
                            }
                            p.logs.push(line);
                        }
                    }
                }
                let status = child.wait().map_err(|e| format!("wait error: {e}"))?;
                if !status.success() {
                    if let Some(stderr) = child.stderr.take() {
                        let reader = BufReader::new(stderr);
                        for line in reader.lines().map_while(Result::ok) {
                            if let Ok(mut p) = progress.lock() {
                                p.logs.push(format!("stderr: {line}"));
                            }
                        }
                    }
                    return Err(format!("{title_owned} failed (exit {:?})", status.code()));
                }
                Ok(())
            })();

            if let Ok(mut p) = progress.lock() {
                p.running = false;
                p.done = true;
                match result {
                    Ok(()) => {
                        p.succeeded = true;
                        p.fraction = 1.0;
                        p.status = format!("{title_owned} complete.");
                    }
                    Err(err) => {
                        p.succeeded = false;
                        p.logs.push(format!("ERROR: {err}"));
                        p.status = format!("Failed: {err}");
                    }
                }
            }
        });
    }

    fn launch_hub(&self) {
        let exe = PathBuf::from(self.opfor_dir.trim()).join("OPFOR.exe");
        if exe.is_file() {
            let _ = Command::new(&exe).current_dir(self.opfor_dir.trim()).spawn();
        }
    }
}

impl eframe::App for SetupApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        // DL1: Tool Suite Design Language Dark tokens
        let mut visuals = egui::Visuals::dark();
        let surface_1 = egui::Color32::from_rgb(0x1C, 0x1C, 0x1C);
        let surface_2 = egui::Color32::from_rgb(0x26, 0x26, 0x26);
        let surface_3 = egui::Color32::from_rgb(0x30, 0x30, 0x30);
        let line = egui::Color32::from_rgb(0x33, 0x33, 0x33);
        let line_strong = egui::Color32::from_rgb(0x4A, 0x4A, 0x4A);
        let ink = egui::Color32::from_rgb(0xE3, 0xE3, 0xE3);
        let accent = egui::Color32::from_rgb(0x34, 0x75, 0xD0);
        visuals.panel_fill = surface_1;
        visuals.window_fill = surface_1;
        visuals.extreme_bg_color = surface_2;
        visuals.faint_bg_color = surface_2;
        visuals.selection.bg_fill = egui::Color32::from_rgba_unmultiplied(0x34, 0x75, 0xD0, 0x44);
        visuals.selection.stroke = egui::Stroke::new(1.0, accent);
        visuals.window_stroke = egui::Stroke::new(1.0, line);
        visuals.window_corner_radius = egui::CornerRadius::same(2);
        visuals.widgets.inactive.bg_fill = surface_2;
        visuals.widgets.inactive.weak_bg_fill = surface_2;
        visuals.widgets.inactive.bg_stroke = egui::Stroke::NONE;
        visuals.widgets.inactive.fg_stroke = egui::Stroke::new(1.0, ink);
        visuals.widgets.hovered.bg_fill = surface_3;
        visuals.widgets.hovered.bg_stroke = egui::Stroke::new(1.0, line_strong);
        visuals.widgets.active.bg_fill = surface_3;
        visuals.widgets.active.fg_stroke = egui::Stroke::new(1.0, ink);
        ui.ctx().set_visuals(visuals);

        let (running, done, succeeded, is_install_run, fraction, status, logs) = self
            .progress
            .lock()
            .map(|p| {
                (
                    p.running,
                    p.done,
                    p.succeeded,
                    p.is_install_run,
                    p.fraction,
                    p.status.clone(),
                    p.logs.clone(),
                )
            })
            .unwrap_or_default();

        if running {
            ui.ctx().request_repaint_after(std::time::Duration::from_millis(100));
        }
        if done && succeeded && is_install_run && self.launch_after && !self.auto_launched {
            self.auto_launched = true;
            self.launch_hub();
        }

        egui::CentralPanel::default().show(ui, |ui| {
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new("BATTLEFIELD OPFOR")
                        .size(22.0)
                        .strong()
                        .color(egui::Color32::from_rgb(224, 168, 46)),
                );
                ui.label(
                    egui::RichText::new("— Client Setup & Console Porting Utility")
                        .size(16.0)
                        .color(egui::Color32::from_rgb(185, 195, 208)),
                );
            });
            ui.label(
                egui::RichText::new(
                    "Backed by opfor-cli install (step-graph cache + xenolith-ledger). \
                     Original BFBC2 folder and console images are strictly read-only; saves are isolated per era.",
                )
                .size(12.0)
                .color(egui::Color32::from_rgb(140, 152, 168)),
            );
            ui.add_space(10.0);
            ui.separator();
            ui.add_space(8.0);

            ui.add_enabled_ui(!running, |ui| {
                egui::Grid::new("paths_grid")
                    .num_columns(3)
                    .spacing([8.0, 8.0])
                    .show(ui, |ui| {
                        ui.label("OPFOR Folder:");
                        ui.add(egui::TextEdit::singleline(&mut self.opfor_dir).desired_width(480.0));
                        if ui.button("Browse...").clicked()
                            && let Some(p) = pick_folder("Select Battlefield OPFOR folder")
                        {
                            self.opfor_dir = p;
                        }
                        ui.end_row();

                        ui.label("BFBC2 PC Folder (read-only):");
                        ui.add(egui::TextEdit::singleline(&mut self.bfbc2_dir).desired_width(480.0));
                        if ui.button("Browse...").clicked()
                            && let Some(p) = pick_folder("Select Battlefield: Bad Company 2 installation")
                        {
                            self.bfbc2_dir = p;
                        }
                        ui.end_row();

                        ui.label("BFBC1 Xbox 360 ISO (optional):");
                        ui.add(egui::TextEdit::singleline(&mut self.bfbc1_iso).desired_width(480.0));
                        if ui.button("Browse...").clicked()
                            && let Some(p) = pick_file(
                                "Select BFBC1 Xbox 360 ISO",
                                "ISO Images (*.iso)|*.iso|All Files (*.*)|*.*",
                            )
                        {
                            self.bfbc1_iso = p;
                            self.enable_bfbc1 = true;
                        }
                        ui.end_row();

                        ui.label("BF1943 XBLA File (optional):");
                        ui.add(egui::TextEdit::singleline(&mut self.bf1943_xbla).desired_width(480.0));
                        if ui.button("Browse...").clicked()
                            && let Some(p) = pick_file("Select BF1943 XBLA STFS Package", "All Files (*.*)|*.*")
                        {
                            self.bf1943_xbla = p;
                            self.enable_bf1943 = true;
                        }
                        ui.end_row();

                        ui.label("Onslaught Xbox Levels Dir (optional):");
                        ui.add(egui::TextEdit::singleline(&mut self.onslaught_dir).desired_width(480.0));
                        if ui.button("Browse...").clicked()
                            && let Some(p) = pick_folder("Select extracted Xbox Onslaught levels folder")
                        {
                            self.onslaught_dir = p;
                            self.enable_onslaught = true;
                        }
                        ui.end_row();

                        // PAD-AIM-ERA-2: read only for BFBC2's controller aim (its console original); never shipped
                        ui.label("BFBC2 Xbox 360 copy (optional, pad aim):").on_hover_text(
                            "Your BFBC2 Xbox 360 copy: the disc image (.iso), a Games on Demand copy (the file \
                                 without an extension next to its .data folder, or that folder), an STFS package \
                                 or the extracted folder. Setup reads only its controller aim settings, so a pad \
                                 aims in BFBC2 as on the console. Left empty, pads use the PC aim settings.",
                        );
                        ui.add(egui::TextEdit::singleline(&mut self.bfbc2_xbox).desired_width(480.0));
                        if ui.button("Browse...").clicked()
                            && let Some(p) = pick_file(
                                "Select BFBC2 Xbox 360 copy (ISO, or Games on Demand / STFS file)",
                                "ISO Images (*.iso)|*.iso|Games on Demand / STFS (*.*)|*.*",
                            )
                        {
                            self.bfbc2_xbox = p;
                        }
                        ui.end_row();
                    });

                ui.add_space(10.0);
                ui.checkbox(
                    &mut self.enable_vietnam,
                    "Enable Battlefield: Bad Company 2 Vietnam expansion module",
                );
                ui.horizontal(|ui| {
                    ui.checkbox(&mut self.enable_bfbc1, "Enable Battlefield: Bad Company 1 (ISO)");
                    egui::ComboBox::from_id_salt("bfbc1_mode")
                        .selected_text(self.bfbc1_mode.label())
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut self.bfbc1_mode, Bfbc1Mode::Oasis, Bfbc1Mode::Oasis.label());
                            ui.selectable_value(&mut self.bfbc1_mode, Bfbc1Mode::MpAll, Bfbc1Mode::MpAll.label());
                            ui.selectable_value(&mut self.bfbc1_mode, Bfbc1Mode::SpAll, Bfbc1Mode::SpAll.label());
                            ui.selectable_value(&mut self.bfbc1_mode, Bfbc1Mode::Full, Bfbc1Mode::Full.label());
                        });
                });
                ui.horizontal(|ui| {
                    ui.checkbox(&mut self.enable_bf1943, "Enable Battlefield 1943 (XBLA STFS)");
                    egui::ComboBox::from_id_salt("ww2_weapon_shaders")
                        .selected_text(self.weapon_shaders.label())
                        .show_ui(ui, |ui| {
                            ui.selectable_value(
                                &mut self.weapon_shaders,
                                WeaponShaders::Donor,
                                WeaponShaders::Donor.label(),
                            );
                            ui.selectable_value(
                                &mut self.weapon_shaders,
                                WeaponShaders::Translated,
                                WeaponShaders::Translated.label(),
                            );
                        });
                });
                ui.add_enabled_ui(self.enable_bf1943, |ui| {
                    ui.checkbox(
                        &mut self.enable_bf1943plus,
                        "Also install BF1943+ (optional extra era on BF1943 Vanilla)",
                    );
                });
                ui.horizontal(|ui| {
                    ui.label("Squad commands:");
                    for (era, name, enabled) in [
                        (opfor_vfs::ModeId::Bfbc1, "BFBC1", self.enable_bfbc1),
                        (opfor_vfs::ModeId::Bf1943, "BF1943", self.enable_bf1943),
                    ] {
                        ui.add_enabled_ui(enabled, |ui| {
                            ui.label(name);
                            let mut d = self.commands.display_for(era);
                            egui::ComboBox::from_id_salt(("command_display", name))
                                .selected_text(d.label())
                                .show_ui(ui, |ui| {
                                    for c in opfor_vfs::CommandDisplay::ALL {
                                        ui.selectable_value(&mut d, c, c.label());
                                    }
                                });
                            self.commands.set(era, d);
                        });
                    }
                });
                if self.enable_bf1943 && self.enable_bf1943plus {
                    ui.label(
                        egui::RichText::new(BF1943PLUS_NOTE)
                            .small()
                            .color(egui::Color32::from_rgb(220, 170, 60)),
                    );
                }
                ui.checkbox(&mut self.enable_onslaught, "Enable Onslaught Co-op module (Xbox DLC)");
                ui.checkbox(
                    &mut self.launch_after,
                    "Launch OPFOR.exe (Hub) automatically after Install",
                );
            });

            ui.add_space(12.0);
            let can_run = !running && !self.bfbc2_dir.trim().is_empty() && !self.opfor_dir.trim().is_empty();
            ui.horizontal(|ui| {
                if ui
                    .add_enabled(
                        can_run,
                        egui::Button::new(egui::RichText::new("Install & Port").strong().size(15.0))
                            .fill(egui::Color32::from_rgb(224, 168, 46))
                            .min_size(egui::vec2(145.0, 32.0)),
                    )
                    .clicked()
                {
                    if let Err(e) = self.save_command_settings()
                        && let Ok(mut p) = self.progress.lock()
                    {
                        p.logs.push(e);
                    }
                    let args = self.build_install_args(false, false);
                    self.spawn_cli("Install & Port", args, true);
                }

                if ui
                    .add_enabled(
                        can_run,
                        egui::Button::new("Preview Plan (Dry Run)").min_size(egui::vec2(145.0, 32.0)),
                    )
                    .clicked()
                {
                    let args = self.build_install_args(false, true);
                    self.spawn_cli("Dry-Run Plan", args, false);
                }

                if ui
                    .add_enabled(can_run, egui::Button::new("Repair").min_size(egui::vec2(85.0, 32.0)))
                    .clicked()
                {
                    if let Err(e) = self.save_command_settings()
                        && let Ok(mut p) = self.progress.lock()
                    {
                        p.logs.push(e);
                    }
                    let args = self.build_install_args(true, false);
                    self.spawn_cli("Repair Install", args, false);
                }

                ui.add_enabled_ui(!running && !self.opfor_dir.trim().is_empty(), |ui| {
                    egui::ComboBox::from_id_salt("uninstall_scope")
                        .width(85.0)
                        .selected_text(self.uninstall_scope.label())
                        .show_ui(ui, |ui| {
                            ui.selectable_value(
                                &mut self.uninstall_scope,
                                UninstallScope::All,
                                UninstallScope::All.label(),
                            );
                            ui.selectable_value(
                                &mut self.uninstall_scope,
                                UninstallScope::Vietnam,
                                UninstallScope::Vietnam.label(),
                            );
                            ui.selectable_value(
                                &mut self.uninstall_scope,
                                UninstallScope::Bfbc1,
                                UninstallScope::Bfbc1.label(),
                            );
                            ui.selectable_value(
                                &mut self.uninstall_scope,
                                UninstallScope::Bf1943,
                                UninstallScope::Bf1943.label(),
                            );
                            ui.selectable_value(
                                &mut self.uninstall_scope,
                                UninstallScope::Bf1943Plus,
                                UninstallScope::Bf1943Plus.label(),
                            );
                            ui.selectable_value(
                                &mut self.uninstall_scope,
                                UninstallScope::Onslaught,
                                UninstallScope::Onslaught.label(),
                            );
                        });
                    if self.uninstall_scope == UninstallScope::All {
                        ui.checkbox(&mut self.keep_settings, "Keep settings & saves")
                            .on_hover_text(
                                "Uninstalling all eras returns the folder to how it was before Setup ran. \
                                 Ticked: config\\*.ini and user\\ (profile, stats, era saves) stay.",
                            );
                    }
                    if ui
                        .add(egui::Button::new("Uninstall").min_size(egui::vec2(80.0, 32.0)))
                        .clicked()
                    {
                        let args = self.uninstall_args();
                        let scope_label = self.uninstall_scope.label();
                        self.spawn_cli(&format!("Uninstall ({scope_label})"), args, false);
                    }
                });

                if ui
                    .add_enabled(
                        !running && Path::new(self.opfor_dir.trim()).join("OPFOR.exe").is_file(),
                        egui::Button::new("Launch Hub").min_size(egui::vec2(95.0, 32.0)),
                    )
                    .clicked()
                {
                    self.launch_hub();
                }
            });

            ui.add_space(10.0);
            ui.add(egui::ProgressBar::new(fraction).text(&status).animate(running));
            ui.add_space(8.0);

            egui::Frame::new()
                .fill(egui::Color32::from_rgb(10, 12, 16))
                .inner_margin(8.0)
                .show(ui, |ui| {
                    egui::ScrollArea::vertical()
                        .auto_shrink([false, false])
                        .stick_to_bottom(true)
                        .show(ui, |ui| {
                            for line in &logs {
                                ui.label(egui::RichText::new(line).monospace().size(11.5));
                            }
                        });
                });
        });
    }
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Battlefield OPFOR — Setup & Porting Utility")
            .with_inner_size([840.0, 600.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Battlefield OPFOR Setup",
        options,
        Box::new(|_cc| Ok(Box::new(SetupApp::default()))),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_step_progress_reads_runner_prefix() {
        let (f, msg) = parse_step_progress("[4/15] bootstrap-cache RUN - Seed cache/").unwrap();
        assert!((f - 3.0 / 15.0).abs() < 0.01);
        assert!(msg.contains("bootstrap-cache"));
        assert!(parse_step_progress("plain log line").is_none());
    }

    #[test]
    fn build_install_args_respects_era_toggles_and_flags() {
        let mut app = SetupApp {
            opfor_dir: r"C:\OPFOR".into(),
            bfbc2_dir: r"C:\BFBC2".into(),
            bfbc1_iso: r"C:\bfbc1.iso".into(),
            bf1943_xbla: String::new(),
            onslaught_dir: String::new(),
            bfbc2_xbox: String::new(),
            enable_vietnam: false,
            enable_bfbc1: true,
            enable_bf1943: false,
            enable_onslaught: false,
            bfbc1_mode: Bfbc1Mode::Oasis,
            weapon_shaders: WeaponShaders::Translated,
            enable_bf1943plus: false,
            commands: opfor_vfs::CommandSettings::default(),
            uninstall_scope: UninstallScope::All,
            keep_settings: true,
            launch_after: false,
            auto_launched: false,
            progress: Arc::new(Mutex::new(SharedProgress::default())),
        };
        let args = app.build_install_args(true, true);
        assert!(args.contains(&"--no-vietnam".to_string()));
        assert!(args.contains(&"--no-bf1943".to_string()));
        assert!(args.contains(&"--bfbc1-iso".to_string()));
        assert!(args.contains(&"oasis".to_string()));
        assert!(args.contains(&"translated".to_string()));
        assert!(args.contains(&"--repair".to_string()));
        assert!(args.contains(&"--dry-run".to_string()));

        assert!(
            !args.iter().any(|a| a.contains("bf1943plus")),
            "no BF1943+ choice without BF1943"
        );

        app.enable_bfbc1 = false;
        let args2 = app.build_install_args(false, false);
        assert!(args2.contains(&"--no-bfbc1".to_string()));
        assert!(!args2.contains(&"--bfbc1-iso".to_string()));

        // BF1943+ goes to install and repair alike, off unless chosen (BF43-ERA-02)
        app.enable_bf1943 = true;
        for repair in [false, true] {
            let a = app.build_install_args(repair, false);
            assert!(a.contains(&"--no-bf1943plus".to_string()), "{a:?}");
            assert!(!a.contains(&"--bf1943plus".to_string()));
        }
        app.enable_bf1943plus = true;
        let a = app.build_install_args(true, false);
        assert!(a.contains(&"--bf1943plus".to_string()), "{a:?}");
        assert!(!bf1943plus_installed(Path::new("no/such/root")));
    }

    fn app(plus: bool) -> SetupApp {
        SetupApp {
            opfor_dir: r"C:\OPFOR".into(),
            bfbc2_dir: r"C:\BFBC2".into(),
            bfbc1_iso: String::new(),
            bf1943_xbla: r"C:\bf1943.xbla".into(),
            onslaught_dir: String::new(),
            bfbc2_xbox: String::new(),
            enable_vietnam: false,
            enable_bfbc1: false,
            enable_bf1943: true,
            enable_onslaught: false,
            bfbc1_mode: Bfbc1Mode::Full,
            weapon_shaders: WeaponShaders::Donor,
            enable_bf1943plus: plus,
            commands: opfor_vfs::CommandSettings::default(),
            uninstall_scope: UninstallScope::All,
            keep_settings: true,
            launch_after: false,
            auto_launched: false,
            progress: Arc::new(Mutex::new(SharedProgress::default())),
        }
    }

    /// BOT-14: Setup writes the squad command display choices where the host reads them.
    #[test]
    fn the_command_display_choice_is_saved_to_user_commands_ini() {
        let root = std::env::temp_dir().join(format!("opfor-setup-commands-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let mut a = app(false);
        a.opfor_dir = root.display().to_string();
        a.commands
            .set(opfor_vfs::ModeId::Bf1943, opfor_vfs::CommandDisplay::Bfbc2Style);
        a.save_command_settings().expect("saved");
        let back = opfor_vfs::CommandSettings::load(&root);
        assert_eq!(back.bf1943, opfor_vfs::CommandDisplay::Bfbc2Style);
        assert_eq!(back.bfbc1, opfor_vfs::CommandDisplay::Faithful, "the default");
        a.opfor_dir = "  ".into();
        assert!(a.save_command_settings().is_err());
        let _ = std::fs::remove_dir_all(&root);
    }

    /// BF43-ERA-02: choosing BF1943+ is a Repair with `--bf1943plus`, an option the CLI's table accepts. opfor-cli's
    /// `bf1943_plus_is_an_overlay_era_installed_and_removed_through_the_ledger` runs this same list on a fake install.
    #[test]
    fn bf1943_plus_reaches_the_cli_as_its_own_era() {
        let args = app(true).build_install_args(true, false);
        assert_eq!(
            args,
            [
                "install",
                "--bfbc2",
                r"C:\BFBC2",
                "--opfor",
                r"C:\OPFOR",
                "--bfbc1-mode",
                "all",
                "--ww2-weapon-shaders",
                "donor",
                "--no-vietnam",
                "--no-bfbc1",
                "--bf1943-xbla",
                r"C:\bf1943.xbla",
                "--bf1943plus",
                "--no-onslaught",
                "--repair",
            ]
        );
        opfor_vfs::cli_spec::check("install", &args[1..]).unwrap();
    }

    /// SETUP-09: every argument list Setup builds is one the CLI accepts (unknown options are now an error there).
    #[test]
    fn every_argument_list_setup_builds_is_accepted_by_the_cli() {
        let mut n = 0;
        for plus in [false, true] {
            let mut a = app(plus);
            for mask in 0..16u8 {
                a.enable_vietnam = mask & 1 != 0;
                a.enable_bfbc1 = mask & 2 != 0;
                a.enable_bf1943 = mask & 4 != 0;
                a.enable_onslaught = mask & 8 != 0;
                a.bfbc1_iso = if mask & 2 != 0 {
                    r"C:\bc1.iso".into()
                } else {
                    String::new()
                };
                a.onslaught_dir = if mask & 8 != 0 { r"C:\ons".into() } else { String::new() };
                for (repair, dry_run) in [(false, false), (false, true), (true, false)] {
                    let args = a.build_install_args(repair, dry_run);
                    assert_eq!(args[0], "install");
                    opfor_vfs::cli_spec::check("install", &args[1..]).unwrap_or_else(|e| panic!("{args:?}: {e}"));
                    n += 1;
                }
            }
        }
        assert_eq!(n, 96);
        // the Uninstall button's lists (UNINSTALL-RESTORE: All Eras with or without --keep-settings)
        let mut a = app(false);
        a.opfor_dir = r"C:\OPFOR".into();
        for scope in [UninstallScope::All, UninstallScope::Bf1943Plus] {
            for keep in [false, true] {
                a.uninstall_scope = scope;
                a.keep_settings = keep;
                let args = a.uninstall_args();
                assert_eq!(args[..2], ["install", "--uninstall"]);
                assert_eq!(
                    args.iter().any(|x| x == "--keep-settings"),
                    keep && scope == UninstallScope::All,
                    "{args:?}"
                );
                opfor_vfs::cli_spec::check("install", &args[1..]).unwrap_or_else(|e| panic!("{args:?}: {e}"));
            }
        }
    }

    /// PAD-AIM-ERA-2: the optional BFBC2 Xbox 360 copy reaches the CLI as `--bfbc2-xbox` (install and repair alike,
    /// whichever eras are on); left empty, nothing is passed; a typed path that is not there is refused.
    #[test]
    fn the_bfbc2_xbox_copy_is_optional_and_reaches_the_cli() {
        let mut a = app(false);
        let args = a.build_install_args(false, false);
        assert!(!args.iter().any(|x| x == "--bfbc2-xbox"), "{args:?}");
        a.bfbc2_xbox = r" C:\bfbc2-x360.iso ".into();
        for repair in [false, true] {
            a.enable_bf1943 = repair;
            let args = a.build_install_args(repair, false);
            let at = args.iter().position(|x| x == "--bfbc2-xbox").expect("passed");
            assert_eq!(args[at + 1], r"C:\bfbc2-x360.iso");
            opfor_vfs::cli_spec::check("install", &args[1..]).unwrap_or_else(|e| panic!("{args:?}: {e}"));
        }
        let tmp = std::env::temp_dir();
        a.bfbc2_dir = tmp.to_string_lossy().into_owned();
        a.enable_bf1943 = false;
        a.bfbc2_xbox = tmp.join("no-such-bfbc2-x360.iso").to_string_lossy().into_owned();
        let err = a.validate_install_paths().unwrap_err();
        assert!(err.contains("BFBC2 Xbox 360"), "{err}");
        a.bfbc2_xbox = tmp.to_string_lossy().into_owned();
        assert!(a.validate_install_paths().is_ok());
        a.bfbc2_xbox.clear();
        assert!(a.validate_install_paths().is_ok());
    }

    /// SETUP-09: Setup runs only a CLI that names its own option table.
    #[test]
    fn a_stale_or_foreign_cli_is_refused() {
        let cli = Path::new(r"C:\OPFOR\utility\opfor-cli.exe");
        let own = opfor_vfs::cli_spec::identity_line("0.1.0");
        assert_eq!(cli_identity_problem(cli, Ok((true, format!("{own}\n")))), None);
        // the Dec 3 CLI: no `version` command (`error: unknown command` on stderr, exit 1, nothing on stdout)
        let stale = cli_identity_problem(cli, Ok((false, String::new()))).unwrap();
        assert!(
            stale.contains("is stale") && stale.contains("BF1943+ kit set"),
            "{stale}"
        );
        // a CLI with another option table
        let other =
            cli_identity_problem(cli, Ok((true, "opfor-cli 0.1.0 cli-spec 0123456789abcdef\n".into()))).unwrap();
        assert!(other.contains("another build (cli-spec 0123456789abcdef)"), "{other}");
        assert!(other.contains(&opfor_vfs::cli_spec::fingerprint()), "{other}");
        // one that cannot run
        assert!(cli_identity_problem(cli, Err("not found".into())).is_some());
        // a missing file is refused too (Command fails)
        assert!(check_cli_identity(Path::new("no/such/opfor-cli.exe")).is_err());
    }

    #[test]
    fn validate_install_paths_rejects_missing_enabled_sources() {
        let mut app = SetupApp {
            opfor_dir: r"C:\OPFOR".into(),
            bfbc2_dir: String::new(),
            bfbc1_iso: String::new(),
            bf1943_xbla: String::new(),
            onslaught_dir: String::new(),
            bfbc2_xbox: String::new(),
            enable_vietnam: false,
            enable_bfbc1: true,
            enable_bf1943: false,
            enable_onslaught: false,
            bfbc1_mode: Bfbc1Mode::Oasis,
            weapon_shaders: WeaponShaders::Donor,
            enable_bf1943plus: false,
            commands: opfor_vfs::CommandSettings::default(),
            uninstall_scope: UninstallScope::All,
            keep_settings: true,
            launch_after: false,
            auto_launched: false,
            progress: Arc::new(Mutex::new(SharedProgress::default())),
        };
        let err = app.validate_install_paths().unwrap_err();
        assert!(err.contains("BFBC2"), "expected BFBC2 error, got: {err}");

        let tmp = std::env::temp_dir();
        app.bfbc2_dir = tmp.to_string_lossy().into_owned();
        let err_bc1 = app.validate_install_paths().unwrap_err();
        assert!(err_bc1.contains("BFBC1"), "expected BFBC1 ISO error, got: {err_bc1}");

        app.enable_bfbc1 = false;
        app.enable_bf1943 = true;
        let err_43 = app.validate_install_paths().unwrap_err();
        assert!(err_43.contains("BF1943"), "expected BF1943 XBLA error, got: {err_43}");

        app.enable_bf1943 = false;
        app.enable_onslaught = true;
        let err_ons = app.validate_install_paths().unwrap_err();
        assert!(
            err_ons.contains("Onslaught"),
            "expected Onslaught dir error, got: {err_ons}"
        );

        app.enable_onslaught = false;
        assert!(app.validate_install_paths().is_ok());
    }
}
