//! mp — render Markdown in the terminal.

mod highlight;
mod parse;
mod render;
mod style;
mod wrap;

use std::env;
use std::fs;
use std::io::{self, IsTerminal, Read, Write};
use std::process::{Command, ExitCode, Stdio};

use render::Renderer;
use style::{DARK, LIGHT, Painter, Theme};

const USAGE: &str = "\
Usage: mp [OPTION]... [FILE]...
Render Markdown FILEs to standard output as formatted terminal text.

With no FILE, or when FILE is -, read standard input.

Options:
  -w, --width=COLS     wrap output at COLS columns (default: terminal width)
  -p, --pager          send output through a pager ($MP_PAGER, $PAGER or less)
      --no-pager       do not use a pager; overrides an earlier -p
  -c, --color[=WHEN]   colorize output; WHEN is auto (default), always or never
  -t, --theme=THEME    colour theme: dark (default) or light
  -h, --help           display this help and exit
  -V, --version        output version information and exit

When standard output is not a terminal, colour is off unless --color=always
is given, so `mp README.md | less` and `mp README.md > out.txt` give plain text.

Environment:
  NO_COLOR    if set and not empty, same as --color=never (when WHEN is auto)
  MP_THEME    default theme (dark or light)
  MP_PAGER    pager command, used instead of PAGER
  COLUMNS     width to use when output is not a terminal

Exit status: 0 on success, 1 if a FILE could not be read, 2 on usage error.

Full documentation: man mp, or <https://gridcell.github.io/mp/>
Report bugs to: <https://github.com/gridcell/mp/issues>";

#[derive(PartialEq)]
enum When {
    Auto,
    Always,
    Never,
}

/// What the command line asks for.
enum Cmd {
    Render(Opts),
    Help,
    Version,
}

struct Opts {
    width: Option<usize>,
    pager: bool,
    color: When,
    theme: Option<&'static Theme>,
    files: Vec<String>,
}

fn usage_error(msg: &str) -> ExitCode {
    eprintln!("mp: {msg}");
    eprintln!("Try 'mp --help' for more information.");
    ExitCode::from(2)
}

fn parse_theme(s: &str) -> Result<&'static Theme, String> {
    match s {
        "dark" => Ok(&DARK),
        "light" => Ok(&LIGHT),
        _ => Err(format!("invalid theme '{s}' (expected 'dark' or 'light')")),
    }
}

/// Parse command-line arguments in the usual GNU style: short options can be
/// grouped (`-pw80`), long options take `--opt=val` or `--opt val`, and `--`
/// ends option processing.
fn parse_args(args: Vec<String>) -> Result<Cmd, String> {
    let mut o = Opts {
        width: None,
        pager: false,
        color: When::Auto,
        theme: None,
        files: Vec::new(),
    };
    let mut it = args.into_iter();
    let mut only_files = false;

    let width = |v: &str| -> Result<usize, String> {
        v.parse::<usize>()
            .ok()
            .filter(|n| *n > 0)
            .ok_or_else(|| format!("invalid width '{v}'"))
    };
    let when = |v: &str| -> Result<When, String> {
        match v {
            "auto" | "tty" | "if-tty" => Ok(When::Auto),
            "always" | "yes" | "force" => Ok(When::Always),
            "never" | "no" | "none" => Ok(When::Never),
            _ => Err(format!("invalid argument '{v}' for '--color'")),
        }
    };

    while let Some(arg) = it.next() {
        if only_files || arg == "-" || !arg.starts_with('-') {
            o.files.push(arg);
        } else if arg == "--" {
            only_files = true;
        } else if let Some(long) = arg.strip_prefix("--") {
            let (name, val) = match long.split_once('=') {
                Some((n, v)) => (n, Some(v.to_string())),
                None => (long, None),
            };
            let need = |it: &mut std::vec::IntoIter<String>| {
                val.clone()
                    .or_else(|| it.next())
                    .ok_or_else(|| format!("option '--{name}' requires an argument"))
            };
            match name {
                "width" => o.width = Some(width(&need(&mut it)?)?),
                "pager" => o.pager = true,
                "no-pager" => o.pager = false,
                "color" | "colour" => o.color = val.as_deref().map_or(Ok(When::Always), when)?,
                "theme" => o.theme = Some(parse_theme(&need(&mut it)?)?),
                "help" => return Ok(Cmd::Help),
                "version" => return Ok(Cmd::Version),
                _ => return Err(format!("unrecognized option '--{name}'")),
            }
        } else {
            let flags = &arg[1..];
            for (i, c) in flags.char_indices() {
                let rest = &flags[i + c.len_utf8()..];
                let mut value = || -> Result<String, String> {
                    if rest.is_empty() {
                        it.next()
                            .ok_or_else(|| format!("option requires an argument -- '{c}'"))
                    } else {
                        Ok(rest.to_string())
                    }
                };
                match c {
                    'p' => o.pager = true,
                    'h' => return Ok(Cmd::Help),
                    'V' => return Ok(Cmd::Version),
                    'w' => {
                        o.width = Some(width(&value()?)?);
                        break;
                    }
                    't' => {
                        o.theme = Some(parse_theme(&value()?)?);
                        break;
                    }
                    'c' => {
                        // Like --color, the argument is optional and must be attached.
                        o.color = if rest.is_empty() {
                            When::Always
                        } else {
                            when(rest)?
                        };
                        break;
                    }
                    _ => return Err(format!("invalid option -- '{c}'")),
                }
            }
        }
    }
    if o.files.is_empty() {
        o.files.push("-".into());
    }
    Ok(Cmd::Render(o))
}

/// Print the text for --help or --version. A closed pipe (`mp --help | head`)
/// is not an error, but any other write failure is.
fn print_info(text: &str) -> ExitCode {
    let mut out = io::stdout().lock();
    match writeln!(out, "{text}").and_then(|()| out.flush()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) if e.kind() == io::ErrorKind::BrokenPipe => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("mp: write error: {e}");
            ExitCode::from(1)
        }
    }
}

fn env_nonempty(name: &str) -> Option<String> {
    env::var(name).ok().filter(|v| !v.is_empty())
}

/// Guess a theme from COLORFGBG ("fg;bg"), which some terminals set.
fn detect_theme() -> &'static Theme {
    if let Some(t) = env_nonempty("MP_THEME").and_then(|t| parse_theme(&t).ok()) {
        return t;
    }
    let light_bg = env_nonempty("COLORFGBG")
        .and_then(|v| v.rsplit(';').next().and_then(|b| b.parse::<u8>().ok()))
        .is_some_and(|bg| bg == 7 || bg == 15);
    if light_bg { &LIGHT } else { &DARK }
}

fn read_input(path: &str) -> io::Result<String> {
    let mut buf = Vec::new();
    if path == "-" {
        io::stdin().lock().read_to_end(&mut buf)?;
    } else {
        buf = fs::read(path)?;
    }
    Ok(String::from_utf8_lossy(&buf).into_owned())
}

fn describe(e: &io::Error) -> String {
    match e.kind() {
        io::ErrorKind::NotFound => "No such file or directory".into(),
        io::ErrorKind::PermissionDenied => "Permission denied".into(),
        io::ErrorKind::IsADirectory => "Is a directory".into(),
        _ => e.to_string(),
    }
}

fn spawn_pager() -> Option<std::process::Child> {
    let cmd = env_nonempty("MP_PAGER")
        .or_else(|| env_nonempty("PAGER"))
        .unwrap_or_else(|| "less".into());
    let mut c = Command::new("sh");
    c.arg("-c").arg(&cmd).stdin(Stdio::piped());
    if env::var_os("LESS").is_none() {
        // Pass colours through, quit if it fits on one screen, keep output.
        c.env("LESS", "FRX");
    }
    match c.spawn() {
        Ok(child) => Some(child),
        Err(e) => {
            eprintln!("mp: cannot run pager '{cmd}': {e}");
            None
        }
    }
}

fn main() -> ExitCode {
    let opts = match parse_args(env::args().skip(1).collect()) {
        Ok(Cmd::Render(o)) => o,
        Ok(Cmd::Help) => return print_info(USAGE),
        Ok(Cmd::Version) => return print_info(concat!("mp ", env!("CARGO_PKG_VERSION"))),
        Err(msg) => return usage_error(&msg),
    };

    let tty = io::stdout().is_terminal();
    let color = match opts.color {
        When::Always => true,
        When::Never => false,
        When::Auto => {
            tty && env_nonempty("NO_COLOR").is_none()
                && env::var("TERM").map_or(true, |t| t != "dumb")
        }
    };
    let width = opts
        .width
        .or_else(|| {
            tty.then(|| terminal_size::terminal_size().map(|(w, _)| w.0 as usize))
                .flatten()
        })
        .or_else(|| env_nonempty("COLUMNS").and_then(|c| c.parse().ok()))
        .unwrap_or(80);
    let truecolor = env::var("COLORTERM").is_ok_and(|v| v == "truecolor" || v == "24bit");
    let theme = opts.theme.unwrap_or_else(detect_theme);
    let renderer = Renderer::new(theme, Painter { color, truecolor });

    let mut pager = if opts.pager && tty {
        spawn_pager()
    } else {
        None
    };
    let mut out: Box<dyn Write> = match pager.as_mut().and_then(|p| p.stdin.take()) {
        Some(stdin) => Box::new(io::BufWriter::new(stdin)),
        None => Box::new(io::BufWriter::new(io::stdout().lock())),
    };

    let mut status = ExitCode::SUCCESS;
    let mut first = true;
    let mut result = Ok(());
    for path in &opts.files {
        let src = match read_input(path) {
            Ok(s) => s,
            Err(e) => {
                eprintln!("mp: {path}: {}", describe(&e));
                status = ExitCode::from(1);
                continue;
            }
        };
        let blocks = parse::parse(&src);
        let mut text = String::new();
        if !first {
            text.push('\n');
        }
        first = false;
        for line in renderer.render(&blocks, width) {
            text.push_str(&line);
            text.push('\n');
        }
        result = out.write_all(text.as_bytes());
        if result.is_err() {
            break;
        }
    }
    if result.is_ok() {
        result = out.flush();
    }
    drop(out);
    if let Some(mut p) = pager {
        let _ = p.wait();
    }
    match result {
        // A closed pipe (`mp file | head`) is not an error worth reporting.
        Err(e) if e.kind() == io::ErrorKind::BrokenPipe => status,
        Err(e) => {
            eprintln!("mp: write error: {e}");
            ExitCode::from(1)
        }
        Ok(()) => status,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(a: &[&str]) -> Result<Cmd, String> {
        parse_args(a.iter().map(|s| s.to_string()).collect())
    }

    fn opts(a: &[&str]) -> Opts {
        match args(a) {
            Ok(Cmd::Render(o)) => o,
            Ok(_) => panic!("{a:?}: expected options, got help or version"),
            Err(e) => panic!("{a:?}: {e}"),
        }
    }

    /// The long options that `--help` lists, for example `--width`.
    fn long_options() -> Vec<&'static str> {
        let opts: Vec<&str> = USAGE
            .lines()
            .filter(|l| l.trim_start().starts_with('-'))
            .flat_map(|l| l.split([' ', ',']))
            .filter(|w| w.starts_with("--"))
            .map(|w| w.split(['=', '[']).next().unwrap())
            .collect();
        assert!(opts.contains(&"--width") && opts.contains(&"--no-pager"));
        opts
    }

    #[test]
    fn no_file_means_standard_input() {
        assert_eq!(opts(&[]).files, ["-"]);
        assert_eq!(opts(&["-", "a.md"]).files, ["-", "a.md"]);
    }

    #[test]
    fn short_options_can_be_grouped() {
        let o = opts(&["-pw80", "a.md"]);
        assert!(o.pager);
        assert_eq!(o.width, Some(80));
        assert_eq!(o.files, ["a.md"]);
    }

    #[test]
    fn option_arguments_can_be_attached_or_separate() {
        assert_eq!(opts(&["--width=60"]).width, Some(60));
        assert_eq!(opts(&["--width", "60"]).width, Some(60));
        assert_eq!(opts(&["-w", "60"]).width, Some(60));
        assert_ne!(DARK.syntax, LIGHT.syntax);
        assert_eq!(opts(&["-tlight"]).theme.unwrap().syntax, LIGHT.syntax);
        assert_eq!(
            opts(&["--theme", "dark"]).theme.unwrap().syntax,
            DARK.syntax
        );
    }

    #[test]
    fn color_argument_is_optional() {
        assert!(opts(&[]).color == When::Auto);
        assert!(opts(&["-c"]).color == When::Always);
        assert!(opts(&["--color=never"]).color == When::Never);
        assert!(opts(&["-cnever"]).color == When::Never);
        // A separate word is a file, as with ls(1).
        let o = opts(&["--color", "never"]);
        assert!(o.color == When::Always);
        assert_eq!(o.files, ["never"]);
    }

    #[test]
    fn no_pager_overrides_pager() {
        assert!(opts(&["-p"]).pager);
        assert!(!opts(&["-p", "--no-pager"]).pager);
    }

    #[test]
    fn double_dash_ends_options() {
        let o = opts(&["--", "-p", "--help"]);
        assert!(!o.pager);
        assert_eq!(o.files, ["-p", "--help"]);
    }

    #[test]
    fn help_and_version() {
        assert!(matches!(args(&["--help"]), Ok(Cmd::Help)));
        assert!(matches!(args(&["-h"]), Ok(Cmd::Help)));
        assert!(matches!(args(&["--version"]), Ok(Cmd::Version)));
        assert!(matches!(args(&["-V"]), Ok(Cmd::Version)));
    }

    #[test]
    fn usage_errors() {
        for bad in [
            &["--bogus"][..],
            &["-x"],
            &["-w"],
            &["--width"],
            &["--width=0"],
            &["--width=wide"],
            &["--theme=blue"],
            &["--color=sometimes"],
        ] {
            assert!(args(bad).is_err(), "{bad:?} should be a usage error");
        }
    }

    #[test]
    fn man_page_matches_the_program() {
        let man = include_str!("../doc/mp.1");
        let version = concat!("\"mp ", env!("CARGO_PKG_VERSION"), "\"");
        assert!(
            man.contains(version),
            "doc/mp.1: .TH does not have {version}"
        );
        for opt in long_options() {
            let roff = opt.replace('-', "\\-");
            assert!(man.contains(&roff), "doc/mp.1 does not document {opt}");
        }
    }

    #[test]
    fn completions_have_every_option() {
        let bash = include_str!("../completions/mp.bash");
        let zsh = include_str!("../completions/_mp");
        let fish = include_str!("../completions/mp.fish");
        for opt in long_options() {
            assert!(bash.contains(opt), "completions/mp.bash: no {opt}");
            assert!(zsh.contains(opt), "completions/_mp: no {opt}");
            let name = format!("-l {}", opt.trim_start_matches("--"));
            assert!(fish.contains(&name), "completions/mp.fish: no {opt}");
        }
    }
}
