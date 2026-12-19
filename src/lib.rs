//! dpkg-buildtree — clean dpkg-generated artifacts from a build tree.
//!
//! Byte-compatible port of the reference perl tool (dpkg 1.22.6),
//! including `Dpkg::BuildTree::clean` and `Dpkg::Source::Functions::erasedir`
//! semantics: `unlink` failures are ignored, `debian/tmp` is removed via
//! `rm -rf --` resolved through PATH, and perl `die` exit codes propagate
//! `$!`/`$?` (ENOTTY=25 after the first non-tty diagnostic ioctl).

#![forbid(unsafe_code)]

use std::io::{IsTerminal, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

pub const PROG: &str = "dpkg-buildtree";
const PROGVERSION: &str = "1.22.6";

const FILES: [&str; 4] = [
    "debian/files",
    "debian/files.new",
    "debian/substvars",
    "debian/substvars.new",
];
const DIRS: [&str; 1] = ["debian/tmp"];

struct Ctx<'a> {
    prog: &'a str,
    out: &'a mut dyn Write,
    err: &'a mut dyn Write,
    /// perl `$!` — errno left behind by the last failed syscall or by the
    /// one-time `-t` ioctl inside `Dpkg::ErrorHandling::setup_color`.
    bang: i32,
    /// perl `$?` — raw wait status of the last `system()` child.
    qmarks: i32,
    /// `state $use_color` inside `report_pretty` — resolved lazily on the
    /// first report call by `setup_color`.
    use_color: Option<bool>,
}

impl<'a> Ctx<'a> {
    /// `state $use_color = setup_color()` inside `report_pretty` — runs
    /// once, on the first report. `DPKG_COLORS=always` colors without any
    /// `-t` ioctl; `auto`/unset runs `-t *STDOUT or -t *STDERR` (a failed
    /// `-t` leaves `$! = ENOTTY`, and a successful `-t` does not clear it);
    /// any other value never colors and never ioctls.
    fn setup_color(&mut self) -> bool {
        if let Some(c) = self.use_color {
            return c;
        }
        let mode = std::env::var("DPKG_COLORS").unwrap_or_else(|_| "auto".into());
        let color = match mode.as_str() {
            "always" => true,
            "auto" => {
                let out_tty = std::io::stdout().is_terminal();
                if !out_tty {
                    self.bang = 25; // ENOTTY
                }
                out_tty || std::io::stderr().is_terminal()
            }
            _ => false,
        };
        self.use_color = Some(color);
        color
    }

    /// `Term::ANSIColor::colored($msg, $attrs)`.
    fn colored(msg: &str, attrs: &str) -> String {
        let codes = match attrs {
            "bold" => "1",
            "bold red" => "1;31",
            "bold yellow" => "1;33",
            _ => return msg.to_string(),
        };
        format!("\x1b[{}m{}\x1b[0m", codes, msg)
    }

    /// `Dpkg::ErrorHandling::report` — `"$progname$typename: $msg\n"` where
    /// progname is `bold`-colored `"<prog>: "` and typename is its
    /// report-mode name/color when color is enabled.
    fn report(&mut self, name: &str, attrs: &str, msg: &str) {
        let color = self.setup_color();
        let prog = if color {
            Self::colored(&format!("{}: ", self.prog), "bold")
        } else {
            format!("{}: ", self.prog)
        };
        let ty = if color {
            Self::colored(name, attrs)
        } else {
            name.to_string()
        };
        let _ = writeln!(self.err, "{}{}: {}", prog, ty, msg);
    }

    /// perl `warn` — deduplicated per unique message+location.
    fn perl_warn(&mut self, msg: &str) {
        let _ = writeln!(self.err, "{}", msg);
    }

    /// perl `die report(ERROR, ...)` — exits `$!` else `$?>>8` else 255.
    fn die(&mut self, kind_msg: String) -> i32 {
        self.report("error", "bold red", &kind_msg);
        if self.bang != 0 {
            self.bang
        } else if self.qmarks >> 8 != 0 {
            self.qmarks >> 8
        } else {
            255
        }
    }

    /// `usageerr` — warn report + help hint, always exit 2.
    fn usageerr(&mut self, msg: &str) -> i32 {
        self.report("error", "bold red", msg);
        let _ = writeln!(self.err, "\nUse --help for program usage information.");
        2
    }
}

fn errno_str(e: &std::io::Error) -> String {
    let raw = e.raw_os_error().unwrap_or(0);
    let s = std::io::Error::from_raw_os_error(raw).to_string();
    s.strip_suffix(&format!(" (os error {})", raw))
        .unwrap_or(&s)
        .to_string()
}

fn is_enoent(e: &std::io::Error) -> bool {
    e.raw_os_error() == Some(2)
}

/// `Dpkg::Source::Functions::erasedir`.
fn erasedir(ctx: &mut Ctx, dir: &Path) -> i32 {
    // lstat — ENOENT returns silently; other errors are fatal.
    if let Err(e) = std::fs::symlink_metadata(dir) {
        if is_enoent(&e) {
            return 0;
        }
        ctx.bang = e.raw_os_error().unwrap_or(0);
        let en = errno_str(&e);
        let msg = format!(
            "cannot stat directory {} (before removal): {}",
            dir.display(),
            en
        );
        return ctx.die(msg);
    }

    // system 'rm', '-rf', '--', $dir  (list form — PATH lookup, no shell)
    let status = Command::new("rm")
        .arg("-rf")
        .arg("--")
        .arg(dir)
        .stdin(Stdio::null())
        .status();
    match status {
        Ok(st) => {
            #[cfg(unix)]
            {
                use std::os::unix::process::ExitStatusExt;
                ctx.qmarks = st
                    .code()
                    .map(|c| c << 8)
                    .unwrap_or_else(|| st.signal().unwrap_or(0));
            }
            #[cfg(not(unix))]
            {
                ctx.qmarks = st.code().unwrap_or(1) << 8;
            }
            if ctx.qmarks != 0 {
                // POSIX::WIFEXITED / WIFSIGNALED decode of $?.
                let exited = ctx.qmarks & 0x7f == 0;
                let msg = if exited {
                    format!(
                        "rm -rf {} subprocess returned exit status {}",
                        dir.display(),
                        ctx.qmarks >> 8
                    )
                } else {
                    let sig = ctx.qmarks & 0x7f;
                    if sig == 0 || sig == 0x7f {
                        format!(
                            "rm -rf {} subprocess failed with unknown status code {}",
                            dir.display(),
                            ctx.qmarks
                        )
                    } else {
                        format!(
                            "rm -rf {} subprocess was killed by signal {}",
                            dir.display(),
                            sig
                        )
                    }
                };
                return ctx.die(msg);
            }
        }
        Err(_) => {
            // system() failed to exec — perl leaves $? = -1.
            ctx.qmarks = -1;
            return ctx.die(format!(
                "rm -rf {} subprocess failed with unknown status code -1",
                dir.display()
            ));
        }
    }

    // stat (follows symlinks) — ENOENT returns; still existing is fatal.
    match std::fs::metadata(dir) {
        Err(e) => {
            if is_enoent(&e) {
                return 0;
            }
            ctx.bang = e.raw_os_error().unwrap_or(0);
            let en = errno_str(&e);
            let msg = format!(
                "unable to check for removal of directory '{}': {}",
                dir.display(),
                en
            );
            ctx.die(msg)
        }
        Ok(_) => {
            let msg = format!("rm -rf failed to remove '{}'", dir.display());
            ctx.die(msg)
        }
    }
}

fn version(ctx: &mut Ctx) -> i32 {
    let _ = writeln!(ctx.out, "Debian {} version {}.", ctx.prog, PROGVERSION);
    let _ = write!(
        ctx.out,
        "\nThis is free software; see the GNU General Public License version 2 or\n\
         later for copying conditions. There is NO warranty.\n"
    );
    0
}

fn usage(ctx: &mut Ctx) -> i32 {
    let _ = write!(
        ctx.out,
        "Usage: {} [<command>]\n\nCommands:\n  clean              clean dpkg generated artifacts from the build tree.\n  --help             show this help message.\n  --version          show the version.\n",
        ctx.prog
    );
    0
}

/// `dpkg-buildtree [<command>]` — perl `main`.
pub fn execute(args: &[String], prog: &str, out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    let mut ctx = Ctx {
        prog,
        out,
        err,
        bang: 0,
        qmarks: 0,
        use_color: None,
    };

    let mut action: Option<String> = None;
    for arg in args {
        if arg == "clean" {
            if action.is_some() {
                // usageerr(..., $1, $action): $1 is always undef here —
                // the sprintf warns about $args[0] then prints it empty.
                ctx.perl_warn(
                    "Use of uninitialized value $args[0] in sprintf at \
                     /usr/share/perl5/Dpkg/ErrorHandling.pm line 282.",
                );
                return ctx.usageerr(&format!(
                    "two commands specified:  and {}",
                    action.as_deref().unwrap_or("")
                ));
            }
            action = Some(arg.clone());
        } else if arg == "-?" || arg == "--help" {
            return usage(&mut ctx);
        } else if arg == "--version" {
            return version(&mut ctx);
        } else {
            return ctx.usageerr(&format!("unknown option '{}'", arg));
        }
    }

    if action.is_none() {
        return ctx.usageerr("missing action");
    }

    // Dpkg::BuildTree->new() — getcwd() returns undef on failure.
    let cwd = std::env::current_dir().ok();
    let buildtree: String = cwd
        .as_ref()
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_default();

    // clean(): `return unless -f "$buildtree/debian/control";`
    // An undef $buildtree warns once at BuildTree.pm line 83.
    if cwd.is_none() {
        ctx.perl_warn(
            "Use of uninitialized value $buildtree in concatenation (.) or string \
             at /usr/share/perl5/Dpkg/BuildTree.pm line 83.",
        );
    }
    let control = PathBuf::from(format!("{}/debian/control", buildtree));
    if !control.is_file() {
        return 0;
    }

    for f in FILES {
        let _ = std::fs::remove_file(format!("{}/{}", buildtree, f));
    }
    for d in DIRS {
        let rc = erasedir(&mut ctx, Path::new(&format!("{}/{}", buildtree, d)));
        if rc != 0 {
            return rc;
        }
    }
    0
}
